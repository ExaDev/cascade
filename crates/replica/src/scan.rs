//! Reading the replicated directory: a stat-only walk, and a read that refuses a file still being written.
//!
//! A pass over the directory costs one `lstat` per file and reads no content: a file is hashed only when its size or modification time differs from the state last synced, which the replica engine decides. [`Work`] counts both, so a test can bound a pass by the work it did rather than by the time it took.

use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use cascade_backend_local::manifest::WalkFilter;
use cascade_backend_local::preset::Preset;
use sha2::{Digest as _, Sha256};

use crate::name::{NameError, fold_key, tree_path};

/// The prefix of the temporary files the replica writes beside a file before renaming them over it. A walk never reports one.
pub const TEMP_PREFIX: &str = ".cascade-replica-";

/// Counts of the filesystem work a pass did.
#[derive(Debug, Default)]
pub struct Work {
    stats: AtomicU64,
    hashes: AtomicU64,
}

impl Work {
    /// `lstat` calls made.
    #[must_use]
    pub fn stats(&self) -> u64 {
        self.stats.load(Ordering::Relaxed)
    }

    /// Files read and hashed.
    #[must_use]
    pub fn hashes(&self) -> u64 {
        self.hashes.load(Ordering::Relaxed)
    }

    /// `lstat` `path`, counting the call.
    ///
    /// # Errors
    ///
    /// The error `lstat` returns.
    pub fn lstat(&self, path: &Path) -> std::io::Result<std::fs::Metadata> {
        self.stats.fetch_add(1, Ordering::Relaxed);
        std::fs::symlink_metadata(path)
    }

    fn hashed(&self) {
        self.hashes.fetch_add(1, Ordering::Relaxed);
    }
}

/// What identifies one write of a file without reading it: its size and modification time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Stamp {
    /// Size in bytes.
    pub size: u64,
    /// Modification time in nanoseconds since the Unix epoch (negative before it).
    pub mtime_ns: i128,
}

impl Stamp {
    /// The stamp of a file's metadata.
    ///
    /// # Errors
    ///
    /// When the platform reports no modification time.
    pub fn of(metadata: &std::fs::Metadata) -> std::io::Result<Self> {
        let nanos = |span: std::time::Duration| {
            i128::from(span.as_secs()) * 1_000_000_000 + i128::from(span.subsec_nanos())
        };
        let mtime_ns = match metadata.modified()?.duration_since(std::time::UNIX_EPOCH) {
            Ok(after) => nanos(after),
            Err(before) => -nanos(before.duration()),
        };
        Ok(Self {
            size: metadata.len(),
            mtime_ns,
        })
    }
}

/// A regular file a walk found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFile {
    /// Its tree path ([`tree_path`]).
    pub path: String,
    /// Its path below the root as named on disk, which may differ from the tree path in normalisation.
    pub disk: PathBuf,
    /// Its size and modification time when walked.
    pub stamp: Stamp,
}

/// What a walk found.
#[derive(Debug, Default)]
pub struct Scan {
    /// Regular files by tree path.
    pub files: BTreeMap<String, LocalFile>,
    /// Symbolic links met; none is followed or reported as a file.
    pub symlinks: u64,
    /// Files left out because another file already holds their [`fold_key`]: on-disk path and the tree path that holds the key.
    pub collisions: Vec<(PathBuf, String)>,
    /// Files left out because their name has no tree path.
    pub unnamed: Vec<NameError>,
    /// Entries that could not be read, with the reason.
    pub unreadable: Vec<String>,
    /// Entries left out by an exclusion (a directory counts once and is not entered).
    pub excluded: u64,
    /// Replica temporary files found, as named on disk below the root: what a write cut short (a crash between writing and renaming) left behind.
    pub temporaries: Vec<PathBuf>,
}

/// The content of a file read whole, with what was true of it before and after the read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stable {
    /// The file was not written to during the read: its bytes, their SHA-256 in hex and its stamp.
    Read {
        /// The file's content.
        data: Vec<u8>,
        /// Hex SHA-256 of `data`.
        sha256: String,
        /// The stamp both before and after the read.
        stamp: Stamp,
    },
    /// The file changed while it was read (its stamp moved, or the bytes read disagree with its size): read it again on a later pass.
    Changing,
    /// Nothing is at the path.
    Gone,
    /// Something other than a regular file is at the path (a directory, or a symbolic link, which is never followed).
    NotAFile,
}

/// Hex SHA-256 of `data`.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

/// Walks one replica root by the exclusion presets and the `.cascade` ignore rules found in it.
#[derive(Debug, Clone)]
pub struct Scanner {
    root: PathBuf,
    presets: Vec<Preset>,
}

impl Scanner {
    /// A scanner of `root` that leaves out what `presets` exclude.
    #[must_use]
    pub fn new(root: &Path, presets: &[Preset]) -> Self {
        Self {
            root: root.to_path_buf(),
            presets: presets.to_vec(),
        }
    }

    /// The replica root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether `relative`, a path below the root as named on disk, is left out: a replica temporary file, or excluded itself or through a directory above it. `is_dir` says what the last component is.
    #[must_use]
    pub fn is_excluded(&self, relative: &Path, is_dir: bool) -> bool {
        self.exclusions().is_excluded(relative, is_dir)
    }

    /// An exclusion check for many paths, reading each directory's `.cascade` files once rather than once per path.
    #[must_use]
    pub fn exclusions(&self) -> Exclusions<'_> {
        Exclusions {
            scanner: self,
            filter: WalkFilter::new(&self.root, &self.presets),
        }
    }

    /// Whether a change at `relative` can be ignored without looking at the filesystem: it is a replica temporary file, or a directory above it is excluded by a preset. The last component itself is never judged here, since an event does not say whether it is a file or a directory and a preset may exclude a name as one and keep it as the other (a folder named `credentials`, a file named `.trash`); the walk that follows judges it.
    #[must_use]
    pub fn ignores_change_at(&self, relative: &Path) -> bool {
        let mut path = self.root.clone();
        let mut components = relative.components().peekable();
        while let Some(component) = components.next() {
            path.push(component);
            let last = components.peek().is_none();
            let name_is_temp = component
                .as_os_str()
                .to_str()
                .is_some_and(|name| name.starts_with(TEMP_PREFIX));
            if name_is_temp {
                return true;
            }
            if !last
                && self
                    .presets
                    .iter()
                    .any(|preset| preset.excludes(&path, true))
            {
                return true;
            }
        }
        false
    }

    fn excluded_with(&self, filter: &mut WalkFilter, relative: &Path, is_dir: bool) -> bool {
        let names: Vec<_> = relative.components().collect();
        let mut path = self.root.clone();
        for (index, component) in names.iter().enumerate() {
            path.push(component);
            let last = index + 1 == names.len();
            let name_is_temp = component
                .as_os_str()
                .to_str()
                .is_some_and(|name| name.starts_with(TEMP_PREFIX));
            if name_is_temp || filter.skips(&path, !last || is_dir) {
                return true;
            }
        }
        false
    }

    /// Walk the whole root.
    ///
    /// # Errors
    ///
    /// When the root itself cannot be read.
    pub fn scan(&self, work: &Work) -> anyhow::Result<Scan> {
        self.scan_within(&[PathBuf::new()], work)
    }

    /// Walk only below `paths`, each relative to the root as named on disk (an empty path is the whole root). A path that names a file reports that file; one that names nothing reports nothing.
    ///
    /// # Errors
    ///
    /// When the root itself cannot be read.
    pub fn scan_within(&self, paths: &[PathBuf], work: &Work) -> anyhow::Result<Scan> {
        work.lstat(&self.root)?;
        let mut scan = Scan::default();
        let mut taken: HashMap<String, String> = HashMap::new();
        let mut filter = WalkFilter::new(&self.root, &self.presets);
        for start in paths {
            let start_abs = self.root.join(start);
            if start.as_os_str().is_empty() {
                self.walk(&start_abs, &mut filter, &mut scan, &mut taken, work);
                continue;
            }
            if !self.reached_without_links(start, work) {
                scan.symlinks += 1;
                continue;
            }
            match work.lstat(&start_abs) {
                Ok(metadata) if metadata.is_dir() => {
                    if !self.excluded_with(&mut filter, start, true) {
                        self.walk(&start_abs, &mut filter, &mut scan, &mut taken, work);
                    }
                }
                Ok(metadata) if metadata.is_file() => {
                    if !self.excluded_with(&mut filter, start, false) {
                        record(&mut scan, &mut taken, start, &metadata);
                    }
                }
                Ok(metadata) if metadata.is_symlink() => scan.symlinks += 1,
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => scan
                    .unreadable
                    .push(format!("{}: {error}", start_abs.display())),
            }
        }
        Ok(scan)
    }

    /// Whether every directory above `relative` is a real directory, so `lstat` of it, which follows links in every component but the last, cannot leave the root.
    fn reached_without_links(&self, relative: &Path, work: &Work) -> bool {
        let mut path = self.root.clone();
        let Some(parent) = relative.parent() else {
            return true;
        };
        for component in parent.components() {
            path.push(component);
            match work.lstat(&path) {
                Ok(metadata) if metadata.is_dir() => {}
                // Missing: nothing below it to report, and the lstat that follows finds nothing.
                Err(error) if error.kind() == ErrorKind::NotFound => return true,
                _ => return false,
            }
        }
        true
    }

    fn walk(
        &self,
        top: &Path,
        filter: &mut WalkFilter,
        scan: &mut Scan,
        taken: &mut HashMap<String, String>,
        work: &Work,
    ) {
        let mut walker = walkdir::WalkDir::new(top)
            .follow_links(false)
            .sort_by_file_name()
            .into_iter();
        while let Some(entry) = walker.next() {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    scan.unreadable.push(error.to_string());
                    continue;
                }
            };
            let Ok(relative) = entry.path().strip_prefix(&self.root) else {
                continue;
            };
            if relative.as_os_str().is_empty() {
                continue;
            }
            let kind = entry.file_type();
            if kind.is_symlink() {
                scan.symlinks += 1;
                continue;
            }
            let name_is_temp = entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(TEMP_PREFIX));
            if name_is_temp {
                if kind.is_file() {
                    scan.temporaries.push(relative.to_path_buf());
                }
                continue;
            }
            if filter.skips(entry.path(), kind.is_dir()) {
                if kind.is_dir() {
                    walker.skip_current_dir();
                }
                scan.excluded += 1;
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            match work.lstat(entry.path()) {
                Ok(metadata) => record(scan, taken, relative, &metadata),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => scan
                    .unreadable
                    .push(format!("{}: {error}", entry.path().display())),
            }
        }
    }

    /// Read the file at `relative` whole, refusing a read the file changed under.
    ///
    /// # Errors
    ///
    /// An I/O error other than the file being absent.
    pub fn read_stable(&self, relative: &Path, work: &Work) -> std::io::Result<Stable> {
        let abs = self.root.join(relative);
        let before = match work.lstat(&abs) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Stable::Gone),
            Err(error) => return Err(error),
        };
        if !before.is_file() {
            return Ok(Stable::NotAFile);
        }
        let data = match std::fs::read(&abs) {
            Ok(data) => data,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Stable::Gone),
            Err(error) => return Err(error),
        };
        work.hashed();
        let sha256 = sha256_hex(&data);
        let after = match work.lstat(&abs) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Stable::Gone),
            Err(error) => return Err(error),
        };
        let after = if after.is_file() {
            Some(Stamp::of(&after)?)
        } else {
            None
        };
        Ok(judge(Stamp::of(&before)?, data, sha256, after))
    }
}

/// What a read of `data` (hashed to `sha256`) between a stat giving `before` and one giving `after` (`None` when no longer a regular file) shows: a stable read only when both stats agree and the bytes read are as many as they say.
fn judge(before: Stamp, data: Vec<u8>, sha256: String, after: Option<Stamp>) -> Stable {
    let data_len = u64::try_from(data.len()).unwrap_or(u64::MAX);
    if after != Some(before) || data_len != before.size {
        return Stable::Changing;
    }
    Stable::Read {
        data,
        sha256,
        stamp: before,
    }
}

/// [`Scanner::is_excluded`] for many paths, keeping the `.cascade` files it has read.
#[derive(Debug)]
pub struct Exclusions<'a> {
    scanner: &'a Scanner,
    filter: WalkFilter,
}

impl Exclusions<'_> {
    /// Whether `relative`, a path below the root as named on disk, is left out, as [`Scanner::is_excluded`] says.
    pub fn is_excluded(&mut self, relative: &Path, is_dir: bool) -> bool {
        self.scanner
            .excluded_with(&mut self.filter, relative, is_dir)
    }
}

/// Add the file at `relative` to `scan`, unless its name has no tree path or another file holds its fold key.
fn record(
    scan: &mut Scan,
    taken: &mut HashMap<String, String>,
    relative: &Path,
    metadata: &std::fs::Metadata,
) {
    let path = match tree_path(relative) {
        Ok(path) => path,
        Err(error) => {
            scan.unnamed.push(error);
            return;
        }
    };
    let stamp = match Stamp::of(metadata) {
        Ok(stamp) => stamp,
        Err(error) => {
            scan.unreadable
                .push(format!("{}: {error}", relative.display()));
            return;
        }
    };
    let key = fold_key(&path);
    if let Some(holder) = taken.get(&key) {
        if scan
            .files
            .get(holder)
            .is_some_and(|file| file.disk == relative)
        {
            return;
        }
        scan.collisions
            .push((relative.to_path_buf(), holder.clone()));
        return;
    }
    taken.insert(key, path.clone());
    scan.files.insert(
        path.clone(),
        LocalFile {
            path,
            disk: relative.to_path_buf(),
            stamp,
        },
    );
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
