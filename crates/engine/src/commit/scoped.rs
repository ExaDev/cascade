//! Holding every presenter's reads and writes to a backend to the scope
//! policy of the path they touch.
//!
//! Presenters (`WebDAV`, NFS, File Provider, `ProjFS`) and the sync runner write
//! through [`Backend::upload`] and [`Backend::update`], which overwrite with no
//! precondition and no fence. [`ScopedBackend`] wraps the backend the daemon
//! mounts and, per path, applies the policy its `.cascade` files set:
//!
//! - In a `writers = lease` scope a write lands only through
//!   [`commit_with_policy`] under a lease this node holds
//!   ([`ScopedBackend::hold_lease`]), with the version committed at the path as
//!   its precondition; with no held lease covering the path it is refused with
//!   [`CommitError::FenceRequired`], as are deletes, moves and new
//!   directories there.
//! - In any scope that sets `block_size`, a write to a backend that commits
//!   (the block stores all do) goes through [`commit_with_policy`] so the size
//!   is applied; a backend without commits stores whole objects and has no
//!   blocks to size.
//! - The volume class is disabled ([`volume_class_disabled`]): a `class =
//!   volume` scope refuses every read and write made through this wrapper
//!   other than of its own `.cascade` files, and a `.cascade` file setting
//!   `class = volume` is refused when written through it. Blocks a P2P peer
//!   requests are served from the block store, below this layer.
//! - Under `reads = latest` a read returns content whose committed version did
//!   not change while it was read (retried up to [`LATEST_READ_ATTEMPTS`]
//!   times), and [`Backend::reads_latest`] tells a presenter not to serve that
//!   file from its own cache.
//!
//! What this layer cannot give: "latest" is the newest version the serving
//! backend holds. A P2P node may not yet hold a newer commit made through
//! another peer, and the lease holder may be elsewhere. A composite backend
//! serves a latest read from its authority child alone, the child whose
//! version it reports, so its store children's older copies are never read;
//! a commit another machine made that the authority has not yet received is
//! still not seen.
//!
//! The policy for a path comes from a [`PolicySource`]; the daemon uses
//! [`BackendPolicySource`], which reads the `.cascade` files stored in the
//! backend itself along the path's ancestors.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use cascade_config::{CascadeConfig, Reads, ScopeClass, Writers};

use super::policy::{ScopePolicy, commit_with_policy, volume_class_disabled};
use super::{Commit, CommitError, CommitOutcome, Committed, ContentVersion, Fence, Precondition};
use crate::backend::{Backend, BackendError};
use crate::content::Content;
use crate::digest::ContentDigest;
use crate::types::{Change, Cursor, FileEntry, FileId, Quota};

/// How long a `.cascade` layer read from a backend is reused.
///
/// It bounds how long a policy edit made outside this node (a
/// peer's, or another program's on the backing store) takes to apply here;
/// an edit written through this node applies at once.
pub const POLICY_CACHE_TTL: Duration = Duration::from_secs(5);

/// How many times a `reads = latest` read is retried when the file is
/// committed again while it is being read, before the read fails.
pub const LATEST_READ_ATTEMPTS: u32 = 8;

/// The policy in force for a backend-relative path.
#[async_trait]
pub trait PolicySource: Send + Sync {
    /// The resolved policy for the file at `path`.
    ///
    /// # Errors
    ///
    /// A `.cascade` file on the path that cannot be read or parsed: a policy
    /// that cannot be read must not quietly become the permissive default.
    async fn policy_for(&self, path: &Path) -> anyhow::Result<ScopePolicy>;

    /// Forget any cached policy, after a `.cascade` file was written.
    fn invalidate(&self);
}

/// The `.cascade` file names of one directory, in the order their settings
/// merge, with the parser for each. Every policy reader uses this list, so a
/// file one reader applies is never one another ignores.
pub const CASCADE_FILES: [(&str, fn(&str) -> anyhow::Result<CascadeConfig>); 4] = [
    (".cascade", cascade_config::parse::gitignore::parse),
    (".cascade.toml", cascade_config::parse::toml::parse),
    (".cascade.yaml", cascade_config::parse::yaml::parse),
    (".cascade.json", cascade_config::parse::json::parse),
];

/// Whether `path` names one of the `.cascade` files.
#[must_use]
pub fn is_cascade_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| CASCADE_FILES.iter().any(|(file, _)| *file == name))
}

/// Refuse `data` written as the `.cascade` file at `path` when it sets
/// `class = volume`: configuring a volume scope is the error while the class
/// is disabled ([`volume_class_disabled`]). Content that does not parse is
/// let through, since reading it then fails every operation in its scope.
fn refuse_volume_setting(path: &Path, data: &[u8]) -> anyhow::Result<()> {
    let name = path.file_name().and_then(|n| n.to_str());
    let Some((_, parse)) = CASCADE_FILES.iter().find(|(file, _)| Some(*file) == name) else {
        return Ok(());
    };
    let class = std::str::from_utf8(data)
        .ok()
        .and_then(|text| parse(text).ok())
        .and_then(|config| config.policy)
        .and_then(|policy| policy.class);
    if class == Some(ScopeClass::Volume) {
        return Err(volume_class_disabled().into());
    }
    Ok(())
}

type Layer = Option<CascadeConfig>;

/// A [`PolicySource`] reading the `.cascade` files a backend stores.
pub struct BackendPolicySource {
    backend: Arc<dyn Backend>,
    layers: std::sync::Mutex<HashMap<String, (Instant, Layer)>>,
}

impl std::fmt::Debug for BackendPolicySource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackendPolicySource")
            .field("backend", &self.backend.id())
            .finish_non_exhaustive()
    }
}

impl BackendPolicySource {
    /// Read policy from the `.cascade` files stored in `backend`.
    #[must_use]
    pub fn new(backend: Arc<dyn Backend>) -> Self {
        Self {
            backend,
            layers: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// The merged `.cascade` files of directory `dir`, `None` when it has none.
    ///
    /// `dir` is backend-relative with `/` between components (empty for the
    /// root): backends name paths with `/` on every platform, so a path built
    /// with the platform separator would miss the file on Windows.
    async fn layer(&self, dir: &str) -> anyhow::Result<Layer> {
        if let Some((read_at, layer)) = self.cached_layers().get(dir)
            && read_at.elapsed() < POLICY_CACHE_TTL
        {
            return Ok(layer.clone());
        }
        let mut merged: Layer = None;
        for (name, parse) in CASCADE_FILES {
            let path = if dir.is_empty() {
                PathBuf::from(name)
            } else {
                PathBuf::from(format!("{dir}/{name}"))
            };
            let entry = match self.backend.metadata(&path).await {
                Ok(entry) => entry,
                Err(error)
                    if matches!(
                        error.downcast_ref::<BackendError>(),
                        Some(BackendError::NotFound(_))
                    ) =>
                {
                    continue;
                }
                Err(error) => return Err(error.context(format!("read {}", path.display()))),
            };
            let bytes = self.backend.download(&entry).await?;
            let config = parse(&String::from_utf8(bytes)?)
                .map_err(|error| error.context(format!("parse {}", path.display())))?;
            match merged.as_mut() {
                Some(existing) => existing.merge(config),
                None => merged = Some(config),
            }
        }
        self.cached_layers()
            .insert(dir.to_owned(), (Instant::now(), merged.clone()));
        Ok(merged)
    }

    fn cached_layers(&self) -> std::sync::MutexGuard<'_, HashMap<String, (Instant, Layer)>> {
        self.layers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl PolicySource for BackendPolicySource {
    async fn policy_for(&self, path: &Path) -> anyhow::Result<ScopePolicy> {
        let mut layers = Vec::new();
        let mut dir = String::new();
        if let Some(layer) = self.layer(&dir).await? {
            layers.push(layer);
        }
        let parent = path.parent().unwrap_or_else(|| Path::new(""));
        for component in parent.components() {
            if let std::path::Component::Normal(name) = component {
                if !dir.is_empty() {
                    dir.push('/');
                }
                dir.push_str(&name.to_string_lossy());
                if let Some(layer) = self.layer(&dir).await? {
                    layers.push(layer);
                }
            }
        }
        let resolved = cascade_config::merge::resolve_from_configs(layers);
        Ok(ScopePolicy::resolve(resolved.policy.as_ref()))
    }

    fn invalidate(&self) {
        self.cached_layers().clear();
    }
}

/// A backend whose reads and writes follow the scope policy of each path.
pub struct ScopedBackend {
    inner: Arc<dyn Backend>,
    policy: Arc<dyn PolicySource>,
    leases: RwLock<Vec<Fence>>,
    copy_label: String,
}

impl std::fmt::Debug for ScopedBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScopedBackend")
            .field("backend", &self.inner.id())
            .finish_non_exhaustive()
    }
}

impl ScopedBackend {
    /// Wrap `inner`, taking each path's policy from `policy`. Conflict copies
    /// made by a forked write are named for `copy_label`.
    #[must_use]
    pub fn new(
        inner: Arc<dyn Backend>,
        policy: Arc<dyn PolicySource>,
        copy_label: impl Into<String>,
    ) -> Self {
        Self {
            inner,
            policy,
            leases: RwLock::new(Vec::new()),
            copy_label: copy_label.into(),
        }
    }

    /// Wrap `inner`, reading policy from the `.cascade` files it stores.
    #[must_use]
    pub fn reading_own_policy(inner: Arc<dyn Backend>, copy_label: impl Into<String>) -> Self {
        let policy = Arc::new(BackendPolicySource::new(Arc::clone(&inner)));
        Self::new(inner, policy, copy_label)
    }

    /// Record that this node holds the lease `fence` belongs to, so writes in
    /// its scope land under it. Replaces a lease held for the same scope.
    pub fn hold_lease(&self, fence: Fence) {
        let mut leases = self
            .leases
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        leases.retain(|held| held.scope != fence.scope);
        leases.push(fence);
    }

    /// Forget the lease held for `scope`.
    pub fn release_lease(&self, scope: &str) {
        self.leases
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retain(|held| held.scope != scope);
    }

    /// The held lease whose scope most narrowly covers `path`.
    fn held_fence(&self, path: &Path) -> Option<Fence> {
        self.leases
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .filter(|fence| fence.covers(path))
            .max_by_key(|fence| fence.scope.trim_matches('/').len())
            .cloned()
    }

    /// The backend-relative path a native id names, the backend root when the
    /// backend's ids are not paths.
    fn path_of(&self, native_id: &str) -> PathBuf {
        self.inner.path_of_native_id(native_id).unwrap_or_default()
    }

    /// Refuse a change at `path` that the policy does not let a mount make:
    /// any change in a volume scope other than to its `.cascade` files, and
    /// in a lease scope any change while
    /// this node holds no lease covering it. Returns the policy and the held
    /// fence, if any.
    async fn admit(&self, path: &Path) -> anyhow::Result<(ScopePolicy, Option<Fence>)> {
        let policy = self.policy.policy_for(path).await?;
        if policy.class == ScopeClass::Volume && !is_cascade_file(path) {
            return Err(volume_class_disabled().into());
        }
        let fence = self.held_fence(path);
        if policy.writers == Writers::Lease && fence.is_none() {
            return Err(CommitError::FenceRequired {
                path: path.to_path_buf(),
            }
            .into());
        }
        Ok((policy, fence))
    }

    /// Write `data` at `path` under its policy: through a commit in a lease
    /// scope or a scope that sizes blocks, otherwise through `plain`.
    async fn write<F>(&self, path: &Path, data: &[u8], plain: F) -> anyhow::Result<FileEntry>
    where
        F: Future<Output = anyhow::Result<FileEntry>> + Send,
    {
        let (policy, fence) = self.admit(path).await?;
        if is_cascade_file(path) {
            refuse_volume_setting(path, data)?;
            self.policy.invalidate();
        }
        if policy.writers == Writers::Any && policy.block_size.is_none() {
            return plain.await;
        }
        let current = match self.inner.committed_version(path).await {
            Ok(current) => current,
            // A backend without commits stores whole objects, so no block
            // size applies to it. In a lease scope the error stands: a lease
            // cannot be honoured on a backend that cannot fence.
            Err(error)
                if policy.writers == Writers::Any
                    && matches!(
                        error.downcast_ref::<CommitError>(),
                        Some(CommitError::Unsupported { .. })
                    ) =>
            {
                return plain.await;
            }
            Err(error) => return Err(error),
        };
        let commit = Commit {
            path,
            content: Content::Bytes(data),
            precondition: current
                .map_or(Precondition::CreateIfAbsent, Precondition::ReplaceIfVersion),
            fence,
            block_size: None,
        };
        match commit_with_policy(self.inner.as_ref(), &policy, &commit, &self.copy_label).await? {
            CommitOutcome::Landed(Committed { entry, .. })
            | CommitOutcome::Forked {
                copy: Committed { entry, .. },
                ..
            } => Ok(entry),
        }
    }

    /// Read `file` through `read`, which under `reads = latest` must return
    /// content whose committed version held still while it ran.
    async fn read<F, Fut>(&self, file: &FileEntry, read: F) -> anyhow::Result<Vec<u8>>
    where
        F: Fn() -> Fut + Send + Sync,
        Fut: Future<Output = anyhow::Result<Vec<u8>>> + Send,
    {
        let path = self.path_of(file.id.native_id());
        let policy = self.policy.policy_for(&path).await?;
        if policy.class == ScopeClass::Volume && !is_cascade_file(&path) {
            return Err(volume_class_disabled().into());
        }
        if policy.reads == Reads::Local {
            return read().await;
        }
        for _ in 0..LATEST_READ_ATTEMPTS {
            let before = match self.inner.committed_version(&path).await {
                Ok(version) => version,
                // A backend without versions reads from its own authority.
                Err(error)
                    if matches!(
                        error.downcast_ref::<CommitError>(),
                        Some(CommitError::Unsupported { .. })
                    ) =>
                {
                    return read().await;
                }
                Err(error) => return Err(error),
            };
            let data = read().await?;
            if self.inner.committed_version(&path).await? == before {
                return Ok(data);
            }
        }
        anyhow::bail!(
            "{} was committed again during each of {LATEST_READ_ATTEMPTS} latest reads",
            path.display()
        )
    }
}

#[async_trait]
impl Backend for ScopedBackend {
    fn id(&self) -> &str {
        self.inner.id()
    }

    fn display_name(&self) -> &str {
        self.inner.display_name()
    }

    async fn quota(&self) -> anyhow::Result<Option<Quota>> {
        self.inner.quota().await
    }

    async fn changes(&self, cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
        self.inner.changes(cursor).await
    }

    async fn metadata(&self, path: &Path) -> anyhow::Result<FileEntry> {
        self.inner.metadata(path).await
    }

    async fn download(&self, file: &FileEntry) -> anyhow::Result<Vec<u8>> {
        self.read(file, || self.inner.download(file)).await
    }

    async fn read_range(
        &self,
        file: &FileEntry,
        offset: u64,
        length: u32,
    ) -> anyhow::Result<Vec<u8>> {
        self.read(file, || self.inner.read_range(file, offset, length))
            .await
    }

    async fn upload(
        &self,
        path: &Path,
        data: &[u8],
        parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        self.write(path, data, self.inner.upload(path, data, parent_id))
            .await
    }

    async fn update(&self, file_id: &FileId, data: &[u8]) -> anyhow::Result<FileEntry> {
        let path = self.path_of(file_id.native_id());
        self.write(&path, data, self.inner.update(file_id, data))
            .await
    }

    async fn create_dir(&self, path: &Path) -> anyhow::Result<FileEntry> {
        // A new directory is a change inside the scope it creates, so it is
        // admitted as an entry within it.
        self.admit(&path.join("_")).await?;
        self.inner.create_dir(path).await
    }

    async fn create_dir_with_parent(
        &self,
        name: &str,
        parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        self.admit(&self.path_of(parent_id.native_id()).join(name).join("_"))
            .await?;
        self.inner.create_dir_with_parent(name, parent_id).await
    }

    async fn delete(&self, file: &FileEntry) -> anyhow::Result<()> {
        let path = self.path_of(file.id.native_id());
        self.admit(&path).await?;
        if is_cascade_file(&path) {
            self.policy.invalidate();
        }
        self.inner.delete(file).await
    }

    async fn move_entry(&self, src: &Path, dst: &Path) -> anyhow::Result<FileEntry> {
        self.admit(src).await?;
        self.admit(dst).await?;
        if is_cascade_file(src) || is_cascade_file(dst) {
            self.policy.invalidate();
        }
        self.inner.move_entry(src, dst).await
    }

    async fn move_by_id(
        &self,
        src_id: &FileId,
        dst_parent_id: &FileId,
        new_name: &str,
    ) -> anyhow::Result<FileEntry> {
        let src = self.path_of(src_id.native_id());
        let dst = self.path_of(dst_parent_id.native_id()).join(new_name);
        self.admit(&src).await?;
        self.admit(&dst).await?;
        if is_cascade_file(&src) || is_cascade_file(&dst) {
            self.policy.invalidate();
        }
        self.inner.move_by_id(src_id, dst_parent_id, new_name).await
    }

    async fn list_children(&self, parent_native_id: &str) -> anyhow::Result<Vec<FileEntry>> {
        self.inner.list_children(parent_native_id).await
    }

    fn lists_children(&self) -> bool {
        self.inner.lists_children()
    }

    fn is_root_native_id(&self, native_id: &str) -> bool {
        self.inner.is_root_native_id(native_id)
    }

    fn root_native_id(&self) -> &'static str {
        self.inner.root_native_id()
    }

    async fn poll_interval(&self) -> Option<Duration> {
        self.inner.poll_interval().await
    }

    /// A direct commit (the HTTP API's conditional `PUT`, a session store)
    /// is held to the scope policy too: refused in a volume scope (but for
    /// its `.cascade` files), and in a
    /// lease scope given this node's covering lease when it carries none
    /// (refused when the node holds none); the scope's block size applies
    /// when the commit names none. Its precondition outcome is the caller's.
    async fn commit(&self, commit: &Commit<'_>) -> anyhow::Result<Committed> {
        let mut commit = commit.clone();
        if commit.fence.is_none() {
            let (policy, fence) = self.admit(commit.path).await?;
            commit.fence = fence;
            commit.block_size = commit.block_size.or(policy.block_size);
        } else {
            let policy = self.policy.policy_for(commit.path).await?;
            if policy.class == ScopeClass::Volume && !is_cascade_file(commit.path) {
                return Err(volume_class_disabled().into());
            }
            commit.block_size = commit.block_size.or(policy.block_size);
        }
        if is_cascade_file(commit.path) {
            refuse_volume_setting(commit.path, &commit.content.to_bytes().await?)?;
            self.policy.invalidate();
        }
        self.inner.commit(&commit).await
    }

    /// An edit is admitted as any write to its path is, under this node's
    /// covering lease when the commit carries none, and a failed precondition
    /// is resolved by the path's `conflicts` policy.
    async fn commit_edit(&self, commit: &Commit<'_>) -> anyhow::Result<CommitOutcome> {
        let (policy, held) = self.admit(commit.path).await?;
        if is_cascade_file(commit.path) {
            refuse_volume_setting(commit.path, &commit.content.to_bytes().await?)?;
            self.policy.invalidate();
        }
        let commit = Commit {
            fence: commit.fence.clone().or(held),
            ..commit.clone()
        };
        commit_with_policy(self.inner.as_ref(), &policy, &commit, &self.copy_label).await
    }

    async fn committed_version(&self, path: &Path) -> anyhow::Result<Option<ContentVersion>> {
        self.inner.committed_version(path).await
    }

    /// The inner backend's digest, except in a volume scope, which offers
    /// none: its content is refused to every reader, and a client offered no
    /// digest falls back to a read, which the scope then refuses.
    async fn content_digest(&self, path: &Path) -> anyhow::Result<Option<ContentDigest>> {
        let policy = self.policy.policy_for(path).await?;
        if policy.class == ScopeClass::Volume && !is_cascade_file(path) {
            return Ok(None);
        }
        self.inner.content_digest(path).await
    }

    /// A conditional delete is admitted as any delete is.
    async fn delete_if_version(
        &self,
        path: &Path,
        expected: &ContentVersion,
    ) -> anyhow::Result<()> {
        self.admit(path).await?;
        if is_cascade_file(path) {
            self.policy.invalidate();
        }
        self.inner.delete_if_version(path, expected).await
    }

    async fn advance_fence(&self, fence: &Fence) -> anyhow::Result<()> {
        self.inner.advance_fence(fence).await
    }

    fn path_of_native_id(&self, native_id: &str) -> Option<PathBuf> {
        self.inner.path_of_native_id(native_id)
    }

    fn block_holder(&self) -> Option<&dyn crate::holdings::BlockHolder> {
        self.inner.block_holder()
    }

    fn acknowledges(&self, target: &str) -> bool {
        self.inner.acknowledges(target)
    }

    fn replication_status(&self) -> Option<crate::holdings::ReplicationStatus> {
        self.inner.replication_status()
    }

    async fn path_holdings(&self, path: &Path) -> anyhow::Result<crate::holdings::PathHoldings> {
        self.inner.path_holdings(path).await
    }

    async fn reads_latest(&self, file: &FileEntry) -> anyhow::Result<bool> {
        let path = self.path_of(file.id.native_id());
        Ok(self.policy.policy_for(&path).await?.reads == Reads::Latest)
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.inner.close().await
    }

    #[cfg(feature = "p2p")]
    async fn set_manage_dispatch(&self, dispatch: Arc<dyn crate::manage::ManageDispatch>) {
        self.inner.set_manage_dispatch(dispatch).await;
    }

    #[cfg(feature = "p2p")]
    async fn set_capability_service(&self, service: Arc<dyn crate::manage::CapabilityService>) {
        self.inner.set_capability_service(service).await;
    }

    #[cfg(feature = "p2p")]
    async fn set_data_authority(&self, authority: Arc<dyn crate::manage::DataAuthority>) {
        self.inner.set_data_authority(authority).await;
    }
}

#[cfg(test)]
#[path = "scoped_tests.rs"]
mod tests;
