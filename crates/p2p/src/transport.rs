//! Unified frame-level transport for BEP message exchange.
//!
//! BEP messages are produced by [`crate::protocol::encode_message`] as complete length-prefixed byte frames: the first four bytes carry the body length and the remainder is the encoded message body. The [`Transport`] trait carries them over whatever connects two peers, so the BEP session loop does not need to know which it is:
//!
//! - direct TLS over TCP ([`TlsTransport`]),
//! - QUIC over a UDP socket that a hole punch opened ([`crate::punched::PunchedTransport`]),
//! - a WebSocket through a relay ([`RelayTransport`]), whose frames the relay can read. A session is therefore sealed before it is run over one.
//!
//! Each adapter splits into a [`TransportReader`] / [`TransportWriter`] pair so the session can drive a concurrent reader task and a writer task independently.
//!
//! `Transport` operates at the frame level, not the byte level, because a relay message already has boundaries of its own: re-splitting a stream the lower layer already split would be wasted work and a source of framing bugs. An adapter over a byte stream ([`StreamFrameReader`], [`StreamFrameWriter`]) reads the length prefix and assembles the body before it returns the frame.

use anyhow::{Context, Result};
use async_trait::async_trait;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::net::TcpStream;
use tokio_rustls::TlsStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::framed::MAX_FRAME_BODY;
use crate::relay::RelayConnection;

/// Read half of a frame-level transport.
///
/// Each [`Self::recv_frame`] call returns exactly one BEP frame in
/// the `[4-byte big-endian length][body]` shape expected by
/// [`crate::protocol::decode_message`]. Returns `Ok(None)` on clean
/// transport close so the session loop can distinguish a graceful
/// shutdown from a real error.
#[async_trait]
pub trait TransportReader: Send {
    /// Receive one BEP frame.
    ///
    /// Returns `Ok(None)` when the peer closes the underlying
    /// transport cleanly.
    async fn recv_frame(&mut self) -> Result<Option<Vec<u8>>>;
}

/// Write half of a frame-level transport.
///
/// Each [`Self::send_frame`] call sends one complete BEP frame —
/// the bytes are the output of [`crate::protocol::encode_message`].
#[async_trait]
pub trait TransportWriter: Send {
    /// Send one BEP frame. `frame` is the complete length-prefixed
    /// encoded message.
    async fn send_frame(&mut self, frame: &[u8]) -> Result<()>;

    /// Shut down the write side of the underlying transport.
    ///
    /// Best-effort: callers treat shutdown errors as informational.
    async fn shutdown(&mut self) -> Result<()>;
}

/// Frame-level transport that splits into independent reader and
/// writer halves.
///
/// Implementations carry one [`crate::protocol::encode_message`]-shaped
/// frame per call. The pair of halves can be driven concurrently from
/// separate tasks, which the session loop relies on.
pub trait Transport: Send {
    /// Reader half type.
    type Reader: TransportReader + Send + 'static;
    /// Writer half type.
    type Writer: TransportWriter + Send + 'static;

    /// Split into independent read and write halves.
    fn split(self) -> (Self::Reader, Self::Writer);
}

// ── TLS adapter ──

/// Adapter wrapping a direct TLS stream as a [`Transport`].
///
/// The TLS stream is byte-oriented, so the reader half consumes the
/// four length-prefix bytes, validates the body length against
/// [`MAX_FRAME_BODY`], and assembles the full frame in a single
/// allocation before returning it. The writer half writes the
/// caller-provided frame verbatim (its length prefix is already
/// present) and flushes before returning.
#[derive(Debug)]
pub struct TlsTransport {
    stream: TlsStream<TcpStream>,
}

impl TlsTransport {
    /// Wrap a fully-handshaken TLS stream.
    #[must_use]
    pub const fn new(stream: TlsStream<TcpStream>) -> Self {
        Self { stream }
    }
}

impl Transport for TlsTransport {
    type Reader = StreamFrameReader<ReadHalf<TlsStream<TcpStream>>>;
    type Writer = StreamFrameWriter<WriteHalf<TlsStream<TcpStream>>>;

    fn split(self) -> (Self::Reader, Self::Writer) {
        let (reader, writer) = tokio::io::split(self.stream);
        (
            StreamFrameReader::new(reader),
            StreamFrameWriter::new(writer),
        )
    }
}

/// Reads BEP frames off a byte stream, such as the read half of a TLS or QUIC stream.
#[derive(Debug)]
pub struct StreamFrameReader<R> {
    inner: R,
}

impl<R> StreamFrameReader<R> {
    /// Read frames from `inner`, which must be at the start of one.
    pub const fn new(inner: R) -> Self {
        Self { inner }
    }
}

#[async_trait]
impl<R: AsyncRead + Unpin + Send> TransportReader for StreamFrameReader<R> {
    async fn recv_frame(&mut self) -> Result<Option<Vec<u8>>> {
        let mut len_buf = [0u8; 4];
        match self.inner.read_exact(&mut len_buf).await {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e).context("reading BEP frame length"),
        }
        let body_len = u32::from_be_bytes(len_buf) as usize;
        if body_len > MAX_FRAME_BODY {
            anyhow::bail!("BEP frame body length {body_len} exceeds limit {MAX_FRAME_BODY}");
        }
        let mut frame = vec![0u8; 4 + body_len];
        let (header, body) = frame.split_at_mut(4);
        header.copy_from_slice(&len_buf);
        self.inner
            .read_exact(body)
            .await
            .context("reading BEP frame body")?;
        Ok(Some(frame))
    }
}

/// Writes BEP frames to a byte stream, such as the write half of a TLS or QUIC stream.
#[derive(Debug)]
pub struct StreamFrameWriter<W> {
    inner: W,
}

impl<W> StreamFrameWriter<W> {
    /// Write frames to `inner`.
    pub const fn new(inner: W) -> Self {
        Self { inner }
    }

    /// The stream the frames go to.
    pub const fn get_ref(&self) -> &W {
        &self.inner
    }
}

#[async_trait]
impl<W: AsyncWrite + Unpin + Send> TransportWriter for StreamFrameWriter<W> {
    async fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        self.inner
            .write_all(frame)
            .await
            .context("writing BEP frame")?;
        self.inner.flush().await.context("flushing BEP frame")?;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<()> {
        self.inner
            .shutdown()
            .await
            .context("shutting down the stream")
    }
}

// ── Relay adapter ──

type RelaySocket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Adapter wrapping a [`RelayConnection`] as a [`Transport`].
///
/// One WebSocket binary message carries one frame, which this adapter passes through as it is. The relay can read whatever it is given, so a session is never run over this directly: the caller seals it first.
pub struct RelayTransport {
    socket: RelaySocket,
}

impl std::fmt::Debug for RelayTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RelayTransport").finish_non_exhaustive()
    }
}

impl RelayTransport {
    /// Wrap an authenticated relay connection, taking its WebSocket over. The length prefix of [`RelayConnection::send`] is not used: each binary message *is* one frame.
    pub fn new(connection: RelayConnection) -> Self {
        Self {
            socket: connection.into_socket(),
        }
    }
}

impl Transport for RelayTransport {
    type Reader = RelayTransportReader;
    type Writer = RelayTransportWriter;

    fn split(self) -> (Self::Reader, Self::Writer) {
        // The halves share the socket only for the length of one poll, so a reader waiting for the peer does not hold up the writer.
        let (sink, stream) = self.socket.split();
        (
            RelayTransportReader { socket: stream },
            RelayTransportWriter { socket: sink },
        )
    }
}

/// Read half of [`RelayTransport`].
pub struct RelayTransportReader {
    socket: SplitStream<RelaySocket>,
}

impl std::fmt::Debug for RelayTransportReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RelayTransportReader")
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl TransportReader for RelayTransportReader {
    async fn recv_frame(&mut self) -> Result<Option<Vec<u8>>> {
        while let Some(message) = self.socket.next().await {
            let msg = message.context("receiving relay WebSocket message")?;
            match msg {
                Message::Binary(bytes) => return Ok(Some(bytes.to_vec())),
                Message::Close(_) => return Ok(None),
                Message::Ping(_) | Message::Pong(_) => {
                    // Skip keep-alives and wait for the next message.
                }
                Message::Text(_) | Message::Frame(_) => {
                    anyhow::bail!("relay sent non-binary BEP frame")
                }
            }
        }
        // Stream ended without a close frame — treat as clean EOF.
        Ok(None)
    }
}

/// Write half of [`RelayTransport`].
pub struct RelayTransportWriter {
    socket: SplitSink<RelaySocket, Message>,
}

impl std::fmt::Debug for RelayTransportWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RelayTransportWriter")
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl TransportWriter for RelayTransportWriter {
    async fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        self.socket
            .send(Message::Binary(frame.to_vec().into()))
            .await
            .context("sending relay BEP frame")
    }

    async fn shutdown(&mut self) -> Result<()> {
        // Best-effort close — dropping the WebSocket is also valid.
        let _ = self.socket.close().await;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    use tokio::sync::mpsc;

    /// In-memory `Transport` pair backed by `mpsc` channels.
    ///
    /// One side's `send_frame` lands in the other side's `recv_frame` queue.
    /// Both sides shut down by dropping their senders. Used by unit tests for
    /// the BEP session loop — no sockets involved.
    #[derive(Debug)]
    pub struct ChannelTransport {
        tx: mpsc::UnboundedSender<Vec<u8>>,
        rx: mpsc::UnboundedReceiver<Vec<u8>>,
    }

    impl ChannelTransport {
        #[must_use]
        pub fn pair() -> (Self, Self) {
            let (a_tx, b_rx) = mpsc::unbounded_channel();
            let (b_tx, a_rx) = mpsc::unbounded_channel();
            (Self { tx: a_tx, rx: a_rx }, Self { tx: b_tx, rx: b_rx })
        }
    }

    impl Transport for ChannelTransport {
        type Reader = ChannelTransportReader;
        type Writer = ChannelTransportWriter;

        fn split(self) -> (Self::Reader, Self::Writer) {
            (
                ChannelTransportReader { rx: self.rx },
                ChannelTransportWriter { tx: self.tx },
            )
        }
    }

    #[derive(Debug)]
    pub struct ChannelTransportReader {
        rx: mpsc::UnboundedReceiver<Vec<u8>>,
    }

    #[async_trait]
    impl TransportReader for ChannelTransportReader {
        async fn recv_frame(&mut self) -> Result<Option<Vec<u8>>> {
            Ok(self.rx.recv().await)
        }
    }

    #[derive(Debug)]
    pub struct ChannelTransportWriter {
        tx: mpsc::UnboundedSender<Vec<u8>>,
    }

    #[async_trait]
    impl TransportWriter for ChannelTransportWriter {
        async fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
            self.tx
                .send(frame.to_vec())
                .map_err(|_| anyhow::anyhow!("channel transport closed"))
        }

        async fn shutdown(&mut self) -> Result<()> {
            Ok(())
        }
    }

    /// Two channel transports must round-trip frames bidirectionally.
    #[tokio::test]
    async fn channel_pair_round_trips_frames() {
        let (a, b) = ChannelTransport::pair();
        let (mut a_r, mut a_w) = a.split();
        let (mut b_r, mut b_w) = b.split();

        a_w.send_frame(b"hello").await.unwrap();
        let got = b_r.recv_frame().await.unwrap().unwrap();
        assert_eq!(got, b"hello");

        b_w.send_frame(b"world").await.unwrap();
        let got = a_r.recv_frame().await.unwrap().unwrap();
        assert_eq!(got, b"world");
    }

    /// Dropping the writer surfaces `Ok(None)` on the matching reader —
    /// the contract for graceful EOF.
    #[tokio::test]
    async fn channel_pair_eof_on_drop() {
        let (a, b) = ChannelTransport::pair();
        let (_a_r, a_w) = a.split();
        let (mut b_r, _b_w) = b.split();
        // Drop A's writer — recv on B sees EOF.
        drop(a_w);
        let got = b_r.recv_frame().await.unwrap();
        assert!(got.is_none(), "expected None on clean EOF");
    }

    /// `RelayTransport` wraps a real WebSocket pair and round-trips a
    /// BEP frame end to end through `FramedSession`. A TCP listener +
    /// tungstenite accept/connect produces a genuine WebSocket on
    /// loopback; the server echoes binary frames back so the client's
    /// `FramedSession<RelayTransport>` can send and receive without a
    /// full relay server.
    #[tokio::test]
    async fn relay_transport_round_trips_bep_frame() {
        use futures_util::StreamExt;
        use tokio::net::TcpListener;
        use tokio_tungstenite::tungstenite::Message;
        use tokio_tungstenite::{accept_async, connect_async};

        use crate::framed::FramedSession;
        use crate::protocol::{BepMessage, Folder};
        use crate::relay::RelayConnection;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        // Server: accept TCP, upgrade to WS, echo binary frames.
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = accept_async(stream).await.unwrap();
            while let Some(result) = ws.next().await {
                match result.unwrap() {
                    Message::Binary(bytes) => {
                        ws.send(Message::Binary(bytes)).await.unwrap();
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
        });

        // Client: connect, upgrade to WS, wrap in RelayTransport.
        let (client_ws, _) = connect_async(format!("ws://{addr}")).await.unwrap();
        let conn = RelayConnection::from_websocket(client_ws);
        let transport = RelayTransport::new(conn);
        let (mut reader, mut writer) = FramedSession::new(transport).split();

        // Round-trip a ClusterConfig message.
        let msg = BepMessage::ClusterConfig {
            folders: vec![Folder {
                id: "relay-test".into(),
                label: "Relay Test".into(),
            }],
            data_token: None,
            index_states: Vec::new(),
        };
        writer.send(&msg).await.unwrap();
        let got = reader.recv().await.unwrap().unwrap();
        assert_eq!(got, msg);

        // Close cleanly.
        writer.shutdown().await.unwrap();
        let _ = server.await;
    }

    /// A reader that waits for the peer must not hold up the writer: both ends of a session wait for the other's first frame while they send their own.
    #[tokio::test]
    async fn relay_transport_sends_while_a_receive_waits() {
        use tokio::net::TcpListener;
        use tokio_tungstenite::{accept_async, connect_async};

        use crate::relay::RelayConnection;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = accept_async(stream).await.unwrap();
            // Answers only once it has been sent something.
            let first = ws.next().await.unwrap().unwrap();
            ws.send(first).await.unwrap();
        });
        let (client, _) = connect_async(format!("ws://{addr}")).await.unwrap();
        let (mut reader, mut writer) =
            RelayTransport::new(RelayConnection::from_websocket(client)).split();
        let receiving = tokio::spawn(async move { reader.recv_frame().await.unwrap() });
        // Long enough for the receive to be waiting on the socket.
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        let exchange = async {
            writer.send_frame(b"hello").await.unwrap();
            receiving.await.unwrap()
        };
        let answer = tokio::time::timeout(std::time::Duration::from_secs(10), exchange).await;
        assert_eq!(answer.unwrap().as_deref(), Some(&b"hello"[..]));
        server.await.unwrap();
    }
}

// Re-export the channel pair for the framed-session tests above us.
// The pair is gated on `cfg(test)`; the parent module's tests reach
// for it via `crate::transport::test_support::ChannelTransport`.
#[cfg(test)]
pub mod test_support {
    pub use super::tests::ChannelTransport;
}
