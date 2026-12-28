//! Named trees of a [`LocalCasLeaseStore`], and overlays on them.
//!
//! A volume is a name whose tree changes with every publication, unlike a root, which always means the same files. An overlay is a volume that keeps only what it changed: the files it wrote and the paths it deleted. The rest shows through from the volume below, either as that was when the overlay was made ([`BaseView::Snapshot`]) or as it is at each read ([`BaseView::LiveLower`]).
//!
//! A reader of the volume below takes no lease and writes nothing of it, so the writer never waits for one and is never revoked.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File};
use std::io;
use std::iter;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use fabric_schema::lease::Digest32;
use fabric_schema::tree::{CAS_CHUNK_BYTES, MerkleTree, TreeDiff, TreeFileEntry};
use fabric_traits::{FabricError, FabricResult};
use minicbor::{Decode, Encode};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::Notify;

use crate::trees::{failed, is_executable};
use crate::{LocalCasLeaseStore, TEMPORARY_FILES, encode_hex, matches_filter, write_file_durable};

/// The most live overlays that can lie on one another. A snapshot overlay starts again from none.
pub const MAX_OVERLAY_DEPTH: u32 = 16;

/// Directory of the records. Not `volumes`, in which `fabric-checkpoint` kept its manifests, and a store may come from there.
pub const VOLUMES: &str = "names";

/// What an overlay shows of the volume below where it changed nothing itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseView {
    /// The files that the volume had when the overlay was made.
    Snapshot,
    /// The files that the volume has at each read.
    LiveLower,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
enum Lower {
    #[n(0)]
    Tree(#[n(0)] Digest32),
    #[n(1)]
    Volume(#[n(0)] String),
}

/// The stored state of a volume.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct VolumeRecord {
    #[n(1)]
    name: String,
    /// How often the volume was changed.
    #[n(2)]
    version: u64,
    /// Only an overlay has one.
    #[n(3)]
    lower: Option<Lower>,
    /// The files of the volume, or of an overlay those that it wrote.
    #[n(4)]
    upper: Digest32,
    /// The paths that an overlay deleted.
    #[n(5)]
    whiteouts: BTreeSet<String>,
    /// How many live overlays lie on one another here, this one included.
    #[n(6)]
    depth: u32,
}

/// The files that one volume of a stack has itself.
#[derive(Debug, Clone)]
struct Layer {
    upper: Arc<MerkleTree>,
    whiteouts: BTreeSet<String>,
}

impl Layer {
    /// Whether the volumes below show nothing at `path`: it was written or deleted here, or a file here takes the place of a directory of it or the other way round.
    fn hides(&self, path: &str) -> bool {
        let files = &self.upper.files;
        let below = format!("{path}/");
        self.whiteouts.contains(path)
            || files.contains_key(path)
            || path
                .match_indices('/')
                .any(|(end, _)| path.get(..end).is_some_and(|dir| files.contains_key(dir)))
            || files
                .range(below.clone()..)
                .next()
                .is_some_and(|(next, _)| next.starts_with(&below))
    }
}

/// How much a [`VolumeView`] has read from the store.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewReads {
    /// Records of volumes, one of each volume of the stack for every look at it.
    pub records: u64,
    pub trees: u64,
    pub chunks: u64,
    pub chunk_bytes: u64,
}

#[derive(Debug, Default)]
struct ViewState {
    /// Trees of the stack at the last look. A root never means other files, so they stay valid.
    trees: BTreeMap<[u8; 32], Arc<MerkleTree>>,
    reads: ViewReads,
}

/// A read-only view of a volume, live where the volume is.
#[derive(Debug)]
pub struct VolumeView<'a> {
    store: &'a LocalCasLeaseStore,
    name: String,
    state: Mutex<ViewState>,
}

/// Wakes when a volume, or one that shows through it, changes.
///
/// It only watches the records, so it holds up no writer. A change by another process of the host counts too.
pub struct VolumeSubscription<'a> {
    store: &'a LocalCasLeaseStore,
    name: String,
    seen: Vec<(String, u64)>,
    changed: Arc<Notify>,
    _watcher: RecommendedWatcher,
}

impl fmt::Debug for VolumeSubscription<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VolumeSubscription")
            .field("name", &self.name)
            .field("seen", &self.seen)
            .finish_non_exhaustive()
    }
}

impl LocalCasLeaseStore {
    fn volume_file(name: &str) -> String {
        format!(
            "{}.cbor",
            encode_hex(blake3::hash(name.as_bytes()).as_bytes())
        )
    }

    fn volumes_dir(&self) -> PathBuf {
        self.root_dir.join(VOLUMES)
    }

    fn load_volume(&self, name: &str) -> FabricResult<Option<VolumeRecord>> {
        let path = self.volumes_dir().join(Self::volume_file(name));
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(FabricError::Transport(format!("read volume '{name}': {e}"))),
        };
        minicbor::decode(&bytes)
            .map(Some)
            .map_err(|e| FabricError::InvalidState(format!("decode volume '{name}': {e}")))
    }

    fn known_volume(&self, name: &str) -> FabricResult<VolumeRecord> {
        self.load_volume(name)?
            .ok_or_else(|| FabricError::NotFound(format!("volume '{name}'")))
    }

    fn store_volume(&self, record: &VolumeRecord) -> FabricResult<()> {
        let bytes = minicbor::to_vec(record)
            .map_err(|e| FabricError::InvalidState(format!("encode a volume: {e}")))?;
        write_file_durable(
            &self.volumes_dir(),
            &Self::volume_file(&record.name),
            &bytes,
        )
    }

    /// Runs `change`, which reads and replaces the record of a volume, with no other writer of the host in between. Readers do not wait for it.
    fn change_volume<T>(&self, change: impl FnOnce() -> FabricResult<T>) -> FabricResult<T> {
        // Beside the records and not among them, so that it wakes no subscription.
        let path = self.root_dir.join("names.lock");
        let lock = File::create(&path).map_err(|e| failed(&path, &e))?;
        // Until `lock` is closed, which a crash does too.
        lock.lock().map_err(|e| failed(&path, &e))?;
        change()
    }

    /// Gives the volume `name` the files of the tree `root`, and makes the volume if there is none. Returns its version, which grows by one with each change.
    ///
    /// # Errors
    /// `FabricError::NotFound` for a root that the store does not have, and `FabricError::InvalidState` for an overlay, which [`Self::commit_overlay`] changes.
    pub fn publish_volume(&self, name: &str, root: Digest32) -> FabricResult<u64> {
        if !self.has_tree(root)? {
            return Err(FabricError::NotFound(format!(
                "tree {}",
                encode_hex(&root.0)
            )));
        }
        self.change_volume(|| {
            let before = self.load_volume(name)?;
            if before.as_ref().is_some_and(|volume| volume.lower.is_some()) {
                return Err(FabricError::InvalidState(format!(
                    "volume '{name}' is an overlay"
                )));
            }
            let version = before.map_or(0, |volume| volume.version).saturating_add(1);
            self.store_volume(&VolumeRecord {
                name: name.to_owned(),
                version,
                lower: None,
                upper: root,
                whiteouts: BTreeSet::new(),
                depth: 0,
            })?;
            Ok(version)
        })
    }

    /// Makes the volume `name`, which shows the volume `of` and has changed nothing yet.
    ///
    /// # Errors
    /// `FabricError::Denied` for a live overlay on [`MAX_OVERLAY_DEPTH`] others, `FabricError::NotFound` if there is no volume `of`, and `FabricError::AlreadyExists` if there is one with the name.
    pub fn create_overlay(&self, name: &str, of: &str, base: BaseView) -> FabricResult<()> {
        self.change_volume(|| {
            let below = self.known_volume(of)?;
            if self.load_volume(name)?.is_some() {
                return Err(FabricError::AlreadyExists(format!("volume '{name}'")));
            }
            let (lower, depth) = match base {
                BaseView::Snapshot => {
                    let files = self.volume_view(of).tree()?;
                    (Lower::Tree(self.store_tree(&files)?), 0)
                }
                BaseView::LiveLower if below.depth >= MAX_OVERLAY_DEPTH => {
                    return Err(FabricError::Denied(format!(
                        "a live overlay on {} others exceeds max_overlay_depth ({MAX_OVERLAY_DEPTH})",
                        below.depth
                    )));
                }
                BaseView::LiveLower => (Lower::Volume(of.to_owned()), below.depth.saturating_add(1)),
            };
            self.store_volume(&VolumeRecord {
                name: name.to_owned(),
                version: 1,
                lower: Some(lower),
                upper: self.store_tree(&MerkleTree::default())?,
                whiteouts: BTreeSet::new(),
                depth,
            })
        })
    }

    /// Keeps in the overlay `name` what its user changed, which is what differs between the tree `seen`, the files that the user was shown, and `now`. The volume below is not touched.
    ///
    /// Of the paths that differ, only those that the globs admit are kept. Returns `seen` with the kept changes, so what still differs from it are the changes that were not kept.
    pub fn commit_overlay(
        &self,
        name: &str,
        seen: Digest32,
        now: Digest32,
        include_globs: &[String],
        exclude_globs: &[String],
    ) -> FabricResult<Digest32> {
        let now = self.load_tree(now)?;
        let mut seen = self.load_tree(seen)?;
        let diff = seen.diff(&now);
        let kept = |path: &&String| matches_filter(path, include_globs, exclude_globs);
        self.change_volume(|| {
            let mut volume = self.known_volume(name)?;
            if volume.lower.is_none() {
                return Err(FabricError::InvalidState(format!(
                    "volume '{name}' is no overlay"
                )));
            }
            let mut upper = self.load_tree(volume.upper)?;
            for path in diff.added.iter().chain(&diff.modified).filter(kept) {
                if let Some(entry) = now.files.get(path) {
                    seen.files.insert(path.clone(), entry.clone());
                    upper.files.insert(path.clone(), entry.clone());
                    volume.whiteouts.remove(path);
                }
            }
            for path in diff.removed.iter().filter(kept) {
                seen.files.remove(path);
                upper.files.remove(path);
                volume.whiteouts.insert(path.clone());
            }
            volume.upper = self.store_tree(&upper)?;
            volume.version = volume.version.saturating_add(1);
            self.store_volume(&volume)?;
            self.store_tree(&seen)
        })
    }

    /// The volume `name` as it is at each read. That there is none shows at the first.
    #[must_use]
    pub fn volume_view(&self, name: &str) -> VolumeView<'_> {
        VolumeView {
            store: self,
            name: name.to_owned(),
            state: Mutex::default(),
        }
    }

    /// Watches the volume `name` and those that show through it from now on.
    pub fn subscribe_volume(&self, name: &str) -> FabricResult<VolumeSubscription<'_>> {
        let changed = Arc::new(Notify::new());
        let wake = Arc::clone(&changed);
        let unwatched =
            |e: notify::Error| FabricError::Transport(format!("watch the volumes: {e}"));
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            // The look that a wake leads to opens the records, so it must not count as a change itself. An error may hide a change, so it wakes too.
            if event.map_or(true, |event| !event.kind.is_access()) {
                wake.notify_one();
            }
        })
        .map_err(unwatched)?;
        watcher
            .watch(&self.volumes_dir(), RecursiveMode::NonRecursive)
            .map_err(unwatched)?;
        // After the watch began, so that no change is missed between the two.
        let seen = self.versions(name)?;
        Ok(VolumeSubscription {
            store: self,
            name: name.to_owned(),
            seen,
            changed,
            _watcher: watcher,
        })
    }

    /// The records from the volume `name` down to the one that has no live volume below.
    fn stack(&self, name: &str) -> FabricResult<Vec<VolumeRecord>> {
        let mut stack = vec![self.known_volume(name)?];
        while let Some(VolumeRecord {
            lower: Some(Lower::Volume(below)),
            ..
        }) = stack.last()
        {
            let below = self.known_volume(below)?;
            stack.push(below);
        }
        Ok(stack)
    }

    fn versions(&self, name: &str) -> FabricResult<Vec<(String, u64)>> {
        let stack = self.stack(name)?;
        Ok(stack
            .into_iter()
            .map(|volume| (volume.name, volume.version))
            .collect())
    }
}

impl VolumeSubscription<'_> {
    /// Waits until the volume differs from what it was when this last returned, or when the subscription began. Changes in between count as one.
    pub async fn changed(&mut self) -> FabricResult<()> {
        loop {
            let now = self.store.versions(&self.name)?;
            if now != self.seen {
                self.seen = now;
                return Ok(());
            }
            self.changed.notified().await;
        }
    }
}

impl VolumeView<'_> {
    fn state(&self) -> MutexGuard<'_, ViewState> {
        // The state is a cache and counters, sound after a panic of another holder.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What this view has read from the store so far.
    #[must_use]
    pub fn reads(&self) -> ViewReads {
        self.state().reads
    }

    /// The layers of the volume now, the newest first.
    fn layers(&self) -> FabricResult<Vec<Layer>> {
        let stack = self.store.stack(&self.name)?;
        let mut state = self.state();
        state.reads.records = state.reads.records.saturating_add(stack.len() as u64);
        let mut trees = BTreeMap::new();
        let mut layers = Vec::with_capacity(stack.len().saturating_add(1));
        for volume in stack {
            let base = match volume.lower {
                Some(Lower::Tree(root)) => Some((root, BTreeSet::new())),
                Some(Lower::Volume(_)) | None => None,
            };
            for (root, whiteouts) in iter::once((volume.upper, volume.whiteouts)).chain(base) {
                let known = trees.get(&root.0).or_else(|| state.trees.get(&root.0));
                let upper = if let Some(tree) = known {
                    Arc::clone(tree)
                } else {
                    state.reads.trees = state.reads.trees.saturating_add(1);
                    Arc::new(self.store.load_tree(root)?)
                };
                trees.insert(root.0, Arc::clone(&upper));
                layers.push(Layer { upper, whiteouts });
            }
        }
        state.trees = trees;
        Ok(layers)
    }

    /// The file at `path` now, `None` if there is none.
    pub fn lookup(&self, path: &str) -> FabricResult<Option<TreeFileEntry>> {
        for layer in self.layers()? {
            if let Some(entry) = layer.upper.files.get(path) {
                return Ok(Some(entry.clone()));
            }
            if layer.hides(path) {
                return Ok(None);
            }
        }
        Ok(None)
    }

    /// At most `len` bytes of the file at `path` from `offset` on, fewer at its end. Reads only the chunks that hold them.
    ///
    /// # Errors
    /// `FabricError::NotFound` if there is no such file.
    pub fn read(&self, path: &str, offset: u64, len: u64) -> FabricResult<Vec<u8>> {
        let entry = self
            .lookup(path)?
            .ok_or_else(|| FabricError::NotFound(format!("{path} in volume '{}'", self.name)))?;
        let end = offset.saturating_add(len).min(entry.size_bytes);
        let mut content = Vec::new();
        let chunk_len = CAS_CHUNK_BYTES as u64;
        let mut start = 0_u64;
        for digest in &entry.chunks {
            let next = start.saturating_add(chunk_len);
            if start < end && next > offset {
                let chunk = self.store.get_chunk_verified(*digest)?;
                {
                    let mut state = self.state();
                    state.reads.chunks = state.reads.chunks.saturating_add(1);
                    state.reads.chunk_bytes =
                        state.reads.chunk_bytes.saturating_add(chunk.len() as u64);
                }
                let within = |at: u64| usize::try_from(at.clamp(start, next).saturating_sub(start));
                let (from, to) = (within(offset), within(end));
                let part = from
                    .ok()
                    .zip(to.ok())
                    .and_then(|(from, to)| chunk.get(from..to));
                content.extend_from_slice(part.ok_or_else(|| {
                    FabricError::InvalidState(format!(
                        "a chunk of {path} is shorter than its place"
                    ))
                })?);
            }
            start = next;
        }
        Ok(content)
    }

    /// Every file of the volume now.
    pub fn tree(&self) -> FabricResult<MerkleTree> {
        let mut merged = MerkleTree::default();
        // From the lowest layer up.
        for layer in self.layers()?.into_iter().rev() {
            merged.files.retain(|path, _| !layer.hides(path));
            let files = layer.upper.files.iter();
            merged
                .files
                .extend(files.map(|(path, entry)| (path.clone(), entry.clone())));
        }
        Ok(merged)
    }

    /// Keeps the files of the volume now as a tree, and returns its root.
    pub fn snapshot(&self) -> FabricResult<Digest32> {
        self.store.store_tree(&self.tree()?)
    }

    /// Brings `dir`, a directory that has shown the tree `seen` and that its user has written to since, up to the volume. Returns the tree that `dir` now shows where its user changed nothing, and what was brought.
    ///
    /// A path that the user wrote or deleted is left as it is, and keeps its place in `seen`, so that [`LocalCasLeaseStore::commit_overlay`] still finds the change. Only the paths that changed in the volume are read. A write that the user makes between the look at a file and its replacement is lost, as a plain directory cannot exclude it.
    pub fn refresh_directory(
        &self,
        dir: &Path,
        seen: Digest32,
    ) -> FabricResult<(Digest32, TreeDiff)> {
        let mut shown = self.store.load_tree(seen)?;
        let now = self.tree()?;
        let mut brought = shown.diff(&now);
        // Removals first, because a file may take the place of a directory.
        let mut apply = |paths: &mut Vec<String>| -> FabricResult<()> {
            let mut kept = Vec::with_capacity(paths.len());
            for path in std::mem::take(paths) {
                let at = dir.join(&path);
                if !shows(&at, shown.files.get(&path))? {
                    continue;
                }
                if let Some(entry) = now.files.get(&path) {
                    if !self.store.replace_file(dir, &at, entry)? {
                        continue;
                    }
                    shown.files.insert(path.clone(), entry.clone());
                } else {
                    remove_file(dir, &at)?;
                    shown.files.remove(&path);
                }
                kept.push(path);
            }
            *paths = kept;
            Ok(())
        };
        apply(&mut brought.removed)?;
        apply(&mut brought.modified)?;
        apply(&mut brought.added)?;
        Ok((self.store.store_tree(&shown)?, brought))
    }
}

/// The user of the directory runs while it is brought up to date, so what was there a moment ago may be gone.
fn is_gone(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// Removes a file and the directories below `dir` that it leaves empty.
fn remove_file(dir: &Path, at: &Path) -> FabricResult<()> {
    if let Err(e) = fs::remove_file(at)
        && !is_gone(&e)
    {
        return Err(failed(at, &e));
    }
    for parent in at.ancestors().skip(1).take_while(|parent| *parent != dir) {
        // Refused for a directory with something in it.
        if fs::remove_dir(parent).is_err() {
            break;
        }
    }
    Ok(())
}

/// Whether `at` holds the file `expected`, or nothing if that is `None`.
fn shows(at: &Path, expected: Option<&TreeFileEntry>) -> FabricResult<bool> {
    let looked = at.symlink_metadata().and_then(|found| {
        let Some(expected) = expected.filter(|_| found.is_file()) else {
            return Ok(false);
        };
        Ok(is_executable(at)? == expected.executable
            && *blake3::hash(&fs::read(at)?).as_bytes() == expected.file_digest.0)
    });
    match looked {
        Err(e) if is_gone(&e) => Ok(expected.is_none()),
        looked => looked.map_err(|e| failed(at, &e)),
    }
}

impl LocalCasLeaseStore {
    /// Puts the file `entry` at `at` in one step. Returns false if the user of `dir` has something else in the place of one of its directories, or removes one meanwhile.
    fn replace_file(&self, dir: &Path, at: &Path, entry: &TreeFileEntry) -> FabricResult<bool> {
        let Some(parent) = at.parent() else {
            return Ok(false);
        };
        let taken = parent
            .ancestors()
            .take_while(|ancestor| *ancestor != dir)
            .any(|ancestor| {
                ancestor
                    .symlink_metadata()
                    .is_ok_and(|found| !found.is_dir())
            });
        if taken {
            return Ok(false);
        }
        fs::create_dir_all(parent).map_err(|e| failed(parent, &e))?;
        let sequence = TEMPORARY_FILES.fetch_add(1, Ordering::Relaxed);
        let staged = parent.join(format!(".cascade.{}.{sequence}.tmp", std::process::id()));
        let written = self
            .write_entry(entry, &staged)
            .and_then(|()| fs::rename(&staged, at).map_err(|e| failed(at, &e)));
        if written.is_err() {
            // The failure is the one to report.
            let _ = fs::remove_file(&staged);
            if !parent.is_dir() {
                return Ok(false);
            }
        }
        written.map(|()| true)
    }
}
