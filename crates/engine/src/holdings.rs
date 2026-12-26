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
use std::ops::Range;
use std::path::Path;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// The bytes of a disk's free space placement leaves alone.
///
/// A node at this limit can still finish a full window of blocks in flight and
/// record an index row of the largest size twice over (in the write-ahead log
/// and in the index), each at most two blocks of the largest block size: five
/// blocks of 8 MiB in all.
pub const RESERVED_FREE_BYTES: u64 = 5 * 8 * 1024 * 1024;

#[cfg(feature = "p2p")]
const _: () = assert!(RESERVED_FREE_BYTES == 5 * crate::p2p::block::MAX_BLOCK_SIZE as u64);

/// A set of indexes below a fixed length, one bit each: the blocks of a file,
/// or its block ranges, a holder has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexSet {
    /// Bit `i % 8` of byte `i / 8` is index `i`, least significant first.
    bits: Vec<u8>,
    len: u64,
}

impl IndexSet {
    /// An empty set of indexes below `len`.
    #[must_use]
    pub fn new(len: u64) -> Self {
        Self {
            bits: vec![0; usize::try_from(len.div_ceil(8)).unwrap_or(usize::MAX)],
            len,
        }
    }

    /// The set whose bytes are `bits`, or `None` when they are not exactly
    /// the bytes of a set of indexes below `len`.
    #[must_use]
    pub fn from_bytes(len: u64, bits: Vec<u8>) -> Option<Self> {
        let spare = len.div_ceil(8) * 8 - len;
        let fits = u64::try_from(bits.len()).ok()? == len.div_ceil(8)
            && bits
                .last()
                .is_none_or(|last| u64::from(last.leading_zeros()) >= spare);
        fits.then_some(Self { bits, len })
    }

    /// The set's bytes, as [`Self::from_bytes`] takes them.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bits
    }

    /// The bound of the indexes.
    #[must_use]
    pub const fn len(&self) -> u64 {
        self.len
    }

    /// Whether no index is in the set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|byte| *byte == 0)
    }

    /// Add `index`. An index at or past the bound is not added.
    pub fn insert(&mut self, index: u64) {
        if index < self.len
            && let Some(byte) = usize::try_from(index / 8)
                .ok()
                .and_then(|at| self.bits.get_mut(at))
        {
            *byte |= 1 << (index % 8);
        }
    }

    /// Take `index` out.
    pub fn remove(&mut self, index: u64) {
        if let Some(byte) = usize::try_from(index / 8)
            .ok()
            .and_then(|at| self.bits.get_mut(at))
        {
            *byte &= !(1 << (index % 8));
        }
    }

    /// Whether `index` is in the set.
    #[must_use]
    pub fn contains(&self, index: u64) -> bool {
        usize::try_from(index / 8)
            .ok()
            .and_then(|at| self.bits.get(at))
            .is_some_and(|byte| byte & (1 << (index % 8)) != 0)
    }

    /// How many indexes are in the set.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.bits.iter().map(|b| u64::from(b.count_ones())).sum()
    }

    /// The indexes below the bound that are not in the set, ascending.
    pub fn missing(&self) -> impl Iterator<Item = u64> + '_ {
        (0..self.len).filter(|index| !self.contains(*index))
    }
}

/// Which blocks of a file to fetch or drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocks<'a> {
    /// Every block.
    All,
    /// The blocks these index ranges cover. They are ascending and none
    /// overlaps another.
    Ranges(&'a [Range<u64>]),
}

impl Blocks<'_> {
    /// Whether block `index` is one of them.
    #[must_use]
    pub fn contains(self, index: u64) -> bool {
        match self {
            Self::All => true,
            Self::Ranges(ranges) => ranges
                .get(ranges.partition_point(|range| range.end <= index))
                .is_some_and(|range| range.contains(&index)),
        }
    }
}

/// How a node keeps the blocks it stores: what a composite backend tells its
/// P2P child of the machine target this node is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HolderRole {
    /// Reads leave the blocks they fetched here while the disk has room.
    #[default]
    Cache,
    /// The node stores the share placement gives it, at most `capacity` bytes
    /// of it. A read leaves its blocks here only when there is room for the
    /// whole file: part of a file too large for the node, once kept, would
    /// take the room placement counts on.
    Store {
        /// The target's declared capacity.
        capacity: Option<u64>,
    },
}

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
    /// The fewest verified copies any block of the file has. It is more than
    /// the length of `verified` when targets hold different parts of the file.
    #[serde(default)]
    pub fewest_copies: usize,
    /// Each store target placement names that has not confirmed its share, the
    /// whole file or some of its blocks: its blocks so far, when it answered,
    /// and why it is behind.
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
    /// Files with at least `min_copies` verified copies of every block.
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
    /// Files placed by block range, because too few targets have room for the
    /// whole file.
    #[serde(default)]
    pub split_files: usize,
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
    /// the peer's device id. `missing_blocks` is empty; [`Self::maps`] says
    /// which blocks an incomplete copy has. [`HoldState::Complete`] only when the peer holds every block
    /// of the version this node holds; a copy confirmed earlier at that
    /// version is answered from this node's own record without asking again.
    pub holdings: Vec<(String, HolderBlocks)>,
    /// The blocks the peer has of each path it holds only some blocks of, at
    /// the version this node holds. A path whose peer cannot say which blocks
    /// it has is missing.
    pub maps: Vec<(String, IndexSet)>,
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
    /// How many more bytes the target can take: what its disk has free less
    /// [`RESERVED_FREE_BYTES`], and no more than its declared `capacity`
    /// leaves.
    #[must_use]
    pub fn room(self, capacity: Option<u64>) -> u64 {
        let free = self.free_bytes.saturating_sub(RESERVED_FREE_BYTES);
        capacity.map_or(free, |capacity| {
            free.min(capacity.saturating_sub(self.stored_bytes))
        })
    }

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

    /// The fewest copies any block of the file has, on holders that are not
    /// caches. A holder that has some blocks and does not say which it lacks
    /// counts for none.
    #[must_use]
    pub fn fewest_copies(&self) -> usize {
        let parts: Vec<&HolderBlocks> = self
            .holders
            .iter()
            .filter(|h| {
                !h.cache
                    && h.state != HoldState::Complete
                    && h.held_blocks > 0
                    && u64::try_from(h.missing_blocks.len())
                        .is_ok_and(|missing| missing + h.held_blocks == h.total_blocks)
            })
            .collect();
        let mut lacking: BTreeMap<u64, usize> = BTreeMap::new();
        for index in parts.iter().flat_map(|h| &h.missing_blocks) {
            *lacking.entry(*index).or_default() += 1;
        }
        self.complete_holders() + parts.len() - lacking.values().max().copied().unwrap_or(0)
    }

    /// Whether some block has fewer copies than the policy requires
    /// (cascade issue 58's under-replicated state). `false` when no policy
    /// applies.
    #[must_use]
    pub fn degraded(&self) -> bool {
        self.required_copies.is_some_and(|required| {
            self.fewest_copies() < usize::try_from(required).unwrap_or(usize::MAX)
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

    /// The size of `path`'s blocks in bytes, the last one's excepted.
    ///
    /// # Errors
    ///
    /// The path is unknown, or the index cannot be read.
    async fn block_size(&self, path: &Path) -> anyhow::Result<u32>;

    /// Set how this node keeps the blocks it stores.
    fn hold_as(&self, role: HolderRole);

    /// Fetch and keep those of `blocks` of `path` this node lacks. Returns the
    /// bytes fetched.
    ///
    /// # Errors
    ///
    /// A block no connected peer could supply, or too little room here for the
    /// blocks, which is found before any is fetched.
    async fn prefetch(&self, path: &Path, blocks: Blocks<'_>) -> anyhow::Result<u64>;

    /// Drop those of `blocks` of `path` this node holds that no other live
    /// file uses. The index row stays, so the file still reads by streaming.
    /// Returns the bytes freed.
    ///
    /// # Errors
    ///
    /// The index or block store cannot be read or written.
    async fn evict(&self, path: &Path, blocks: Blocks<'_>) -> anyhow::Result<u64>;

    /// The connected peers that can say which blocks of a file they have, so
    /// that part of a file on them can be verified.
    async fn part_holders(&self) -> Vec<String>;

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
#[path = "holdings_tests.rs"]
mod tests;
