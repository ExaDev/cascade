//! The injected ports through which a peer reaches the node's capability
//! registry over the BEP `capabilities` domain.
//!
//! The backend that owns the peer transport carries opaque frames and knows
//! nothing of their contents: it hands each inbound frame to a
//! [`CapabilitySession`] and relays whatever the session sends back through
//! [`CapabilityAnswers`]. Keeping these traits here preserves the backend to
//! engine dependency direction, as [`ManageDispatch`](super::ManageDispatch)
//! does for the older management frames.

use std::sync::Arc;

use super::DeviceId;

/// Where a [`CapabilitySession`] sends its frames back to the peer.
pub trait CapabilityAnswers: Send + Sync {
    /// Queue `frame` for the peer, returning `false` once the peer's session
    /// has ended and nothing can be delivered.
    ///
    /// The queue behind this is unbounded, so a peer that never reads its
    /// subscription frames grows it; a service bounds what it produces.
    fn send(&self, frame: Vec<u8>) -> bool;
}

/// One peer's conversation with the capability registry, alive as long as the
/// peer's session is.
pub trait CapabilitySession: Send + Sync {
    /// Handle one inbound request frame, answering through the
    /// [`CapabilityAnswers`] the session was opened with.
    ///
    /// `token` is the signed capability token (JSON form) the peer presented
    /// with the frame, if any. Never blocks: work runs on the service's own
    /// tasks.
    fn handle(&self, token: Option<String>, frame: Vec<u8>);

    /// End the conversation: cancel every subscription and unfinished request
    /// the peer started. Called once, when the peer's session ends.
    fn close(&self);
}

/// The node's capability registry as the peer transport sees it.
pub trait CapabilityService: Send + Sync {
    /// Open a session for `peer`.
    ///
    /// `verified` says whether the transport proved the peer's device id with
    /// the mutual-TLS handshake. An unverified id is only a claim made on the
    /// wire, so the session must refuse every frame instead of acting on it.
    fn open(
        &self,
        peer: &DeviceId,
        verified: bool,
        answers: Arc<dyn CapabilityAnswers>,
    ) -> Arc<dyn CapabilitySession>;
}
