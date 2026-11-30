//! The conflict worker: resolves conflicts deferred because the losing
//! version's blocks were not held here, fetching those blocks from the
//! connected peers first. Split out of `sync.rs` to keep that file under the
//! source-length cap; declared from there via `mod conflict_worker;`, so it
//! is a child module with full private access to `SyncEngine`.
//!
//! A conflict is resolved only once this node holds the loser's blocks, so a
//! conflict copy is never a row whose content lives nowhere: until then the
//! loser stays where it was, unsuperseded. Deferred conflicts are kept in the
//! index, so the worker picks them up again after a restart.

use std::sync::atomic::Ordering;
use std::time::Duration;

use super::{BlockHash, IndexEntry, Result, SyncEngine, entry_to_file_info, merge::Merged, warn};

/// Most blocks one pass of the worker fetches. Blocks are fetched one at a
/// time, so this bounds both the work and the disk one pass takes; the rest
/// wait for the next pass.
const BLOCKS_PER_PASS: usize = 256;

/// How long the worker waits between passes while conflicts are pending and
/// nothing wakes it (a new deferral or a peer session starting does).
const RETRY_INTERVAL: Duration = Duration::from_mins(1);

impl SyncEngine {
    /// Start the conflict worker if it is not running, and wake it.
    pub(crate) fn wake_conflict_worker(&self) {
        if !self.conflict_worker_started.swap(true, Ordering::AcqRel) {
            let engine = self.clone();
            tokio::spawn(async move { engine.run_conflict_worker().await });
        }
        self.conflict_wake.notify_one();
    }

    async fn run_conflict_worker(&self) {
        loop {
            let progressed = match self.retry_pending_conflicts().await {
                Ok(progressed) => progressed,
                Err(e) => {
                    warn!(
                        target: "cascade::backend::p2p",
                        error = %e,
                        "could not retry pending conflicts",
                    );
                    false
                }
            };
            let pending = self
                .index
                .pending_conflicts()
                .map_or(true, |pending| !pending.is_empty());
            if progressed && pending {
                continue;
            }
            tokio::select! {
                () = self.conflict_wake.notified() => {}
                () = tokio::time::sleep(RETRY_INTERVAL), if pending => {}
            }
        }
    }

    /// One pass over the deferred conflicts: resolve each whose loser's
    /// blocks are now held, and fetch up to [`BLOCKS_PER_PASS`] missing
    /// blocks for the rest. Returns whether the pass resolved a conflict or
    /// stored a block.
    pub(crate) async fn retry_pending_conflicts(&self) -> Result<bool> {
        let mut budget = BLOCKS_PER_PASS;
        let mut progressed = false;
        for pending in self.index.pending_conflicts()? {
            let file = entry_to_file_info(&pending)?;
            let (merged, _) = self.merge_one(&file, None)?;
            if merged != Merged::Deferred {
                self.index.clear_pending_conflict(&pending)?;
                progressed = true;
                continue;
            }
            // Either side may be the loser; fetching both is what lets the
            // conflict resolve, and the winner's content is wanted anyway.
            let local = self.index.get(&pending.path)?;
            for entry in std::iter::once(&pending).chain(local.as_ref()) {
                if budget == 0 {
                    return Ok(progressed);
                }
                let fetched = self.fetch_missing_blocks(entry, &mut budget).await;
                progressed |= fetched > 0;
            }
        }
        Ok(progressed)
    }

    /// Fetch the blocks of `entry` this node lacks from the connected peers,
    /// one at a time, spending one unit of `budget` per attempt. Returns how
    /// many were stored.
    async fn fetch_missing_blocks(&self, entry: &IndexEntry, budget: &mut usize) -> usize {
        let block_size = cascade_p2p::block::block_size_for_file(entry.size);
        let mut stored = 0;
        for (index, chunk) in entry.block_hashes.chunks_exact(32).enumerate() {
            let Ok(hash) = <[u8; 32]>::try_from(chunk).map(BlockHash) else {
                continue;
            };
            if self.blocks.has_block(&hash) {
                continue;
            }
            if *budget == 0 {
                break;
            }
            *budget -= 1;
            let held = match self
                .fetch_block(&entry.path, index, block_size, hash.0)
                .await
            {
                Some(data) => self.blocks.store_block(&hash, &data).await,
                None => Err(anyhow::anyhow!("no connected peer has it")),
            };
            match held {
                Ok(()) => stored += 1,
                Err(e) => {
                    warn!(
                        target: "cascade::backend::p2p",
                        path = %entry.path,
                        block = index,
                        error = %e,
                        "could not fetch a block a pending conflict needs",
                    );
                    break;
                }
            }
        }
        stored
    }
}
