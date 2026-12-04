//! The holdings exchange (the `holdings` capability domain): ask a peer how
//! many blocks of named files it holds and at which version, and answer the
//! same question from this node's index and block store.
//!
//! A node advertises the domain unless [`SyncEngine::set_advertise_holdings`]
//! turned it off, and sends a `HoldingsRequest` only to a peer that advertised
//! it, so a peer that predates the exchange never sees its frames.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use cascade_engine::holdings::PeerQueryError;
use cascade_p2p::block::BlockHash;
use cascade_p2p::protocol::{
    BepMessage, CapabilityDomain, HoldingReport, MAX_HOLDINGS_PATHS, Version,
};
use tokio::sync::{Mutex, mpsc, oneshot};

use super::{BLOCK_REQUEST_TIMEOUT, CallerAuthentication, SyncEngine};

/// An answer to one request: the answering peer's fetched-block counter and
/// one report per path.
type Answer = (u64, Vec<HoldingReport>);

/// The holdings exchange's state on one engine.
#[derive(Debug)]
pub struct HoldingsState {
    /// Whether the opening Handshake advertises [`CapabilityDomain::Holdings`].
    advertise: AtomicBool,
    /// Blocks this node has stored from its peers since it started.
    fetched_blocks: AtomicU64,
    /// The last fetch error per path, cleared by a fetch that succeeds.
    fetch_errors: std::sync::Mutex<HashMap<String, String>>,
    /// Requests awaiting an answer, keyed by peer and request id.
    waiters: Mutex<HashMap<(String, u64), oneshot::Sender<Answer>>>,
}

impl Default for HoldingsState {
    fn default() -> Self {
        Self {
            advertise: AtomicBool::new(true),
            fetched_blocks: AtomicU64::new(0),
            fetch_errors: std::sync::Mutex::new(HashMap::new()),
            waiters: Mutex::new(HashMap::new()),
        }
    }
}

impl SyncEngine {
    /// Whether this node advertises [`CapabilityDomain::Holdings`]: `true`
    /// unless turned off.
    #[must_use]
    pub fn advertise_holdings(&self) -> bool {
        self.holdings.advertise.load(Ordering::Acquire)
    }

    /// Advertise [`CapabilityDomain::Holdings`] on sessions opened from now
    /// on, or stop: a node that does not advertise it neither asks nor answers,
    /// as a node that predates the exchange does.
    pub fn set_advertise_holdings(&self, enabled: bool) {
        self.holdings.advertise.store(enabled, Ordering::Release);
    }

    /// Count one block stored from a peer.
    pub(super) fn note_fetched_block(&self) {
        self.holdings.fetched_blocks.fetch_add(1, Ordering::Relaxed);
    }

    /// Record the outcome of fetching `path`'s missing blocks: the error that
    /// stopped it, or `None` once a fetch succeeded.
    pub fn note_fetch_outcome(&self, path: &str, error: Option<String>) {
        let mut errors = self
            .holdings
            .fetch_errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match error {
            Some(error) => errors.insert(path.to_owned(), error),
            None => errors.remove(path),
        };
    }

    /// The error that stopped the last fetch of `path`'s blocks, until one
    /// succeeds.
    #[must_use]
    pub fn fetch_error(&self, path: &str) -> Option<String> {
        self.holdings
            .fetch_errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(path)
            .cloned()
    }

    /// Ask `peer` what it holds of `paths`, in requests of at most
    /// [`MAX_HOLDINGS_PATHS`]. Returns the peer's fetched-block counter from
    /// its last answer and one report per path.
    ///
    /// # Errors
    ///
    /// [`PeerQueryError::NotConnected`] with no session to the peer,
    /// [`PeerQueryError::Unsupported`] when it did not advertise the exchange,
    /// [`PeerQueryError::Unanswered`] when a request got no answer.
    pub async fn request_holdings(
        &self,
        peer: &str,
        paths: &[String],
    ) -> Result<Answer, PeerQueryError> {
        let handle = self
            .peers
            .lock()
            .await
            .get(peer)
            .cloned()
            .ok_or(PeerQueryError::NotConnected)?;
        if !self.advertise_holdings() || !handle.peer_domains.contains(&CapabilityDomain::Holdings)
        {
            return Err(PeerQueryError::Unsupported);
        }
        let mut progress = 0;
        let mut reports = Vec::with_capacity(paths.len());
        for chunk in paths.chunks(MAX_HOLDINGS_PATHS as usize) {
            let request_id = handle.next_request_id.fetch_add(1, Ordering::Relaxed);
            let key = (peer.to_owned(), request_id);
            let (tx, rx) = oneshot::channel();
            self.holdings.waiters.lock().await.insert(key.clone(), tx);
            let sent = handle.outbound.send(BepMessage::HoldingsRequest {
                request_id,
                folder: self.folder_id.clone(),
                paths: chunk.to_vec(),
            });
            let answer = match sent {
                Ok(()) => tokio::time::timeout(BLOCK_REQUEST_TIMEOUT, rx)
                    .await
                    .map_err(|_| PeerQueryError::Unanswered("timed out".into()))
                    .and_then(|answer| {
                        answer.map_err(|_| PeerQueryError::Unanswered("session closed".into()))
                    }),
                Err(_) => Err(PeerQueryError::Unanswered("session closed".into())),
            };
            self.holdings.waiters.lock().await.remove(&key);
            let (fetched, answered) = answer?;
            progress = fetched;
            reports.extend(answered);
        }
        Ok((progress, reports))
    }

    /// Answer a peer's `HoldingsRequest` on `outbound`. A peer that may not
    /// read this folder, or asks about another folder, learns nothing: every
    /// path is reported with no version, as a path with no live row is.
    pub(super) async fn answer_holdings(
        &self,
        peer: &str,
        caller_auth: CallerAuthentication,
        request_id: u64,
        folder: &str,
        paths: Vec<String>,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        let readable =
            folder == self.folder_id && self.data_access_for(peer, caller_auth).await.read;
        let reports = paths
            .into_iter()
            .map(|path| {
                if readable {
                    self.report(path)
                } else {
                    unknown(path)
                }
            })
            .collect();
        outbound
            .send(BepMessage::HoldingsResponse {
                request_id,
                fetched_blocks: self.holdings.fetched_blocks.load(Ordering::Relaxed),
                reports,
            })
            .ok();
    }

    /// This node's blocks of `path`, for a holdings answer.
    fn report(&self, path: String) -> HoldingReport {
        let entry = match self.index.get(&path) {
            Ok(Some(entry)) if !entry.deleted && !entry.is_dir => entry,
            _ => return unknown(path),
        };
        let hashes = entry.block_hashes.chunks_exact(32);
        let total = hashes.len() as u64;
        let held = hashes
            .filter(|chunk| {
                let mut hash = [0u8; 32];
                hash.copy_from_slice(chunk);
                self.blocks.has_block(&BlockHash(hash))
            })
            .count() as u64;
        let error = self.fetch_error(&path);
        HoldingReport {
            path,
            version: Some(Version {
                counters: entry.version,
            }),
            total_blocks: total,
            held_blocks: held,
            error,
        }
    }

    /// Hand a peer's `HoldingsResponse` to the request waiting for it; an
    /// answer nobody waits for (it came after the timeout) is dropped.
    pub(super) async fn deliver_holdings(
        &self,
        peer: &str,
        request_id: u64,
        fetched_blocks: u64,
        reports: Vec<HoldingReport>,
    ) {
        let waiter = self
            .holdings
            .waiters
            .lock()
            .await
            .remove(&(peer.to_owned(), request_id));
        if let Some(waiter) = waiter {
            waiter.send((fetched_blocks, reports)).ok();
        }
    }
}

const fn unknown(path: String) -> HoldingReport {
    HoldingReport {
        path,
        version: None,
        total_blocks: 0,
        held_blocks: 0,
        error: None,
    }
}
