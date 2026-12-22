//! The version a presenter last served for each path, as the base of a write
//! whose client stated none (cascade issue 169).
//!
//! A client that writes with a precondition (`If-Match`) names the version it
//! edited. One that writes plainly (a `WebDAV` `PUT` with no `If-Match`, an
//! app's save) names none, yet it edited the content the presenter served it.
//! Writing that plainly through [`Backend::update`] extends whatever version
//! is current when the write lands, so a peer's edit that arrived after the
//! client's read is superseded without a conflict copy. [`ServedVersions`]
//! keeps the version a presenter served per path and [`ServedVersions::write`]
//! commits against it through [`Backend::commit_edit`], so such a write is a
//! conflict the scope's policy resolves (a conflict copy under `fork`, a
//! refusal under `reject`) and a write over the version the client did see
//! lands at the path.
//!
//! The base of a plain write to `path` is, in order:
//!
//! 1. the version this presenter last served for `path` (read before the
//!    content was fetched, so it is never newer than what the client got) or
//!    last wrote there itself;
//! 2. nothing, when the client's view of the folder did not hold `path` (it
//!    is creating the file), so a file a peer created meanwhile is kept too;
//! 3. otherwise the version current at the write: a client that never read
//!    the file through this presenter (one that writes blind, or one that
//!    read it before the presenter restarted) replaces what is there, as an
//!    unconditional write does.
//!
//! A presenter with no per-client handle (`WebDAV`) shares one record per
//! path among its clients, so any client's read moves the base for all.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::{Commit, CommitError, CommitOutcome, ContentVersion, Precondition};
use crate::backend::Backend;
use crate::content::Content;

/// The version served or written per backend and backend-relative path.
#[derive(Debug, Default)]
pub struct ServedVersions {
    versions: Mutex<HashMap<(String, PathBuf), ContentVersion>>,
}

impl ServedVersions {
    /// An empty record.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn versions(&self) -> std::sync::MutexGuard<'_, HashMap<(String, PathBuf), ContentVersion>> {
        self.versions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Record that `version` of `path` on `backend_id` was served to a client
    /// or written by one through this presenter.
    pub fn record(&self, backend_id: &str, path: &Path, version: ContentVersion) {
        self.versions()
            .insert((backend_id.to_owned(), path.to_path_buf()), version);
    }

    /// Forget `path` on `backend_id`, after it was deleted or moved away.
    pub fn forget(&self, backend_id: &str, path: &Path) {
        self.versions()
            .remove(&(backend_id.to_owned(), path.to_path_buf()));
    }

    /// The version last served or written for `path` on `backend_id`.
    #[must_use]
    pub fn base(&self, backend_id: &str, path: &Path) -> Option<ContentVersion> {
        self.versions()
            .get(&(backend_id.to_owned(), path.to_path_buf()))
            .cloned()
    }

    /// Record the version of `path` committed now, read before its content
    /// is served: a write landing during the read leaves the record older
    /// than the content served, which can only make a later write fork, never
    /// let it replace a version its client did not see. Nothing is recorded
    /// for a backend without committed versions.
    ///
    /// # Errors
    ///
    /// The version cannot be read for a reason other than the backend having
    /// none.
    pub async fn record_before_serving(
        &self,
        backend: &dyn Backend,
        path: &Path,
    ) -> anyhow::Result<()> {
        match backend.committed_version(path).await {
            Ok(Some(version)) => self.record(backend.id(), path, version),
            Ok(None) => self.forget(backend.id(), path),
            Err(error) if is_unsupported(&error) => {}
            Err(error) => return Err(error),
        }
        Ok(())
    }

    /// Write `content` at `path` for a client that stated no precondition, as an
    /// edit of the base the module documentation sets out; `listed` says
    /// whether the client's view of the folder held `path`. The write lands
    /// through [`Backend::commit_edit`], so the scope's `conflicts` policy
    /// decides a write over a version the client did not see. A write that
    /// lands at the path becomes the path's base; a forked one leaves the base
    /// as it was, since the client has still not seen what the path holds.
    ///
    /// `Ok(None)` when the backend cannot commit (it has no committed
    /// versions), for the caller to write unconditionally as before.
    ///
    /// # Errors
    ///
    /// [`CommitError::Rejected`] in a reject scope, and any error the
    /// backend's commit or version read returns.
    pub async fn write(
        &self,
        backend: &dyn Backend,
        path: &Path,
        content: Content<'_>,
        listed: bool,
    ) -> anyhow::Result<Option<CommitOutcome>> {
        let current = match backend.committed_version(path).await {
            Ok(current) => current,
            Err(error) if is_unsupported(&error) => return Ok(None),
            Err(error) => return Err(error),
        };
        let base = match self.base(backend.id(), path) {
            Some(served) => Some(served),
            None if listed => current,
            None => None,
        };
        let outcome = backend
            .commit_edit(&Commit {
                path,
                content,
                precondition: base
                    .map_or(Precondition::CreateIfAbsent, Precondition::ReplaceIfVersion),
                fence: None,
                block_size: None,
            })
            .await?;
        if let CommitOutcome::Landed(committed) = &outcome {
            self.record(backend.id(), path, committed.version.clone());
        }
        Ok(Some(outcome))
    }
}

fn is_unsupported(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<CommitError>(),
        Some(CommitError::Unsupported { .. })
    )
}
