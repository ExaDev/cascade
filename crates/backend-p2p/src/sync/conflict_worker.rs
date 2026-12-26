//! The conflict worker: writes the conflict copies that waited because the
//! losing version's blocks were not held here, fetching those blocks from the
//! connected peers first. Split out of `sync.rs` to keep that file under the
//! source-length cap; declared from there via `mod conflict_worker;`, so it
//! is a child module with full private access to `SyncEngine`.
//!
//! The winner of a conflict is written at once; only the loser's copy waits,
//! so no copy row is ever advertised without its content held here. A losing
//! version there is no room for here is not fetched: its copy is written once
//! the connected peers hold every block of it between them. Waiting copies are
//! kept in the index, so the worker picks them up again after a restart.

use std::sync::atomic::Ordering;
use std::time::Duration;

use super::{BlockHash, IndexEntry, Result, SyncEngine, Version, unix_timestamp_seconds, warn};

/// Most block fetches one pass of the worker attempts. Blocks are fetched
/// one at a time, so this bounds both the work and the disk one pass takes;
/// the rest wait for the next pass. A copy whose blocks are already held is
/// written without spending any of it.
const BLOCKS_PER_PASS: usize = 256;

/// How long the worker waits between passes while copies are pending and
/// nothing wakes it (a new deferral or a peer session starting does).
const RETRY_INTERVAL: Duration = Duration::from_mins(1);

/// The wait after a copy's first failed fetch; it doubles with each further
/// failure up to [`MAX_BACKOFF`], so a copy no connected peer can serve does
/// not take the fetch budget from the others.
const FIRST_BACKOFF: Duration = Duration::from_mins(1);

/// The longest a copy waits between attempts. A new peer session makes every
/// pending copy due at once, since that peer may hold the blocks.
const MAX_BACKOFF: Duration = Duration::from_hours(24);

impl SyncEngine {
    /// Start the conflict worker if it is not running, and wake it.
    pub(crate) fn wake_conflict_worker(&self) {
        if !self.conflict_worker_started.swap(true, Ordering::AcqRel) {
            let engine = self.clone();
            self.spawn_tracked(async move { engine.run_conflict_worker().await });
        }
        self.conflict_wake.notify_one();
    }

    /// A new peer session may hold blocks a waiting copy needs: make every
    /// waiting copy due and wake the worker.
    pub(crate) fn retry_copies_for_new_peer(&self) -> Result<()> {
        self.index.make_pending_copies_due()?;
        self.wake_conflict_worker();
        Ok(())
    }

    async fn run_conflict_worker(&self) {
        loop {
            let progressed = match self.retry_pending_copies().await {
                Ok(progressed) => progressed,
                Err(e) => {
                    warn!(
                        target: "cascade::backend::p2p",
                        error = %e,
                        "could not retry pending conflict copies",
                    );
                    false
                }
            };
            let pending = self
                .index
                .pending_copies()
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

    /// One pass over the waiting copies: write each whose loser's blocks are
    /// held, fetch up to [`BLOCKS_PER_PASS`] missing blocks for those that
    /// are due, and back off the ones whose fetch failed. Returns whether
    /// the pass wrote a copy or stored a block.
    pub(crate) async fn retry_pending_copies(&self) -> Result<bool> {
        let mut budget = BLOCKS_PER_PASS;
        let mut progressed = false;
        let now = unix_timestamp_seconds();
        for pending in self.index.pending_copies()? {
            let loser = &pending.loser;
            if !self.holds_blocks(loser) {
                if pending.next_attempt > now || budget == 0 {
                    continue;
                }
                if self.ensure_room(self.missing_bytes(loser)).is_err() {
                    if self.held_between_peers(loser).await {
                        self.write_pending_copy(loser)?;
                        progressed = true;
                    } else {
                        self.back_off(loser, pending.attempts, now)?;
                    }
                    continue;
                }
                let fetched = self.fetch_missing_blocks(loser, &mut budget).await;
                progressed |= fetched > 0;
                if !self.holds_blocks(loser) {
                    if fetched == 0 {
                        self.back_off(loser, pending.attempts, now)?;
                    }
                    continue;
                }
            }
            self.write_pending_copy(loser)?;
            progressed = true;
        }
        Ok(progressed)
    }

    /// Put `loser` off after an attempt that got nowhere.
    fn back_off(&self, loser: &IndexEntry, attempts: u64, now: i64) -> Result<()> {
        let wait = i64::try_from(backoff(attempts).as_secs()).unwrap_or(i64::MAX);
        self.index
            .back_off_pending_copy(loser, now.saturating_add(wait))
    }

    /// Bytes of `entry`'s blocks this node lacks, each counted at the full
    /// block size and in all at most the file's size.
    fn missing_bytes(&self, entry: &IndexEntry) -> u64 {
        let held = self.own_block_map(entry);
        (held.len() - held.count())
            .saturating_mul(u64::from(entry.effective_block_size()))
            .min(entry.size)
    }

    /// Write the conflict copy of `loser`, whose blocks are held, unless one
    /// is no longer needed, then give the row at its path the merged vector
    /// if it does not yet supersede the loser, and stop waiting for it.
    fn write_pending_copy(&self, loser: &IndexEntry) -> Result<()> {
        self.index.write_atomically(|write| {
            let mut rows: Vec<IndexEntry> = self
                .plan_conflict_copy(&loser.path, loser, &|path| write.get(path))?
                .into_iter()
                .collect();
            if let Some(mut current) = write.get(&loser.path)? {
                let mut version = Version {
                    counters: current.version.clone(),
                };
                let lost = Version {
                    counters: loser.version.clone(),
                };
                if version != lost && !version.dominates(&lost) {
                    version.merge(&lost);
                    // A vector over the limit may not be stored; the row then
                    // keeps its own, with the copy written all the same.
                    if version.exceeds_limit() {
                        return Ok(rows);
                    }
                    current.version = version.counters;
                    rows.push(current);
                }
            }
            Ok(rows)
        })?;
        self.index.clear_pending_copy(loser)
    }

    /// Fetch the blocks of `entry` this node lacks from the connected peers,
    /// one at a time, spending one unit of `budget` per attempt and stopping
    /// at the first that fails. Returns how many were stored.
    async fn fetch_missing_blocks(&self, entry: &IndexEntry, budget: &mut usize) -> usize {
        let block_size = entry.effective_block_size();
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
                Ok(data) => self.blocks.store_block(&hash, &data).await,
                Err(e) => Err(e.into()),
            };
            match held {
                Ok(()) => stored += 1,
                Err(e) => {
                    warn!(
                        target: "cascade::backend::p2p",
                        path = %entry.path,
                        block = index,
                        error = %e,
                        "could not fetch a block a conflict copy needs",
                    );
                    break;
                }
            }
        }
        stored
    }
}

/// The wait after `attempts` earlier failures.
fn backoff(attempts: u64) -> Duration {
    let doublings = u32::try_from(attempts.min(16)).unwrap_or(16);
    FIRST_BACKOFF
        .saturating_mul(2u32.saturating_pow(doublings))
        .min(MAX_BACKOFF)
}
