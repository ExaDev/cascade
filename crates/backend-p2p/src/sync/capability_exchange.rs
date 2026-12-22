//! The capability exchange (the `capabilities` domain): a peer calls any
//! capability this node's registry holds, and this node calls the peer's.
//!
//! The frames are opaque to this module. A node that serves the domain hands
//! each inbound request to a [`CapabilitySession`] the engine's
//! [`CapabilityService`] opened for the peer, and relays what the session
//! sends back; a node that calls a peer's capabilities reads the frames the
//! peer sends back through a [`CapabilityChannel`]. Only a session whose peer
//! identity the mutual-TLS handshake proved is offered the channel, and the
//! served side tells its session whether the identity was proven so that a
//! claim made on the wire never authorises anything.

use std::collections::HashMap;
use std::sync::Arc;

use cascade_engine::manage::{CapabilityAnswers, CapabilityService, CapabilitySession, DeviceId};
use cascade_p2p::protocol::{BepMessage, CapabilityDomain};
use tokio::sync::{Mutex, RwLock, mpsc};

use super::{CallerAuthentication, SyncEngine};

/// The capability exchange's state on one engine.
#[derive(Default)]
pub struct CapabilityState {
    /// The registry served to peers; `None` leaves the domain unadvertised.
    service: RwLock<Option<Arc<dyn CapabilityService>>>,
    /// The session open for each connected peer, with the outbound queue of
    /// the transport session it belongs to (a reconnecting peer gets a new
    /// session, never the old one's), closed when that transport session ends.
    sessions: Mutex<
        HashMap<
            String,
            (
                mpsc::UnboundedSender<BepMessage>,
                Arc<dyn CapabilitySession>,
            ),
        >,
    >,
    /// Where each peer's response frames go when this node is the caller.
    consumers: Mutex<
        HashMap<
            String,
            (
                mpsc::UnboundedSender<BepMessage>,
                mpsc::UnboundedSender<Vec<u8>>,
            ),
        >,
    >,
}

impl std::fmt::Debug for CapabilityState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CapabilityState").finish_non_exhaustive()
    }
}

/// Why a peer's capabilities cannot be called.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapabilityChannelError {
    /// No session to the peer is open.
    #[error("not connected")]
    NotConnected,
    /// The peer did not advertise the `capabilities` domain, so it predates it
    /// or serves no registry.
    #[error("the peer does not serve capabilities")]
    Unsupported,
    /// The session's peer identity was not proven by a mutual-TLS handshake
    /// (a relayed or hole-punched session), which the peer refuses.
    #[error("the session is not mutually authenticated")]
    Unauthenticated,
    /// The session ended.
    #[error("the session closed")]
    Closed,
}

/// This node's side of a conversation with a peer's registry: request frames
/// out, response frames in.
#[derive(Debug)]
pub struct CapabilityChannel {
    outbound: mpsc::UnboundedSender<BepMessage>,
    inbox: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl CapabilityChannel {
    /// Send one request frame, with the capability token that authorises it.
    ///
    /// # Errors
    ///
    /// [`CapabilityChannelError::Closed`] once the session has ended.
    pub fn send(
        &self,
        token: Option<String>,
        payload: Vec<u8>,
    ) -> Result<(), CapabilityChannelError> {
        self.outbound
            .send(BepMessage::CapabilityRequest { token, payload })
            .map_err(|_| CapabilityChannelError::Closed)
    }

    /// The next frame the peer sent, or `None` once the session has ended.
    pub async fn recv(&mut self) -> Option<Vec<u8>> {
        self.inbox.recv().await
    }
}

/// Relays a session's frames to the peer as `CapabilityResponse` frames.
struct Answers(mpsc::UnboundedSender<BepMessage>);

impl CapabilityAnswers for Answers {
    fn send(&self, frame: Vec<u8>) -> bool {
        self.0
            .send(BepMessage::CapabilityResponse { payload: frame })
            .is_ok()
    }
}

impl SyncEngine {
    /// Install (or replace) the registry served to peers on a live engine.
    ///
    /// A session advertises its domains when it opens, so peers that connected
    /// earlier are not offered the domain; the daemon wires it before it
    /// accepts connections.
    pub async fn set_capability_service(&self, service: Arc<dyn CapabilityService>) {
        *self.capability.service.write().await = Some(service);
    }

    /// Whether this node serves capabilities, so its handshake offers the
    /// domain.
    pub(super) async fn advertise_capabilities(&self) -> bool {
        self.capability.service.read().await.is_some()
    }

    /// Open a channel to `peer`'s registry. A later channel to the same peer
    /// replaces the earlier one, which then reads nothing more.
    ///
    /// # Errors
    ///
    /// See [`CapabilityChannelError`].
    pub async fn open_capability_channel(
        &self,
        peer: &str,
    ) -> Result<CapabilityChannel, CapabilityChannelError> {
        let handle = self
            .peers
            .lock()
            .await
            .get(peer)
            .cloned()
            .ok_or(CapabilityChannelError::NotConnected)?;
        if !handle
            .peer_domains
            .contains(&CapabilityDomain::Capabilities)
        {
            return Err(CapabilityChannelError::Unsupported);
        }
        if !handle.caller_auth.permits_management() {
            return Err(CapabilityChannelError::Unauthenticated);
        }
        let (tx, inbox) = mpsc::unbounded_channel();
        self.capability
            .consumers
            .lock()
            .await
            .insert(peer.to_owned(), (handle.outbound.clone(), tx));
        Ok(CapabilityChannel {
            outbound: handle.outbound,
            inbox,
        })
    }

    /// Give a peer's request frame to the session open for it, opening one at
    /// its first frame. Dropped when this node serves no registry.
    pub(super) async fn serve_capability_request(
        &self,
        peer: &str,
        caller_auth: CallerAuthentication,
        token: Option<String>,
        payload: Vec<u8>,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        let session = {
            let mut sessions = self.capability.sessions.lock().await;
            match sessions.get(peer) {
                Some((queue, session)) if queue.same_channel(outbound) => Arc::clone(session),
                stale => {
                    let Some(service) = self.capability.service.read().await.clone() else {
                        return;
                    };
                    if let Some((_, old)) = stale {
                        old.close();
                    }
                    let session = service.open(
                        &DeviceId::new(peer.to_owned()),
                        caller_auth.permits_management(),
                        Arc::new(Answers(outbound.clone())),
                    );
                    sessions.insert(peer.to_owned(), (outbound.clone(), Arc::clone(&session)));
                    session
                }
            }
        };
        session.handle(token, payload);
    }

    /// Hand a peer's response frame to the channel open for it; a frame nobody
    /// reads any more is dropped.
    pub(super) async fn deliver_capability_response(&self, peer: &str, payload: Vec<u8>) {
        let mut consumers = self.capability.consumers.lock().await;
        if consumers
            .get(peer)
            .is_some_and(|(_, consumer)| consumer.send(payload).is_err())
        {
            consumers.remove(peer);
        }
    }

    /// End the conversation `peer` has over the transport session whose
    /// outbound queue is `outbound`: cancel what its session started and stop
    /// its channel. A newer session to the same peer is left alone.
    pub(super) async fn release_capability_session(
        &self,
        peer: &str,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        let session = {
            let mut sessions = self.capability.sessions.lock().await;
            if sessions
                .get(peer)
                .is_some_and(|(queue, _)| queue.same_channel(outbound))
            {
                sessions.remove(peer).map(|(_, session)| session)
            } else {
                None
            }
        };
        if let Some(session) = session {
            session.close();
        }
        let mut consumers = self.capability.consumers.lock().await;
        if consumers
            .get(peer)
            .is_some_and(|(queue, _)| queue.same_channel(outbound))
        {
            consumers.remove(peer);
        }
    }
}
