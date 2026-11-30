//! `SyncEngine` methods that merge peer index rows into the local index and
//! preserve conflict copies, split out of
//! `sync.rs` to keep that file under the source-length cap. Declared from
//! there via `mod merge;`, so this is a child module of the parent and the
//! methods stay part of the same `impl SyncEngine` surface with full private
//! access.

use std::cmp::Ordering;

use super::{
    FILE_TYPE_DIR, FILE_TYPE_FILE, FileInfo, IndexEntry, Result, SyncEngine, Version,
    conflict_content_id, conflict_copy_path, debug, info,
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
    /// then a tie-break on the version vectors, as Syncthing does. A local
    /// winner is kept unchanged. A local loser is preserved as a conflict
    /// copy (unless its content equals the winner's) and replaced by the
    /// incoming row under the merged vector, which then dominates both
    /// sides' versions. Only a node that held the loser writes the merged
    /// vector, so no node can supersede a loser it never preserved.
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
                    // the same on every node, so a node holding the winner
                    // keeps it and waits for the loser's holder to send
                    // the merged row.
                    if !incoming_wins_conflict(local_entry, file) {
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
            if file.deleted {
                let entry = IndexEntry {
                    path: file.name.clone(),
                    is_dir: false,
                    size: 0,
                    modified: file.modified,
                    block_hashes: vec![],
                    deleted: true,
                    row_version: 0,
                    version: persisted_version.counters,
                };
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
                continue;
            }
            let mut hash_blob = Vec::with_capacity(file.block_hashes.len() * 32);
            for h in &file.block_hashes {
                hash_blob.extend_from_slice(h);
            }
            let entry = IndexEntry {
                path: file.name.clone(),
                is_dir: false,
                size: file.size,
                modified: file.modified,
                block_hashes: hash_blob,
                deleted: false,
                row_version: 0,
                version: persisted_version.counters,
            };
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

    /// Persist the local row at `original_path` as a conflict copy at
    /// a sibling path before the row is overwritten by an incoming
    /// concurrent write, and return the copy's row (with the sequence it was
    /// written at) so it can be broadcast.
    ///
    /// The copy is a new file in its own right, synced like any other (as
    /// Syncthing treats its conflict copies): same content and modified time
    /// as the local row, and a version vector of its own started by this
    /// device. Its path comes from [`conflict_copy_path`] with the loser's
    /// content id and modified time, so every node that preserves the same
    /// loser writes the same path (their rows then merge as concurrent rows
    /// with equal content) and different losers never overwrite each other.
    /// When a row already exists at that path, live or deleted, the loser is
    /// already preserved or its copy was deliberately removed, so nothing is
    /// written.
    ///
    /// A row whose content is empty (zero size, no block hashes) is
    /// skipped: there is nothing meaningful to preserve.
    pub(super) fn persist_conflict_copy(
        &self,
        original_path: &str,
        local: &IndexEntry,
    ) -> Result<Option<IndexEntry>> {
        if local.size == 0 && local.block_hashes.is_empty() {
            return Ok(None);
        }
        let conflict_path = conflict_copy_path(
            original_path,
            &conflict_content_id(&local.block_hashes),
            local.modified,
        );
        if self.index.get(&conflict_path)?.is_some() {
            return Ok(None);
        }
        let mut version = Version::default();
        version.bump(self.device_short_id());
        let conflict_entry = self.upsert_returning(IndexEntry {
            path: conflict_path.clone(),
            is_dir: false,
            size: local.size,
            modified: local.modified,
            block_hashes: local.block_hashes.clone(),
            deleted: false,
            row_version: 0,
            version: version.counters,
        })?;
        info!(
            target: "cascade::backend::p2p",
            path = %original_path,
            conflict_copy = %conflict_path,
            "preserved local version as conflict copy",
        );
        Ok(Some(conflict_entry))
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
