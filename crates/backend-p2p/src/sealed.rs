//! A session with a peer that is reached through a relay, sealed from end to end.
//!
//! A relay, whether an operated server or a volunteering peer, carries frames between two devices and can read, alter, drop or invent any of them. So neither what it carries nor whom it says it carries for is believed. The two ends run a [wire-mesh](https://github.com/ExaDev/wire-mesh) secure channel through it (`conformance/spec/secure-channel.md` there) and the session's bytes as one flow-controlled stream on that channel. The relay sees who the two devices are, how much they send and when, and nothing of what they send.
//!
//! **Identity.** Cascade names a device by the hash of its certificate, wire-mesh by the hash of its public key. Each end therefore sends its certificate first. One that does not hash to the device id the session is meant for ends the attempt, and the channel is then made with the key in it. Only the holder of that key can sign the channel's handshake, so a session that opens has proved its peer's device id as mutual TLS would.
//!
//! **No fallback.** The pipe to the relay takes nothing but the channel's own frames and yields nothing else, so there is no form in which an unsealed frame could be sent or acted on.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
use cascade_p2p::framed::MAX_FRAME_BODY;
use cascade_p2p::identity::{DeviceIdentity, PeerCertificate};
use cascade_p2p::transport::{Transport, TransportReader, TransportWriter};
use futures_util::{Stream, stream};
use tokio::sync::oneshot;
use tokio_util::sync::{CancellationToken, DropGuard};
use wire_mesh_kernel::adapters::MonotonicClock;
use wire_mesh_kernel::adapters::node_identity::{
    derive_device_id_from_public_key, verify_with_identity_key,
};
use wire_mesh_kernel::domain::relay_channels::{RelayChannels, RelayOptions};
use wire_mesh_kernel::domain::relay_client::RelayClient;
use wire_mesh_kernel::ports::{Connection, CoreError, Identity};
use wire_mesh_kernel::wire::Frame;
use wire_mesh_kernel::wire::identity::{DeviceId as MeshId, IdentityKey};
use wire_mesh_kernel::wire::management::{
    ManageCommand, ManageError, ManageOk, ManageOutcome, ManageParams,
};
use wire_mesh_kernel::wire::tokens::{CapabilityScope, CapabilityVerb};
use wire_mesh_kernel::wire::transport::RelayDataFrame;
use wire_mesh_kernel::wire::value::{CanonicalMap, CborValue};
use wire_mesh_tokio::domain::session::{
    HandlerRegistry, IncomingManageRequest, ManageRequestHandler, Session,
};
use wire_mesh_tokio::domain::stream::{ByteStream, StreamEvent};

/// How long to wait at the relay for the peer to come. A relay may give up on it sooner.
const ARRIVAL_TIMEOUT: Duration = Duration::from_secs(90);

/// How long the two ends may take to prove themselves and open the stream once both are there.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

/// The most bytes on their way to one end, and so held for it when it reads slowly: what a path of 40 MB/s and 100 ms round trip needs to be kept full.
const WINDOW: u64 = 4 * 1024 * 1024;

/// The most bytes a certificate may have. A device's own is well under one kilobyte.
const MAX_CERTIFICATE: usize = 16 * 1024;

/// The capability and command that ask for the session's stream.
const SESSION_VERB: &str = "cascade-p2p:session";

/// The stream's one channel.
const CHANNEL: &str = "bep";

/// A sealed session with a peer that has proved its device id.
pub struct SealedTransport {
    held: Arc<Held>,
}

/// What the two halves keep alive. The stream is given up before the pipe is closed.
struct Held {
    stream: ByteStream,
    _session: Session,
    _pipe: DropGuard,
}

impl SealedTransport {
    /// Seal `carrier` for a session with the device `expected_device_id`, which does the same at its far end.
    ///
    /// # Errors
    ///
    /// The far end did not come, or did not prove that it is `expected_device_id`.
    pub async fn establish<T: Transport + 'static>(
        carrier: T,
        identity: &DeviceIdentity,
        expected_device_id: &str,
    ) -> Result<Self> {
        let (mut reader, mut writer) = carrier.split();
        writer
            .send_frame(&identity.cert_der()?)
            .await
            .context("sending this device's certificate")?;
        let certificate = tokio::time::timeout(ARRIVAL_TIMEOUT, reader.recv_frame())
            .await
            .with_context(|| format!("{expected_device_id} did not come to the relay"))?
            .context("receiving the peer's certificate")?
            .with_context(|| format!("the relay closed before {expected_device_id} came"))?;
        let peer = mesh_id_of(&certificate, expected_device_id)?;
        tokio::time::timeout(
            HANDSHAKE_TIMEOUT,
            Self::open(reader, writer, identity, expected_device_id, peer),
        )
        .await
        .with_context(|| format!("no handshake with {expected_device_id} through the relay"))?
    }

    async fn open<R, W>(
        reader: R,
        writer: W,
        identity: &DeviceIdentity,
        expected_device_id: &str,
        peer: MeshId,
    ) -> Result<Self>
    where
        R: TransportReader + 'static,
        W: TransportWriter + 'static,
    {
        let closed = CancellationToken::new();
        let pipe = Pipe {
            peer,
            reader: Mutex::new(Some(reader)),
            writer: tokio::sync::Mutex::new(writer),
            closed: closed.clone(),
        };
        let identity_port = Arc::new(DeviceKey::new(identity)?);
        // Both ends know which of them asks for the stream, so exactly one does.
        let asks = identity.device_id.as_str() < expected_device_id;
        let (opened, stream) = oneshot::channel();
        let registry = HandlerRegistry::new().registered_only();
        let registry = if asks {
            registry
        } else {
            registry.register(
                SESSION_VERB,
                Arc::new(OpenOnce {
                    peer,
                    opened: Mutex::new(Some(opened)),
                }),
            )
        };
        let (session, _events) =
            Session::accept_relayed(Box::new(pipe), Vec::new(), registry, move |link| {
                let hellos = RelayClient::hello_sender(Arc::clone(&link));
                let channels = RelayChannels::new(
                    identity_port,
                    hellos,
                    Arc::new(MonotonicClock::default()),
                    RelayOptions::default(),
                );
                Arc::new(RelayClient::new(link, Arc::new(channels)))
            })
            .await
            .context("starting the secure channel")?;
        let pipe = closed.clone().drop_guard();
        let stream = if asks {
            let (_, stream) = session
                .open_stream_via(peer, command(), scope(), None, None, WINDOW)
                .await
                .context("asking the peer for a session")?;
            stream
        } else {
            tokio::select! {
                stream = stream => stream.context("the secure channel ended")?,
                () = closed.cancelled() => anyhow::bail!("the relay closed during the handshake"),
            }
        };
        Ok(Self {
            held: Arc::new(Held {
                stream,
                _session: session,
                _pipe: pipe,
            }),
        })
    }
}

/// The wire-mesh id of the key in `certificate`, which must be that of the device `expected_device_id`.
fn mesh_id_of(certificate: &[u8], expected_device_id: &str) -> Result<MeshId> {
    anyhow::ensure!(
        certificate.len() <= MAX_CERTIFICATE,
        "what came in place of {expected_device_id}'s certificate is {} bytes",
        certificate.len()
    );
    let certificate = PeerCertificate::from_der(certificate)
        .with_context(|| format!("what came is no certificate of {expected_device_id}"))?;
    anyhow::ensure!(
        certificate.device_id == expected_device_id,
        "{} came to the relay in place of {expected_device_id}",
        certificate.device_id
    );
    Ok(derive_device_id_from_public_key(&certificate.public_key))
}

fn command() -> ManageCommand {
    ManageCommand {
        verb: CapabilityVerb(SESSION_VERB.to_owned()),
        params: ManageParams::Json(
            std::iter::once(("verb".to_owned(), CborValue::Text(SESSION_VERB.to_owned())))
                .collect(),
        ),
    }
}

fn scope() -> CapabilityScope {
    CapabilityScope {
        kind: "node".to_owned(),
        path: None,
    }
}

/// Serves the peer the session's stream, once.
struct OpenOnce {
    peer: MeshId,
    opened: Mutex<Option<oneshot::Sender<ByteStream>>>,
}

#[async_trait]
impl ManageRequestHandler for OpenOnce {
    async fn handle(&self, request: IncomingManageRequest) -> ManageOutcome {
        let refused = |code: &str| {
            ManageOutcome::Error(ManageError {
                code: code.to_owned(),
                message: None,
            })
        };
        // The device the secure channel authenticated.
        if request.from_device != Some(self.peer) {
            return refused("unauthorised");
        }
        let opened = self
            .opened
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(opened) = opened else {
            return refused("already-open");
        };
        let Ok(stream) = request.streams.open(WINDOW) else {
            return refused("disconnected");
        };
        let mut extra = CanonicalMap::new();
        let named = extra.insert("session".to_owned(), CborValue::UInt(stream.session().0));
        if named.is_err() || opened.send(stream).is_err() {
            return refused("disconnected");
        }
        ManageOutcome::Ok(ManageOk { extra })
    }
}

/// This device's identity key as wire-mesh uses it: a P-256 key that signs with SHA-256, as it does for capability tokens.
struct DeviceKey {
    identity: DeviceIdentity,
    key: IdentityKey,
    id: MeshId,
}

impl DeviceKey {
    fn new(identity: &DeviceIdentity) -> Result<Self> {
        let public_key = PeerCertificate::from_der(&identity.cert_der()?)?.public_key;
        Ok(Self {
            identity: identity.clone(),
            id: derive_device_id_from_public_key(&public_key),
            key: IdentityKey {
                alg: IdentityKey::ALG_ES256,
                public_key,
            },
        })
    }
}

#[async_trait]
impl Identity for DeviceKey {
    fn device_id(&self) -> &MeshId {
        &self.id
    }

    fn identity_key(&self) -> &IdentityKey {
        &self.key
    }

    async fn sign(&self, message: &[u8]) -> Result<Vec<u8>, CoreError> {
        self.identity
            .sign_capability(message)
            .map(|signature| signature.to_vec())
            .map_err(|error| CoreError::Crypto(error.to_string()))
    }

    async fn verify(
        &self,
        key: &IdentityKey,
        message: &[u8],
        signature: &[u8],
    ) -> Result<bool, CoreError> {
        verify_with_identity_key(key, message, signature)
    }

    fn derive_device_id(&self, public_key: &[u8]) -> MeshId {
        derive_device_id_from_public_key(public_key)
    }
}

/// The relayed connection as wire-mesh's session sees it: a hub on which the one other device is the peer. A frame on the carrier is the payload of a `relay-data`, which is always one of the secure channel's own frames, and the session's other frames, meant for a hub, go nowhere.
struct Pipe<R, W> {
    peer: MeshId,
    reader: Mutex<Option<R>>,
    writer: tokio::sync::Mutex<W>,
    /// Ends the inbound side when the session is dropped, and tells the session when the carrier ended.
    closed: CancellationToken,
}

#[async_trait]
impl<R: TransportReader + 'static, W: TransportWriter> Connection for Pipe<R, W> {
    async fn send(&self, frame: Frame) -> Result<(), CoreError> {
        let Frame::RelayData(data) = frame else {
            return Ok(());
        };
        self.writer
            .lock()
            .await
            .send_frame(&data.payload)
            .await
            .map_err(|error| CoreError::Transport(format!("{error:#}")))
    }

    fn receive(
        &mut self,
    ) -> Result<std::pin::Pin<Box<dyn Stream<Item = Frame> + Send>>, CoreError> {
        let reader = self
            .reader
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .ok_or_else(|| CoreError::Transport("the pipe is already being read".to_owned()))?;
        let (peer, closed) = (self.peer, self.closed.clone());
        Ok(Box::pin(stream::unfold(
            (reader, closed),
            move |(mut reader, closed)| async move {
                let payload = tokio::select! {
                    () = closed.cancelled() => return None,
                    received = reader.recv_frame() => received,
                };
                let Ok(Some(payload)) = payload else {
                    closed.cancel();
                    return None;
                };
                // Only the peer is at the far end, so it is the device to try the frame as. The channel decides whether it really is.
                let frame = Frame::RelayData(RelayDataFrame {
                    payload,
                    to_device: None,
                    from_device: Some(peer),
                });
                Some((frame, (reader, closed)))
            },
        )))
    }

    async fn close(&mut self) -> Result<(), CoreError> {
        self.closed.cancel();
        self.writer
            .lock()
            .await
            .shutdown()
            .await
            .map_err(|error| CoreError::Transport(format!("{error:#}")))
    }
}

impl Transport for SealedTransport {
    type Reader = SealedReader;
    type Writer = SealedWriter;

    fn split(self) -> (Self::Reader, Self::Writer) {
        (
            SealedReader {
                held: Arc::clone(&self.held),
                buffer: Vec::new(),
            },
            SealedWriter { held: self.held },
        )
    }
}

/// Read half of [`SealedTransport`].
pub struct SealedReader {
    held: Arc<Held>,
    /// Received and not yet returned.
    buffer: Vec<u8>,
}

impl SealedReader {
    /// The first frame of the buffer, once all of it is there.
    fn take_frame(&mut self) -> Result<Option<Vec<u8>>> {
        let Some((length, body)) = self.buffer.split_first_chunk::<4>() else {
            return Ok(None);
        };
        let expected = u32::from_be_bytes(*length) as usize;
        anyhow::ensure!(
            expected <= MAX_FRAME_BODY,
            "BEP frame body length {expected} exceeds limit {MAX_FRAME_BODY}"
        );
        if body.len() < expected {
            return Ok(None);
        }
        let rest = self.buffer.split_off(length.len() + expected);
        Ok(Some(std::mem::replace(&mut self.buffer, rest)))
    }
}

#[async_trait]
impl TransportReader for SealedReader {
    async fn recv_frame(&mut self) -> Result<Option<Vec<u8>>> {
        loop {
            if let Some(frame) = self.take_frame()? {
                return Ok(Some(frame));
            }
            match self.held.stream.recv().await? {
                StreamEvent::Data { bytes, .. } => self.buffer.extend_from_slice(&bytes),
                StreamEvent::ChannelEnd { .. } | StreamEvent::End(_) => {
                    anyhow::ensure!(self.buffer.is_empty(), "the session ended within a frame");
                    return Ok(None);
                }
            }
        }
    }
}

/// Write half of [`SealedTransport`].
pub struct SealedWriter {
    held: Arc<Held>,
}

#[async_trait]
impl TransportWriter for SealedWriter {
    async fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        self.held
            .stream
            .send(CHANNEL, frame)
            .await
            .context("sending a sealed frame")
    }

    async fn shutdown(&mut self) -> Result<()> {
        self.held
            .stream
            .end_channel(CHANNEL)
            .await
            .context("ending the sealed session")
    }
}

#[cfg(test)]
#[path = "sealed_tests.rs"]
mod tests;
