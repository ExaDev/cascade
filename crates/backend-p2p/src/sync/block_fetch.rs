//! How a node fetches the blocks of a file it does not hold from its peers,
//! and the counters that report the work each fetch did.
//!
//! A file's blocks are fetched with a window of requests in flight (see
//! [`fetch_window`]) and yielded in block order, so a reader assembles the
//! file as before. Each request goes first to the peer most likely to hold
//! the block: the peer that last supplied a block of the same file, else the
//! peer that sent this node the file's row. Until one of those is known, the
//! file's first missing block is asked of the peers one at a time while the
//! rest of the window waits, so a whole window is never sent to a peer
//! without the file. A peer that fails a block is asked last for the rest of
//! the file, and the block is asked of every other connected peer before the
//! fetch fails. Where peers have said which blocks of a file each has (it is
//! spread over them by block range), a block is asked of those that have it
//! first.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use anyhow::{Context, Result};
use cascade_engine::holdings::IndexSet;
use cascade_engine::p2p::block::{BlockHash, MAX_BLOCK_SIZE};
use futures_util::stream::{self, Stream, StreamExt};
use tokio::sync::oneshot;
use tracing::{debug, warn};

use super::{BlockFetchError, Keep, PeerFetchFailure, PeerHandle, SyncEngine};
use crate::index::IndexEntry;

/// The most block bytes this node keeps requested and unanswered at once,
/// across every file and peer.
///
/// It is one block of [`MAX_BLOCK_SIZE`]: a fetch that asked for one block at
/// a time already needed a peer to deliver a block that large within the block
/// request timeout, so a window of this many bytes asks no link to carry more
/// per timeout than a single request already did, and a link that served the
/// largest block before still serves a full window. For the default block
/// sizes it keeps 64 blocks of 128 KiB, 16 of 512 KiB or 8 of 1 MiB in flight,
/// which covers the bandwidth-delay product of a 70 MB/s link at about 120 ms
/// per block round trip.
pub const FETCH_WINDOW_BYTES: u32 = MAX_BLOCK_SIZE;

/// [`FETCH_WINDOW_BYTES`] as the permit count of the engine's fetch budget.
pub(super) const FETCH_WINDOW_PERMITS: usize = FETCH_WINDOW_BYTES as usize;

/// How many blocks of `block_size` bytes one file keeps in flight: as many as
/// fit [`FETCH_WINDOW_BYTES`], and never fewer than one.
#[must_use]
pub const fn fetch_window(block_size: u32) -> usize {
    if block_size == 0 || block_size >= FETCH_WINDOW_BYTES {
        1
    } else {
        (FETCH_WINDOW_BYTES / block_size) as usize
    }
}

/// The work block fetches have done since the engine started, read with
/// [`super::SyncEngine::block_fetch_stats`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockFetchStats {
    /// Block requests sent to peers.
    pub requests: u64,
    /// Requests a peer answered with no data: it did not hold the block or
    /// would not share it.
    pub empty_answers: u64,
    /// Requests that went unanswered until the block request timeout.
    pub timed_out: u64,
    /// The most requests that were sent and not yet answered at one time.
    pub peak_in_flight: u64,
}

/// Running counters behind [`BlockFetchStats`].
#[derive(Debug, Default)]
pub(super) struct BlockFetchCounters {
    requests: AtomicU64,
    empty_answers: AtomicU64,
    timed_out: AtomicU64,
    in_flight: AtomicU64,
    peak_in_flight: AtomicU64,
}

impl BlockFetchCounters {
    /// Count a request as sent; it stays in flight until the returned guard
    /// is dropped.
    fn start(&self) -> InFlight<'_> {
        self.requests.fetch_add(1, Ordering::Relaxed);
        let now = self.in_flight.fetch_add(1, Ordering::Relaxed) + 1;
        self.peak_in_flight.fetch_max(now, Ordering::Relaxed);
        InFlight(self)
    }

    fn note_failure(&self, failure: PeerFetchFailure) {
        let counter = match failure {
            PeerFetchFailure::Empty => &self.empty_answers,
            PeerFetchFailure::TimedOut => &self.timed_out,
            _ => return,
        };
        counter.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn snapshot(&self) -> BlockFetchStats {
        BlockFetchStats {
            requests: self.requests.load(Ordering::Relaxed),
            empty_answers: self.empty_answers.load(Ordering::Relaxed),
            timed_out: self.timed_out.load(Ordering::Relaxed),
            peak_in_flight: self.peak_in_flight.load(Ordering::Relaxed),
        }
    }
}

/// One sent block request, counted in flight until dropped.
struct InFlight<'a>(&'a BlockFetchCounters);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Lock `mutex`, taking the data even if a holder panicked: every value kept
/// behind these locks is a hint or a waiter list that is valid at any point.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The identity of a row's content: the hash of its block hash list, so a
/// hint learned for one version of a path is not used for another.
pub(super) fn content_key(entry: &IndexEntry) -> BlockHash {
    BlockHash::from_data(&entry.block_hashes)
}

/// The most files [`HolderHints`] remembers a holder for. A hint is a path
/// and a device id, so the map stays small; a file whose hint was dropped
/// costs one block asked of the peers one at a time on its next read.
const HOLDER_HINTS: usize = 4096;

/// Which peer to ask first for each file's blocks, by path and content.
#[derive(Debug, Default)]
pub(super) struct HolderHints(Mutex<HashMap<String, (BlockHash, String)>>);

impl HolderHints {
    fn get(&self, path: &str, key: &BlockHash) -> Option<String> {
        lock(&self.0)
            .get(path)
            .filter(|(held, _)| held == key)
            .map(|(_, peer)| peer.clone())
    }

    /// Remember `peer` as the holder of `path` at `key`. A peer that only
    /// sent the row (`supplied` false) does not replace a hint for the same
    /// content: a peer relays rows whose blocks it does not hold, while a
    /// peer that supplied a block holds the file.
    fn note(&self, path: &str, key: BlockHash, peer: &str, supplied: bool) {
        let mut hints = lock(&self.0);
        if !supplied && hints.get(path).is_some_and(|(held, _)| *held == key) {
            return;
        }
        if hints.len() >= HOLDER_HINTS
            && !hints.contains_key(path)
            && let Some(evicted) = hints.keys().next().cloned()
        {
            hints.remove(&evicted);
        }
        hints.insert(path.to_owned(), (key, peer.to_owned()));
    }
}

/// Blocks being fetched now, each with the readers waiting for it.
#[derive(Debug, Clone, Default)]
pub(super) struct InFlightBlocks(Arc<Mutex<HashMap<[u8; 32], Vec<oneshot::Sender<Vec<u8>>>>>>);

/// A reader's part in fetching one block: fetch it, or wait for the reader
/// that is.
enum Join {
    Lead(Lead),
    Follow(oneshot::Receiver<Vec<u8>>),
}

impl InFlightBlocks {
    fn join(&self, hash: [u8; 32]) -> Join {
        let mut blocks = lock(&self.0);
        if let Some(waiters) = blocks.get_mut(&hash) {
            let (tx, rx) = oneshot::channel();
            waiters.push(tx);
            return Join::Follow(rx);
        }
        blocks.insert(hash, Vec::new());
        Join::Lead(Lead {
            blocks: self.clone(),
            hash,
        })
    }
}

/// The reader fetching a block. Dropping it without [`Lead::supply`] (the
/// fetch failed or was abandoned) releases the waiters, which then fetch the
/// block themselves.
struct Lead {
    blocks: InFlightBlocks,
    hash: [u8; 32],
}

impl Lead {
    fn supply(self, data: &[u8]) {
        let waiters = lock(&self.blocks.0).remove(&self.hash);
        for waiter in waiters.into_iter().flatten() {
            let _ = waiter.send(data.to_vec());
        }
    }
}

impl Drop for Lead {
    fn drop(&mut self) {
        lock(&self.blocks.0).remove(&self.hash);
    }
}

/// What one read of a file has learned about which peers hold it.
#[derive(Debug)]
struct FileFetch {
    name: String,
    key: BlockHash,
    block_size: u32,
    /// The peer that last supplied a block of the file, or the hinted holder.
    holder: Mutex<Option<String>>,
    /// Peers that failed a block of the file, asked last from then on.
    failed: Mutex<HashSet<String>>,
    /// Whether a peer has supplied a block of the file in this read, so
    /// requests need not wait for a probe. A hinted holder does not set it:
    /// the probe asks the hinted peer first, and a wrong hint then costs one
    /// empty answer rather than a window of them.
    known: AtomicBool,
    /// The blocks each peer that has part of the file last said it has.
    maps: HashMap<String, IndexSet>,
    /// What becomes of the blocks fetched.
    keep: Keep,
    /// Held while the first block is asked of the peers one at a time.
    probe: tokio::sync::Mutex<()>,
}

impl FileFetch {
    /// Where `peer` comes in the order of peers to ask for block `index`: one
    /// that said it has the block, then the known holder, then peers not yet
    /// tried, then peers that failed a block of the file whatever they said,
    /// then one that said it lacks the block.
    fn rank(&self, peer: &str, index: u64) -> u8 {
        let has = self.maps.get(peer).map(|map| map.contains(index));
        if has == Some(false) {
            4
        } else if lock(&self.failed).contains(peer) {
            3
        } else if has == Some(true) {
            0
        } else if lock(&self.holder).as_deref() == Some(peer) {
            1
        } else {
            2
        }
    }

    fn supplied_by(&self, peer: &str) {
        lock(&self.failed).remove(peer);
        *lock(&self.holder) = Some(peer.to_owned());
        self.known.store(true, Ordering::Release);
    }

    fn failed_by(&self, peer: &str) {
        let mut holder = lock(&self.holder);
        if holder.as_deref() == Some(peer) {
            *holder = None;
        }
        lock(&self.failed).insert(peer.to_owned());
    }
}

impl SyncEngine {
    /// Ask every connected peer for `hash`, returning the first block whose
    /// content matches it.
    ///
    /// # Errors
    ///
    /// [`BlockFetchError::NoPeerConnected`] when no session is open, and
    /// [`BlockFetchError::NotSupplied`] with each asked peer's reason when no
    /// peer returned the block.
    pub async fn fetch_block(
        &self,
        name: &str,
        block_index: usize,
        block_size: u32,
        hash: [u8; 32],
    ) -> Result<Vec<u8>, BlockFetchError> {
        let peers = self.ordered_peers(None).await;
        self.ask_peers(name, block_index, block_size, hash, peers, None)
            .await
            .map(|(data, _)| data)
    }

    /// Note that `peer` sent this node `entry`, so it is asked first for the
    /// entry's blocks until a peer supplies one.
    ///
    /// The sender is the likely holder (a writer sends its row before any
    /// peer relays it), so only the first sender of a row's content is kept.
    pub(super) fn note_row_from(&self, peer: &str, entry: &IndexEntry) {
        if !entry.deleted && !entry.block_hashes.is_empty() {
            self.holder_hints
                .note(&entry.path, content_key(entry), peer, false);
        }
    }

    /// The blocks of `entry` at `indices`, in that order: each read from the
    /// local store, or fetched from peers with a window of requests in flight
    /// (see the module documentation) and stored as `keep` says before it is
    /// yielded.
    ///
    /// The stream ends at the first block that cannot be had, with an error
    /// naming the block and why each peer did not supply it; the blocks
    /// fetched before it stay stored, and the file stays incomplete.
    pub(crate) fn file_blocks<'a>(
        &'a self,
        entry: &IndexEntry,
        indices: Vec<usize>,
        keep: Keep,
    ) -> impl Stream<Item = Result<Vec<u8>>> + Send + 'a {
        let key = content_key(entry);
        let hint = self.holder_hints.get(&entry.path, &key);
        let file = Arc::new(FileFetch {
            name: entry.path.clone(),
            key,
            block_size: entry.effective_block_size(),
            known: AtomicBool::new(false),
            holder: Mutex::new(hint),
            failed: Mutex::new(HashSet::new()),
            maps: self.known_block_maps(entry),
            keep,
            probe: tokio::sync::Mutex::new(()),
        });
        let hashes = Arc::new(entry.block_hashes.clone());
        let window = fetch_window(file.block_size);
        stream::iter(indices)
            .map(move |index| {
                let (file, hashes) = (file.clone(), hashes.clone());
                async move {
                    let start = index.saturating_mul(32);
                    let hash: [u8; 32] = hashes
                        .get(start..start.saturating_add(32))
                        .and_then(|chunk| chunk.try_into().ok())
                        .ok_or_else(|| {
                            anyhow::anyhow!("block hash {index} out of range for {}", file.name)
                        })?;
                    self.file_block(&file, index, hash).await.with_context(|| {
                        format!(
                            "block {} of {} is not held here",
                            BlockHash(hash),
                            file.name
                        )
                    })
                }
            })
            .buffered(window)
    }

    /// Block `index` of `file`, from the local store or a peer.
    async fn file_block(&self, file: &FileFetch, index: usize, hash: [u8; 32]) -> Result<Vec<u8>> {
        let block = BlockHash(hash);
        let lead = loop {
            if let Some(data) = self.blocks.get_block(&block).await? {
                return Ok(data);
            }
            match self.fetch_inflight.join(hash) {
                Join::Lead(lead) => break lead,
                Join::Follow(rx) => {
                    if let Ok(data) = rx.await {
                        // The reader that fetched it may not have kept it.
                        if file.keep == Keep::Always && !self.blocks.has_block(&block) {
                            self.keep_block(&block, &data, file.keep).await?;
                        }
                        return Ok(data);
                    }
                    // The reader fetching it failed or gave up: try again.
                }
            }
        };
        let _probe = if file.known.load(Ordering::Acquire) {
            None
        } else {
            let probe = file.probe.lock().await;
            // A probe that finished while this request waited found a holder.
            (!file.known.load(Ordering::Acquire)).then_some(probe)
        };
        let _budget = self
            .fetch_budget
            .acquire_many(file.block_size.min(FETCH_WINDOW_BYTES))
            .await
            .context("the block fetch budget was closed")?;
        let peers = self.ordered_peers(Some((file, index as u64))).await;
        let (data, supplier) = self
            .ask_peers(&file.name, index, file.block_size, hash, peers, Some(file))
            .await?;
        file.supplied_by(&supplier);
        self.holder_hints
            .note(&file.name, file.key, &supplier, true);
        self.keep_block(&block, &data, file.keep).await?;
        lead.supply(&data);
        Ok(data)
    }

    /// Every connected peer, in the order to ask it for the block at the index
    /// given with `file`: the peers that said they have it and the file's
    /// known holder, then the preferred peers in their order, then
    /// the rest by device id, with peers that failed the file and those that
    /// said they lack the block last.
    async fn ordered_peers(&self, file: Option<(&FileFetch, u64)>) -> Vec<(String, PeerHandle)> {
        let mut peers: Vec<(String, PeerHandle)> = self
            .peers
            .lock()
            .await
            .iter()
            .map(|(id, handle)| (id.clone(), handle.clone()))
            .collect();
        let preferred = self.preferred_peers.lock().await;
        peers.sort_by_cached_key(|(id, _)| {
            (
                file.map_or(0, |(file, index)| file.rank(id, index)),
                preferred
                    .iter()
                    .position(|p| p == id)
                    .unwrap_or(preferred.len()),
                id.clone(),
            )
        });
        peers
    }

    /// Ask `peers` in turn for block `block_index` of `name`, returning the
    /// first matching block and the peer that supplied it. Each peer that
    /// fails is recorded against `file` and logged at `warn`, or at `debug`
    /// when it answered that it does not have the block, which is what a
    /// holder of part of a file does.
    async fn ask_peers(
        &self,
        name: &str,
        block_index: usize,
        block_size: u32,
        hash: [u8; 32],
        peers: Vec<(String, PeerHandle)>,
        file: Option<&FileFetch>,
    ) -> Result<(Vec<u8>, String), BlockFetchError> {
        if peers.is_empty() {
            warn!(
                target: "cascade::backend::p2p",
                path = %name,
                block = block_index,
                "block is not held here and no peer is connected to fetch it from",
            );
            return Err(BlockFetchError::NoPeerConnected);
        }
        let offset = (block_index as u64) * u64::from(block_size);
        let mut failures = Vec::with_capacity(peers.len());
        for (device_id, handle) in peers {
            let in_flight = self.fetch_counters.start();
            let answer = handle
                .request_block(
                    self.folder_id.clone(),
                    name.to_owned(),
                    offset,
                    block_size,
                    hash,
                )
                .await;
            drop(in_flight);
            match answer {
                Ok(data) => return Ok((data, device_id)),
                Err(failure) => {
                    self.fetch_counters.note_failure(failure);
                    if let Some(file) = file {
                        file.failed_by(&device_id);
                    }
                    if matches!(failure, PeerFetchFailure::Empty) {
                        debug!(
                            target: "cascade::backend::p2p",
                            peer = %device_id,
                            path = %name,
                            block = block_index,
                            "peer does not have a block",
                        );
                    } else {
                        warn!(
                            target: "cascade::backend::p2p",
                            peer = %device_id,
                            path = %name,
                            block = block_index,
                            reason = %failure,
                            "peer did not supply a block",
                        );
                    }
                    failures.push((device_id, failure));
                }
            }
        }
        Err(BlockFetchError::NotSupplied(failures))
    }
}
