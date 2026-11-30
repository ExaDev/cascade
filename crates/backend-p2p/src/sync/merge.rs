//! `SyncEngine` methods that merge peer index rows into the local index,
//! preserve conflict copies and broadcast local index changes, split out of
//! `sync.rs` to keep that file under the source-length cap. Declared from
//! there via `mod merge;`, so this is a child module of the parent and the
//! methods stay part of the same `impl SyncEngine` surface with full private
//! access.

use super::{
    BepMessage, CallerAuthentication, FILE_TYPE_DIR, FILE_TYPE_FILE, FileInfo, IndexEntry, Result,
    SyncEngine, Version, conflict_copy_path, debug, entry_to_file_info, info,
    local_short_device_id, sanitise_for_path, unix_timestamp_seconds, warn,
};

impl SyncEngine {
    /// Merge a peer-provided file list into the local index using
    /// per-file version vector dominance. The local row wins if it
    /// dominates the incoming version; the incoming row wins if it
    /// dominates the local. Equal vectors are no-ops. When neither
    /// dominates (concurrent edit on disconnected peers) the local row
    /// is preserved as a conflict copy at a sibling path before the
    /// incoming content overwrites it.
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
    /// Returns the rows written to the local index, each with the local
    /// sequence it was written at, so the caller can pass them on to other
    /// peers.
    pub(super) fn merge_files(
        &self,
        peer_device_id: &str,
        files: &[FileInfo],
    ) -> Result<Vec<IndexEntry>> {
        let mut accepted = Vec::new();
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
                    // Neither dominates — concurrent edit. The version
                    // vector itself must merge so a third peer later
                    // receiving this row sees the union of history.
                    // Preserve the local row's content as a conflict
                    // copy at a sibling path before the incoming
                    // content overwrites the original.
                    persisted_version.merge(&local_version);
                    self.persist_conflict_copy(&file.name, local_entry)?;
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
                accepted.push(self.upsert_returning(entry)?);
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
            accepted.push(self.upsert_returning(entry)?);
        }
        if let Some(max_seq) = files.iter().map(|f| f.sequence).max() {
            self.index
                .advance_peer_max_sequence(peer_device_id, max_seq)?;
        }
        Ok(accepted)
    }

    /// Write `entry` to the index and return it carrying the sequence it was
    /// written at.
    fn upsert_returning(&self, mut entry: IndexEntry) -> Result<IndexEntry> {
        entry.row_version = self.index.upsert(&entry)?;
        Ok(entry)
    }

    /// Persist the local row at `original_path` as a conflict copy at
    /// a sibling path before the row is overwritten by an incoming
    /// concurrent write. The conflict copy is a snapshot of the local
    /// state — same content, same modified time, same version vector —
    /// but at a unique path so it does not collide on any peer.
    ///
    /// The path identifier comes from the friendly name configured for
    /// the LOCAL device when one is set (sanitised for filesystem use);
    /// otherwise it falls back to the first eight characters of the
    /// device id. An empty sanitised name also triggers the fallback
    /// so the resulting path is never `<stem>.conflict--<ts>.<ext>`.
    ///
    /// A row whose content is empty (zero size, no block hashes) is
    /// skipped — there's nothing meaningful to preserve.
    pub(super) fn persist_conflict_copy(
        &self,
        original_path: &str,
        local: &IndexEntry,
    ) -> Result<()> {
        if local.size == 0 && local.block_hashes.is_empty() {
            return Ok(());
        }
        let identifier = self
            .local_device_name
            .as_deref()
            .map(sanitise_for_path)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| local_short_device_id(self.device_id()));
        let timestamp = unix_timestamp_seconds();
        let conflict_path = conflict_copy_path(original_path, &identifier, timestamp);
        let conflict_entry = IndexEntry {
            path: conflict_path.clone(),
            is_dir: false,
            size: local.size,
            modified: local.modified,
            block_hashes: local.block_hashes.clone(),
            deleted: false,
            row_version: 0,
            version: local.version.clone(),
        };
        self.index.upsert(&conflict_entry)?;
        info!(
            target: "cascade::backend::p2p",
            path = %original_path,
            conflict_copy = %conflict_path,
            "preserved local version as conflict copy",
        );
        Ok(())
    }

    /// Broadcast an `IndexUpdate` for a single locally-changed entry to
    /// every connected peer; see [`Self::broadcast_entries`].
    pub async fn broadcast_update(&self, entry: &IndexEntry) {
        self.broadcast_entries(std::slice::from_ref(entry), None)
            .await;
    }

    /// Broadcast an `IndexUpdate` carrying `entries` to every connected peer
    /// except `except`, which is the peer the entries came from when they are
    /// being passed on. Each entry must carry the local sequence it was
    /// written at. Tombstones (`entry.deleted`) are sent so peers can mirror
    /// the delete. Directory rows are skipped: BEP carries directories
    /// implicitly via the parent path of each file. A session whose opening
    /// `Index` has not been queued yet is skipped too; that `Index`, built
    /// after these rows were written, already carries them.
    pub(crate) async fn broadcast_entries(&self, entries: &[IndexEntry], except: Option<&str>) {
        let mut files = Vec::with_capacity(entries.len());
        for entry in entries.iter().filter(|e| !e.is_dir) {
            match entry_to_file_info(entry) {
                Ok(file_info) => files.push(file_info),
                Err(e) => warn!(
                    target: "cascade::backend::p2p",
                    path = %entry.path,
                    error = %e,
                    "could not encode index row for broadcast",
                ),
            }
        }
        if files.is_empty() {
            return;
        }
        let msg = BepMessage::IndexUpdate {
            folder: self.folder_id.clone(),
            files,
        };
        // Per-peer read gate: an `IndexUpdate` advertises a local change, so it
        // must only reach peers that may read this folder. A `data:read`-denied
        // peer (write-only / no-share) is skipped: it never learns of our edits.
        // Snapshot the peer ids and their session authentication first, then
        // evaluate access per peer outside the peers lock, because
        // `data_access_for` may itself take other locks (the authority port, the
        // presented-token map). Default-open (port unset) sends to every peer as
        // before.
        let peer_sessions: Vec<(String, CallerAuthentication)> = {
            let peers = self.peers.lock().await;
            peers
                .iter()
                .filter(|(id, _)| Some(id.as_str()) != except)
                .map(|(id, handle)| (id.clone(), handle.caller_auth))
                .collect()
        };
        for (peer_id, caller_auth) in peer_sessions {
            if !self.data_access_for(&peer_id, caller_auth).await.read {
                debug!(
                    target: "cascade::backend::p2p",
                    peer = %peer_id,
                    folder = %self.folder_id,
                    "data:read denied — skipping IndexUpdate broadcast to peer",
                );
                continue;
            }
            let peers = self.peers.lock().await;
            if let Some(handle) = peers.get(&peer_id).filter(|h| h.index_sent) {
                let _ = handle.outbound.send(msg.clone());
            }
        }
    }
}
