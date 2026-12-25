//! Backend trait — every cloud provider implements this.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

use crate::commit::{Commit, CommitError, CommitOutcome, Committed, ContentVersion, Fence};
use crate::digest::ContentDigest;
use crate::holdings::{BlockHolder, HolderBlocks, PathHoldings};
#[cfg(feature = "p2p")]
use crate::manage::{CapabilityService, DataAuthority, ManageDispatch};
use crate::types::{Change, Cursor, FileEntry, FileId, Quota};

/// The native id of the entry at `path` on a backend whose ids are paths and whose root container's id is `root`: the path itself, except that an entry called `root` at the top is given `/root`, which no relative path is, so that it is not taken for the root (cascade issue 266).
#[must_use]
pub fn native_id_of_path(path: &str) -> &str {
    if path == "root" { "/root" } else { path }
}

/// The path of the entry an id made by [`native_id_of_path`] names. The root's own id is not an entry's and is the caller's to recognise first.
#[must_use]
pub fn entry_path_of_native_id(native_id: &str) -> &str {
    if native_id == "/root" {
        "root"
    } else {
        native_id
    }
}

/// A backend-level error category that presenters can map to specific
/// HTTP status codes (or equivalent OS error codes for FUSE/File Provider).
///
/// Backends return `anyhow::Error` and wrap a `BackendError` inside it
/// when the error has a well-defined category; presenters can downcast
/// to recover the category. Returning a plain `anyhow::Error` (e.g.
/// `anyhow::anyhow!(...)`) means "generic failure" and maps to 500.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    /// The operation was rejected because the caller lacks permission
    /// (e.g. Drive 403, or a write to a read-only virtual directory).
    #[error("permission denied: {0}")]
    Forbidden(String),
    /// The target resource does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The operation cannot be performed because the destination is a
    /// read-only view (e.g. Bin, Shared with me).
    #[error("read-only: {0}")]
    ReadOnly(String),
    /// The operation conflicts with the current state (e.g. name taken).
    #[error("conflict: {0}")]
    Conflict(String),
}

/// The error a backend returns for a commit operation it cannot perform.
fn unsupported(backend: &str, operation: &'static str) -> anyhow::Error {
    CommitError::Unsupported {
        backend: backend.to_owned(),
        operation,
    }
    .into()
}

// Note: Box<dyn Backend> is the owned concrete return type from create_backend.
// Trait-object dyn Backend is used via Arc<dyn Backend> in VfsTree.

/// Constructs a [`Backend`] from a TOML config fragment, dispatching on the
/// backend type.
///
/// This is the composition port that lets the engine register a backend at
/// runtime — for example when an authorised manager pushes a
/// `BackendAdd` command — without the engine depending on any concrete backend
/// crate. The daemon implements it at the edge by routing to the per-type
/// `create_backend` factories (`cascade_backend_gdrive::create_backend`, …);
/// the engine holds only the contract. An engine with no factory injected
/// cannot add backends and fails loudly rather than silently dropping the
/// request.
pub trait BackendFactory: Send + Sync {
    /// Build a backend instance of `backend_type` named `name` from its TOML
    /// config document. Returns an error for an unsupported type or an invalid
    /// config.
    fn create(
        &self,
        name: &str,
        backend_type: &str,
        config_toml: &str,
    ) -> anyhow::Result<Arc<dyn Backend>>;
}

/// A backend providing file storage. Every cloud provider and the local
/// filesystem implement this trait. The engine never sees provider-specific
/// APIs — all operations go through here.
#[async_trait]
pub trait Backend: Send + Sync {
    /// Unique identifier for this backend instance (e.g. "gdrive-personal").
    fn id(&self) -> &str;

    /// Display name for the mount point (e.g. "Google Drive (Personal)").
    fn display_name(&self) -> &str;

    /// Total and available quota, if the backend reports it.
    async fn quota(&self) -> anyhow::Result<Option<Quota>>;

    /// Stream changes since the given cursor. Returns a new cursor.
    /// If cursor is `None`, returns a full snapshot of the tree.
    async fn changes(&self, cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)>;

    /// Fetch metadata for a single file or directory by path.
    async fn metadata(&self, path: &Path) -> anyhow::Result<FileEntry>;

    /// Download file content, returning the full byte body.
    async fn download(&self, file: &FileEntry) -> anyhow::Result<Vec<u8>>;

    /// Read a byte range of a file's content.
    ///
    /// `offset` is the start byte; `length` is the maximum number of
    /// bytes to return. The returned `Vec` may be shorter than `length`
    /// at end-of-file, and is empty when `offset` is at or past the end.
    ///
    /// The default implementation materialises the whole file via
    /// [`Backend::download`] and slices it — correct, but not
    /// range-efficient. Backends with a native range read (HTTP `Range`,
    /// `seek`+`read`, a block store) should override this so presenters
    /// can serve arbitrary ranges without downloading and pinning the
    /// entire file, and without blocking on a large cold transfer.
    async fn read_range(
        &self,
        file: &FileEntry,
        offset: u64,
        length: u32,
    ) -> anyhow::Result<Vec<u8>> {
        let buf = self.download(file).await?;
        let start = usize::try_from(offset).unwrap_or(usize::MAX).min(buf.len());
        let len = usize::try_from(length).unwrap_or(usize::MAX);
        let end = start.saturating_add(len).min(buf.len());
        Ok(buf.get(start..end).unwrap_or_default().to_vec())
    }

    /// Upload a new file. Does not check for existing files — the caller
    /// should use `update()` when overwriting.
    async fn upload(
        &self,
        path: &Path,
        data: &[u8],
        parent_id: &FileId,
    ) -> anyhow::Result<FileEntry>;

    /// Overwrite the content of an existing file.
    async fn update(&self, file_id: &FileId, data: &[u8]) -> anyhow::Result<FileEntry>;

    /// Create a directory.
    async fn create_dir(&self, path: &Path) -> anyhow::Result<FileEntry>;

    /// Create a directory named `name` inside the directory `parent_id`.
    ///
    /// The default is for a backend whose ids are paths: it creates the directory at the parent's path joined with `name` through [`Self::create_dir`], at the top level when `parent_id` is the root. A backend whose ids are opaque (Google Drive) overrides this to create the directory under the parent's id.
    ///
    /// # Errors
    ///
    /// The default fails when `parent_id` names no path (the backend's ids are opaque and it has not overridden this), since creating the directory anywhere else would put it at the wrong path; otherwise any error of [`Self::create_dir`].
    async fn create_dir_with_parent(
        &self,
        name: &str,
        parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        let parent = parent_id.native_id();
        if self.is_root_native_id(parent) {
            return self.create_dir(Path::new(name)).await;
        }
        let parent_path = self.path_of_native_id(parent).ok_or_else(|| {
            anyhow::anyhow!(
                "{} cannot create {name} in {parent}: its ids name no paths",
                self.id()
            )
        })?;
        // Backends name paths with `/` on every platform.
        let parent_path = parent_path.to_string_lossy();
        let parent_path = parent_path.trim_matches('/');
        if parent_path.is_empty() {
            return self.create_dir(Path::new(name)).await;
        }
        self.create_dir(Path::new(&format!("{parent_path}/{name}")))
            .await
    }

    /// Delete a file or directory.
    async fn delete(&self, file: &FileEntry) -> anyhow::Result<()>;

    /// Move/rename a file or directory by path.
    async fn move_entry(&self, src: &Path, dst: &Path) -> anyhow::Result<FileEntry>;

    /// Move/rename a file or directory by ID. Takes the source file ID,
    /// destination parent directory ID, and new filename. Backends that
    /// can move by ID directly should override this to avoid a slow path
    /// walk. The default falls back to `move_entry`.
    async fn move_by_id(
        &self,
        src_id: &FileId,
        dst_parent_id: &FileId,
        new_name: &str,
    ) -> anyhow::Result<FileEntry> {
        let _ = (src_id, dst_parent_id, new_name);
        anyhow::bail!("move_by_id not implemented, use move_entry")
    }

    /// Delete the file at `path` only if it holds `expected`, checking and deleting in one atomic step, so a version committed after the caller last read the file is never deleted. A deleted file counts as holding nothing.
    ///
    /// The default refuses with [`CommitError::Unsupported`]: a backend that cannot make the check atomic must not fall back to an unchecked delete.
    ///
    /// # Errors
    ///
    /// [`CommitError::PreconditionFailed`] when the path holds another version or nothing, [`CommitError::Unsupported`] when the backend cannot check, or any I/O error.
    async fn delete_if_version(
        &self,
        path: &Path,
        expected: &ContentVersion,
    ) -> anyhow::Result<()> {
        let _ = (path, expected);
        Err(unsupported(self.id(), "conditional delete"))
    }

    /// Write `commit.data` at `commit.path` only if `commit.precondition`
    /// holds and `commit.fence` (when present) is not stale, checking both and
    /// writing in one atomic step. See [`crate::commit`].
    ///
    /// The default refuses with [`CommitError::Unsupported`]: a backend that
    /// cannot make the check atomic must not fall back to an unchecked write.
    ///
    /// # Errors
    ///
    /// [`CommitError::PreconditionFailed`] when the path moved on,
    /// [`CommitError::StaleFence`] when the token is behind this target's
    /// high-water mark, [`CommitError::Unsupported`] when the backend cannot
    /// check, or any I/O error.
    async fn commit(&self, commit: &Commit<'_>) -> anyhow::Result<Committed> {
        let _ = commit;
        Err(unsupported(self.id(), "conditional commit"))
    }

    /// Commit `commit` as an edit of the version its precondition names,
    /// leaving a failed precondition to the scope's `conflicts` policy rather
    /// than to the caller: under `fork` the content lands as a conflict copy
    /// ([`CommitOutcome::Forked`]), under `reject` the commit is refused with
    /// [`CommitError::Rejected`]. This is the write for a client that stated
    /// no condition of its own, whose edit must not replace a version it never
    /// saw.
    ///
    /// The default, for a backend that applies no scope policy, is
    /// [`Backend::commit`] with a failed precondition returned as it is;
    /// [`ScopedBackend`](crate::commit::scoped::ScopedBackend) applies the
    /// path's policy.
    ///
    /// # Errors
    ///
    /// As [`Backend::commit`], and [`CommitError::Rejected`] in a reject scope.
    async fn commit_edit(&self, commit: &Commit<'_>) -> anyhow::Result<CommitOutcome> {
        self.commit(commit).await.map(CommitOutcome::Landed)
    }

    /// The version currently committed at `path` (`None` when nothing is),
    /// to pass as [`Precondition::ReplaceIfVersion`](crate::commit::Precondition)
    /// later. Read it before reading the content the next commit is based on:
    /// a write landing between the two then fails that commit rather than
    /// being overwritten.
    ///
    /// # Errors
    ///
    /// [`CommitError::Unsupported`] by default, or any I/O error.
    async fn committed_version(&self, path: &Path) -> anyhow::Result<Option<ContentVersion>> {
        let _ = path;
        Err(unsupported(self.id(), "committed versions"))
    }

    /// The digest of the content at `path`, for a client to compare with the
    /// digest of its own copy instead of reading the stored bytes (see
    /// [`crate::digest`]). It is read live, never from a listing, since a
    /// stale digest would report a client's different bytes as already
    /// stored. `None`, the default, when nothing is at `path` or the backend
    /// derives no digest a client can compute.
    ///
    /// # Errors
    ///
    /// The backend cannot be read.
    async fn content_digest(&self, path: &Path) -> anyhow::Result<Option<ContentDigest>> {
        let _ = path;
        Ok(None)
    }

    /// Record that a lease with `fence.token` now holds `fence.scope`, so this
    /// target refuses any later commit with a lower token even before the new
    /// holder commits. Raising the mark to a token it already holds, or below
    /// it, leaves it unchanged.
    ///
    /// # Errors
    ///
    /// [`CommitError::StaleFence`] when the target already holds a higher
    /// token, [`CommitError::Unsupported`] by default, or any I/O error.
    async fn advance_fence(&self, fence: &Fence) -> anyhow::Result<()> {
        let _ = fence;
        Err(unsupported(self.id(), "fencing"))
    }

    /// The backend-relative path a native id names, for a backend whose ids
    /// are paths. `None` (the default) for a backend whose ids are opaque.
    fn path_of_native_id(&self, native_id: &str) -> Option<std::path::PathBuf> {
        let _ = native_id;
        None
    }

    /// Whether `file` must be read from the backend each time rather than
    /// from a presenter's own cached copy, because its scope reads `latest`.
    /// The default, for a backend that applies no scope policy, is `false`.
    ///
    /// # Errors
    ///
    /// The scope's policy cannot be read.
    async fn reads_latest(&self, file: &FileEntry) -> anyhow::Result<bool> {
        let _ = file;
        Ok(false)
    }

    /// The block-level view of this backend's content, for a backend that
    /// stores files as blocks it fetches on demand (see
    /// [`crate::holdings`]). `None`, the default, means the backend stores
    /// whole objects: a file it has is a file it holds completely.
    fn block_holder(&self) -> Option<&dyn BlockHolder> {
        None
    }

    /// Every holder's blocks of `path` this backend can see: its
    /// [`BlockHolder`] view when it has one, otherwise one whole-object holder
    /// named after the backend when the path exists. A composite backend
    /// reports each of its targets and the copies its policy requires. This
    /// is the verification query of cascade issue 57.
    ///
    /// # Errors
    ///
    /// The path is unknown or the backend cannot be read.
    async fn path_holdings(&self, path: &Path) -> anyhow::Result<PathHoldings> {
        let holder = match self.block_holder() {
            Some(holder) => holder.holdings(path).await?,
            None => HolderBlocks::whole_object(self.id(), self.metadata(path).await?.hash),
        };
        Ok(PathHoldings {
            path: path.to_string_lossy().trim_start_matches('/').to_owned(),
            holders: vec![holder],
            required_copies: None,
        })
    }

    /// The verified replication counts of this backend's last placement
    /// pass, for a backend that places copies by policy (a composite
    /// backend); `None`, the default, for one that does not or has not run a
    /// pass yet.
    fn replication_status(&self) -> Option<crate::holdings::ReplicationStatus> {
        None
    }

    /// Run `listener` after each placement pass publishes its status, for as long as the caller keeps the `Arc` alive. Returns whether this backend places copies by policy and so has passes to watch; the default, a backend that does not, registers nothing and returns `false`.
    fn observe_replication(&self, listener: &Arc<crate::observers::Listener>) -> bool {
        let _ = listener;
        false
    }

    /// Whether a commit to this backend can count `target`'s acknowledgement
    /// towards a scope's `durability`. A plain backend acknowledges only for
    /// itself; a composite backend also for each of its targets.
    fn acknowledges(&self, target: &str) -> bool {
        target == self.id()
    }

    /// List immediate children of a directory by its native ID.
    /// Used for on-demand directory expansion in presenters.
    /// Returns an empty vec for backends that don't support this; such a
    /// backend also returns `false` from [`Backend::lists_children`].
    async fn list_children(&self, _parent_native_id: &str) -> anyhow::Result<Vec<FileEntry>> {
        Ok(vec![])
    }

    /// The names of what [`Backend::list_children`] returns.
    ///
    /// A backend for which the rest of an entry costs more, as one that hashes each file, overrides this.
    async fn list_names(&self, parent_native_id: &str) -> anyhow::Result<Vec<String>> {
        let children = self.list_children(parent_native_id).await?;
        Ok(children.into_iter().map(|child| child.name).collect())
    }

    /// Whether [`Backend::list_children`] returns a directory's real contents.
    ///
    /// `false` means the backend has no directory listing, so its
    /// `list_children` returns nothing whatever a directory holds. A presenter
    /// that shows a listing to a user (the FUSE mount) refuses such a backend
    /// with an error rather than present its directories as empty.
    fn lists_children(&self) -> bool {
        true
    }

    /// Whether `native_id` names one of this backend's top-level root
    /// containers — the synthetic parent under which the backend's
    /// outermost entries are filed.
    ///
    /// The sync runner uses this to assemble each item's full VFS path. A
    /// backend root container is never itself emitted as a stored file row, so
    /// when an entry's parent has no stored path the runner consults this
    /// predicate: a recognised root maps to the mount root (empty parent path,
    /// so the entry sits directly under the backend's mount prefix), whereas an
    /// unrecognised, unstored parent is a genuine ordering bug (a child arrived
    /// before its parent) and the runner fails that change loudly rather than
    /// guessing.
    ///
    /// The default recognises only the two unambiguous sentinels shared across
    /// the shipped backends: the generic `root` alias and the local-filesystem
    /// root `/`. A backend with additional root containers overrides this to
    /// name them explicitly — for example the Google Drive backend recognises
    /// its four `__`-prefixed virtual views. The default deliberately does not
    /// treat every `__`-prefixed id as a root: a backend whose genuine content
    /// ids happen to begin with `__` would otherwise be misclassified and
    /// mis-pathed directly under its mount prefix.
    fn is_root_native_id(&self, native_id: &str) -> bool {
        native_id == "root" || native_id == "/"
    }

    /// The native id of this backend's primary root container — the single
    /// directory whose immediate children are the backend's top-level entries.
    ///
    /// The sync runner uses this when cold-starting the presenter: it lists the
    /// children of `ItemId::new(self.id(), self.root_native_id())` to hydrate the
    /// mount's top level, and stamps the same id onto the synthetic mount-point
    /// directory it injects under the neutral root. Using the backend's declared
    /// root id keeps hydration free of any `{backend}:root` literal or
    /// most-common-parent heuristic.
    ///
    /// The default is the conventional `root` sentinel, which the cloud backends
    /// and the in-memory scripted backend parent their top-level entries to. A
    /// backend whose root container has a different id (the local-filesystem
    /// backend roots at `/`) overrides this. The returned id must satisfy
    /// [`Backend::is_root_native_id`].
    fn root_native_id(&self) -> &'static str {
        "root"
    }

    /// Recommended poll interval for this backend. Returns `None` if the
    /// backend doesn't support polling (use fixed interval from config).
    async fn poll_interval(&self) -> Option<Duration>;

    /// Inject the management-plane dispatch port the daemon's engine implements.
    ///
    /// A backend that runs its own peer-to-peer transport (the P2P backend)
    /// receives inbound `ManageRequest` frames from remote managers; it needs a
    /// handle to the engine's [`ManageDispatch`] so an authorised remote command
    /// runs through the same authorise → audit → execute core the local CLI
    /// drives. The daemon calls this once, after constructing the engine, before
    /// the backend begins accepting connections.
    ///
    /// The default is a no-op: backends with no transport of their own (cloud
    /// and local-filesystem backends) never serve management requests, so they
    /// have nothing to wire. Overriding backends take `&self` and store the port
    /// behind their own interior mutability so the already-running listener and
    /// session loops observe it.
    #[cfg(feature = "p2p")]
    async fn set_manage_dispatch(&self, dispatch: Arc<dyn ManageDispatch>) {
        let _ = dispatch;
    }

    /// Give a backend that runs its own peer transport the node's capability
    /// registry, so a peer can call any registered capability over the
    /// `capabilities` domain with its mutual-TLS device id as the caller.
    ///
    /// Wired at the same point, and with the same lifetime, as
    /// [`Self::set_manage_dispatch`]; the default is a no-op for backends with
    /// no peer transport.
    #[cfg(feature = "p2p")]
    async fn set_capability_service(&self, service: Arc<dyn CapabilityService>) {
        let _ = service;
    }

    /// Stop every background task this backend started and wait until all of
    /// them have ended, releasing the files and connections they hold.
    ///
    /// The engine calls this when it removes the backend and when the daemon
    /// shuts down, so a backend reopened on the same files at once, or a data
    /// directory deleted afterwards, finds nothing still open. The backend is
    /// not used after it returns. A backend with no background tasks keeps
    /// this default, which does nothing.
    async fn close(&self) -> anyhow::Result<()> {
        Ok(())
    }

    /// Inject the data-plane authority port the daemon's engine implements.
    ///
    /// A backend that runs its own peer-to-peer transport (the P2P backend)
    /// gates serving its index and blocks to a peer, and accepting a peer's
    /// index and blocks, on the engine's [`DataAuthority`] decision for that
    /// (peer, folder) pair. The daemon calls this once, after constructing the
    /// engine, before the backend begins serving sync frames.
    ///
    /// The default is a no-op: backends with no transport of their own never
    /// serve sync frames, so they have nothing to gate. The P2P backend
    /// overrides this and stores the port behind interior mutability so the
    /// already-running session loops observe it. A P2P backend that a node
    /// opens shares nothing until this is called.
    #[cfg(feature = "p2p")]
    async fn set_data_authority(&self, authority: Arc<dyn DataAuthority>) {
        let _ = authority;
    }
}

/// A backend paired with the VFS mount path it is configured to mount at.
///
/// The [`Engine`](crate::engine::Engine) consumes a list of these to build the
/// VFS tree: each backend mounts at its `mount` path under the neutral virtual
/// root, defaulting to the backend's [`id`](Backend::id) when `mount` is `None`.
/// A backend whose `mount` is `Some("/")` mounts at the empty prefix — the
/// at-root case that preserves the single-backend path shape.
#[derive(Clone)]
pub struct MountedBackend {
    /// The configured mount path, or `None` to default to the backend id.
    ///
    /// The literal `"/"` is interpreted as "mount at the neutral root" (the
    /// empty prefix), not as a child directory named `/`.
    pub mount: Option<String>,
    /// The backend type the configuration names (`p2p`, `composite`, `local`,
    /// ...), recorded in the `backends` table so the HTTP API can tell which
    /// folder id serves the mount.
    pub backend_type: String,
    /// The backend to mount.
    pub backend: Arc<dyn Backend>,
}

impl MountedBackend {
    /// Pair a backend of type `backend_type` with its configured mount path.
    #[must_use]
    pub fn new(
        mount: Option<String>,
        backend_type: impl Into<String>,
        backend: Arc<dyn Backend>,
    ) -> Self {
        Self {
            mount,
            backend_type: backend_type.into(),
            backend,
        }
    }

    /// Pair a backend of type `backend_type` with no explicit mount,
    /// defaulting to the backend id.
    #[must_use]
    pub fn at_default(backend_type: impl Into<String>, backend: Arc<dyn Backend>) -> Self {
        Self::new(None, backend_type, backend)
    }

    /// Resolve the configured mount to a concrete VFS prefix.
    ///
    /// Returns the empty path when the backend mounts at the neutral root
    /// (an explicit `"/"`), otherwise the configured mount or — when no mount
    /// is configured — the backend id. The returned [`PathBuf`](std::path::PathBuf) is the prefix
    /// the backend binds to in the VFS tree.
    #[must_use]
    pub fn resolve_prefix(&self) -> std::path::PathBuf {
        self.mount.as_deref().map_or_else(
            || std::path::PathBuf::from(self.backend.id()),
            mount_prefix_from_str,
        )
    }
}

/// Map an explicit mount-path string to the VFS prefix it binds to.
///
/// The literal `"/"` maps to the empty prefix — the neutral root, the at-root
/// case that preserves the single-backend path shape.
///
/// Any other value has leading slashes stripped so that `"/work"` and `"work"`
/// both map to `PathBuf::from("work")`. This normalisation means the config
/// author can write either form without accidentally producing an absolute
/// `PathBuf` that would be treated as a filesystem-rooted path rather than a
/// VFS-relative prefix.
///
/// Shared by [`MountedBackend::resolve_prefix`] and the runtime
/// backend-removal path so the mapping cannot diverge between mounting and
/// unmounting.
#[must_use]
pub fn mount_prefix_from_str(mount: &str) -> std::path::PathBuf {
    // Strip all leading slashes; `"/"` and `"//"` both become the empty prefix.
    let stripped = mount.trim_start_matches('/');
    if stripped.is_empty() {
        // Either the input was `"/"` (or all slashes) → at-root / empty prefix.
        std::path::PathBuf::new()
    } else {
        std::path::PathBuf::from(stripped)
    }
}

impl std::fmt::Debug for MountedBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MountedBackend")
            .field("mount", &self.mount)
            .field("backend_type", &self.backend_type)
            .field("backend_id", &self.backend.id())
            .finish()
    }
}

/// A null backend used for P2P-only folders with no cloud storage.
#[derive(Debug)]
pub struct NullBackend {
    id: String,
}

impl NullBackend {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

#[async_trait]
impl Backend for NullBackend {
    fn id(&self) -> &str {
        &self.id
    }

    fn display_name(&self) -> &'static str {
        "P2P Only"
    }

    async fn quota(&self) -> anyhow::Result<Option<Quota>> {
        Ok(None)
    }

    async fn changes(&self, _cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
        Ok((vec![], Cursor("null".to_string())))
    }

    async fn metadata(&self, _path: &Path) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend has no files")
    }

    async fn download(&self, _file: &FileEntry) -> anyhow::Result<Vec<u8>> {
        anyhow::bail!("null backend has no files")
    }

    async fn upload(
        &self,
        _path: &Path,
        _data: &[u8],
        _parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend cannot upload")
    }

    async fn update(&self, _file_id: &FileId, _data: &[u8]) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend cannot update")
    }

    async fn create_dir(&self, _path: &Path) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend cannot create directories")
    }

    async fn create_dir_with_parent(
        &self,
        _name: &str,
        _parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend cannot create directories")
    }

    async fn delete(&self, _file: &FileEntry) -> anyhow::Result<()> {
        anyhow::bail!("null backend cannot delete")
    }

    async fn move_entry(&self, _src: &Path, _dst: &Path) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend cannot move")
    }

    async fn move_by_id(
        &self,
        _src_id: &FileId,
        _dst_parent_id: &FileId,
        _new_name: &str,
    ) -> anyhow::Result<FileEntry> {
        anyhow::bail!("null backend cannot move")
    }

    async fn poll_interval(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ItemId;
    /// Backend whose `download` returns a fixed buffer; every other method
    /// is unused. Exercises the default `read_range` (download-and-slice).
    #[derive(Debug)]
    struct FixedBackend {
        content: Vec<u8>,
    }

    #[async_trait]
    impl Backend for FixedBackend {
        fn id(&self) -> &'static str {
            "fixed"
        }
        fn display_name(&self) -> &'static str {
            "Fixed"
        }
        async fn quota(&self) -> anyhow::Result<Option<Quota>> {
            Ok(None)
        }
        async fn changes(&self, _cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
            Ok((vec![], Cursor("fixed".to_string())))
        }
        async fn metadata(&self, _path: &Path) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn download(&self, _file: &FileEntry) -> anyhow::Result<Vec<u8>> {
            Ok(self.content.clone())
        }
        async fn upload(
            &self,
            _path: &Path,
            _data: &[u8],
            _parent_id: &FileId,
        ) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn update(&self, _file_id: &FileId, _data: &[u8]) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn create_dir(&self, _path: &Path) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn delete(&self, _file: &FileEntry) -> anyhow::Result<()> {
            anyhow::bail!("unused")
        }
        async fn move_entry(&self, _src: &Path, _dst: &Path) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn move_by_id(
            &self,
            _src_id: &FileId,
            _dst_parent_id: &FileId,
            _new_name: &str,
        ) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn poll_interval(&self) -> Option<Duration> {
            None
        }
    }

    fn entry() -> FileEntry {
        FileEntry {
            id: ItemId::new("fixed", "f"),
            parent_id: ItemId::new("fixed", "root"),
            name: "f.bin".to_string(),
            path: "f.bin".to_string(),
            is_dir: false,
            size: Some(11),
            mod_time: None,
            mime_type: None,
            hash: None,
        }
    }

    #[tokio::test]
    async fn default_read_range_slices_the_downloaded_buffer() {
        let backend = FixedBackend {
            content: b"hello world".to_vec(),
        };
        let e = entry();

        // Mid-range read.
        assert_eq!(backend.read_range(&e, 6, 5).await.unwrap(), b"world");
        // Whole file when length covers it.
        assert_eq!(backend.read_range(&e, 0, 11).await.unwrap(), b"hello world");
        // Length past EOF clamps to what's available.
        assert_eq!(backend.read_range(&e, 6, 999).await.unwrap(), b"world");
    }

    #[tokio::test]
    async fn default_read_range_empty_at_or_past_eof() {
        let backend = FixedBackend {
            content: b"hello world".to_vec(),
        };
        let e = entry();
        // Offset exactly at EOF -> empty.
        assert!(backend.read_range(&e, 11, 10).await.unwrap().is_empty());
        // Offset past EOF -> empty (no panic).
        assert!(backend.read_range(&e, 1000, 10).await.unwrap().is_empty());
        // Zero length -> empty.
        assert!(backend.read_range(&e, 0, 0).await.unwrap().is_empty());
    }

    #[test]
    fn default_is_root_native_id_recognises_only_root_and_slash() {
        let backend = FixedBackend { content: vec![] };
        assert!(backend.is_root_native_id("root"));
        assert!(backend.is_root_native_id("/"));
        // The default no longer treats every "__"-prefixed id as a root, so a
        // backend whose genuine content ids begin with "__" is not misclassified
        // and mis-pathed directly under its mount prefix.
        assert!(!backend.is_root_native_id("__mydrive"));
        assert!(!backend.is_root_native_id("__user_file"));
        assert!(!backend.is_root_native_id("abc123"));
    }

    // --- mount_prefix_from_str tests ----------------------------------------

    #[test]
    fn mount_prefix_slash_yields_empty_prefix() {
        assert_eq!(
            mount_prefix_from_str("/"),
            std::path::PathBuf::new(),
            r#""/" must map to the empty prefix (at-root backend)"#
        );
    }

    #[test]
    fn mount_prefix_bare_name_yields_relative_path() {
        assert_eq!(
            mount_prefix_from_str("work"),
            std::path::PathBuf::from("work"),
        );
    }

    #[test]
    fn mount_prefix_leading_slash_stripped_to_match_bare_form() {
        // A leading slash must be stripped so "/work" and "work" both produce
        // the same VFS prefix — preventing an absolute PathBuf that would be
        // treated as a filesystem root rather than a VFS-relative mount point.
        assert_eq!(
            mount_prefix_from_str("/work"),
            mount_prefix_from_str("work"),
            r#""/work" and "work" must map to the same prefix"#
        );
        assert_eq!(
            mount_prefix_from_str("/work"),
            std::path::PathBuf::from("work"),
        );
    }

    #[test]
    fn mount_prefix_nested_path_leading_slash_stripped() {
        assert_eq!(
            mount_prefix_from_str("/work/projects"),
            mount_prefix_from_str("work/projects"),
        );
        assert_eq!(
            mount_prefix_from_str("/work/projects"),
            std::path::PathBuf::from("work/projects"),
        );
    }

    #[test]
    fn mount_prefix_multiple_leading_slashes_all_stripped() {
        // Any number of leading slashes reduces to the same prefix.
        assert_eq!(
            mount_prefix_from_str("//work"),
            std::path::PathBuf::from("work"),
        );
    }

    #[test]
    fn mount_prefix_multiple_slashes_at_root_yield_empty() {
        // Multiple slashes with no subsequent name → at-root / empty prefix.
        assert_eq!(mount_prefix_from_str("//"), std::path::PathBuf::new(),);
    }
}
