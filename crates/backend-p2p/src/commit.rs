//! The commit primitive on the P2P backend: whole-file writes, conditional
//! ones checked against the row's version vector, fenced ones against the
//! highest fencing token this index has recorded for the fence scope.
//!
//! The precondition, the fence and the new row are read and written in one
//! `IMMEDIATE` index transaction ([`crate::index::FolderIndex::write_atomically`]), so two
//! commits racing on the same path through this index (from this process or
//! another holding the same index file) cannot both see the version they
//! expect: exactly one lands and the other is refused.
//!
//! The version a commit expects is the row's version vector, which is local
//! to this index until it syncs. A commit made here after a peer's row has
//! arrived and been merged sees that row's vector, so a writer that read the
//! file before the peer's edit arrived is refused instead of overwriting it.
//! A commit is checked only against the rows this index holds when it is
//! made: two peers that commit while unable to reach each other still meet as
//! concurrent rows and resolve as before (newer modification time wins, the
//! other kept as a conflict copy).

use std::num::NonZeroU32;
use std::path::Path;

use anyhow::Result;
use cascade_engine::commit::{
    Commit, CommitError, Committed, ContentVersion, Fence, FencingToken, Precondition,
};
use cascade_engine::content::Content;
use cascade_engine::digest::ContentDigest;
use cascade_p2p::block::{BlockHash, MAX_BLOCK_SIZE, block_size_for_file};
use cascade_p2p::protocol::Version;

use crate::P2pBackend;
use crate::index::{AtomicWrite, IndexEntry};

/// The [`ContentVersion`] of a row: its version vector, which is kept sorted
/// by device, as `device:counter` pairs. A deleted row has none.
fn content_version(entry: &IndexEntry) -> Option<ContentVersion> {
    (!entry.deleted).then(|| {
        ContentVersion::new(
            entry
                .version
                .iter()
                .map(|(device, counter)| format!("{device}:{counter}"))
                .collect::<Vec<_>>()
                .join(","),
        )
    })
}

/// The [`ContentDigest`] of a file row: the SHA-256 of its block hashes at
/// the row's block size, read from the row without touching the content. A
/// deleted row and a directory have none.
fn content_digest(entry: &IndexEntry) -> Option<ContentDigest> {
    if entry.deleted || entry.is_dir {
        return None;
    }
    NonZeroU32::new(entry.effective_block_size())
        .map(|block_size| ContentDigest::from_block_hashes(block_size, &entry.block_hashes))
}

/// A backend-relative path in the index's form: no leading slash.
pub fn index_path(path: &Path) -> Result<String> {
    Ok(path
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("non-UTF-8 path {}", path.display()))?
        .trim_start_matches('/')
        .to_owned())
}

impl P2pBackend {
    /// Store `content`'s blocks, holding one block at a time, then write the row for `path_str` in one index
    /// transaction once `check` accepts the row it replaces (`None` when the
    /// path has never had one). The version vector extends the prior row's,
    /// a tombstone's included, so peers see the write as newer than a delete
    /// they already hold rather than concurrent with it.
    pub(super) async fn write_content(
        &self,
        path_str: &str,
        content: Content<'_>,
        block_size: Option<u32>,
        check: impl FnOnce(&AtomicWrite<'_>, Option<&IndexEntry>) -> Result<()>,
    ) -> Result<IndexEntry> {
        let size = content.len();
        let block_size = match block_size {
            Some(chosen) if chosen == 0 || chosen > MAX_BLOCK_SIZE => anyhow::bail!(
                "block size {chosen} for {path_str} is outside 1 to {MAX_BLOCK_SIZE} bytes"
            ),
            Some(chosen) => chosen,
            None => block_size_for_file(size),
        };
        let mut hash_blob = Vec::new();
        let mut buf = Vec::new();
        let mut offset = 0;
        while offset < size {
            let block = content.piece(offset, block_size as usize, &mut buf).await?;
            let hash = BlockHash::from_data(block);
            self.blocks.store_block(&hash, block).await?;
            hash_blob.extend_from_slice(&hash.0);
            offset += block.len() as u64;
        }

        let short_id = self.sync.device_short_id();
        let modified = chrono::Utc::now().timestamp();
        // The prior row is read and the new one written in one step, so a
        // peer row merged in between is extended rather than overwritten.
        // Each peer session's index sender picks the row up from the index.
        let written = self.index.write_atomically(|write| {
            let prior = write.get(path_str)?;
            check(write, prior.as_ref())?;
            // Bump the local device's version-vector counter so peers can
            // tell this write apart from any concurrent edit.
            let mut version = Version {
                counters: prior.map(|e| e.version).unwrap_or_default(),
            };
            version.bump(short_id);
            crate::ensure_version_fits(&version, path_str)?;
            let entry = IndexEntry {
                path: path_str.to_owned(),
                is_dir: false,
                size,
                modified,
                block_hashes: hash_blob,
                deleted: false,
                row_version: 0,
                version: version.counters,
                // The size-adaptive choice is stored as `None` whichever way
                // it was reached, so rows compare and travel the same.
                block_size: (block_size != block_size_for_file(size)).then_some(block_size),
            };
            // A row no index frame can carry would never reach a peer, so
            // the write is refused rather than kept here alone.
            self.sync.check_row_fits_frame(&entry)?;
            Ok(vec![entry])
        })?;
        written
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("write of {path_str} wrote no row"))
    }

    pub(super) async fn commit_content(&self, commit: &Commit<'_>) -> Result<Committed> {
        let path_str = index_path(commit.path)?;
        if let Some(fence) = &commit.fence {
            fence.check_covers(commit.path)?;
        }
        let entry = self
            .write_content(
                &path_str,
                commit.content,
                commit.block_size,
                |write, prior| {
                    let actual = prior.and_then(content_version);
                    let expected = match &commit.precondition {
                        Precondition::CreateIfAbsent => None,
                        Precondition::ReplaceIfVersion(expected) => Some(expected.clone()),
                    };
                    if actual != expected {
                        return Err(CommitError::PreconditionFailed {
                            path: commit.path.to_path_buf(),
                            expected,
                            actual,
                        }
                        .into());
                    }
                    if let Some(fence) = &commit.fence {
                        check_fence(write.fence(&fence.scope)?, fence)?;
                        write.set_fence(&fence.scope, fence.token.0)?;
                    }
                    Ok(())
                },
            )
            .await?;
        // A fenced commit may raise the mark past any advance; peers learn
        // the new mark now rather than at their next session.
        if let Some(fence) = &commit.fence {
            self.sync.broadcast_fence(fence).await;
        }
        let version = content_version(&entry)
            .ok_or_else(|| anyhow::anyhow!("commit of {path_str} wrote a tombstone"))?;
        Ok(Committed {
            entry: self.entry_to_file(&entry),
            version,
        })
    }

    /// Write a tombstone over the row at `native`, when `expected` is given only if that row holds `expected.1` (`expected.0` is the path the caller named, for the error).
    ///
    /// Peers receive the tombstone through their index senders and mirror the delete. The existing row is read and the tombstone written in one step, so a peer row merged in between is not overwritten, and a version merged in between fails the check rather than being deleted.
    pub(super) fn write_tombstone(
        &self,
        native: &str,
        expected: Option<(&Path, &ContentVersion)>,
    ) -> Result<()> {
        let short_id = self.sync.device_short_id();
        let now = chrono::Utc::now().timestamp();
        self.index.write_atomically(|write| {
            let existing = write.get(native)?;
            if let Some((path, expected)) = expected {
                let actual = existing.as_ref().and_then(content_version);
                if actual.as_ref() != Some(expected) {
                    return Err(CommitError::PreconditionFailed {
                        path: path.to_path_buf(),
                        expected: Some(expected.clone()),
                        actual,
                    }
                    .into());
                }
            }
            // Bump the local device's counter so peers see this tombstone
            // as causally newer than whatever they last received for this
            // path. Reading the existing row gives us the prior vector to
            // extend rather than overwrite.
            let existing = existing.ok_or_else(|| anyhow::anyhow!("not in index: {native}"))?;
            // `delete` is never recursive: a directory that still has live
            // rows under it is refused, so they are never orphaned.
            if existing.is_dir && !write.live_descendants(native)?.is_empty() {
                return Err(cascade_engine::backend::BackendError::Conflict(format!(
                    "directory not empty: {native}"
                ))
                .into());
            }
            let mut version = Version {
                counters: existing.version,
            };
            version.bump(short_id);
            crate::ensure_version_fits(&version, native)?;
            Ok(vec![IndexEntry {
                block_size: None,
                path: existing.path,
                is_dir: existing.is_dir,
                size: 0,
                modified: now,
                block_hashes: vec![],
                deleted: true,
                row_version: 0,
                version: version.counters,
            }])
        })?;
        Ok(())
    }

    pub(super) fn content_digest_of(&self, path: &Path) -> Result<Option<ContentDigest>> {
        Ok(self
            .index
            .get(&index_path(path)?)?
            .as_ref()
            .and_then(content_digest))
    }

    pub(super) fn committed_version_of(&self, path: &Path) -> Result<Option<ContentVersion>> {
        Ok(self
            .index
            .get(&index_path(path)?)?
            .as_ref()
            .and_then(content_version))
    }

    /// Raise `fence` here, then on every connected peer (see
    /// [`crate::sync::SyncEngine::advance_fence_on_peers`]), so a stale
    /// holder's token is refused by each of them and not only by this node.
    pub(super) async fn advance_fence_to(&self, fence: &Fence) -> Result<()> {
        let highest = self.index.advance_fence(&fence.scope, fence.token.0)?;
        check_fence(highest, fence)?;
        self.sync.advance_fence_on_peers(fence).await
    }
}

/// Refuse `fence` when this index has recorded a higher token for its scope.
fn check_fence(highest: Option<u64>, fence: &Fence) -> Result<()> {
    match highest {
        Some(highest) if fence.token.0 < highest => Err(CommitError::StaleFence {
            scope: fence.scope.clone(),
            presented: fence.token,
            highest: FencingToken(highest),
        }
        .into()),
        _ => Ok(()),
    }
}
