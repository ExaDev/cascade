#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! Local filesystem backend for Cascade.
//!
//! Adopts an existing local directory and presents it as a `Backend`.
//! Change detection uses a sidecar manifest (`.cascade-cache/manifest.jsonl`)
//! that records each file's mtime, size, and SHA-256 hash.

mod commit;
pub mod manifest;
pub mod preset;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use cascade_engine::backend::{Backend, BackendError};
use cascade_engine::backend::{entry_path_of_native_id, native_id_of_path};
use cascade_engine::commit::{Commit, Committed, ContentVersion, Fence};
use cascade_engine::digest::ContentDigest;
use cascade_engine::types::{Change, Cursor, FileEntry, FileId, ItemId, Quota};
use commit::{CommitLock, content_digest, content_version};
use manifest::{FileState, Manifest, WalkFilter, walk_tree};
use preset::Preset;
use tokio::sync::RwLock;

/// Operating mode for the local backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalMode {
    /// Mirror mode: all local changes are tracked and can be synced to cloud.
    Mirror,
    /// Upload-only mode: changes are detected but write operations from cloud
    /// are not applied to the local filesystem.
    UploadOnly,
}

/// Configuration for creating a local backend.
#[derive(Debug)]
pub struct LocalConfig {
    /// Unique backend identifier (e.g. "local-photos").
    pub id: String,
    /// Display name shown in mount points.
    pub display_name: String,
    /// Root directory to adopt.
    pub root_path: PathBuf,
    /// Operating mode.
    pub mode: LocalMode,
}

/// Create a local backend from a TOML config value.
///
/// Expected config keys:
/// - `root_path` — the directory to adopt (required)
/// - `mode` — "mirror" or "upload-only" (default: "mirror")
/// - `exclude`: array of preset names (`"secrets"`, `"regenerable"`, `"vcs"`, `"agent-state"`, `"trash"`, `"obsidian-device-state"`; see [`preset::Preset`]) whose files and directories are never indexed (default: none)
/// - `id` — backend identifier (default: "local")
/// - `display_name` — display name (default: "Local Files (\<basename\>)")
pub fn create_backend(config: &toml::Value) -> anyhow::Result<Box<dyn Backend>> {
    let root_path = config
        .get("root_path")
        .and_then(|v| v.as_str())
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("local backend requires 'root_path' config"))?;

    if !root_path.exists() {
        anyhow::bail!("root_path does not exist: {}", root_path.display());
    }

    let mode = match config
        .get("mode")
        .and_then(|v| v.as_str())
        .unwrap_or("mirror")
    {
        "mirror" => LocalMode::Mirror,
        "upload-only" => LocalMode::UploadOnly,
        other => anyhow::bail!("unknown local backend mode: {other}"),
    };

    let id = config
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("local")
        .to_string();

    let display_name = config
        .get("display_name")
        .and_then(|v| v.as_str())
        .map_or_else(
            || {
                format!(
                    "Local Files ({})",
                    root_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown")
                )
            },
            String::from,
        );

    let presets = match config.get("exclude") {
        None => Vec::new(),
        Some(value) => value
            .as_array()
            .ok_or_else(|| {
                anyhow::anyhow!("local backend 'exclude' must be an array of preset names")
            })?
            .iter()
            .map(|name| {
                name.as_str()
                    .ok_or_else(|| anyhow::anyhow!("local backend 'exclude' must hold strings"))
                    .and_then(Preset::from_name)
            })
            .collect::<anyhow::Result<Vec<_>>>()?,
    };

    let manifest_path = root_path.join(".cascade-cache").join("manifest.jsonl");

    Ok(Box::new(LocalBackend {
        id,
        display_name,
        root: root_path,
        manifest_path,
        mode,
        presets,
        manifest: Arc::new(RwLock::new(Manifest::default())),
    }))
}

/// Local filesystem backend.
#[derive(Debug)]
pub struct LocalBackend {
    id: String,
    display_name: String,
    root: PathBuf,
    manifest_path: PathBuf,
    mode: LocalMode,
    presets: Vec<Preset>,
    manifest: Arc<RwLock<Manifest>>,
}

impl LocalBackend {
    /// Ensure the manifest is loaded from disk. If this is the first call,
    /// or the manifest file exists but hasn't been loaded, reads it.
    async fn ensure_manifest_loaded(&self) -> anyhow::Result<()> {
        let mut manifest = self.manifest.write().await;
        // Reload from disk each time to pick up external changes.
        *manifest = Manifest::load(&self.manifest_path).await?;
        Ok(())
    }

    /// Apply `edit` to the manifest as it stands on disk and save it, so a write by this instance never drops the entries another instance, or this one before a restart, recorded.
    async fn edit_manifest(&self, edit: impl FnOnce(&mut Manifest)) -> anyhow::Result<()> {
        let mut manifest = self.manifest.write().await;
        *manifest = Manifest::load(&self.manifest_path).await?;
        edit(&mut manifest);
        manifest.save(&self.manifest_path).await
    }

    /// Persist the current manifest to disk.
    async fn save_manifest(&self) -> anyhow::Result<()> {
        let manifest = self.manifest.read().await;
        manifest.save(&self.manifest_path).await
    }

    /// Resolve a VFS-relative path to a sandboxed absolute path under the
    /// backend root, returning the absolute path and its normalised
    /// VFS-relative form.
    ///
    /// VFS paths are forward-slash rooted on every OS; the leading separator is
    /// stripped and the remainder joined under the root. `.` segments fold away
    /// and `..` segments climb, but the instant a `..` would rise above the
    /// root the path is rejected, so a value like
    /// `/notes/../../../etc/passwd` fails loudly instead of being resolved by
    /// the OS to a path outside the backend's sandbox. An embedded absolute
    /// segment (a `RootDir` or Windows `Prefix` component) is rejected too.
    fn resolve_under_root(&self, relative: &Path) -> anyhow::Result<(PathBuf, String)> {
        use std::path::Component;

        let nested = relative.strip_prefix("/").unwrap_or(relative);

        // Walk the relative components under the root, mirroring them into a
        // normalised relative string. `components` and `abs` stay in lockstep:
        // a `..` with a component to pop climbs within the sandbox; a `..` with
        // nothing to pop would escape the root and is refused.
        let mut abs = self.root.clone();
        let mut components: Vec<String> = Vec::new();
        for component in nested.components() {
            match component {
                Component::Normal(name) => {
                    abs.push(name);
                    if let Some(name) = name.to_str() {
                        components.push(name.to_owned());
                    }
                }
                Component::CurDir => {}
                Component::ParentDir => {
                    if components.pop().is_some() {
                        abs.pop();
                    } else {
                        anyhow::bail!(
                            "path '{}' escapes the local backend root",
                            relative.display()
                        );
                    }
                }
                Component::RootDir | Component::Prefix(_) => {
                    anyhow::bail!(
                        "path '{}' escapes the local backend root",
                        relative.display()
                    );
                }
            }
        }
        Ok((abs, components.join("/")))
    }

    /// Record the file just written at `abs` (VFS-relative `relative`) with
    /// content `data` in the manifest, and return its state.
    async fn record_written(
        &self,
        abs: &Path,
        relative: String,
        hash: String,
    ) -> anyhow::Result<FileState> {
        let metadata = tokio::fs::metadata(abs).await?;
        let modified = metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();

        let state = FileState {
            path: relative,
            mtime_secs: i64::try_from(modified.as_secs()).unwrap_or(i64::MAX),
            mtime_nanos: modified.subsec_nanos(),
            size: metadata.len(),
            hash,
        };

        self.edit_manifest(|manifest| manifest.update(std::slice::from_ref(&state)))
            .await?;
        Ok(state)
    }

    /// Convert a `FileState` into a `FileEntry`.
    fn state_to_entry(&self, state: &FileState, is_dir: bool) -> FileEntry {
        let path = Path::new(&state.path);
        let parent_relative = path.parent().unwrap_or_else(|| Path::new(""));
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let id = ItemId::new(&self.id, native_id_of_path(&state.path));
        let parent_id = if parent_relative.as_os_str().is_empty() {
            ItemId::new(&self.id, "/")
        } else {
            ItemId::new(
                &self.id,
                native_id_of_path(parent_relative.to_string_lossy().as_ref()),
            )
        };

        let mut entry = if is_dir {
            FileEntry::dir(id, parent_id, name)
        } else {
            FileEntry::file(id, parent_id, name)
                .with_size(Some(state.size))
                .with_hash(Some(state.hash.clone()))
        };

        entry.mod_time = Some(
            chrono::DateTime::from_timestamp(state.mtime_secs, state.mtime_nanos)
                .unwrap_or(chrono::DateTime::UNIX_EPOCH),
        );

        entry
    }

    /// Build a `FileEntry` for a directory at the given relative path.
    fn dir_entry(&self, relative_path: &str) -> FileEntry {
        let path = Path::new(relative_path);
        let parent_relative = path.parent().unwrap_or_else(|| Path::new(""));
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let id = ItemId::new(&self.id, native_id_of_path(relative_path));
        let parent_id = if parent_relative.as_os_str().is_empty() {
            ItemId::new(&self.id, "/")
        } else {
            ItemId::new(
                &self.id,
                native_id_of_path(parent_relative.to_string_lossy().as_ref()),
            )
        };

        FileEntry::dir(id, parent_id, name)
    }
}

#[async_trait]
impl Backend for LocalBackend {
    fn id(&self) -> &str {
        &self.id
    }

    fn display_name(&self) -> &str {
        &self.display_name
    }

    /// The local backend roots its tree at the filesystem root marker `/`, so
    /// its top-level entries parent to `ItemId::new(self.id(), "/")` rather than
    /// the conventional `root` sentinel.
    fn root_native_id(&self) -> &'static str {
        "/"
    }

    async fn quota(&self) -> anyhow::Result<Option<Quota>> {
        // Report local disk usage for the root path.
        let available = fs2::available_space(&self.root)?;
        let total = fs2::total_space(&self.root)?;

        // Calculate used space by summing all files in the tree.
        let mut used: u64 = 0;
        let mut filter = WalkFilter::new(&self.root, &self.presets);
        for entry in walkdir::WalkDir::new(&self.root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| !filter.skips(e.path(), e.file_type().is_dir()))
        {
            let entry = entry?;
            if entry.file_type().is_file() {
                used += entry.metadata()?.len();
            }
        }

        Ok(Some(Quota {
            total: Some(total),
            used: Some(used),
            available: Some(available),
        }))
    }

    async fn changes(&self, _cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
        self.ensure_manifest_loaded().await?;

        let current_states = walk_tree(&self.root, &self.presets).await?;

        let manifest = self.manifest.read().await;
        let diff = manifest.diff(&current_states);
        drop(manifest);

        let mut changes = Vec::new();

        for state in &diff.created {
            changes.push(Change::Created(self.state_to_entry(state, false)));
        }

        for (old, new) in &diff.modified {
            changes.push(Change::Updated {
                old: self.state_to_entry(old, false),
                new: self.state_to_entry(new, false),
            });
        }

        for state in &diff.deleted {
            changes.push(Change::Deleted(self.state_to_entry(state, false)));
        }

        // Update manifest with current state.
        let mut manifest = self.manifest.write().await;
        // Add created and modified.
        for state in &diff.created {
            manifest.update(std::slice::from_ref(state));
        }
        for (_, new) in &diff.modified {
            manifest.update(std::slice::from_ref(new));
        }
        // Remove deleted.
        let deleted_paths: Vec<&str> = diff.deleted.iter().map(|s| s.path.as_str()).collect();
        manifest.remove(&deleted_paths);
        drop(manifest);

        self.save_manifest().await?;

        // Use a timestamp-based cursor.
        let new_cursor = Cursor(format!("{}", chrono::Utc::now().timestamp()));
        Ok((changes, new_cursor))
    }

    /// List the immediate children of a directory by its native id.
    ///
    /// The local backend serves the live filesystem — no manifest or sync cursor
    /// is consulted — so on-demand presenters (and the mobile FFI node, which
    /// drives listing directly without a sync runner) see current disk state.
    /// `native_id` is a root-relative path (`"/"` for the backend root); it is
    /// resolved under `self.root` the same way [`metadata`](Self::metadata) does.
    async fn list_children(&self, native_id: &str) -> anyhow::Result<Vec<FileEntry>> {
        let dir = self.resolve_under_root(Path::new(native_id))?.0;
        let mut entries = Vec::new();
        let mut reader = tokio::fs::read_dir(&dir).await?;
        let mut filter = WalkFilter::new(&self.root, &self.presets);
        while let Some(child) = reader.next_entry().await? {
            let child_path = child.path();
            if filter.skips(&child_path, child.file_type().await?.is_dir()) {
                continue;
            }
            let relative = child_path
                .strip_prefix(&self.root)
                .unwrap_or(&child_path)
                .to_string_lossy()
                .to_string();
            let metadata = child.metadata().await?;
            if metadata.is_dir() {
                entries.push(self.dir_entry(&relative));
            } else if metadata.is_file() {
                let modified = metadata
                    .modified()?
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default();
                let state = FileState {
                    path: relative,
                    mtime_secs: i64::try_from(modified.as_secs()).unwrap_or(i64::MAX),
                    mtime_nanos: modified.subsec_nanos(),
                    size: metadata.len(),
                    hash: manifest::hash_file(&child_path).await?,
                };
                entries.push(self.state_to_entry(&state, false));
            }
        }
        Ok(entries)
    }

    async fn list_names(&self, native_id: &str) -> anyhow::Result<Vec<String>> {
        let dir = self.resolve_under_root(Path::new(native_id))?.0;
        let mut names = Vec::new();
        let mut reader = tokio::fs::read_dir(&dir).await?;
        let mut filter = WalkFilter::new(&self.root, &self.presets);
        while let Some(child) = reader.next_entry().await? {
            let kind = child.file_type().await?;
            if !filter.skips(&child.path(), kind.is_dir()) && (kind.is_dir() || kind.is_file()) {
                names.push(child.file_name().to_string_lossy().into_owned());
            }
        }
        Ok(names)
    }

    async fn metadata(&self, path: &Path) -> anyhow::Result<FileEntry> {
        let (abs, relative) = self.resolve_under_root(path)?;
        if !abs.exists() {
            return Err(BackendError::NotFound(path.display().to_string()).into());
        }

        let metadata = tokio::fs::metadata(&abs).await?;

        if metadata.is_dir() {
            return Ok(self.dir_entry(&relative));
        }

        let modified = metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let mtime_secs = i64::try_from(modified.as_secs()).unwrap_or(i64::MAX);
        let mtime_nanos = modified.subsec_nanos();
        let size = metadata.len();
        let hash = manifest::hash_file(&abs).await?;

        let state = FileState {
            path: relative,
            mtime_secs,
            mtime_nanos,
            size,
            hash,
        };

        Ok(self.state_to_entry(&state, false))
    }

    async fn download(&self, file: &FileEntry) -> anyhow::Result<Vec<u8>> {
        let relative = entry_path_of_native_id(file.id.native_id());
        let abs = self.root.join(relative);

        if !abs.exists() {
            anyhow::bail!("file not found: {}", abs.display());
        }

        let data = tokio::fs::read(&abs).await?;

        tracing::debug!(file = %file.id, size = data.len(), "downloaded from local");
        Ok(data)
    }

    async fn read_range(
        &self,
        file: &FileEntry,
        offset: u64,
        length: u32,
    ) -> anyhow::Result<Vec<u8>> {
        let relative = entry_path_of_native_id(file.id.native_id());
        let abs = self.root.join(relative);

        if !abs.exists() {
            anyhow::bail!("file not found: {}", abs.display());
        }

        // A zero-length request never touches the file.
        if length == 0 {
            return Ok(Vec::new());
        }

        let mut handle = tokio::fs::File::open(&abs).await?;
        // Seek past EOF is permitted; the subsequent read simply yields no
        // bytes, which matches the "empty at or past EOF" contract.
        tokio::io::AsyncSeekExt::seek(&mut handle, std::io::SeekFrom::Start(offset)).await?;

        let cap = usize::try_from(length).unwrap_or(usize::MAX);
        let mut buf = Vec::with_capacity(cap);
        let mut limited = tokio::io::AsyncReadExt::take(handle, u64::from(length));
        tokio::io::AsyncReadExt::read_to_end(&mut limited, &mut buf).await?;

        tracing::debug!(
            file = %file.id,
            offset,
            length,
            read = buf.len(),
            "range read from local"
        );
        Ok(buf)
    }

    async fn upload(
        &self,
        path: &Path,
        data: &[u8],
        _parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        if self.mode == LocalMode::UploadOnly {
            anyhow::bail!("local backend is in upload-only mode");
        }

        let (abs, relative) = self.resolve_under_root(path)?;

        // Ensure parent directory exists.
        if let Some(parent) = abs.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        write_atomic(&abs, data).await?;

        tracing::debug!(path = %relative, size = data.len(), "uploaded to local");

        let state = self.record_written(&abs, relative, sha256_of(data)).await?;
        Ok(self.state_to_entry(&state, false))
    }

    async fn commit(&self, commit: &Commit<'_>) -> anyhow::Result<Committed> {
        if self.mode == LocalMode::UploadOnly {
            anyhow::bail!("local backend is in upload-only mode");
        }
        let (abs, relative) = self.resolve_under_root(commit.path)?;
        if let Some(fence) = &commit.fence {
            fence.check_covers(Path::new(&relative))?;
        }
        let staged = commit::stage(&self.root, commit.content).await?;
        let hash = staged.sha256().to_owned();
        let (root, target, name, precondition, fence) = (
            self.root.clone(),
            abs.clone(),
            relative.clone(),
            commit.precondition.clone(),
            commit.fence.clone(),
        );
        let version = tokio::task::spawn_blocking(move || {
            let lock = CommitLock::acquire(&root)?;
            if let Some(fence) = &fence {
                lock.admit_fence(fence)?;
            }
            staged.place(&lock, &target, &name, &precondition)?;
            content_version(&target)?
                .ok_or_else(|| anyhow::anyhow!("{name} vanished as it was committed"))
        })
        .await??;
        let state = self.record_written(&abs, relative, hash).await?;
        Ok(Committed {
            entry: self.state_to_entry(&state, false),
            version,
        })
    }

    async fn committed_version(&self, path: &Path) -> anyhow::Result<Option<ContentVersion>> {
        let (abs, _) = self.resolve_under_root(path)?;
        tokio::task::spawn_blocking(move || content_version(&abs)).await?
    }

    async fn content_digest(&self, path: &Path) -> anyhow::Result<Option<ContentDigest>> {
        let (abs, _) = self.resolve_under_root(path)?;
        tokio::task::spawn_blocking(move || content_digest(&abs)).await?
    }

    fn path_of_native_id(&self, native_id: &str) -> Option<PathBuf> {
        Some(PathBuf::from(
            entry_path_of_native_id(native_id).trim_start_matches('/'),
        ))
    }

    /// Checked and removed under the root's commit lock, as a commit is.
    async fn delete_if_version(
        &self,
        path: &Path,
        expected: &ContentVersion,
    ) -> anyhow::Result<()> {
        if self.mode == LocalMode::UploadOnly {
            anyhow::bail!("local backend is in upload-only mode");
        }
        let (abs, relative) = self.resolve_under_root(path)?;
        let (root, target, name, expected) =
            (self.root.clone(), abs, relative.clone(), expected.clone());
        tokio::task::spawn_blocking(move || {
            // Held until the removal returns, as a commit holds it until its rename.
            let _lock = CommitLock::acquire(&root)?;
            commit::remove_if_version(&target, &name, &expected)
        })
        .await??;
        self.edit_manifest(|manifest| manifest.remove(&[relative.as_str()]))
            .await
    }

    async fn advance_fence(&self, fence: &Fence) -> anyhow::Result<()> {
        let (root, fence) = (self.root.clone(), fence.clone());
        tokio::task::spawn_blocking(move || CommitLock::acquire(&root)?.admit_fence(&fence)).await?
    }

    async fn update(&self, file_id: &FileId, data: &[u8]) -> anyhow::Result<FileEntry> {
        let relative = entry_path_of_native_id(file_id.native_id());
        let full_path = self.root.join(relative);

        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        write_atomic(&full_path, data).await?;

        let size = u64::try_from(data.len()).unwrap_or(u64::MAX);
        let metadata = tokio::fs::metadata(&full_path).await?;
        let modified = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|d| {
                chrono::DateTime::from_timestamp(i64::try_from(d.as_secs()).unwrap_or(0), 0)
            });

        let name = full_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let parent_relative = Path::new(&relative)
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or("")
            .to_string();
        let parent_id = ItemId::new(&self.id, native_id_of_path(&parent_relative));

        Ok(FileEntry {
            id: ItemId::new(&self.id, native_id_of_path(relative)),
            parent_id,
            // Path defaults to name at this phase; later phases thread the
            // mount-prefixed VFS path through the local backend entry.
            path: name.clone(),
            name,
            is_dir: false,
            size: Some(size),
            mod_time: modified,
            mime_type: None,
            hash: None,
        })
    }

    async fn create_dir(&self, path: &Path) -> anyhow::Result<FileEntry> {
        if self.mode == LocalMode::UploadOnly {
            anyhow::bail!("local backend is in upload-only mode");
        }

        let (abs, relative) = self.resolve_under_root(path)?;

        tokio::fs::create_dir_all(&abs).await?;

        tracing::debug!(path = %relative, "created directory");

        Ok(self.dir_entry(&relative))
    }

    async fn delete(&self, file: &FileEntry) -> anyhow::Result<()> {
        if self.mode == LocalMode::UploadOnly {
            anyhow::bail!("local backend is in upload-only mode");
        }

        let relative = entry_path_of_native_id(file.id.native_id());
        let abs = self.root.join(relative);

        if abs.is_dir() {
            // Non-recursive: `remove_dir` errors on a non-empty directory rather
            // than recursively destroying its contents. A recursive delete here
            // is silent data loss for callers (e.g. an NFS RMDIR), which must see
            // a not-empty refusal — RFC 1813 §3.3.13 NFS3ERR_NOTEMPTY — not a
            // wiped subtree. The not-empty case is tagged `Conflict` so presenters
            // can map it to the protocol's not-empty status.
            tokio::fs::remove_dir(&abs).await.map_err(|err| {
                if err.kind() == std::io::ErrorKind::DirectoryNotEmpty {
                    anyhow::Error::from(BackendError::Conflict(format!(
                        "directory not empty: {}",
                        abs.display()
                    )))
                } else {
                    anyhow::Error::from(err)
                }
            })?;
        } else {
            tokio::fs::remove_file(&abs).await?;
        }

        self.edit_manifest(|manifest| manifest.remove(&[relative]))
            .await?;

        tracing::debug!(file = %file.id, "deleted");
        Ok(())
    }

    async fn move_entry(&self, src: &Path, dst: &Path) -> anyhow::Result<FileEntry> {
        if self.mode == LocalMode::UploadOnly {
            anyhow::bail!("local backend is in upload-only mode");
        }

        let (src_abs, src_relative) = self.resolve_under_root(src)?;
        let (dst_abs, dst_relative) = self.resolve_under_root(dst)?;

        if !src_abs.exists() {
            anyhow::bail!("source path not found: {}", src.display());
        }

        // Ensure destination parent exists.
        if let Some(parent) = dst_abs.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        tokio::fs::rename(&src_abs, &dst_abs).await?;

        // Compute state for the new path.
        let metadata = tokio::fs::metadata(&dst_abs).await?;
        let modified = metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let is_dir = metadata.is_dir();
        // Only files have a content hash; hashing a directory fails with EISDIR
        // (you cannot read a directory as a file), matching `metadata`/`create_dir`
        // which never hash directories.
        let hash = if is_dir {
            String::new()
        } else {
            manifest::hash_file(&dst_abs).await?
        };

        let new_state = FileState {
            path: dst_relative.clone(),
            mtime_secs: i64::try_from(modified.as_secs()).unwrap_or(i64::MAX),
            mtime_nanos: modified.subsec_nanos(),
            size: metadata.len(),
            hash,
        };
        self.edit_manifest(|manifest| {
            manifest.remove(&[&src_relative]);
            manifest.update(std::slice::from_ref(&new_state));
        })
        .await?;

        tracing::debug!(src = %src_relative, dst = %dst_relative, "moved");

        Ok(self.state_to_entry(&new_state, is_dir))
    }

    async fn poll_interval(&self) -> Option<Duration> {
        Some(Duration::from_secs(5))
    }
}

/// Counter that makes each temporary file name unique within the process.
static WRITE_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The hex SHA-256 of `data`, as the manifest records it.
fn sha256_of(data: &[u8]) -> String {
    hex::encode(<sha2::Sha256 as sha2::Digest>::digest(data))
}

/// Write `data` to `path` so that a reader, a crash or a full disk sees either the previous file
/// or the complete new one, never a truncated or partial file.
///
/// The content goes to a temporary file in the same directory (a `.cascade` prefix keeps it out
/// of the walk), is flushed to disk, takes the permission bits of the file it replaces and is
/// renamed over the destination. A symbolic link at `path` is replaced, not written through. On
/// failure the temporary file is removed and the destination is untouched.
///
/// # Errors
///
/// Returns the I/O error from creating, writing, flushing or renaming the temporary file.
async fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use tokio::io::AsyncWriteExt as _;

    let directory = path.parent().unwrap_or_else(|| Path::new("."));
    let sequence = WRITE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temporary = directory.join(format!(".cascade-write-{}-{sequence}", std::process::id()));
    let permissions = tokio::fs::symlink_metadata(path)
        .await
        .ok()
        .filter(std::fs::Metadata::is_file)
        .map(|metadata| metadata.permissions());

    let written = async {
        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .await?;
        file.write_all(data).await?;
        file.sync_all().await?;
        drop(file);
        if let Some(permissions) = permissions {
            tokio::fs::set_permissions(&temporary, permissions).await?;
        }
        tokio::fs::rename(&temporary, path).await
    }
    .await;

    if written.is_err()
        && let Err(error) = tokio::fs::remove_file(&temporary).await
        // The temporary file does not exist when it could not even be created.
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(path = %temporary.display(), %error, "could not remove a temporary file");
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use cascade_engine::commit::{CommitError, Precondition};
    use cascade_engine::content::Content;

    /// Build a TOML config table programmatically.
    fn make_config(root_path: &str, extra: &[(&str, &str)]) -> toml::Value {
        let mut table = toml::map::Map::new();
        table.insert(
            "root_path".to_string(),
            toml::Value::String(root_path.to_string()),
        );
        for (key, value) in extra {
            table.insert(key.to_string(), toml::Value::String(value.to_string()));
        }
        toml::Value::Table(table)
    }

    #[test]
    fn create_backend_from_config() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(
            dir.path().to_str().unwrap(),
            &[("mode", "mirror"), ("id", "local-test")],
        );
        let backend = create_backend(&config).unwrap();
        assert_eq!(backend.id(), "local-test");
    }

    #[test]
    fn create_backend_rejects_an_unknown_exclude_preset() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = make_config(dir.path().to_str().unwrap(), &[]);
        config.as_table_mut().unwrap().insert(
            "exclude".to_string(),
            toml::Value::Array(vec![toml::Value::String("everything".to_string())]),
        );
        let err = create_backend(&config).err().unwrap();
        assert!(err.to_string().contains("everything"));
    }

    #[tokio::test]
    async fn excluded_presets_hide_secrets_from_listings_and_changes() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join(".env"), b"KEY=value")
            .await
            .unwrap();
        tokio::fs::write(dir.path().join("main.rs"), b"fn main() {}")
            .await
            .unwrap();
        let mut config = make_config(dir.path().to_str().unwrap(), &[]);
        config.as_table_mut().unwrap().insert(
            "exclude".to_string(),
            toml::Value::Array(vec![toml::Value::String("secrets".to_string())]),
        );
        let backend = create_backend(&config).unwrap();

        let listed = backend.list_children("/").await.unwrap();
        let names: Vec<&str> = listed.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["main.rs"]);

        let (changes, _) = backend.changes(None).await.unwrap();
        assert_eq!(changes.len(), 1);
    }

    #[test]
    fn create_backend_requires_root_path() {
        let config = toml::Value::Table(toml::map::Map::new());
        let err = create_backend(&config).err().unwrap();
        assert!(err.to_string().contains("root_path"));
    }

    #[test]
    fn create_backend_rejects_nonexistent_root() {
        let config = make_config("/nonexistent/path/that/does/not/exist", &[]);
        let err = create_backend(&config).err().unwrap();
        assert!(err.to_string().contains("does not exist"));
    }

    #[test]
    fn create_backend_rejects_bad_mode() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[("mode", "invalid")]);
        let err = create_backend(&config).err().unwrap();
        assert!(err.to_string().contains("unknown"));
    }

    #[tokio::test]
    async fn an_entry_named_root_never_takes_the_root_id() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        let made = backend.create_dir(Path::new("root")).await.unwrap();
        assert!(
            !backend.is_root_native_id(made.id.native_id()),
            "{}",
            made.id.0
        );

        let nested = backend
            .upload(
                Path::new("root/a.txt"),
                b"nested",
                &FileId(made.id.0.clone()),
            )
            .await
            .unwrap();
        assert_eq!(nested.parent_id, made.id);
        assert_eq!(backend.download(&nested).await.unwrap(), b"nested");

        let top = backend
            .list_children(backend.root_native_id())
            .await
            .unwrap();
        assert_eq!(top[0].id, made.id);
        let inside = backend.list_children(made.id.native_id()).await.unwrap();
        assert_eq!(inside[0].parent_id, made.id);
    }

    #[tokio::test]
    async fn create_dir_rejects_path_that_escapes_root() {
        // A `..` that climbs above the root must be refused before it reaches
        // the filesystem, so the local backend cannot be used to write or read
        // outside its sandbox.
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        let err = backend
            .create_dir(Path::new("/../escape"))
            .await
            .expect_err("a path escaping the root must be rejected");
        assert!(err.to_string().contains("escapes"), "got: {err}");
        assert!(
            !dir.path().parent().unwrap().join("escape").exists(),
            "nothing must be created outside the root"
        );
    }

    #[tokio::test]
    async fn metadata_rejects_traversal_path() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        let err = backend
            .metadata(Path::new("/../../../etc/passwd"))
            .await
            .expect_err("a traversal path must be rejected");
        assert!(err.to_string().contains("escapes"), "got: {err}");
    }

    #[tokio::test]
    async fn non_escaping_parent_refs_fold_normally() {
        // A `..` that stays within the root is normalisation, not an escape:
        // `/a/../b` resolves to `/b`.
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        backend
            .create_dir(Path::new("/b"))
            .await
            .expect("create /b");
        backend
            .create_dir(Path::new("/a/../b"))
            .await
            .expect("/a/../b normalises to /b");
    }

    #[tokio::test]
    async fn move_entry_renames_a_directory() {
        // Renaming a directory must not fail: move_entry used to hash the
        // destination unconditionally, and hashing a directory fails with
        // EISDIR (you cannot read a directory as a file).
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        backend
            .create_dir(Path::new("/folder"))
            .await
            .expect("create /folder");
        backend
            .move_entry(Path::new("/folder"), Path::new("/renamed"))
            .await
            .expect("rename a directory");
        assert!(dir.path().join("renamed").is_dir(), "renamed dir exists");
        assert!(!dir.path().join("folder").exists(), "old dir is gone");
    }

    #[tokio::test]
    async fn poll_interval_is_5_seconds() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        assert_eq!(backend.poll_interval().await, Some(Duration::from_secs(5)));
    }

    /// A file whose content cannot be read shows that the names are found without it.
    #[cfg(unix)]
    #[tokio::test]
    async fn names_are_those_of_the_children_and_need_no_content() {
        use std::collections::BTreeSet;
        use std::os::unix::fs::{PermissionsExt, symlink};

        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("folder")).unwrap();
        let file = dir.path().join("file");
        std::fs::write(&file, b"content").unwrap();
        std::fs::write(dir.path().join(".cascade"), b"").unwrap();
        symlink("file", dir.path().join("link")).unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[]);
        let backend = create_backend(&config).unwrap();
        let children = backend.list_children("/").await.unwrap();
        let children: BTreeSet<String> = children.into_iter().map(|child| child.name).collect();
        assert!(children.contains("file"));

        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
        let names = backend.list_names("/").await.unwrap();
        assert_eq!(names.into_iter().collect::<BTreeSet<_>>(), children);
    }

    #[tokio::test]
    async fn metadata_returns_file_entry() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        assert_eq!(entry.name, "test.txt");
        assert!(!entry.is_dir);
        assert_eq!(entry.size, Some(11));
        assert!(entry.hash.is_some());
    }

    #[tokio::test]
    async fn metadata_for_directory() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::create_dir(dir.path().join("subdir"))
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("subdir")).await.unwrap();

        assert_eq!(entry.name, "subdir");
        assert!(entry.is_dir);
    }

    #[tokio::test]
    async fn download_reads_file() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        let buf = backend.download(&entry).await.unwrap();

        assert_eq!(buf, b"hello world");
    }

    #[tokio::test]
    async fn read_range_mid_range() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        assert_eq!(backend.read_range(&entry, 6, 5).await.unwrap(), b"world");
    }

    #[tokio::test]
    async fn read_range_whole_file_via_covering_length() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        assert_eq!(
            backend.read_range(&entry, 0, 11).await.unwrap(),
            b"hello world"
        );
    }

    #[tokio::test]
    async fn read_range_length_past_eof_clamps() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        // Length runs past EOF; the result clamps to the available bytes.
        assert_eq!(backend.read_range(&entry, 6, 999).await.unwrap(), b"world");
    }

    #[tokio::test]
    async fn read_range_offset_at_or_past_eof_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        // Offset exactly at EOF -> empty.
        assert!(backend.read_range(&entry, 11, 10).await.unwrap().is_empty());
        // Offset well past EOF -> empty, no panic.
        assert!(
            backend
                .read_range(&entry, 1000, 10)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn read_range_zero_length_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("test.txt")).await.unwrap();

        assert!(backend.read_range(&entry, 0, 0).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn read_range_missing_file_bails() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("test.txt"), b"hello world")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let mut entry = backend.metadata(Path::new("test.txt")).await.unwrap();
        // Point the entry at a path that does not exist.
        entry.id = ItemId::new("test-local", "missing.txt");

        let err = backend.read_range(&entry, 0, 4).await.err().unwrap();
        assert!(err.to_string().contains("not found"));
    }

    #[tokio::test]
    async fn upload_writes_file() {
        let dir = tempfile::tempdir().unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();

        let data = b"uploaded content";
        let parent_id = FileId("/".to_string());

        let entry = backend
            .upload(Path::new("new-file.txt"), data, &parent_id)
            .await
            .unwrap();

        assert_eq!(entry.name, "new-file.txt");

        let written = tokio::fs::read(dir.path().join("new-file.txt"))
            .await
            .unwrap();
        assert_eq!(written, b"uploaded content");
    }

    /// Names of every entry directly under `dir`, sorted, without the backend's manifest cache.
    fn entry_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name != ".cascade-cache")
            .collect();
        names.sort();
        names
    }

    /// A write replaces the file with a complete new one in a single rename. Rewriting it in
    /// place would truncate the old content first, so a crash or a full disk mid-write would
    /// leave an empty or partial file and lose the previous version. The inode changing is the
    /// observable difference between the two.
    #[cfg(unix)]
    #[tokio::test]
    async fn update_replaces_the_file_instead_of_truncating_it() {
        use std::os::unix::fs::MetadataExt as _;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.txt");
        std::fs::write(&path, b"old content").unwrap();
        let before = std::fs::metadata(&path).unwrap().ino();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        backend
            .update(&FileId("doc.txt".to_string()), b"new content")
            .await
            .unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"new content");
        assert_ne!(std::fs::metadata(&path).unwrap().ino(), before);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn upload_over_an_existing_file_replaces_it_instead_of_truncating_it() {
        use std::os::unix::fs::MetadataExt as _;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.txt");
        std::fs::write(&path, b"old content").unwrap();
        let before = std::fs::metadata(&path).unwrap().ino();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        backend
            .upload(
                Path::new("doc.txt"),
                b"new content",
                &FileId("/".to_string()),
            )
            .await
            .unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"new content");
        assert_ne!(std::fs::metadata(&path).unwrap().ino(), before);
    }

    /// Replacing a file keeps its permission bits, so an update never loosens or tightens access.
    #[cfg(unix)]
    #[tokio::test]
    async fn update_keeps_the_existing_permissions() {
        use std::os::unix::fs::PermissionsExt as _;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("script.sh");
        std::fs::write(&path, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o750)).unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        backend
            .update(&FileId("script.sh".to_string()), b"#!/bin/sh\necho hi\n")
            .await
            .unwrap();

        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o750);
    }

    /// A write leaves no temporary file behind, so nothing besides the real files is ever
    /// listed or synced.
    #[tokio::test]
    async fn writes_leave_no_temporary_files_behind() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let root = FileId("/".to_string());

        backend
            .upload(Path::new("a.txt"), b"one", &root)
            .await
            .unwrap();
        backend
            .update(&FileId("a.txt".to_string()), b"two")
            .await
            .unwrap();
        backend
            .upload(Path::new("sub/b.txt"), b"three", &root)
            .await
            .unwrap();

        assert_eq!(entry_names(dir.path()), ["a.txt", "sub"]);
        assert_eq!(entry_names(&dir.path().join("sub")), ["b.txt"]);
    }

    /// When the new content cannot be written, the previous version is still intact and no
    /// temporary file is left. Pointing the destination at a directory makes the final rename
    /// fail after the temporary file was written, which exercises the clean-up path.
    #[tokio::test]
    async fn a_failed_write_keeps_the_previous_version_and_cleans_up() {
        let dir = tempfile::tempdir().unwrap();
        let blocker = dir.path().join("target");
        std::fs::create_dir(&blocker).unwrap();
        std::fs::write(blocker.join("inside.txt"), b"keep").unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let result = backend
            .update(&FileId("target".to_string()), b"new content")
            .await;

        assert!(result.is_err());
        assert_eq!(std::fs::read(blocker.join("inside.txt")).unwrap(), b"keep");
        assert_eq!(entry_names(dir.path()), ["target"]);
    }

    #[tokio::test]
    async fn create_dir_creates_directory() {
        let dir = tempfile::tempdir().unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();

        let entry = backend.create_dir(Path::new("new-dir")).await.unwrap();
        assert_eq!(entry.name, "new-dir");
        assert!(entry.is_dir);
        assert!(dir.path().join("new-dir").is_dir());
    }

    #[tokio::test]
    async fn delete_removes_file() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("to-delete.txt"), b"bye")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let entry = backend.metadata(Path::new("to-delete.txt")).await.unwrap();

        backend.delete(&entry).await.unwrap();
        assert!(!dir.path().join("to-delete.txt").exists());
    }

    fn commit_of<'a>(path: &'a str, data: &'a [u8], precondition: Precondition) -> Commit<'a> {
        Commit {
            path: Path::new(path),
            content: Content::Bytes(data),
            precondition,
            fence: None,
            block_size: None,
        }
    }

    #[tokio::test]
    async fn delete_if_version_deletes_only_the_version_named() {
        let dir = tempfile::tempdir().unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();
        let first = backend
            .commit(&commit_of("doc.txt", b"one", Precondition::CreateIfAbsent))
            .await
            .unwrap();
        let second = backend
            .commit(&commit_of(
                "doc.txt",
                b"two, edited",
                Precondition::ReplaceIfVersion(first.version.clone()),
            ))
            .await
            .unwrap();
        let error = backend
            .delete_if_version(Path::new("doc.txt"), &first.version)
            .await
            .unwrap_err();
        assert_eq!(
            error.downcast_ref::<CommitError>(),
            Some(&CommitError::PreconditionFailed {
                path: "doc.txt".into(),
                expected: Some(first.version.clone()),
                actual: Some(second.version.clone()),
            })
        );
        assert_eq!(
            std::fs::read(dir.path().join("doc.txt")).unwrap(),
            b"two, edited"
        );
        backend
            .delete_if_version(Path::new("doc.txt"), &second.version)
            .await
            .unwrap();
        assert!(!dir.path().join("doc.txt").exists());
        let error = backend
            .delete_if_version(Path::new("doc.txt"), &second.version)
            .await
            .unwrap_err();
        assert!(matches!(
            error.downcast_ref::<CommitError>(),
            Some(CommitError::PreconditionFailed { actual: None, .. })
        ));
        let (changes, _) = backend.changes(None).await.unwrap();
        assert!(changes.is_empty(), "{changes:?}");
    }

    #[tokio::test]
    async fn a_write_by_a_fresh_instance_keeps_what_another_recorded() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), b"a").unwrap();
        std::fs::write(dir.path().join("b.txt"), b"b").unwrap();
        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let first = create_backend(&config).unwrap();
        assert_eq!(first.changes(None).await.unwrap().0.len(), 2);
        // A second instance on the same root (a restarted daemon) writes and deletes before it has scanned.
        let second = create_backend(&config).unwrap();
        second
            .commit(&commit_of("c.txt", b"c", Precondition::CreateIfAbsent))
            .await
            .unwrap();
        let entry = second.metadata(Path::new("a.txt")).await.unwrap();
        second.delete(&entry).await.unwrap();
        // Neither write may forget b.txt, which would report it as created again.
        let (changes, _) = second.changes(None).await.unwrap();
        assert!(changes.is_empty(), "{changes:?}");
    }

    #[tokio::test]
    async fn move_entry_renames_file() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("original.txt"), b"content")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();

        let entry = backend
            .move_entry(Path::new("original.txt"), Path::new("renamed.txt"))
            .await
            .unwrap();

        assert_eq!(entry.name, "renamed.txt");
        assert!(!dir.path().join("original.txt").exists());
        assert!(dir.path().join("renamed.txt").exists());
    }

    #[tokio::test]
    async fn changes_detects_new_file() {
        let dir = tempfile::tempdir().unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();

        // First call — empty.
        let (changes, cursor) = backend.changes(None).await.unwrap();
        assert!(changes.is_empty());

        // Write a file.
        tokio::fs::write(dir.path().join("hello.txt"), b"hello")
            .await
            .unwrap();

        let (changes, cursor) = backend.changes(Some(&cursor)).await.unwrap();
        assert_eq!(changes.len(), 1);
        match &changes[0] {
            Change::Created(entry) => assert_eq!(entry.name, "hello.txt"),
            other => panic!("expected Created, got {other:?}"),
        }

        // No more changes after manifest update.
        let (changes, _) = backend.changes(Some(&cursor)).await.unwrap();
        assert!(changes.is_empty());
    }

    #[tokio::test]
    async fn changes_detects_deletion() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("to-delete.txt"), b"bye")
            .await
            .unwrap();

        let config = make_config(dir.path().to_str().unwrap(), &[("id", "test-local")]);
        let backend = create_backend(&config).unwrap();

        // Seed the manifest.
        let (_, cursor) = backend.changes(None).await.unwrap();

        // Delete the file.
        tokio::fs::remove_file(dir.path().join("to-delete.txt"))
            .await
            .unwrap();

        let (changes, _) = backend.changes(Some(&cursor)).await.unwrap();
        assert_eq!(changes.len(), 1);
        match &changes[0] {
            Change::Deleted(entry) => assert_eq!(entry.name, "to-delete.txt"),
            other => panic!("expected Deleted, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn upload_only_mode_blocks_writes() {
        let dir = tempfile::tempdir().unwrap();

        let config = make_config(
            dir.path().to_str().unwrap(),
            &[("id", "test-local"), ("mode", "upload-only")],
        );
        let backend = create_backend(&config).unwrap();

        let data = b"content";
        let parent_id = FileId("/".to_string());

        let result = backend
            .upload(Path::new("file.txt"), data, &parent_id)
            .await;
        assert!(result.is_err());
    }
}
