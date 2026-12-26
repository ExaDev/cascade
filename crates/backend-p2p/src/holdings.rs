//! The P2P backend's block-level status (cascade issue 57): which blocks of a
//! file this node holds, read from its index and block store, and the
//! prefetch and eviction a composite backend's placement drives.

use std::collections::HashSet;
use std::path::Path;

use anyhow::Result;
use async_trait::async_trait;
use cascade_engine::holdings::{
    BlockHolder, Blocks, HoldState, HolderBlocks, HolderRole, IndexSet, PeerHoldings,
    PeerQueryError, StorageBudget,
};
use cascade_engine::p2p::block::BlockHash;
use futures_util::StreamExt;

use crate::P2pBackend;
use crate::index::IndexEntry;
use crate::sync::{Keep, file_content};

/// The width of one block hash in an index row's `block_hashes`.
const HASH_LEN: usize = 32;

fn block_hashes(entry: &IndexEntry) -> impl Iterator<Item = BlockHash> + '_ {
    entry.block_hashes.chunks_exact(HASH_LEN).map(|chunk| {
        let mut hash = [0u8; HASH_LEN];
        hash.copy_from_slice(chunk);
        BlockHash(hash)
    })
}

/// The length of block `index` of `entry`: the block size, or what is left
/// of the file for the last block.
fn block_len(entry: &IndexEntry, index: u64) -> u64 {
    let size = u64::from(entry.effective_block_size());
    entry
        .size
        .saturating_sub(index.saturating_mul(size))
        .min(size)
}

fn path_key(path: &Path) -> Result<String> {
    Ok(path
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("non-utf8 path {}", path.display()))?
        .trim_start_matches('/')
        .to_owned())
}

/// The row's version vector as `device:counter` pairs, comma separated.
fn version_string(entry: &IndexEntry) -> String {
    format_version(&entry.version)
}

/// A version vector as `device:counter` pairs, comma separated: the form
/// [`HolderBlocks::version`] carries and peer copies are recorded under.
fn format_version(version: &[(u64, u64)]) -> String {
    version
        .iter()
        .map(|(device, counter)| format!("{device:x}:{counter}"))
        .collect::<Vec<_>>()
        .join(",")
}

impl P2pBackend {
    fn live_entry(&self, path: &str) -> Result<IndexEntry> {
        let entry = self
            .index
            .get(path)?
            .ok_or_else(|| anyhow::anyhow!("not found: {path}"))?;
        if entry.deleted {
            anyhow::bail!("not found (deleted): {path}");
        }
        Ok(entry)
    }
}

#[async_trait]
impl BlockHolder for P2pBackend {
    fn holder_id(&self) -> String {
        self.sync.device_id().to_owned()
    }

    async fn holdings(&self, path: &Path) -> Result<HolderBlocks> {
        let key = path_key(path)?;
        let entry = self.live_entry(&key)?;
        let missing: Vec<u64> = (0u64..)
            .zip(block_hashes(&entry))
            .filter(|(_, hash)| !self.blocks.has_block(hash))
            .map(|(index, _)| index)
            .collect();
        let total = u64::try_from(entry.block_hashes.len() / HASH_LEN)?;
        let state = if missing.is_empty() {
            HoldState::Complete
        } else if self.prefetching.lock().await.contains(&key) {
            HoldState::Pending
        } else {
            HoldState::Streaming
        };
        Ok(HolderBlocks {
            holder: self.holder_id(),
            total_blocks: total,
            held_blocks: total.saturating_sub(u64::try_from(missing.len())?),
            missing_blocks: missing,
            state,
            version: Some(version_string(&entry)),
            error: self.fetch_error(&key),
            cache: false,
        })
    }

    async fn block_size(&self, path: &Path) -> Result<u32> {
        Ok(self.live_entry(&path_key(path)?)?.effective_block_size())
    }

    fn hold_as(&self, role: HolderRole) {
        self.sync.hold_as(role);
    }

    async fn part_holders(&self) -> Vec<String> {
        self.sync.block_map_peers().await
    }

    async fn own_neighbours(&self) -> Option<Vec<String>> {
        self.sync.lan_neighbours().await
    }

    async fn peer_neighbours(&self, peer: &str) -> Result<Option<Vec<String>>, PeerQueryError> {
        self.sync.request_sites(peer).await
    }

    async fn own_budget(&self) -> Result<StorageBudget> {
        self.sync.own_budget()
    }

    async fn peer_budget(&self, peer: &str) -> Result<StorageBudget, PeerQueryError> {
        self.sync.request_budget(peer).await
    }

    async fn peer_holdings(&self, peer: &str, paths: &[String]) -> Result<PeerHoldings> {
        let mut answer = PeerHoldings::default();
        // This node's version and block count of each path it has a live row
        // for; a path it does not know cannot be verified against anything.
        let mut ours: Vec<(String, String, u64)> = Vec::new();
        let mut ask: Vec<String> = Vec::new();
        for path in paths {
            let Ok(entry) = self.live_entry(path) else {
                continue;
            };
            let version = version_string(&entry);
            let total = u64::try_from(entry.block_hashes.len() / HASH_LEN)?;
            if self.index.peer_copy(peer, path)?.as_deref() == Some(version.as_str()) {
                answer
                    .holdings
                    .push((path.clone(), complete(peer, total, version.clone())));
            } else {
                ask.push(path.clone());
            }
            ours.push((path.clone(), version, total));
        }
        if ask.is_empty() {
            return Ok(answer);
        }
        let (progress, reports) = match self.sync.request_holdings(peer, &ask).await {
            Ok(answered) => answered,
            Err(failure) => {
                answer.failure = Some(failure);
                return Ok(answer);
            }
        };
        answer.progress = Some(progress);
        // The rows of the paths the peer has some blocks of.
        let mut parts: Vec<IndexEntry> = Vec::new();
        for report in reports {
            let Some((path, version, _)) = ours.iter().find(|(p, _, _)| *p == report.path) else {
                continue;
            };
            let theirs = report.version.map(|v| format_version(&v.counters));
            if theirs.as_deref() == Some(version.as_str())
                && report.held_blocks == report.total_blocks
            {
                self.index.record_peer_copy(peer, path, version)?;
                self.forget_block_map(peer, path);
                answer.holdings.push((
                    path.clone(),
                    complete(peer, report.total_blocks, version.clone()),
                ));
                continue;
            }
            self.index.forget_peer_copy(peer, path)?;
            if theirs.as_deref() == Some(version.as_str())
                && report.held_blocks > 0
                && let Ok(entry) = self.live_entry(path)
            {
                parts.push(entry);
            } else {
                self.forget_block_map(peer, path);
            }
            let state = if report.error.is_none() && theirs.as_deref() == Some(version.as_str()) {
                HoldState::Pending
            } else {
                HoldState::Streaming
            };
            answer.holdings.push((
                path.clone(),
                HolderBlocks {
                    holder: peer.to_owned(),
                    total_blocks: report.total_blocks,
                    held_blocks: report.held_blocks,
                    missing_blocks: Vec::new(),
                    state,
                    version: theirs,
                    error: report.error,
                    cache: false,
                },
            ));
        }
        answer.maps = self.peer_block_maps(peer, parts).await;
        // The peer may have stored more since it gave its counts.
        for (path, map) in &answer.maps {
            for (_, held) in answer.holdings.iter_mut().filter(|(p, _)| p == path) {
                held.held_blocks = map.count();
            }
        }
        Ok(answer)
    }

    async fn prefetch(&self, path: &Path, blocks: Blocks<'_>) -> Result<u64> {
        let key = path_key(path)?;
        let entry = self.live_entry(&key)?;
        if !self.prefetching.lock().await.insert(key.clone()) {
            // Another prefetch of the path is running; it fetches the blocks.
            return Ok(0);
        }
        let fetched = self.fetch_missing(&entry, blocks).await;
        self.prefetching.lock().await.remove(&key);
        self.sync
            .note_fetch_outcome(&key, fetched.as_ref().err().map(|e| format!("{e:#}")));
        fetched
    }

    async fn evict(&self, path: &Path, blocks: Blocks<'_>) -> Result<u64> {
        let key = path_key(path)?;
        let entry = self.live_entry(&key)?;
        // Blocks are content-addressed and shared between files with equal
        // content, so keep every block another live row still uses.
        let shared: HashSet<BlockHash> = self
            .index
            .entries_since(0)?
            .iter()
            .filter(|other| !other.deleted && other.path != key)
            .flat_map(|other| block_hashes(other).collect::<Vec<_>>())
            .collect();
        let mut freed = 0u64;
        for (index, hash) in (0u64..).zip(block_hashes(&entry)) {
            if blocks.contains(index) && self.blocks.has_block(&hash) && !shared.contains(&hash) {
                self.blocks.remove_block(&hash).await?;
                freed = freed.saturating_add(block_len(&entry, index));
            }
        }
        Ok(freed)
    }

    async fn connected_holders(&self) -> Vec<String> {
        self.sync.peer_ids().await
    }

    async fn prefer_holders(&self, order: Vec<String>) {
        self.sync.prefer_peers(order).await;
    }
}

/// A peer's complete copy of a file of `total` blocks at `version`.
fn complete(peer: &str, total: u64, version: String) -> HolderBlocks {
    HolderBlocks {
        holder: peer.to_owned(),
        total_blocks: total,
        held_blocks: total,
        missing_blocks: Vec::new(),
        state: HoldState::Complete,
        version: Some(version),
        error: None,
        cache: false,
    }
}

impl P2pBackend {
    fn fetch_error(&self, path: &str) -> Option<String> {
        self.sync.fetch_error(path)
    }

    /// Which blocks `peer` has of each of `parts`, by path, kept as well for
    /// the block fetches to ask it for those. A peer that cannot be asked, or
    /// has no such version any more, is left out.
    async fn peer_block_maps(&self, peer: &str, parts: Vec<IndexEntry>) -> Vec<(String, IndexSet)> {
        if parts.is_empty() {
            return Vec::new();
        }
        let asked: Vec<_> = parts.iter().map(file_content).collect();
        let answered = match self.sync.request_block_maps(peer, &asked).await {
            Ok(maps) => maps,
            Err(PeerQueryError::Unsupported) => return Vec::new(),
            Err(error) => {
                tracing::debug!(
                    target: "cascade::backend::p2p",
                    peer = %peer,
                    %error,
                    "a peer did not say which blocks it has",
                );
                return Vec::new();
            }
        };
        let mut maps = Vec::with_capacity(parts.len());
        for (entry, map) in parts.into_iter().zip(answered) {
            let map = map.filter(|m| m.len() == (entry.block_hashes.len() / HASH_LEN) as u64);
            self.sync.note_block_map(peer, &entry, map.clone());
            if let Some(map) = map {
                maps.push((entry.path, map));
            }
        }
        maps
    }

    fn forget_block_map(&self, peer: &str, path: &str) {
        if let Ok(entry) = self.live_entry(path) {
            self.sync.note_block_map(peer, &entry, None);
        }
    }

    async fn fetch_missing(&self, entry: &IndexEntry, wanted: Blocks<'_>) -> Result<u64> {
        let mut missing: Vec<usize> = Vec::new();
        let mut bytes = 0u64;
        for (index, hash) in (0u64..).zip(block_hashes(entry)) {
            if wanted.contains(index) && !self.blocks.has_block(&hash) {
                missing.push(usize::try_from(index)?);
                bytes = bytes.saturating_add(block_len(entry, index));
            }
        }
        if missing.is_empty() {
            return Ok(0);
        }
        self.sync.ensure_room(bytes)?;
        let blocks = self.sync.file_blocks(entry, missing, Keep::Always);
        futures_util::pin_mut!(blocks);
        let mut fetched = 0u64;
        while let Some(block) = blocks.next().await {
            fetched = fetched.saturating_add(u64::try_from(block?.len())?);
        }
        Ok(fetched)
    }
}
