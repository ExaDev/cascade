//! The P2P backend's block-level status (cascade issue 57): which blocks of a
//! file this node holds, read from its index and block store, and the
//! prefetch and eviction a composite backend's placement drives.

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result};
use async_trait::async_trait;
use cascade_engine::holdings::{BlockHolder, HoldState, HolderBlocks};
use cascade_p2p::block::BlockHash;

use crate::P2pBackend;
use crate::index::IndexEntry;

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
    entry
        .version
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
        })
    }

    async fn prefetch(&self, path: &Path) -> Result<u64> {
        let key = path_key(path)?;
        let entry = self.live_entry(&key)?;
        if !self.prefetching.lock().await.insert(key.clone()) {
            // Another prefetch of the path is running; it fetches the blocks.
            return Ok(0);
        }
        let fetched = self.fetch_missing(&key, &entry).await;
        self.prefetching.lock().await.remove(&key);
        fetched
    }

    async fn evict(&self, path: &Path) -> Result<u64> {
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
            if self.blocks.has_block(&hash) && !shared.contains(&hash) {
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

impl P2pBackend {
    async fn fetch_missing(&self, key: &str, entry: &IndexEntry) -> Result<u64> {
        let block_size = entry.effective_block_size();
        let mut fetched = 0u64;
        for (index, hash) in (0usize..).zip(block_hashes(entry)) {
            if self.blocks.has_block(&hash) {
                continue;
            }
            let data = self
                .sync
                .fetch_block(key, index, block_size, hash.0)
                .await
                .with_context(|| {
                    format!("block {hash} of {key} is not held by any connected peer")
                })?;
            self.blocks.store_block(&hash, &data).await?;
            fetched = fetched.saturating_add(u64::try_from(data.len())?);
        }
        Ok(fetched)
    }
}
