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

use std::path::Path;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// How much of a file one holder has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
        }
    }
}

/// Every known holder's blocks of one path.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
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
    /// How many holders have every block.
    #[must_use]
    pub fn complete_holders(&self) -> usize {
        self.holders
            .iter()
            .filter(|h| h.state == HoldState::Complete)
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

    /// Device ids of the peers connected now.
    async fn connected_holders(&self) -> Vec<String>;

    /// Ask peers for missing blocks in this order (device ids, first tried
    /// first); peers not named are tried after, in any order.
    async fn prefer_holders(&self, order: Vec<String>);
}
