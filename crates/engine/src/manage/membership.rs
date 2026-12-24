//! The port that says whether a peer linked to a group is still one of its members.

use super::DeviceId;
use async_trait::async_trait;

/// Says whether a peer may use what this node granted it, by its membership of the group its owner linked it to.
///
/// A linked peer that is not admitted has nothing: no folder's data, no capability and no management command, whatever its grants and tokens say. The engine asks for each, so a removal counts from the next one on. The daemon wires the implementation; a node with none refuses every linked peer.
#[async_trait]
pub trait PeerMembership: Send + Sync + std::fmt::Debug {
    /// Whether `peer` is admitted. A peer that is linked to no group is.
    ///
    /// # Errors
    ///
    /// When the membership cannot be read, which callers treat as a refusal.
    async fn admits(&self, peer: &DeviceId) -> anyhow::Result<bool>;
}
