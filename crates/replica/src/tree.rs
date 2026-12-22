//! The replica's view of its folder of the shared tree.
//!
//! [`SharedTree`] is all the engine asks of the tree: a listing with a fingerprint per file, the committed version of a path, a read that says which version it read, a conditional commit, a conditional delete and the folder's `conflicts` policy. [`BackendTree`] serves it from a [`Backend`] and a folder within it; tests serve it from memory.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cascade_config::Conflicts;
use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::{BackendPolicySource, PolicySource as _};
use cascade_engine::commit::{Commit, ContentVersion, Precondition};
use cascade_engine::content::Content;

/// A file the tree lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// Path below the folder, `/`-separated.
    pub path: String,
    /// What the listing says of the file's current version (size, modification time, hash): it changes whenever the version does, so an unchanged fingerprint saves asking for the version.
    pub fingerprint: String,
}

/// Content read from the tree with the version it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    /// The file's content.
    pub data: Vec<u8>,
    /// The version the content is.
    pub version: ContentVersion,
}

/// One folder of the shared tree.
#[async_trait::async_trait]
pub trait SharedTree: Send + Sync + std::fmt::Debug {
    /// Every file below the folder.
    async fn list(&self) -> anyhow::Result<Vec<Listed>>;

    /// The version committed at `path`, `None` when nothing is.
    async fn version(&self, path: &str) -> anyhow::Result<Option<ContentVersion>>;

    /// The content at `path` and its version, `None` when nothing is there. A version committed while the content was read is not returned as the version of what was read.
    async fn read(&self, path: &str) -> anyhow::Result<Option<Fetched>>;

    /// Commit `data` at `path` if `precondition` holds, returning the new version.
    ///
    /// # Errors
    ///
    /// [`cascade_engine::commit::CommitError::PreconditionFailed`] when the path has moved on, or any error the backend returns.
    async fn commit(
        &self,
        path: &str,
        data: &[u8],
        precondition: Precondition,
    ) -> anyhow::Result<ContentVersion>;

    /// Delete `path` if it holds `expected`.
    ///
    /// # Errors
    ///
    /// [`cascade_engine::commit::CommitError::PreconditionFailed`] when it holds another version, [`cascade_engine::commit::CommitError::Unsupported`] when the backend cannot check and delete in one step.
    async fn delete(&self, path: &str, expected: &ContentVersion) -> anyhow::Result<()>;

    /// The `conflicts` policy the folder's `.cascade` files set for `path`.
    async fn conflicts(&self, path: &str) -> anyhow::Result<Conflicts>;
}

/// A folder of a backend.
pub struct BackendTree {
    backend: Arc<dyn Backend>,
    policy: BackendPolicySource,
    folder: String,
}

impl std::fmt::Debug for BackendTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackendTree")
            .field("backend", &self.backend.id())
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}

impl BackendTree {
    /// The folder `folder` (backend-relative, `/`-separated, empty for the root) of `backend`.
    #[must_use]
    pub fn new(backend: Arc<dyn Backend>, folder: &str) -> Self {
        Self {
            policy: BackendPolicySource::new(Arc::clone(&backend)),
            backend,
            folder: folder.trim_matches('/').to_owned(),
        }
    }

    /// The backend-relative path of `path` below the folder.
    fn full(&self, path: &str) -> PathBuf {
        if self.folder.is_empty() {
            PathBuf::from(path)
        } else {
            PathBuf::from(format!("{}/{path}", self.folder))
        }
    }

    /// `path`, backend-relative, as a path below the folder; `None` outside it.
    fn below_folder(&self, path: &Path) -> Option<String> {
        let slashed = path
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if self.folder.is_empty() {
            return Some(slashed);
        }
        slashed
            .strip_prefix(&self.folder)
            .and_then(|rest| rest.strip_prefix('/'))
            .map(str::to_owned)
    }
}

#[async_trait::async_trait]
impl SharedTree for BackendTree {
    async fn list(&self) -> anyhow::Result<Vec<Listed>> {
        if !self.backend.lists_children() {
            anyhow::bail!(
                "backend {} cannot list a directory's children, so a replica cannot follow it",
                self.backend.id()
            );
        }
        let start = if self.folder.is_empty() {
            self.backend.root_native_id().to_owned()
        } else {
            self.folder.clone()
        };
        let mut listed = Vec::new();
        let mut directories = vec![start];
        while let Some(directory) = directories.pop() {
            for entry in self.backend.list_children(&directory).await? {
                let native = entry.id.native_id().to_owned();
                if entry.is_dir {
                    directories.push(native);
                    continue;
                }
                let Some(path) = self
                    .backend
                    .path_of_native_id(&native)
                    .and_then(|path| self.below_folder(&path))
                else {
                    continue;
                };
                listed.push(Listed {
                    path,
                    fingerprint: format!("{:?}/{:?}/{:?}", entry.size, entry.mod_time, entry.hash),
                });
            }
        }
        listed.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(listed)
    }

    async fn version(&self, path: &str) -> anyhow::Result<Option<ContentVersion>> {
        self.backend.committed_version(&self.full(path)).await
    }

    async fn read(&self, path: &str) -> anyhow::Result<Option<Fetched>> {
        let full = self.full(path);
        let Some(before) = self.backend.committed_version(&full).await? else {
            return Ok(None);
        };
        let entry = self.backend.metadata(&full).await?;
        let data = self.backend.download(&entry).await?;
        let after = self.backend.committed_version(&full).await?;
        if after.as_ref() != Some(&before) {
            anyhow::bail!("{path} was committed again while it was read");
        }
        Ok(Some(Fetched {
            data,
            version: before,
        }))
    }

    async fn commit(
        &self,
        path: &str,
        data: &[u8],
        precondition: Precondition,
    ) -> anyhow::Result<ContentVersion> {
        let full = self.full(path);
        let committed = self
            .backend
            .commit(&Commit {
                path: &full,
                content: Content::Bytes(data),
                precondition,
                fence: None,
                block_size: None,
            })
            .await?;
        Ok(committed.version)
    }

    async fn delete(&self, path: &str, expected: &ContentVersion) -> anyhow::Result<()> {
        self.backend
            .delete_if_version(&self.full(path), expected)
            .await
    }

    async fn conflicts(&self, path: &str) -> anyhow::Result<Conflicts> {
        Ok(self.policy.policy_for(&self.full(path)).await?.conflicts)
    }
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
