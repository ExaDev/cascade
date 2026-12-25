//! Block-level completion status: which blocks of a file each holder has,
//! and how many holders have all of them.
//!
//! A backend that stores content in blocks and can fetch the ones it lacks
//! (the P2P backend) implements [`BlockHolder`] and returns it from
//! [`Backend::block_holder`](crate::backend::Backend::block_holder). A backend
//! that stores whole objects (S3, Google Drive, the local filesystem) holds a
//! file completely or not at all, so it needs no implementation: a composite
//! backend reports such a child as one block, held when the path exists.
//!
//! The status is answered from the holder's own index and block store, never
//! by reading the file, so a health checker can ask about a tree of large
//! files cheaply.

use std::collections::BTreeMap;
use std::path::Path;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// How much of a file one holder has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum HoldState {
    /// Every block is held: the file reads with no peer connected.
    Complete,
    /// A fetch of the missing blocks is in progress.
    Pending,
    /// Some or all blocks are missing and none are being fetched: reads
    /// stream the missing blocks from other holders on demand.
    Streaming,
}

/// One holder's blocks of one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct HolderBlocks {
    /// The holder: a target name, or the device id of a P2P node.
    pub holder: String,
    /// Blocks the file has in this holder's view of it.
    pub total_blocks: u64,
    /// Blocks this holder has.
    pub held_blocks: u64,
    /// Indexes of the blocks this holder lacks, ascending.
    pub missing_blocks: Vec<u64>,
    /// Complete, pending or streaming.
    pub state: HoldState,
    /// The version of the file this holder describes (the P2P version vector,
    /// or the backend's own version string), so holders of different versions
    /// are not counted as copies of one.
    pub version: Option<String>,
    /// Why the holder's last fetch of the missing blocks failed (a full disk,
    /// a block no peer supplied), until a fetch succeeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Whether the holder is a cache: it is listed, but its blocks are never
    /// a copy the replication policy counts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cache: bool,
}

impl HolderBlocks {
    /// A holder of a whole-object store that has the file: one block, held.
    #[must_use]
    pub fn whole_object(holder: impl Into<String>, version: Option<String>) -> Self {
        Self {
            holder: holder.into(),
            total_blocks: 1,
            held_blocks: 1,
            missing_blocks: Vec::new(),
            state: HoldState::Complete,
            version,
            error: None,
            cache: false,
        }
    }
}

/// A file with fewer verified copies than its policy requires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct UnderReplicated {
    /// The backend-relative path.
    pub path: String,
    /// The complete copies the policy requires (`min_copies`).
    pub required_copies: u32,
    /// The distinct zones the copies must span (`min_zones`).
    #[serde(default)]
    pub required_zones: u32,
    /// How many of those zones the verified copies fall short of.
    #[serde(default)]
    pub missing_zones: usize,
    /// The store targets holding every block of the current version.
    pub verified: Vec<String>,
    /// Each store target placement names that has not confirmed a copy:
    /// its blocks so far, when it answered, and why it is behind.
    pub pending: Vec<HolderBlocks>,
}

/// A target that stopped confirming copies, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct StalledTarget {
    /// The target's name.
    pub target: String,
    /// Why: no block progress over the placement passes that bound
    /// promotion, an error the target reported, or a peer that cannot answer.
    pub cause: String,
}

/// The most under-replicated files a [`ReplicationStatus`] lists. The status is
/// kept in memory and copied to every reader, so its size must not grow with
/// the number of files in the folder.
pub const MAX_LISTED_UNDER_REPLICATED: usize = 1000;

/// A placement pass's verified replication counts: what a composite backend
/// reports through [`Backend::replication_status`](crate::backend::Backend::replication_status).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct ReplicationStatus {
    /// Placement passes run since the backend started.
    pub pass: u64,
    /// Live files the pass placed.
    pub files: usize,
    /// Files with at least `min_copies` verified copies.
    pub met_min_copies: usize,
    /// How many files are below `min_copies` verified copies, span fewer
    /// than `min_zones` zones, or are missing a copy on a `must_hold` target.
    pub under_replicated_files: usize,
    /// The first of those files by path, at most
    /// [`MAX_LISTED_UNDER_REPLICATED`] of them.
    pub under_replicated: Vec<UnderReplicated>,
    /// Targets placement moved files away from because they stopped
    /// confirming copies.
    pub stalled_targets: Vec<StalledTarget>,
    /// Files placed on a lower-ranked target because a named one stalled.
    pub promoted_files: usize,
    /// The weight in bytes placement shared copies by this pass, per store
    /// target; a target missing here reported nothing and, while any is
    /// missing, copies are shared evenly.
    #[serde(default)]
    pub budgets: BTreeMap<String, u64>,
    /// The zone placement gave each store or cache target this pass, declared
    /// or inferred from the local link; a target missing here has none.
    #[serde(default)]
    pub zones: BTreeMap<String, String>,
}

/// What a peer told this node about its blocks of some files.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PeerHoldings {
    /// One entry per path the peer accounted for, with the path, named after
    /// the peer's device id. Block indexes are not exchanged, so
    /// `missing_blocks` is empty. [`HoldState::Complete`] only when the peer holds every block
    /// of the version this node holds; a copy confirmed earlier at that
    /// version is answered from this node's own record without asking again.
    pub holdings: Vec<(String, HolderBlocks)>,
    /// The peer's count of blocks it has stored from its peers since it
    /// started, when this call asked it anything: it moves while the peer is
    /// fetching and stands still while it is stuck.
    pub progress: Option<u64>,
    /// Why paths that needed asking went unanswered; those paths are missing
    /// from `holdings`.
    pub failure: Option<PeerQueryError>,
}

/// Why a peer could not be asked what it holds.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PeerQueryError {
    /// No session to the peer is open.
    #[error("not connected")]
    NotConnected,
    /// The peer did not advertise the holdings exchange (it predates it), so
    /// its copies cannot be verified.
    #[error("the peer does not answer holdings requests (it predates them)")]
    Unsupported,
    /// The request was sent and no answer came (the session closed or the
    /// answer timed out).
    #[error("no answer: {0}")]
    Unanswered(String),
}

/// What a store target can hold: the bytes it stores and the bytes its disk
/// has free.
///
/// Their sum is the target's weight in placement. It does not shrink as files
/// are placed on the target, so placement does not chase its own effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageBudget {
    /// Bytes the target's block store holds.
    pub stored_bytes: u64,
    /// Bytes free on the disk the block store is on.
    pub free_bytes: u64,
}

impl StorageBudget {
    /// What the target can hold in all, rounded down to its top three bits:
    /// four steps to each doubling, so a small change in free space leaves the
    /// weight, and with it where files go, unchanged until the figure crosses
    /// into the next step.
    #[must_use]
    pub const fn weight(self) -> u64 {
        let total = self.stored_bytes.saturating_add(self.free_bytes);
        let drop = (u64::BITS - total.leading_zeros()).saturating_sub(3);
        (total >> drop) << drop
    }
}

/// Every known holder's blocks of one path.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PathHoldings {
    /// The backend-relative path.
    pub path: String,
    /// One entry per holder that knows the path.
    pub holders: Vec<HolderBlocks>,
    /// The complete copies the path's replication policy requires, when the
    /// answering backend applies one (a composite backend); `None` otherwise.
    pub required_copies: Option<u32>,
}

impl PathHoldings {
    /// How many holders that are not caches have every block.
    #[must_use]
    pub fn complete_holders(&self) -> usize {
        self.holders
            .iter()
            .filter(|h| h.state == HoldState::Complete && !h.cache)
            .count()
    }

    /// Whether fewer holders have every block than the policy requires
    /// (cascade issue 58's under-replicated state). `false` when no policy
    /// applies.
    #[must_use]
    pub fn degraded(&self) -> bool {
        self.required_copies.is_some_and(|required| {
            self.complete_holders() < usize::try_from(required).unwrap_or(usize::MAX)
        })
    }

    /// Whether at least `copies` holders have every block.
    #[must_use]
    pub fn fully_held_by(&self, copies: usize) -> bool {
        self.complete_holders() >= copies
    }
}

/// A backend that holds content as blocks it can fetch and drop one file at a
/// time.
#[async_trait]
pub trait BlockHolder: Send + Sync {
    /// The name this node holds blocks under (the P2P device id).
    fn holder_id(&self) -> String;

    /// This node's blocks of `path`.
    ///
    /// # Errors
    ///
    /// The path is unknown, or the index cannot be read.
    async fn holdings(&self, path: &Path) -> anyhow::Result<HolderBlocks>;

    /// Fetch every block of `path` this node lacks from connected peers, so it
    /// holds a complete copy. Returns the bytes fetched.
    ///
    /// # Errors
    ///
    /// A block no connected peer could supply.
    async fn prefetch(&self, path: &Path) -> anyhow::Result<u64>;

    /// Drop this node's blocks of `path` that no other live file uses. The
    /// index row stays, so the file still reads by streaming. Returns the
    /// bytes freed.
    ///
    /// # Errors
    ///
    /// The index or block store cannot be read or written.
    async fn evict(&self, path: &Path) -> anyhow::Result<u64>;

    /// What the peer `peer` (a device id) holds of each of `paths`, verified
    /// against this node's current version of each file.
    ///
    /// # Errors
    ///
    /// This node's own index cannot be read or written; a peer that cannot
    /// be asked is reported in [`PeerHoldings::failure`] instead.
    async fn peer_holdings(&self, peer: &str, paths: &[String]) -> anyhow::Result<PeerHoldings>;

    /// Device ids of the peers connected now.
    async fn connected_holders(&self) -> Vec<String>;

    /// This node's own storage budget: the bytes its block store holds and
    /// the bytes free on its disk.
    ///
    /// # Errors
    ///
    /// The block store or the disk cannot be read.
    async fn own_budget(&self) -> anyhow::Result<StorageBudget>;

    /// The storage budget the peer `peer` (a device id) reports.
    ///
    /// # Errors
    ///
    /// [`PeerQueryError`] when the peer cannot be asked or does not answer.
    async fn peer_budget(&self, peer: &str) -> Result<StorageBudget, PeerQueryError>;

    /// The device ids this node hears on its local link, or `None` when it
    /// does not listen and so cannot say.
    async fn own_neighbours(&self) -> Option<Vec<String>>;

    /// What the peer `peer` (a device id) hears on its local link, as
    /// [`own_neighbours`](Self::own_neighbours).
    ///
    /// # Errors
    ///
    /// [`PeerQueryError`] when the peer cannot be asked or does not answer.
    async fn peer_neighbours(&self, peer: &str) -> Result<Option<Vec<String>>, PeerQueryError>;

    /// Ask peers for missing blocks in this order (device ids, first tried
    /// first); peers not named are tried after, in any order.
    async fn prefer_holders(&self, order: Vec<String>);
}

#[cfg(test)]
mod tests {
    use super::StorageBudget;

    fn weight(total: u64) -> u64 {
        StorageBudget {
            stored_bytes: total / 2,
            free_bytes: total - total / 2,
        }
        .weight()
    }

    #[test]
    fn weight_keeps_three_significant_bits_and_never_exceeds_the_total() {
        assert_eq!(weight(0), 0);
        assert_eq!(weight(7), 7);
        for total in [8, 100, 1_000_000, 1_040_000, u64::MAX] {
            let banded = weight(total);
            assert!(banded <= total);
            // Three significant bits keep at least four fifths of the value.
            assert!(u128::from(banded) * 5 >= u128::from(total) * 4);
        }
    }

    #[test]
    fn nearby_totals_share_a_weight_and_a_doubling_does_not() {
        assert_eq!(weight(1_000_000), weight(1_040_000));
        assert_eq!(weight(2_000_000), 2 * weight(1_000_000));
        assert_ne!(weight(1_000_000), weight(1_100_000));
    }

    #[test]
    fn weight_ignores_how_the_total_splits_into_stored_and_free() {
        let a = StorageBudget {
            stored_bytes: 900,
            free_bytes: 100,
        };
        let b = StorageBudget {
            stored_bytes: 0,
            free_bytes: 1000,
        };
        assert_eq!(a.weight(), b.weight());
    }
}
