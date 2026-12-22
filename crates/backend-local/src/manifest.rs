//! Manifest — tracks file state for change detection.
//!
//! The manifest is a JSONL sidecar file stored at `<root>/.cascade-cache/manifest.jsonl`.
//! Each line records one file's state: `{path, mtime_secs, mtime_nanos, size, hash}`.
//! On each `changes()` call, the backend walks the directory tree and diffs
//! against the manifest to detect new, modified, and deleted files.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::preset::Preset;
use cascade_config::ResolvedConfig;
use serde::{Deserialize, Serialize};

/// Recorded state for a single file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileState {
    /// Path relative to the backend root.
    pub path: String,
    /// Modification time — seconds since epoch.
    pub mtime_secs: i64,
    /// Modification time — nanosecond fraction.
    pub mtime_nanos: u32,
    /// File size in bytes.
    pub size: u64,
    /// Hex-encoded SHA-256 hash of the file contents.
    pub hash: String,
}

/// The manifest maps relative paths to their last-known state.
#[derive(Debug, Clone, Default)]
pub struct Manifest {
    entries: HashMap<String, FileState>,
}

impl Manifest {
    /// Load a manifest from a JSONL file. Returns an empty manifest if the
    /// file does not exist.
    pub async fn load(path: &Path) -> anyhow::Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = tokio::fs::read_to_string(path).await?;
        let mut entries = HashMap::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            match serde_json::from_str::<FileState>(line) {
                Ok(state) => {
                    entries.insert(state.path.clone(), state);
                }
                Err(e) => {
                    tracing::warn!(line, "skipping malformed manifest entry: {e}");
                }
            }
        }

        Ok(Self { entries })
    }

    /// Save the manifest to a JSONL file. Creates parent directories as needed.
    pub async fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        // Sort entries by path for deterministic output.
        let mut sorted: Vec<&FileState> = self.entries.values().collect();
        sorted.sort_by(|a, b| a.path.cmp(&b.path));

        let mut content = String::new();
        for entry in sorted {
            content.push_str(&serde_json::to_string(entry)?);
            content.push('\n');
        }

        tokio::fs::write(path, content).await?;
        Ok(())
    }

    /// Diff the current filesystem state against this manifest.
    ///
    /// Returns three sets:
    /// - `created`: files present on disk but not in the manifest
    /// - `modified`: files present on disk with a changed mtime or size (re-hash confirmed)
    /// - `deleted`: files in the manifest but not present on disk
    #[must_use]
    pub fn diff(&self, current: &[FileState]) -> DiffResult {
        let current_paths: HashSet<&str> = current.iter().map(|s| s.path.as_str()).collect();
        let mut created = Vec::new();
        let mut modified = Vec::new();
        let mut deleted = Vec::new();

        // Find created and modified.
        for state in current {
            match self.entries.get(&state.path) {
                None => {
                    created.push(state.clone());
                }
                Some(old) => {
                    // Quick check: if mtime and size match, the file is unchanged.
                    if old.mtime_secs != state.mtime_secs
                        || old.mtime_nanos != state.mtime_nanos
                        || old.size != state.size
                    {
                        // Mtime or size changed — verify with hash comparison.
                        if old.hash != state.hash {
                            modified.push((old.clone(), state.clone()));
                        }
                    }
                }
            }
        }

        // Find deleted — in manifest but not on disk.
        for (path, state) in &self.entries {
            if !current_paths.contains(path.as_str()) {
                deleted.push(state.clone());
            }
        }

        DiffResult {
            created,
            modified,
            deleted,
        }
    }

    /// Update the manifest with a set of current file states, replacing any
    /// existing entries for those paths.
    pub fn update(&mut self, states: &[FileState]) {
        for state in states {
            self.entries.insert(state.path.clone(), state.clone());
        }
    }

    /// Remove entries for the given paths from the manifest.
    pub fn remove(&mut self, paths: &[&str]) {
        for path in paths {
            self.entries.remove(*path);
        }
    }

    /// Look up a file state by relative path.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&FileState> {
        self.entries.get(path)
    }

    /// Number of entries in the manifest.
    #[cfg(test)]
    #[must_use]
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

/// Result of diffing the filesystem against the manifest.
#[derive(Debug)]
pub struct DiffResult {
    pub created: Vec<FileState>,
    pub modified: Vec<(FileState, FileState)>,
    pub deleted: Vec<FileState>,
}

/// Compute the SHA-256 hash of a file's contents.
pub async fn hash_file(path: &Path) -> anyhow::Result<String> {
    let path = path.to_path_buf();
    let hash = tokio::task::spawn_blocking(move || {
        std::fs::File::open(path).and_then(crate::commit::sha256_of_file)
    })
    .await??;
    Ok(hex::encode(hash))
}

/// Walk a directory tree and collect `FileState` for every file found.
///
/// Skips the `.cascade-cache` directory, any `.cascade` config files, what the `.cascade` ignore rules name and what `presets` exclude. Directories are not recorded, only files.
pub async fn walk_tree(root: &Path, presets: &[Preset]) -> anyhow::Result<Vec<FileState>> {
    let mut states = Vec::new();

    let mut filter = WalkFilter::new(root, presets);
    for entry in walkdir::WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !filter.skips(e.path(), e.file_type().is_dir()))
    {
        let entry = entry?;
        let path = entry.path();

        // A symbolic link is not content: following it would index whatever it points at under a name no exclusion rule was written for.
        if !entry.file_type().is_file() {
            continue;
        }

        let relative = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        let metadata = tokio::fs::metadata(path).await?;
        let modified = metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let mtime_secs = i64::try_from(modified.as_secs()).unwrap_or(i64::MAX);
        let mtime_nanos = modified.subsec_nanos();
        let size = metadata.len();

        let hash = hash_file(path).await?;

        states.push(FileState {
            path: relative,
            mtime_secs,
            mtime_nanos,
            size,
            hash,
        });
    }

    Ok(states)
}

/// Decides which entries of a directory walk are content.
///
/// An entry is left out when [`should_skip_entry`] says so, or when the `.cascade`
/// files from the walk root down to its parent directory ignore it. Ignored
/// directories are answered during the walk, so a caller using it as a
/// `walkdir` `filter_entry` predicate never enters them: a tree of a million
/// ignored files costs one directory entry, not a million stats and hashes.
/// The resolved config of each directory is kept, so the `.cascade` files above
/// a directory are read once for the walk, not once per entry.
#[derive(Debug)]
pub struct WalkFilter {
    root: PathBuf,
    presets: Vec<Preset>,
    resolved: HashMap<PathBuf, ResolvedConfig>,
}

impl WalkFilter {
    /// A filter for a walk rooted at `root` that also applies `presets`.
    #[must_use]
    pub fn new(root: &Path, presets: &[Preset]) -> Self {
        Self {
            root: root.to_path_buf(),
            presets: presets.to_vec(),
            resolved: HashMap::new(),
        }
    }

    /// Whether `path`, a directory when `is_dir`, is left out of the walk.
    ///
    /// Ignore rules are matched against the path relative to the walk root, the
    /// anchoring the sync runner uses for a backend mounted at `/`.
    pub fn skips(&mut self, path: &Path, is_dir: bool) -> bool {
        // The walk root is what was asked for, whatever its name: a root called `target` or `node_modules` is not a directory to leave out.
        if path == self.root {
            return false;
        }
        if should_skip_entry(path, &self.root)
            || self
                .presets
                .iter()
                .any(|preset| preset.excludes(path, is_dir))
        {
            return true;
        }
        let Some(parent) = path.parent() else {
            return false;
        };
        let Ok(relative) = path.strip_prefix(&self.root) else {
            return false;
        };
        let root = &self.root;
        let config = self
            .resolved
            .entry(parent.to_path_buf())
            .or_insert_with(|| cascade_config::merge::resolve(root, parent));
        config.is_ignored(&relative.to_string_lossy().replace('\\', "/"), is_dir)
    }
}

/// How many entries of a directory tree a walk would index, counted without reading any file's content.
///
/// A dry run of adoption reports this, so the cost of adopting a tree (files, bytes, what the exclusions leave out) is known before a byte is hashed or sent.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WalkPlan {
    /// Regular files that would be indexed.
    pub files: u64,
    /// Their total size in bytes.
    pub bytes: u64,
    /// Directories left out by an exclusion; each is counted once and never entered.
    pub skipped_dirs: u64,
    /// Files left out by an exclusion, inside directories the walk did enter.
    pub skipped_files: u64,
    /// Symbolic links met; the walk never follows them and indexes none of them.
    pub symlinks: u64,
    /// Entries the walk could not read, with the reason.
    pub unreadable: Vec<String>,
    /// Files and bytes per top-level entry of the root.
    pub top_level: std::collections::BTreeMap<String, (u64, u64)>,
    /// The largest files, biggest first, at most [`WALK_PLAN_LARGEST`].
    pub largest: Vec<(String, u64)>,
}

/// How many of the largest files a [`WalkPlan`] names.
pub const WALK_PLAN_LARGEST: usize = 10;

/// `path` below `root` as a relative path with `/` between components on every platform, the form a remote tree and a variant path use.
fn slash_relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// One thing a walk met.
#[derive(Debug)]
pub enum WalkEvent {
    /// A regular file the walk would index, with its path relative to the root and its size.
    File { relative: String, size: u64 },
    /// A directory left out by an exclusion, never entered.
    SkippedDir,
    /// A file left out by an exclusion.
    SkippedFile,
    /// A symbolic link; the walk never follows or indexes it.
    Symlink,
    /// An entry that could not be read, with the reason.
    Unreadable(String),
}

/// Walk `root` by the filter [`walk_tree`] uses and report each entry to `visit`, reading directory entries and file sizes only.
///
/// # Errors
///
/// Returns an error when `root` itself cannot be read; an unreadable entry below it is reported as [`WalkEvent::Unreadable`].
pub fn walk_visit(
    root: &Path,
    presets: &[Preset],
    visit: &mut dyn FnMut(WalkEvent),
) -> anyhow::Result<()> {
    let mut filter = WalkFilter::new(root, presets);
    let mut walker = walkdir::WalkDir::new(root).follow_links(false).into_iter();
    while let Some(entry) = walker.next() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) if error.depth() == 0 => return Err(error.into()),
            Err(error) => {
                visit(WalkEvent::Unreadable(error.to_string()));
                continue;
            }
        };
        let is_dir = entry.file_type().is_dir();
        if entry.depth() > 0 && filter.skips(entry.path(), is_dir) {
            if is_dir {
                walker.skip_current_dir();
                visit(WalkEvent::SkippedDir);
            } else {
                visit(WalkEvent::SkippedFile);
            }
            continue;
        }
        if entry.file_type().is_symlink() {
            visit(WalkEvent::Symlink);
        } else if entry.file_type().is_file() {
            match entry.metadata() {
                Ok(metadata) => visit(WalkEvent::File {
                    relative: slash_relative(entry.path(), root),
                    size: metadata.len(),
                }),
                Err(error) => visit(WalkEvent::Unreadable(error.to_string())),
            }
        }
    }
    Ok(())
}

/// Count what a walk of `root` would index, by the same filter [`walk_tree`] uses, reading directory entries and file sizes only.
///
/// # Errors
///
/// Returns an error when `root` itself cannot be read; an unreadable entry below it is recorded in [`WalkPlan::unreadable`].
pub fn walk_plan(root: &Path, presets: &[Preset]) -> anyhow::Result<WalkPlan> {
    let mut plan = WalkPlan::default();
    walk_visit(root, presets, &mut |event| match event {
        WalkEvent::SkippedDir => plan.skipped_dirs += 1,
        WalkEvent::SkippedFile => plan.skipped_files += 1,
        WalkEvent::Symlink => plan.symlinks += 1,
        WalkEvent::Unreadable(reason) => plan.unreadable.push(reason),
        WalkEvent::File { relative, size } => {
            plan.files += 1;
            plan.bytes += size;
            let top = relative.split('/').next().unwrap_or_default();
            let counted = plan.top_level.entry(top.to_string()).or_insert((0, 0));
            counted.0 += 1;
            counted.1 += size;
            plan.largest.push((relative, size));
            plan.largest
                .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            plan.largest.truncate(WALK_PLAN_LARGEST);
        }
    })?;
    Ok(plan)
}

/// Whether a path should be skipped during directory walking.
#[must_use]
pub fn should_skip_entry(path: &Path, root: &Path) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let components: Vec<&str> = relative
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();

    // Skip the manifest cache directory.
    if components.first() == Some(&".cascade-cache") {
        return true;
    }

    // Skip .cascade config files (they are not content).
    if components
        .last()
        .is_some_and(|name| name.starts_with(".cascade"))
    {
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_diff_detects_created() {
        let manifest = Manifest::default();
        let current = vec![FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        }];
        let diff = manifest.diff(&current);
        assert_eq!(diff.created.len(), 1);
        assert_eq!(diff.created[0].path, "hello.txt");
        assert!(diff.modified.is_empty());
        assert!(diff.deleted.is_empty());
    }

    #[test]
    fn manifest_diff_detects_modified() {
        let old_state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let mut manifest = Manifest::default();
        manifest.update(&[old_state]);

        let new_state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 200,
            mtime_nanos: 0,
            size: 6,
            hash: "def".to_string(),
        };
        let diff = manifest.diff(&[new_state]);
        assert!(diff.created.is_empty());
        assert_eq!(diff.modified.len(), 1);
        assert_eq!(diff.modified[0].1.hash, "def");
        assert!(diff.deleted.is_empty());
    }

    #[test]
    fn manifest_diff_detects_deleted() {
        let old_state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let mut manifest = Manifest::default();
        manifest.update(&[old_state]);

        let diff = manifest.diff(&[]);
        assert!(diff.created.is_empty());
        assert!(diff.modified.is_empty());
        assert_eq!(diff.deleted.len(), 1);
        assert_eq!(diff.deleted[0].path, "hello.txt");
    }

    #[test]
    fn manifest_diff_unchanged_file_not_reported() {
        let state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let mut manifest = Manifest::default();
        manifest.update(std::slice::from_ref(&state));

        let diff = manifest.diff(&[state]);
        assert!(diff.created.is_empty());
        assert!(diff.modified.is_empty());
        assert!(diff.deleted.is_empty());
    }

    #[test]
    fn manifest_diff_mtime_change_but_same_hash_not_modified() {
        let state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let mut manifest = Manifest::default();
        manifest.update(&[state]);

        // Mtime changed but hash is the same — not modified.
        let current = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 200,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let diff = manifest.diff(&[current]);
        assert!(diff.created.is_empty());
        assert!(diff.modified.is_empty());
        assert!(diff.deleted.is_empty());
    }

    #[test]
    fn manifest_update_replaces_existing() {
        let state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let mut manifest = Manifest::default();
        manifest.update(&[state]);

        let updated = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 200,
            mtime_nanos: 0,
            size: 6,
            hash: "def".to_string(),
        };
        manifest.update(&[updated]);

        assert_eq!(manifest.entry_count(), 1);
        assert_eq!(manifest.get("hello.txt").unwrap().hash, "def");
    }

    #[test]
    fn manifest_remove_deletes_entries() {
        let state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 0,
            size: 5,
            hash: "abc".to_string(),
        };
        let mut manifest = Manifest::default();
        manifest.update(&[state]);
        assert_eq!(manifest.entry_count(), 1);

        manifest.remove(&["hello.txt"]);
        assert_eq!(manifest.entry_count(), 0);
    }

    #[tokio::test]
    async fn manifest_save_and_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.jsonl");

        let state = FileState {
            path: "hello.txt".to_string(),
            mtime_secs: 100,
            mtime_nanos: 500,
            size: 42,
            hash: "deadbeef".to_string(),
        };

        let mut manifest = Manifest::default();
        manifest.update(&[state]);
        manifest.save(&path).await.unwrap();

        let loaded = Manifest::load(&path).await.unwrap();
        assert_eq!(loaded.entry_count(), 1);
        let loaded_state = loaded.get("hello.txt").unwrap();
        assert_eq!(loaded_state.mtime_secs, 100);
        assert_eq!(loaded_state.mtime_nanos, 500);
        assert_eq!(loaded_state.size, 42);
        assert_eq!(loaded_state.hash, "deadbeef");
    }

    #[tokio::test]
    async fn hash_file_produces_sha256() {
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        tokio::fs::write(&file_path, b"hello world").await.unwrap();

        let hash = hash_file(&file_path).await.unwrap();
        // SHA-256 of "hello world"
        assert_eq!(
            hash,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
    }

    #[test]
    fn skip_cascade_cache_directory() {
        let root = Path::new("/tmp/test");
        assert!(should_skip_entry(
            &root.join(".cascade-cache/manifest.jsonl"),
            root
        ));
        assert!(should_skip_entry(&root.join(".cascade-cache"), root));
    }

    #[test]
    fn skip_cascade_config_files() {
        let root = Path::new("/tmp/test");
        assert!(should_skip_entry(&root.join(".cascade"), root));
        assert!(should_skip_entry(&root.join(".cascade.toml"), root));
    }

    #[test]
    fn do_not_skip_normal_files() {
        let root = Path::new("/tmp/test");
        assert!(!should_skip_entry(&root.join("Documents/report.pdf"), root));
        assert!(!should_skip_entry(&root.join("hello.txt"), root));
    }

    /// Walked paths with `/` separators, so one assertion holds on every platform.
    fn slash_paths(states: &[FileState]) -> Vec<String> {
        states.iter().map(|s| s.path.replace('\\', "/")).collect()
    }

    /// Lay out a tree whose `.cascade` ignores `node_modules/` and `.env`, with content
    /// inside both so a walk that ignored the rules would return it.
    async fn ignored_tree() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        tokio::fs::write(root.join(".cascade"), b"node_modules/\n.env\n")
            .await
            .unwrap();
        tokio::fs::write(root.join(".env"), b"KEY=value")
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("src")).await.unwrap();
        tokio::fs::write(root.join("src/a.txt"), b"a")
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("node_modules/dep"))
            .await
            .unwrap();
        tokio::fs::write(root.join("node_modules/dep/index.js"), b"x")
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("pkg/node_modules"))
            .await
            .unwrap();
        tokio::fs::write(root.join("pkg/node_modules/z.js"), b"z")
            .await
            .unwrap();
        tokio::fs::write(root.join("pkg/b.txt"), b"b")
            .await
            .unwrap();
        dir
    }

    #[tokio::test]
    async fn walk_tree_leaves_out_what_cascade_ignores() {
        let dir = ignored_tree().await;
        let states = walk_tree(dir.path(), &[]).await.unwrap();
        let mut paths = slash_paths(&states);
        paths.sort_unstable();
        assert_eq!(paths, ["pkg/b.txt", "src/a.txt"]);
    }

    /// An ignored directory is pruned, not entered and then filtered: a directory the
    /// walk cannot open would fail the whole scan if it were entered.
    #[cfg(unix)]
    #[tokio::test]
    async fn walk_tree_does_not_enter_an_ignored_directory() {
        use std::os::unix::fs::PermissionsExt;
        let dir = ignored_tree().await;
        let sealed = dir.path().join("node_modules");
        std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read_dir(&sealed).is_ok() {
            // Permissions are not enforced (the tests run as root), so entering the directory would succeed and this test could not tell pruning from entering.
            std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o755)).unwrap();
            return;
        }
        let walked = walk_tree(dir.path(), &[]).await;
        std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            walked.is_ok(),
            "an ignored directory was entered: {walked:?}"
        );
    }

    #[tokio::test]
    async fn walk_filter_applies_a_nested_cascade_file_below_its_directory() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        tokio::fs::create_dir_all(root.join("sub/build"))
            .await
            .unwrap();
        tokio::fs::create_dir_all(root.join("build")).await.unwrap();
        tokio::fs::write(root.join("sub/.cascade"), b"build/\n")
            .await
            .unwrap();
        tokio::fs::write(root.join("sub/build/out.bin"), b"o")
            .await
            .unwrap();
        tokio::fs::write(root.join("build/keep.bin"), b"k")
            .await
            .unwrap();
        let states = walk_tree(root, &[]).await.unwrap();
        let mut paths = slash_paths(&states);
        paths.sort_unstable();
        assert_eq!(paths, ["build/keep.bin"]);
    }

    #[tokio::test]
    async fn walk_tree_applies_the_selected_presets() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (path, body) in [
            ("repo/Cargo.toml", "[package]"),
            ("repo/src/main.rs", "fn main() {}"),
            ("repo/target/debug/out", "o"),
            ("repo/.env", "KEY=value"),
            ("repo/node_modules/dep/index.js", "x"),
            ("notes/target/keep.txt", "k"),
        ] {
            tokio::fs::create_dir_all(root.join(path).parent().unwrap())
                .await
                .unwrap();
            tokio::fs::write(root.join(path), body).await.unwrap();
        }
        let none = walk_tree(root, &[]).await.unwrap();
        assert_eq!(none.len(), 6);
        let presets = [Preset::Secrets, Preset::Regenerable];
        let states = walk_tree(root, &presets).await.unwrap();
        let mut paths = slash_paths(&states);
        paths.sort_unstable();
        assert_eq!(
            paths,
            [
                "notes/target/keep.txt",
                "repo/Cargo.toml",
                "repo/src/main.rs"
            ]
        );
    }

    async fn write_tree(root: &Path, files: &[(&str, &str)]) {
        for (path, body) in files {
            let path = path
                .split('/')
                .fold(root.to_path_buf(), |p, part| p.join(part));
            tokio::fs::create_dir_all(path.parent().unwrap())
                .await
                .unwrap();
            tokio::fs::write(path, body).await.unwrap();
        }
    }

    #[tokio::test]
    async fn a_vault_walked_with_every_preset_keeps_only_its_notes_and_shared_config() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_tree(
            root,
            &[
                ("Daily/2026-12-21.md", "note"),
                (".obsidian/app.json", "{}"),
                (".obsidian/workspaces.json", "{}"),
                (".obsidian/plugins/sync/main.js", "js"),
                (".obsidian/workspace.json", "{}"),
                (".obsidian/workspace-mobile.json", "{}"),
                (".obsidian/cache/index", "c"),
                (".trash/old.md", "gone"),
                (".git/HEAD", "ref"),
                ("code/.git", "gitdir: elsewhere"),
                ("code/.gitignore", "target"),
                ("code/.hg/store", "s"),
                (".claude/settings.local.json", "{}"),
                (".pi/session.jsonl", "{}"),
                (".playwright-mcp/page.png", "p"),
                (".mcp.json", "{}"),
                (".env", "KEY=value"),
                ("CLAUDE.md", "instructions"),
            ],
        )
        .await;
        let states = walk_tree(root, &Preset::ALL).await.unwrap();
        let mut paths = slash_paths(&states);
        paths.sort_unstable();
        assert_eq!(
            paths,
            [
                ".obsidian/app.json",
                ".obsidian/plugins/sync/main.js",
                ".obsidian/workspaces.json",
                "CLAUDE.md",
                "Daily/2026-12-21.md",
                "code/.gitignore",
            ]
        );
    }

    /// Every subset of the presets that includes [`Preset::Secrets`].
    fn preset_combinations_with_secrets() -> Vec<Vec<Preset>> {
        let others: Vec<Preset> = Preset::ALL
            .into_iter()
            .filter(|preset| *preset != Preset::Secrets)
            .collect();
        (0..1_u32 << others.len())
            .map(|mask| {
                let mut combination = vec![Preset::Secrets];
                combination.extend(
                    others
                        .iter()
                        .enumerate()
                        .filter(|(bit, _)| mask & (1 << bit) != 0)
                        .map(|(_, preset)| *preset),
                );
                combination
            })
            .collect()
    }

    #[tokio::test]
    async fn no_preset_combination_with_secrets_walks_a_credential() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // Each name gets its own directories, so names differing only in case do not collide on a case-insensitive filesystem.
        let mut files = Vec::new();
        for (index, name) in crate::preset::CREDENTIAL_FILE_NAMES.iter().enumerate() {
            for parent in ["", "notes/deep/", ".obsidian/", ".obsidian/plugins/x/"] {
                files.push(format!("{parent}c{index}/{name}"));
            }
        }
        let tree: Vec<(&str, &str)> = files.iter().map(|path| (path.as_str(), "secret")).collect();
        write_tree(root, &tree).await;
        write_tree(root, &[("notes/keep.md", "k")]).await;

        let combinations = preset_combinations_with_secrets();
        assert_eq!(combinations.len(), 1 << (Preset::ALL.len() - 1));
        for presets in combinations {
            let walked = slash_paths(&walk_tree(root, &presets).await.unwrap());
            assert_eq!(walked, ["notes/keep.md"], "presets {presets:?}");
            let mut planned = Vec::new();
            walk_visit(root, &presets, &mut |event| {
                if let WalkEvent::File { relative, .. } = event {
                    planned.push(relative);
                }
            })
            .unwrap();
            assert_eq!(planned, ["notes/keep.md"], "presets {presets:?}");
        }
    }

    #[test]
    fn a_relative_path_uses_slashes_between_components_on_every_platform() {
        let root = Path::new("root");
        let path = root.join("a").join("b").join("c.txt");
        assert_eq!(slash_relative(&path, root), "a/b/c.txt");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn walk_tree_does_not_follow_a_symlink_to_a_credential() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("id_rsa"), b"private").unwrap();
        std::fs::write(dir.path().join("real.txt"), b"real").unwrap();
        std::os::unix::fs::symlink(outside.path().join("id_rsa"), dir.path().join("notes.txt"))
            .unwrap();
        let states = walk_tree(dir.path(), &[Preset::Secrets]).await.unwrap();
        assert_eq!(slash_paths(&states), ["real.txt"]);
    }

    #[tokio::test]
    async fn a_walk_root_named_like_an_excluded_directory_is_still_walked() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("node_modules");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("kept.txt"), b"k").unwrap();
        let states = walk_tree(&root, &[Preset::Regenerable]).await.unwrap();
        assert_eq!(slash_paths(&states), ["kept.txt"]);
    }

    #[cfg(unix)]
    #[test]
    fn walk_plan_counts_what_a_walk_would_index_without_reading_content() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (path, body) in [
            ("repo/Cargo.toml", "[package]"),
            ("repo/src/main.rs", "fn main() {}"),
            ("repo/target/debug/out", "0123456789"),
            ("repo/.env", "KEY=value"),
            ("repo/node_modules/dep/index.js", "x"),
            ("notes/a.txt", "abc"),
        ] {
            std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            std::fs::write(root.join(path), body).unwrap();
        }
        std::fs::set_permissions(
            root.join("repo/node_modules"),
            std::os::unix::fs::PermissionsExt::from_mode(0o000),
        )
        .unwrap();
        let permissions_enforced = std::fs::read_dir(root.join("repo/node_modules")).is_err();
        let plan = walk_plan(root, &[Preset::Secrets, Preset::Regenerable]).unwrap();
        std::fs::set_permissions(
            root.join("repo/node_modules"),
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();

        assert_eq!(plan.files, 3);
        assert_eq!(plan.bytes, 9 + 12 + 3);
        assert_eq!(
            plan.skipped_dirs, 2,
            "target and node_modules are pruned, not entered"
        );
        assert_eq!(plan.skipped_files, 1, "the .env file");
        assert!(
            plan.unreadable.is_empty(),
            "a pruned directory must not be read: {:?}",
            plan.unreadable
        );
        assert!(permissions_enforced || plan.skipped_dirs == 2);
        assert_eq!(plan.top_level["repo"], (2, 21));
        assert_eq!(plan.top_level["notes"], (1, 3));
        assert_eq!(plan.largest[0], ("repo/src/main.rs".to_string(), 12));
    }

    #[tokio::test]
    async fn walk_tree_discovers_files() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(dir.path().join("hello.txt"), b"hello")
            .await
            .unwrap();
        tokio::fs::create_dir(dir.path().join("subdir"))
            .await
            .unwrap();
        tokio::fs::write(dir.path().join("subdir/nested.txt"), b"nested")
            .await
            .unwrap();

        // Should be skipped.
        tokio::fs::create_dir(dir.path().join(".cascade-cache"))
            .await
            .unwrap();
        tokio::fs::write(dir.path().join(".cascade-cache/manifest.jsonl"), b"{}")
            .await
            .unwrap();

        let states = walk_tree(dir.path(), &[]).await.unwrap();
        let paths: Vec<&str> = states.iter().map(|s| s.path.as_str()).collect();

        assert!(paths.contains(&"hello.txt"));
        assert!(paths.iter().any(|p| p.contains("nested.txt")));
        assert!(!paths.iter().any(|p| p.contains("cascade-cache")));
    }
}
