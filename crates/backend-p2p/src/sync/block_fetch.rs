//! How a node fetches the blocks of a file it does not hold from its peers,
//! and the counters that report the work each fetch did.

use std::sync::atomic::{AtomicU64, Ordering};

use cascade_p2p::block::MAX_BLOCK_SIZE;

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
    /// The most requests that were sent and not yet answered at one time.
    pub peak_in_flight: u64,
}

/// Running counters behind [`BlockFetchStats`].
#[derive(Debug, Default)]
pub(crate) struct BlockFetchCounters {
    requests: AtomicU64,
    empty_answers: AtomicU64,
    in_flight: AtomicU64,
    peak_in_flight: AtomicU64,
}

impl BlockFetchCounters {
    /// Count a request as sent; it stays in flight until the returned guard
    /// is dropped.
    pub(crate) fn start(&self) -> InFlight<'_> {
        self.requests.fetch_add(1, Ordering::Relaxed);
        let now = self.in_flight.fetch_add(1, Ordering::Relaxed) + 1;
        self.peak_in_flight.fetch_max(now, Ordering::Relaxed);
        InFlight(self)
    }

    pub(crate) fn note_empty(&self) {
        self.empty_answers.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn snapshot(&self) -> BlockFetchStats {
        BlockFetchStats {
            requests: self.requests.load(Ordering::Relaxed),
            empty_answers: self.empty_answers.load(Ordering::Relaxed),
            peak_in_flight: self.peak_in_flight.load(Ordering::Relaxed),
        }
    }
}

/// One sent block request, counted in flight until dropped.
pub(crate) struct InFlight<'a>(&'a BlockFetchCounters);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::Relaxed);
    }
}
