//! `SyncEngine` methods that merge peer index rows into the local index and
//! preserve conflict copies, split out of `sync.rs` to keep that file under
//! the source-length cap. Declared from there via `mod merge;`, so this is a
//! child module of the parent and the methods stay part of the same
//! `impl SyncEngine` surface with full private access.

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

/// What merging one peer row did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Merged {
    /// The local row dominates or equals the peer's; nothing was written.
    Unchanged,
    /// The peer's row was stored as it was.
    Accepted,
    /// A conflict was resolved: the winner written under the merged vector,
    /// and the loser kept as a copy, or left waiting for its blocks.
    Resolved {
        /// Whether the loser's copy waits for blocks not held here.
        copy_deferred: bool,
    },
}

impl SyncEngine {
    /// Merge a peer-provided file list into the local index using
    /// per-file version vector dominance. The local row wins if it
    /// dominates the incoming version; the incoming row wins if it
    /// dominates the local. Equal vectors are no-ops.
    ///
    /// When neither dominates (concurrent edits), every node picks the same
    /// winner with [`incoming_wins_conflict`], which looks only at what
    /// travels unchanged with a version (its modification time and content),
    /// never at version vectors that earlier resolutions merged. Whichever
    /// side loses, this node preserves the loser as a conflict copy (unless
    /// its content equals the winner's) and writes the winner under the
    /// merged vector, which then dominates both sides' versions. The
    /// winner's content is taken at once. A copy row is written only with
    /// its content held here, and the merged vector only with the copy: when
    /// the loser's blocks are not held, its copy waits in the index (see
    /// [`Self::retry_pending_copies`]) and the winner keeps its own vector
    /// meanwhile, so every holder of the loser still meets a conflict and
    /// keeps its own copy, and no copy is advertised that no peer can read.
    ///
    /// Each row is read, decided and written in one step (see
    /// [`crate::index::FolderIndex::write_atomically`]), so a local write
    /// landing in between cannot be overwritten without a copy.
    ///
    /// A peer row with `FileInfo.deleted` set marks the local entry
    /// as a tombstone rather than overwriting its blocks.
    ///
    /// After processing the batch, the highest `FileInfo::sequence`
    /// observed is recorded as held of `peer_device_id`'s index (see
    /// [`crate::index::FolderIndex::advance_peer_max_sequence`]), so the next
    /// `ClusterConfig` asks that peer only for rows beyond it; copies waiting
    /// for blocks are kept in the index, so moving past them loses nothing.
    ///
    /// When `session` is the peer's own session, each row stored exactly as
    /// the peer sent it is recorded there before it is written, so that
    /// session's sender passes it over.
    ///
    /// Returns the rows written, split into those accepted from the peer and
    /// those conflict resolution wrote; see [`MergeOutcome`].
    pub(super) fn merge_files(
        &self,
        peer_device_id: &str,
        files: &[FileInfo],
        session: Option<&super::IndexSession>,
    ) -> Result<MergeOutcome> {
        let mut outcome = MergeOutcome::default();
        let mut copy_deferred = false;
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
            let (merged, rows) = self.merge_one(file, session)?;
            match merged {
                Merged::Unchanged => {}
                Merged::Accepted => outcome.accepted.extend(rows),
                Merged::Resolved {
                    copy_deferred: deferred,
                } => {
                    outcome.resolved.extend(rows);
                    copy_deferred |= deferred;
                }
            }
        }
        for row in &outcome.accepted {
            self.note_row_from(peer_device_id, row);
        }
        if let Some(max_seq) = files.iter().map(|f| f.sequence).max() {
            self.index
                .advance_peer_max_sequence(peer_device_id, max_seq)?;
        }
        if copy_deferred {
            self.wake_conflict_worker();
        }
        Ok(outcome)
    }

    /// Merge one peer row, reading, deciding and writing in one step, and
    /// return what it did with the rows it wrote.
    pub(super) fn merge_one(
        &self,
        file: &FileInfo,
        session: Option<&super::IndexSession>,
    ) -> Result<(Merged, Vec<IndexEntry>)> {
        let mut merged = Merged::Unchanged;
        let rows = self.index.write_atomically(|write| {
            let incoming = entry_from_file_info(file, file.version.counters.clone());
            let Some(local) = write.get(&file.name)? else {
                merged = Merged::Accepted;
                return Ok(take_unchanged(incoming, session));
            };
            let local_version = Version {
                counters: local.version.clone(),
            };
            if local_version == file.version || local_version.dominates(&file.version) {
                return Ok(Vec::new());
            }
            if file.version.dominates(&local_version) {
                merged = Merged::Accepted;
                return Ok(take_unchanged(incoming, session));
            }
            // Concurrent edits: the same winner on every node.
            let mut union = local_version;
            union.merge(&file.version);
            if union.exceeds_limit() {
                // No row may carry a vector over the limit, so this conflict
                // cannot be recorded; the local row stays as it is.
                warn!(
                    target: "cascade::backend::p2p",
                    path = %file.name,
                    counters = union.counters.len(),
                    "conflict would give the row too long a version vector; keeping the local row",
                );
                return Ok(Vec::new());
            }
            let differ = !same_content(&local, file);
            let incoming_wins = incoming_wins_conflict(&local, file);
            let (mut winner, loser) = if incoming_wins {
                (incoming, local)
            } else {
                (local, incoming)
            };
            if differ && !self.holds_blocks(&loser) {
                // The loser cannot be kept here yet. Its copy waits for the
                // blocks, and the winner's content is taken at once, but not
                // the merged vector: a vector that supersedes the loser would
                // let the loser's holders drop it without a copy. Under its
                // own vector the winner stays concurrent with the loser, so
                // each holder of the loser keeps its own copy, with the
                // blocks, when the winner reaches it.
                write.defer_copy(loser);
                merged = Merged::Resolved {
                    copy_deferred: true,
                };
                return Ok(if incoming_wins {
                    take_unchanged(winner, session)
                } else {
                    Vec::new()
                });
            }
            let mut rows = Vec::with_capacity(2);
            if differ {
                rows.extend(self.plan_conflict_copy(&file.name, &loser, &|path| write.get(path))?);
            }
            winner.version = union.counters;
            rows.push(winner);
            merged = Merged::Resolved {
                copy_deferred: false,
            };
            Ok(rows)
        })?;
        Ok((merged, rows))
    }

    /// Whether every block of `entry` is in this node's block store.
    pub(super) fn holds_blocks(&self, entry: &IndexEntry) -> bool {
        entry
            .block_hashes
            .chunks_exact(32)
            .filter_map(|chunk| chunk.try_into().ok().map(BlockHash))
            .all(|hash| self.blocks.has_block(&hash))
    }

    /// The conflict-copy row to write for `loser`, the version of
    /// `original_path` that lost a conflict, or `None` when none is needed.
    ///
    /// The copy is a new file in its own right, synced like any other (as
    /// Syncthing treats its conflict copies): same content and modified time
    /// as the loser, and a version vector of its own started by this
    /// device. Its path comes from [`conflict_copy_path`] with the loser's
    /// content id and modified time, so every node that preserves the same
    /// loser writes the same path (their rows then merge as concurrent rows
    /// with equal content) and different losers never overwrite each other.
    /// When a row already at that path holds the loser's content, or is a
    /// tombstone (the copy was deliberately removed), none is needed. When
    /// it holds other content (a file a user gave that name, or a content id
    /// collision), the next numbered path is tried, so the loser is never
    /// dropped.
    ///
    /// A row whose content is empty (zero size, no block hashes) needs none:
    /// there is nothing meaningful to preserve.
    pub(super) fn plan_conflict_copy(
        &self,
        original_path: &str,
        loser: &IndexEntry,
        lookup: &dyn Fn(&str) -> Result<Option<IndexEntry>>,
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
            match lookup(&path)? {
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
        info!(
            target: "cascade::backend::p2p",
            path = %original_path,
            conflict_copy = %conflict_path,
            "preserving losing version as conflict copy",
        );
        Ok(Some(IndexEntry {
            block_size: loser.block_size,
            path: conflict_path,
            is_dir: false,
            size: loser.size,
            modified: loser.modified,
            block_hashes: loser.block_hashes.clone(),
            deleted: false,
            row_version: 0,
            version: version.counters,
        }))
    }
}

/// The row to write for a peer row stored as it was, recorded first on the
/// peer's own session so its sender passes it over.
fn take_unchanged(incoming: IndexEntry, session: Option<&super::IndexSession>) -> Vec<IndexEntry> {
    if let Some(session) = session {
        session.expect_echo(&incoming);
    }
    vec![incoming]
}

/// The local index row for a peer's `file` under version vector `version`:
/// a tombstone with no blocks when the peer deleted it.
pub(super) fn entry_from_file_info(file: &FileInfo, version: Vec<(u64, u64)>) -> IndexEntry {
    let (size, block_hashes) = if file.deleted {
        (0, Vec::new())
    } else {
        (file.size, file.block_hashes.concat())
    };
    IndexEntry {
        // A peer sends the block size its content is split into; the
        // size-adaptive one is stored as `None`, the same as a local row.
        block_size: (file.block_size != cascade_engine::p2p::block::block_size_for_file(file.size))
            .then_some(file.block_size),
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
/// the same winner. The rule looks only at what travels unchanged with a
/// version wherever it goes, so it is a total order over versions however
/// their vectors have been merged since: the newer modification time wins
/// (as in Syncthing); on equal times a live version beats a deletion, then
/// the greater content wins (its block hashes compared in order, then its
/// size). Two versions equal in all of these have the same content and need
/// no copy, and the local one is kept.
pub(super) fn incoming_wins_conflict(local: &IndexEntry, incoming: &FileInfo) -> bool {
    let incoming_hashes = incoming.block_hashes.concat();
    incoming
        .modified
        .cmp(&local.modified)
        .then_with(|| local.deleted.cmp(&incoming.deleted))
        .then_with(|| {
            incoming_hashes
                .as_slice()
                .cmp(local.block_hashes.as_slice())
        })
        .then_with(|| incoming.size.cmp(&local.size))
        == Ordering::Greater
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
