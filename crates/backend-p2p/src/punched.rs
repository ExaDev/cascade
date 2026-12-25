//! QUIC over a punched UDP flow.
//!
//! A hole punch proves only that datagrams get through: neither who sends them nor that they all arrive. This runs QUIC on the punched socket, so the two ends prove their device ids with the same pinned certificates as a direct connection ([`crate::connection`]), nobody on the path can read or alter what they send, and a frame larger than a datagram, as every block is, arrives whole.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn::{Connection, Endpoint, EndpointConfig, RecvStream, SendStream, TransportConfig};
use tokio::net::UdpSocket;

use crate::connection::{pinned_client_config, pinned_server_config};
use crate::transport::{StreamFrameReader, StreamFrameWriter, Transport, TransportWriter};
use cascade_engine::p2p::identity::DeviceIdentity;

/// How long the two ends may take to prove themselves to each other once the punch succeeded.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a closing end waits for the far end to have received what was sent.
const CLOSING_TIMEOUT: Duration = Duration::from_secs(5);

/// How often an idle connection sends something. A NAT may forget a UDP mapping that carried nothing for 30 seconds, and quinn ends a connection that has been silent as long.
const KEEP_ALIVE: Duration = Duration::from_secs(10);

/// What the dialling end sends first on the session's stream.
const OPENING: [u8; 1] = [0];

/// A punched flow whose far end has proved its device id.
#[derive(Debug)]
pub struct PunchedTransport {
    send: SendStream,
    recv: RecvStream,
}

impl PunchedTransport {
    /// Secure the flow to `remote` that a hole punch opened on `socket`.
    ///
    /// Both ends call this, each naming the other. The one whose device id sorts lower dials.
    ///
    /// # Errors
    ///
    /// The far end did not prove in time that it is `expected_device_id`, or does not accept this device.
    pub async fn establish(
        socket: UdpSocket,
        remote: SocketAddr,
        identity: &DeviceIdentity,
        expected_device_id: &str,
    ) -> Result<Self> {
        tokio::time::timeout(
            HANDSHAKE_TIMEOUT,
            Self::handshake(socket, remote, identity, expected_device_id),
        )
        .await
        .with_context(|| format!("no handshake with {expected_device_id} over the punched flow"))?
    }

    async fn handshake(
        socket: UdpSocket,
        remote: SocketAddr,
        identity: &DeviceIdentity,
        expected_device_id: &str,
    ) -> Result<Self> {
        let mut transport = TransportConfig::default();
        transport.keep_alive_interval(Some(KEEP_ALIVE));
        let transport = Arc::new(transport);
        let dials = identity.device_id.as_str() < expected_device_id;
        let server = if dials {
            None
        } else {
            let tls = pinned_server_config(identity, vec![expected_device_id.to_owned()])?;
            let tls = QuicServerConfig::try_from(tls).context("building the QUIC server config")?;
            let mut config = quinn::ServerConfig::with_crypto(Arc::new(tls));
            config.transport_config(Arc::clone(&transport));
            Some(config)
        };
        let endpoint = Endpoint::new(
            EndpointConfig::default(),
            server,
            socket.into_std().context("taking the punched socket")?,
            Arc::new(quinn::TokioRuntime),
        )
        .context("starting QUIC on the punched socket")?;

        let (send, recv) = if dials {
            let tls = pinned_client_config(identity, expected_device_id)?;
            let tls = QuicClientConfig::try_from(tls).context("building the QUIC client config")?;
            let mut config = quinn::ClientConfig::new(Arc::new(tls));
            config.transport_config(transport);
            let connection = endpoint
                .connect_with(config, remote, "cascade-device")
                .context("dialling over the punched flow")?
                .await
                .context("QUIC handshake over the punched flow")?;
            let (mut send, recv) = connection.open_bi().await.context("opening the stream")?;
            // The far end hears of a stream only with its first byte.
            send.write_all(&OPENING)
                .await
                .context("announcing the stream")?;
            (send, recv)
        } else {
            let connection = accept(&endpoint).await?;
            let (send, mut recv) = connection
                .accept_bi()
                .await
                .context("waiting for the stream")?;
            let mut opening = OPENING;
            recv.read_exact(&mut opening)
                .await
                .context("reading the stream's opening")?;
            (send, recv)
        };
        Ok(Self { send, recv })
    }
}

/// The first connection whose far end proves itself. Anyone can send datagrams to the socket, so a handshake that fails does not end the wait for the peer's.
async fn accept(endpoint: &Endpoint) -> Result<Connection> {
    loop {
        let incoming = endpoint
            .accept()
            .await
            .context("the punched socket was closed")?;
        match incoming.await {
            Ok(connection) => return Ok(connection),
            Err(error) => {
                tracing::debug!(%error, "refused a handshake over the punched flow");
            }
        }
    }
}

impl Transport for PunchedTransport {
    type Reader = StreamFrameReader<RecvStream>;
    type Writer = PunchedWriter;

    fn split(self) -> (Self::Reader, Self::Writer) {
        (
            StreamFrameReader::new(self.recv),
            PunchedWriter(StreamFrameWriter::new(self.send)),
        )
    }
}

/// Write half of [`PunchedTransport`].
#[derive(Debug)]
pub struct PunchedWriter(StreamFrameWriter<SendStream>);

#[async_trait]
impl TransportWriter for PunchedWriter {
    async fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        self.0.send_frame(frame).await
    }

    /// Returns once the far end has everything that was sent, since what it lacks is lost with the connection, or after a bounded wait.
    async fn shutdown(&mut self) -> Result<()> {
        self.0.shutdown().await?;
        tokio::time::timeout(CLOSING_TIMEOUT, self.0.get_ref().stopped())
            .await
            .context("the peer did not acknowledge the last frames")?
            .context("the connection was lost before the last frames arrived")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framed::FramedSession;
    use crate::protocol::BepMessage;
    use cascade_engine::p2p::block::BlockHash;

    async fn sockets() -> ((UdpSocket, SocketAddr), (UdpSocket, SocketAddr)) {
        let a = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let b = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let (to_a, to_b) = (a.local_addr().unwrap(), b.local_addr().unwrap());
        ((a, to_b), (b, to_a))
    }

    /// The largest block a peer sends is far larger than a datagram.
    #[tokio::test]
    async fn a_block_crosses_a_punched_flow_both_ways() {
        let (a, b) = (
            DeviceIdentity::generate().unwrap(),
            DeviceIdentity::generate().unwrap(),
        );
        let ((socket_a, to_b), (socket_b, to_a)) = sockets().await;
        let (at_a, at_b) = tokio::join!(
            PunchedTransport::establish(socket_a, to_b, &a, &b.device_id),
            PunchedTransport::establish(socket_b, to_a, &b, &a.device_id),
        );
        let (mut read_a, mut write_a) = FramedSession::new(at_a.unwrap()).split();
        let (mut read_b, mut write_b) = FramedSession::new(at_b.unwrap()).split();
        let data: Vec<u8> = (0..8 * 1024 * 1024_u32).map(|i| (i % 251) as u8).collect();
        let hash = BlockHash::from_data(&data);
        let block = BepMessage::Response {
            request_id: 1,
            data,
        };
        for (write, read) in [(&mut write_a, &mut read_b), (&mut write_b, &mut read_a)] {
            let (sent, received) = tokio::join!(write.send(&block), read.recv());
            sent.unwrap();
            let BepMessage::Response { data, .. } = received.unwrap().unwrap() else {
                panic!("not a response");
            };
            assert_eq!(BlockHash::from_data(&data), hash);
        }
    }

    /// An end that closes right after its last frame, and drops the connection, does not take the frame back.
    #[tokio::test]
    async fn the_last_frame_arrives_though_its_sender_is_gone() {
        let (a, b) = (
            DeviceIdentity::generate().unwrap(),
            DeviceIdentity::generate().unwrap(),
        );
        let ((socket_a, to_b), (socket_b, to_a)) = sockets().await;
        let (at_a, at_b) = tokio::join!(
            PunchedTransport::establish(socket_a, to_b, &a, &b.device_id),
            PunchedTransport::establish(socket_b, to_a, &b, &a.device_id),
        );
        let last = BepMessage::Response {
            request_id: 1,
            data: vec![7; 1024 * 1024],
        };
        let sending = async {
            let (reader, mut writer) = FramedSession::new(at_a.unwrap()).split();
            writer.send(&last).await.unwrap();
            writer.shutdown().await.unwrap();
            drop((reader, writer));
        };
        let (mut reader, _writer) = FramedSession::new(at_b.unwrap()).split();
        let ((), received) = tokio::join!(sending, reader.recv());
        assert!(received.unwrap().unwrap() == last);
    }

    /// Whichever of the two dials, a far end that is not the expected device is refused.
    #[tokio::test]
    async fn another_device_at_the_far_end_is_refused() {
        let mut identities = [
            DeviceIdentity::generate().unwrap(),
            DeviceIdentity::generate().unwrap(),
            DeviceIdentity::generate().unwrap(),
        ];
        identities.sort_by(|a, b| a.device_id.cmp(&b.device_id));
        let [low, middle, high] = identities;
        // The impostor takes the role the expected device would have, so that a handshake does start.
        let refuses = async |this: &DeviceIdentity, impostor: &DeviceIdentity| {
            let ((socket_a, to_b), (socket_b, to_a)) = sockets().await;
            let (at_this, _) = tokio::join!(
                PunchedTransport::establish(socket_a, to_b, this, &middle.device_id),
                PunchedTransport::establish(socket_b, to_a, impostor, &this.device_id),
            );
            at_this.is_err()
        };
        let (dialling, accepting) = tokio::join!(refuses(&low, &high), refuses(&high, &low));
        assert!(dialling && accepting);
    }
}
