//! `SyncEngine` methods that merge peer index rows into the local index and
//! preserve conflict copies, split out of
//! `sync.rs` to keep that file under the source-length cap. Declared from
//! there via `mod merge;`, so this is a child module of the parent and the
//! methods stay part of the same `impl SyncEngine` surface with full private
//! access.

use std::cmp::Ordering;

use super::{
    BlockHash, FILE_TYPE_DIR, FILE_TYPE_FILE, FileInfo, IndexEntry, Result, SyncEngine, Version,
    conflict_content_id, conflict_copy_path, debug, info, warn,
};

/// The rows [`SyncEngine::merge_files`] wrote to the local index, each
/// carrying the local sequence it was written at.
///
/// Both kinds reach the other peers through their index senders, which read
/// them back from the index. An accepted row is the peer's row stored
/// unchanged, so the sending peer's own sender passes it over (see
/// [`super::IndexSession::expect_echo`]); a resolved row carries a merged
/// vector or a new path, so every peer is sent it, the sender included.
#[derive(Debug, Default)]
pub struct MergeOutcome {
    /// Rows taken from the peer as they were.
    pub accepted: Vec<IndexEntry>,
    /// Rows conflict resolution wrote: each merged row and each new conflict
    /// copy.
    pub resolved: Vec<IndexEntry>,
}

impl SyncEngine {
    /// Merge a peer-provided file list into the local index using
    /// per-file version vector dominance. The local row wins if it
    /// dominates the incoming version; the incoming row wins if it
    /// dominates the local. Equal vectors are no-ops.
    ///
    /// When neither dominates (concurrent edits), every node picks the same
    /// winner with [`incoming_wins_conflict`]: the newer modification time,
    /// then a tie-break on the version vectors, as Syncthing does. Whichever
    /// side loses, this node preserves the loser as a conflict copy (unless
    /// its content equals the winner's) and writes the winner under the
    /// merged vector, which then dominates both sides' versions. A node
    /// supersedes only a loser it has preserved, and the loser survives here
    /// even when its sender never receives the winner (a peer that may write
    /// this folder but not read it).
    ///
    /// A peer row with `FileInfo.deleted` set marks the local entry
    /// as a tombstone rather than overwriting its blocks.
    ///
    /// After processing the batch, the highest `FileInfo::sequence`
    /// observed is recorded as held of `peer_device_id`'s index (see
    /// [`crate::index::FolderIndex::advance_peer_max_sequence`]), so the next
    /// `ClusterConfig` asks that peer only for rows beyond it. The recorded
    /// value never moves backwards.
    ///
    /// When `session` is the peer's own session, each row stored exactly as
    /// the peer sent it is recorded there before it is written, so that
    /// session's sender passes it over.
    ///
    /// Returns the rows written, split into those accepted from the peer and
    /// those conflict resolution wrote; see [`MergeOutcome`]. The resolved
    /// rows reach every peer, the sender included, so the winner's holders
    /// adopt the merged vector and every node gains the conflict copy.
    pub(super) fn merge_files(
        &self,
        peer_device_id: &str,
        files: &[FileInfo],
        session: Option<&super::IndexSession>,
    ) -> Result<MergeOutcome> {
        let mut outcome = MergeOutcome::default();
        for file in files {
            if file.file_type == FILE_TYPE_DIR {
                continue;
            }
            if file.file_type != FILE_TYPE_FILE {
                debug!("ignoring file_type {} for {}", file.file_type, file.name);
                continue;
            }
            if file.invalid || file.no_permissions {
                tracing::debug!(
                    target: "cascade::backend::p2p",
                    path = %file.name,
                    invalid = file.invalid,
                    no_permissions = file.no_permissions,
                    "skipping unhealthy index entry",
                );
                continue;
            }
            let local = self.index.get(&file.name)?;
            let incoming_version = file.version.clone();
            // The version vector to persist alongside the incoming row.
            // When there's no local row, or when the incoming row strictly
            // dominates, the incoming counters are correct as-is. On a
            // concurrent edit we must merge the two vectors so that a third
            // peer later receiving this row sees the union of history —
            // otherwise the local device's counter is silently dropped and
            // a subsequent dominance check against that peer regresses.
            let mut persisted_version = incoming_version.clone();
            let mut resolved_conflict = false;
            if let Some(local_entry) = &local {
                let local_version = Version {
                    counters: local_entry.version.clone(),
                };
                if local_version == incoming_version {
                    // Identical version vectors — nothing to do.
                    continue;
                }
                if local_version.dominates(&incoming_version) {
                    // Local row is strictly newer; ignore incoming.
                    continue;
                }
                if !incoming_version.dominates(&local_version) {
                    // Neither dominates: concurrent edits. The winner is
                    // the same on every node.
                    if !incoming_wins_conflict(local_entry, file) {
                        // The incoming row loses. Its sender may never
                        // receive the winner (a peer that may write here but
                        // not read), so keep its content here as a conflict
                        // copy, then give the local row the union of both
                        // histories so it supersedes the loser everywhere.
                        if !same_content(local_entry, file) {
                            let loser = entry_from_file_info(file, file.version.counters.clone());
                            outcome
                                .resolved
                                .extend(self.persist_conflict_copy(&file.name, &loser)?);
                        }
                        let mut merged = local_version;
                        merged.merge(&incoming_version);
                        let mut winner = local_entry.clone();
                        winner.version = merged.counters;
                        outcome.resolved.push(self.upsert_returning(winner)?);
                        continue;
                    }
                    // The local row loses. Keep its content as a conflict
                    // copy, then take the incoming row under the union of
                    // both histories so it supersedes both versions.
                    persisted_version.merge(&local_version);
                    if !same_content(local_entry, file) {
                        outcome
                            .resolved
                            .extend(self.persist_conflict_copy(&file.name, local_entry)?);
                    }
                    resolved_conflict = true;
                }
            }
            // A row with `deleted` set becomes a tombstone rather than
            // overwriting the local blocks.
            let entry = entry_from_file_info(file, persisted_version.counters);
            if !resolved_conflict
                && let Some(session) = session
                && entry.version == file.version.counters
            {
                session.expect_echo(&entry);
            }
            let entry = self.upsert_returning(entry)?;
            if resolved_conflict {
                outcome.resolved.push(entry);
            } else {
                outcome.accepted.push(entry);
            }
        }
        if let Some(max_seq) = files.iter().map(|f| f.sequence).max() {
            self.index
                .advance_peer_max_sequence(peer_device_id, max_seq)?;
        }
        Ok(outcome)
    }

    /// Write `entry` to the index and return it carrying the sequence it was
    /// written at.
    fn upsert_returning(&self, mut entry: IndexEntry) -> Result<IndexEntry> {
        entry.row_version = self.index.upsert(&entry)?;
        Ok(entry)
    }

    /// Persist `loser`, the version of `original_path` that lost a
    /// conflict (the local row or an incoming one), as a conflict copy at a
    /// sibling path, and return the copy's row (with the sequence it was
    /// written at) so it reaches every peer. Starts fetching any of its
    /// blocks this node lacks (see [`Self::hold_copy_blocks`]).
    ///
    /// The copy is a new file in its own right, synced like any other (as
    /// Syncthing treats its conflict copies): same content and modified time
    /// as the loser, and a version vector of its own started by this
    /// device. Its path comes from [`conflict_copy_path`] with the loser's
    /// content id and modified time, so every node that preserves the same
    /// loser writes the same path (their rows then merge as concurrent rows
    /// with equal content) and different losers never overwrite each other.
    /// When a row already at that path holds the loser's content, or is a
    /// tombstone (the copy was deliberately removed), nothing is written.
    /// When it holds other content (a file a user gave that name, or a
    /// content id collision), the next numbered path is tried, so the loser
    /// is never dropped.
    ///
    /// A row whose content is empty (zero size, no block hashes) is
    /// skipped: there is nothing meaningful to preserve.
    pub(super) fn persist_conflict_copy(
        &self,
        original_path: &str,
        loser: &IndexEntry,
    ) -> Result<Option<IndexEntry>> {
        if loser.size == 0 && loser.block_hashes.is_empty() {
            return Ok(None);
        }
        let content_id = conflict_content_id(&loser.block_hashes);
        let mut attempt = 1u32;
        let conflict_path = loop {
            let id = if attempt == 1 {
                content_id.clone()
            } else {
                format!("{content_id}-{attempt}")
            };
            let path = conflict_copy_path(original_path, &id, loser.modified);
            match self.index.get(&path)? {
                None => break path,
                Some(existing)
                    if existing.deleted
                        || (existing.size == loser.size
                            && existing.block_hashes == loser.block_hashes) =>
                {
                    return Ok(None);
                }
                Some(_) => attempt = attempt.saturating_add(1),
            }
        };
        let mut version = Version::default();
        version.bump(self.device_short_id());
        let conflict_entry = self.upsert_returning(IndexEntry {
            path: conflict_path.clone(),
            is_dir: false,
            size: loser.size,
            modified: loser.modified,
            block_hashes: loser.block_hashes.clone(),
            deleted: false,
            row_version: 0,
            version: version.counters,
        })?;
        info!(
            target: "cascade::backend::p2p",
            path = %original_path,
            conflict_copy = %conflict_path,
            "preserved losing version as conflict copy",
        );
        self.hold_copy_blocks(&conflict_entry);
        Ok(Some(conflict_entry))
    }

    /// Fetch the blocks of conflict copy `copy` that this node lacks from
    /// the connected peers and store them, so the version it preserves stays
    /// readable here after the peer that holds it goes. Index rows otherwise
    /// arrive ahead of their blocks, which are fetched on first read; a loser
    /// whose sender never receives the winner would then live nowhere once
    /// that sender is gone.
    ///
    /// Runs in a task of its own: a block's response arrives through a
    /// session's read loop, which may be the one merging this row.
    fn hold_copy_blocks(&self, copy: &IndexEntry) {
        let missing: Vec<(usize, BlockHash)> = copy
            .block_hashes
            .chunks_exact(32)
            .enumerate()
            .filter_map(|(index, chunk)| Some((index, BlockHash(chunk.try_into().ok()?))))
            .filter(|(_, hash)| !self.blocks.has_block(hash))
            .collect();
        if missing.is_empty() {
            return;
        }
        let engine = self.clone();
        let path = copy.path.clone();
        let block_size = cascade_p2p::block::block_size_for_file(copy.size);
        tokio::spawn(async move {
            for (index, hash) in missing {
                let held = match engine.fetch_block(&path, index, block_size, hash.0).await {
                    Some(data) => engine.blocks.store_block(&hash, &data).await,
                    None => Err(anyhow::anyhow!("no connected peer has it")),
                };
                if let Err(e) = held {
                    warn!(
                        target: "cascade::backend::p2p",
                        path = %path,
                        block = index,
                        error = %e,
                        "could not fetch a block of a conflict copy",
                    );
                }
            }
        });
    }
}

/// The local index row for a peer's `file` under version vector `version`:
/// a tombstone with no blocks when the peer deleted it.
fn entry_from_file_info(file: &FileInfo, version: Vec<(u64, u64)>) -> IndexEntry {
    let (size, block_hashes) = if file.deleted {
        (0, Vec::new())
    } else {
        (file.size, file.block_hashes.concat())
    };
    IndexEntry {
        path: file.name.clone(),
        is_dir: false,
        size,
        modified: file.modified,
        block_hashes,
        deleted: file.deleted,
        row_version: 0,
        version,
    }
}

/// Whether `incoming` wins a conflict with the concurrent `local` row.
///
/// Every node evaluates the same rule on the same pair, so all of them pick
/// the same winner. Following Syncthing's `FileInfo.WinsConflict`, the newer
/// modification time wins; on equal times the version vectors break the tie:
/// at the lowest device id whose counters differ, the side with the higher
/// counter wins. Two concurrent vectors always differ somewhere, so the rule
/// is antisymmetric: exactly one side of any conflicting pair wins.
pub(super) fn incoming_wins_conflict(local: &IndexEntry, incoming: &FileInfo) -> bool {
    match incoming.modified.cmp(&local.modified) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => {
            first_differing_counter(&incoming.version.counters, &local.version) == Ordering::Greater
        }
    }
}

/// Compare two version vectors (each sorted ascending by device id, absent
/// devices counting zero) at the lowest device id where their counters
/// differ. `Equal` only when the vectors are equal.
fn first_differing_counter(a: &[(u64, u64)], b: &[(u64, u64)]) -> Ordering {
    let mut ids: Vec<u64> = a.iter().chain(b).map(|(id, _)| *id).collect();
    ids.sort_unstable();
    ids.dedup();
    let counter = |v: &[(u64, u64)], id: u64| {
        v.iter()
            .find(|(device, _)| *device == id)
            .map_or(0, |(_, c)| *c)
    };
    ids.into_iter()
        .map(|id| counter(a, id).cmp(&counter(b, id)))
        .find(|o| *o != Ordering::Equal)
        .unwrap_or(Ordering::Equal)
}

/// Whether `local` and `incoming` hold the same content: both deleted, or
/// both live with the same size and blocks. Concurrent rows with the same
/// content need no conflict copy.
fn same_content(local: &IndexEntry, incoming: &FileInfo) -> bool {
    if local.deleted || incoming.deleted {
        return local.deleted == incoming.deleted;
    }
    local.size == incoming.size
        && local.block_hashes.len() == incoming.block_hashes.len() * 32
        && local
            .block_hashes
            .chunks(32)
            .zip(&incoming.block_hashes)
            .all(|(l, i)| l == i.as_slice())
}
