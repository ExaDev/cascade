//! The block map exchange (the `block_maps` capability domain): ask a peer
//! which blocks it has of named file versions, and answer the same question
//! from this node's index and block store.
//!
//! The maps peers gave are kept, so a fetch asks a holder of the block it
//! wants instead of every peer in turn. A map is a hint: a peer that no longer
//! has a block answers that it does not, and the others are asked.
//!
//! The domain goes with the holdings exchange: a node advertises both or
//! neither ([`SyncEngine::set_advertise_holdings`]), and sends a
//! `BlockMapRequest` only to a peer that advertised it.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, PoisonError};

use cascade_engine::holdings::{IndexSet, PeerQueryError};
use cascade_engine::p2p::block::BlockHash;
use tokio::sync::{mpsc, oneshot};

use super::block_fetch::content_key;
use super::conflict_path::{conflict_content_id, conflict_copy_path};
use super::{BLOCK_REQUEST_TIMEOUT, SyncEngine};
use crate::index::IndexEntry;
use crate::protocol::{BepMessage, CapabilityDomain, FileContent, MAX_BLOCK_MAP_FILES};

/// An answer to one request: a map per file asked.
type Maps = Vec<Option<IndexSet>>;

/// The most files [`BlockMapState`] keeps peers' maps of. A dropped map costs
/// only requests to peers without the block.
const KNOWN_FILES: usize = 4096;

/// The content the maps of a path describe, and each peer's map of it.
type KnownMaps = (BlockHash, HashMap<String, IndexSet>);

/// The block map exchange's state on one engine.
#[derive(Debug, Default)]
pub struct BlockMapState {
    /// Requests awaiting an answer, keyed by peer and request id.
    waiters: tokio::sync::Mutex<HashMap<(String, u64), oneshot::Sender<Maps>>>,
    /// What peers that have part of a file last said they have, by path.
    known: Mutex<HashMap<String, KnownMaps>>,
}

/// `entry`'s version as a request names it.
pub fn file_content(entry: &IndexEntry) -> FileContent {
    FileContent {
        path: entry.path.clone(),
        content_id: content_key(entry).0,
    }
}

impl SyncEngine {
    /// The connected peers that answer block map requests.
    pub async fn block_map_peers(&self) -> Vec<String> {
        if !self.advertise_holdings() {
            return Vec::new();
        }
        self.peers
            .lock()
            .await
            .iter()
            .filter(|(_, handle)| handle.peer_domains.contains(&CapabilityDomain::BlockMaps))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Ask `peer` which blocks it has of each of `files`, in requests of at
    /// most [`MAX_BLOCK_MAP_FILES`]. The maps come in the order of `files`,
    /// `None` for a version the peer does not know.
    ///
    /// # Errors
    ///
    /// [`PeerQueryError::NotConnected`] with no session to the peer,
    /// [`PeerQueryError::Unsupported`] when it did not advertise the exchange,
    /// [`PeerQueryError::Unanswered`] when a request got no answer or one for
    /// another number of files.
    pub async fn request_block_maps(
        &self,
        peer: &str,
        files: &[FileContent],
    ) -> Result<Maps, PeerQueryError> {
        let handle = self
            .peers
            .lock()
            .await
            .get(peer)
            .cloned()
            .ok_or(PeerQueryError::NotConnected)?;
        if !self.advertise_holdings() || !handle.peer_domains.contains(&CapabilityDomain::BlockMaps)
        {
            return Err(PeerQueryError::Unsupported);
        }
        let mut maps = Vec::with_capacity(files.len());
        for chunk in files.chunks(MAX_BLOCK_MAP_FILES) {
            let request_id = handle.next_request_id.fetch_add(1, Ordering::Relaxed);
            let key = (peer.to_owned(), request_id);
            let (tx, rx) = oneshot::channel();
            self.block_maps.waiters.lock().await.insert(key.clone(), tx);
            let sent = handle.outbound.send(BepMessage::BlockMapRequest {
                request_id,
                folder: self.folder_id.clone(),
                files: chunk.to_vec(),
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
            self.block_maps.waiters.lock().await.remove(&key);
            let answer = answer?;
            if answer.len() != chunk.len() {
                return Err(PeerQueryError::Unanswered(format!(
                    "{} block maps for {} files",
                    answer.len(),
                    chunk.len()
                )));
            }
            maps.extend(answer);
        }
        Ok(maps)
    }

    /// Answer a peer's `BlockMapRequest` on `outbound`. A peer that may not
    /// read this folder, or asks about another folder, learns nothing: every
    /// file is answered as one this node does not know.
    pub(super) async fn answer_block_maps(
        &self,
        peer: &str,
        request_id: u64,
        folder: &str,
        files: &[FileContent],
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        let readable = folder == self.folder_id && self.data_access_for(peer).await.read;
        let maps = files
            .iter()
            .map(|file| {
                readable
                    .then(|| self.version_of(file))
                    .flatten()
                    .map(|entry| self.own_block_map(&entry))
            })
            .collect();
        outbound
            .send(BepMessage::BlockMapResponse { request_id, maps })
            .ok();
    }

    /// The version `file` names: the live row at its path, or one that lost a
    /// conflict there and waits for its copy to be written.
    fn version_of(&self, file: &FileContent) -> Option<IndexEntry> {
        let named = |entry: &IndexEntry| {
            !entry.deleted && !entry.is_dir && content_key(entry).0 == file.content_id
        };
        if let Some(entry) = self.index.get(&file.path).ok().flatten().filter(named) {
            return Some(entry);
        }
        self.index
            .pending_copies()
            .ok()?
            .into_iter()
            .map(|pending| pending.loser)
            .find(|loser| loser.path == file.path && named(loser))
    }

    /// The blocks of `entry` in this node's block store.
    pub(crate) fn own_block_map(&self, entry: &IndexEntry) -> IndexSet {
        let hashes = entry.block_hashes.chunks_exact(32);
        let mut map = IndexSet::new(hashes.len() as u64);
        for (index, chunk) in (0u64..).zip(hashes) {
            if <[u8; 32]>::try_from(chunk).is_ok_and(|hash| self.blocks.has_block(&BlockHash(hash)))
            {
                map.insert(index);
            }
        }
        map
    }

    /// Hand a peer's `BlockMapResponse` to the request waiting for it; an
    /// answer nobody waits for is dropped.
    pub(super) async fn deliver_block_maps(&self, peer: &str, request_id: u64, maps: Maps) {
        let waiter = self
            .block_maps
            .waiters
            .lock()
            .await
            .remove(&(peer.to_owned(), request_id));
        if let Some(waiter) = waiter {
            waiter.send(maps).ok();
        }
    }

    /// Keep what `peer` has of `entry`'s version, or with `None` forget what
    /// it had, because it has all of it or none.
    pub(crate) fn note_block_map(&self, peer: &str, entry: &IndexEntry, map: Option<IndexSet>) {
        let content = content_key(entry);
        let mut known = self
            .block_maps
            .known
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(map) = map else {
            if let Some((_, maps)) = known.get_mut(&entry.path) {
                maps.remove(peer);
                if maps.is_empty() {
                    known.remove(&entry.path);
                }
            }
            return;
        };
        if known.len() >= KNOWN_FILES
            && !known.contains_key(&entry.path)
            && let Some(dropped) = known.keys().next().cloned()
        {
            known.remove(&dropped);
        }
        let slot = known
            .entry(entry.path.clone())
            .or_insert_with(|| (content, HashMap::new()));
        if slot.0 != content {
            *slot = (content, HashMap::new());
        }
        slot.1.insert(peer.to_owned(), map);
    }

    /// What each peer last said it has of `entry`'s version, for those that
    /// have part of it.
    pub(super) fn known_block_maps(&self, entry: &IndexEntry) -> HashMap<String, IndexSet> {
        self.block_maps
            .known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&entry.path)
            .filter(|(content, _)| *content == content_key(entry))
            .map(|(_, maps)| maps.clone())
            .unwrap_or_default()
    }

    /// Whether every block of `entry`, the losing version of a conflict, is
    /// held here or by a peer connected now. A peer knows the version by its
    /// path until it has written the conflict copy, and by the copy's after.
    pub(crate) async fn held_between_peers(&self, entry: &IndexEntry) -> bool {
        let mut held = self.own_block_map(entry);
        let total = held.len();
        let original = file_content(entry);
        let copy = FileContent {
            path: conflict_copy_path(
                &entry.path,
                &conflict_content_id(&entry.block_hashes),
                entry.modified,
            ),
            ..original.clone()
        };
        let asked = [original, copy];
        for peer in self.block_map_peers().await {
            if held.count() == total {
                break;
            }
            let Ok(maps) = self.request_block_maps(&peer, &asked).await else {
                continue;
            };
            for map in maps.into_iter().flatten().filter(|m| m.len() == total) {
                let gained: Vec<u64> = held.missing().filter(|b| map.contains(*b)).collect();
                for block in gained {
                    held.insert(block);
                }
            }
        }
        held.count() == total
    }
}
