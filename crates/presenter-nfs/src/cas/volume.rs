//! A writable volume whose durable copy is in a [`CasLeaseStore`].

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::UNIX_EPOCH;

use fabric_schema::lease::{Digest32, LeaseRecord};
use fabric_schema::tree::CAS_CHUNK_BYTES;
use fabric_traits::{CasLeaseStore, FabricError, FabricResult};
use tokio::runtime::Handle;

use super::record::{
    Blob, DirectoryRecord, EntryRecord, FileRecord, corrupt, joined, load_chunks, split_digests,
};
use crate::nfs::directory_volume::DirectoryVolume;
use crate::nfs::volume::{
    AttributeChange, Attributes, Space, Stability, Volume, VolumeError, VolumeResult, child_path,
};

const CHUNK_BYTES: u32 = 4096;
const CHUNK: u64 = CHUNK_BYTES as u64;
const _: () = assert!(CHUNK_BYTES as usize == CAS_CHUNK_BYTES);

/// The name of the file that holds the root of the last commit.
const HEAD: &str = "head";

/// A directory that holds the files as they are, and the store that holds them as they were at the last commit.
///
/// A commit writes the chunks that changed, then the root of the volume with [`CasLeaseStore::commit_extents_fenced`], so it is durable only while the lease holds, and in the way that the store makes a commit durable (`F_FULLFSYNC` on APFS). A commit that fails leaves its changes for the next one.
///
/// The methods of [`Volume`] run futures on the runtime of [`Self::open`], so call them on a thread that may block.
#[derive(Debug)]
pub struct CasVolume {
    files: DirectoryVolume,
    head: PathBuf,
    runtime: Handle,
    state: Mutex<State>,
}

struct State {
    store: Arc<dyn CasLeaseStore>,
    lease: LeaseRecord,
    root: Directory,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("lease", &self.lease)
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

/// A directory as the next commit will store it.
#[derive(Debug, Default)]
struct Directory {
    entries: BTreeMap<String, Entry>,
    /// Its record in the store, until something below it changes.
    stored: Option<Blob>,
}

#[derive(Debug)]
enum Entry {
    Directory(Directory),
    File(StoredFile),
}

/// A file as the last commit stored it, and which of its chunks have changed since.
#[derive(Debug)]
struct StoredFile {
    record: FileRecord,
    chunks: Vec<Digest32>,
    changed: BTreeSet<u64>,
}

fn names(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|name| !name.is_empty())
}

fn split(path: &str) -> VolumeResult<(&str, &str)> {
    path.rsplit_once('/').ok_or(VolumeError::Invalid)
}

impl Directory {
    /// The directory at `path`, whose record and those above it are taken to be out of date.
    fn change(&mut self, path: &str) -> VolumeResult<&mut Self> {
        let mut directory = self;
        directory.stored = None;
        for name in names(path) {
            directory = match directory.entries.get_mut(name) {
                Some(Entry::Directory(below)) => below,
                Some(Entry::File(_)) => return Err(VolumeError::NotDirectory),
                None => return Err(VolumeError::NotFound),
            };
            directory.stored = None;
        }
        Ok(directory)
    }

    /// The file at `path`, for a change that the next commit stores.
    fn file(&mut self, path: &str) -> VolumeResult<&mut StoredFile> {
        let (parent, name) = split(path)?;
        match self.change(parent)?.entries.get_mut(name) {
            Some(Entry::File(file)) => Ok(file),
            Some(Entry::Directory(_)) => Err(VolumeError::IsDirectory),
            None => Err(VolumeError::NotFound),
        }
    }

    async fn store(&mut self, store: &dyn CasLeaseStore) -> FabricResult<Blob> {
        if let Some(stored) = self.stored {
            return Ok(stored);
        }
        let mut record = DirectoryRecord::new();
        for (name, entry) in &mut self.entries {
            let entry = match entry {
                Entry::File(file) => EntryRecord::File(file.record.clone()),
                Entry::Directory(directory) => {
                    EntryRecord::Directory(Box::pin(directory.store(store)).await?)
                }
            };
            record.insert(name.clone(), entry);
        }
        let encoded = minicbor::to_vec(&record)
            .map_err(|e| FabricError::InvalidState(format!("encode a directory: {e}")))?;
        let stored = Blob::store(store, &encoded).await?;
        self.stored = Some(stored);
        Ok(stored)
    }

    /// Loads the record `stored` and writes the files that it describes below `path`.
    async fn load(
        store: &dyn CasLeaseStore,
        stored: Blob,
        files: &DirectoryVolume,
        path: &str,
    ) -> FabricResult<Self> {
        let record: DirectoryRecord = minicbor::decode(&stored.load(store).await?)
            .map_err(|e| corrupt(&format!("a directory: {e}")))?;
        let mut entries = BTreeMap::new();
        for (name, entry) in record {
            // A record must not lead out of the directory, whoever made it.
            if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\0']) {
                return Err(corrupt("an entry has a name that is a path"));
            }
            let path = child_path(path, &name);
            let entry = match entry {
                EntryRecord::Directory(blob) => {
                    files.create_dir(&path).map_err(|e| failed(&path, e))?;
                    Entry::Directory(Box::pin(Self::load(store, blob, files, &path)).await?)
                }
                EntryRecord::File(record) => {
                    let chunks = split_digests(&record.chunks.load(store).await?)?;
                    let content = load_chunks(store, &chunks).await?;
                    if content.len() as u64 != record.size {
                        return Err(corrupt("a file has another size than its record"));
                    }
                    fs::write(files.host_path(&path), content)
                        .map_err(|e| failed(&path, e.into()))?;
                    let change = AttributeChange {
                        size: None,
                        executable: Some(record.executable),
                        modified: Some(record.modified.into()),
                    };
                    files
                        .set_attributes(&path, &change)
                        .map_err(|e| failed(&path, e))?;
                    Entry::File(StoredFile {
                        record,
                        chunks,
                        changed: BTreeSet::new(),
                    })
                }
            };
            entries.insert(name, entry);
        }
        Ok(Self {
            entries,
            stored: Some(stored),
        })
    }

    /// Stores what is below `path`, which the store may have in another form already.
    async fn scan(
        store: &dyn CasLeaseStore,
        files: &DirectoryVolume,
        path: &str,
    ) -> FabricResult<Self> {
        let mut entries = BTreeMap::new();
        for name in files.list(path).map_err(|e| failed(path, e))? {
            let path = child_path(path, &name);
            let attributes = files.attributes(&path).map_err(|e| failed(&path, e))?;
            let entry = if attributes.is_dir {
                Entry::Directory(Box::pin(Self::scan(store, files, &path)).await?)
            } else {
                let mut file = StoredFile::empty(store).await?;
                file.store(store, files, &path).await?;
                Entry::File(file)
            };
            entries.insert(name, entry);
        }
        Ok(Self {
            entries,
            stored: None,
        })
    }

    /// The paths of the files with changes that are not stored.
    fn changed(&self, path: &str) -> Vec<String> {
        self.entries
            .iter()
            .flat_map(|(name, entry)| {
                let path = child_path(path, name);
                match entry {
                    Entry::Directory(directory) => directory.changed(&path),
                    Entry::File(file) if file.changed.is_empty() => Vec::new(),
                    Entry::File(_) => vec![path],
                }
            })
            .collect()
    }
}

fn failed(path: &str, error: VolumeError) -> FabricError {
    FabricError::Transport(format!("{path}: {error:?}"))
}

impl StoredFile {
    async fn empty(store: &dyn CasLeaseStore) -> FabricResult<Self> {
        Ok(Self {
            record: FileRecord {
                size: 0,
                executable: false,
                modified: UNIX_EPOCH.into(),
                chunks: Blob::store(store, &[]).await?,
            },
            chunks: Vec::new(),
            changed: BTreeSet::new(),
        })
    }

    fn mark(&mut self, offset: u64, len: u64) {
        if len > 0 {
            self.changed
                .extend(offset / CHUNK..=(offset + len - 1) / CHUNK);
        }
    }

    /// Stores the chunks of the file at `path` that differ from the last commit.
    async fn store(
        &mut self,
        store: &dyn CasLeaseStore,
        files: &DirectoryVolume,
        path: &str,
    ) -> FabricResult<()> {
        let attributes = files.attributes(path).map_err(|e| failed(path, e))?;
        let count = attributes.size.div_ceil(CHUNK);
        if attributes.size != self.record.size {
            // The chunk at the end of the shorter file is cut or filled up, and those after it are new or gone.
            self.changed
                .extend(attributes.size.min(self.record.size) / CHUNK..count);
        }
        self.changed.retain(|index| *index < count);
        let mut chunks = self.chunks.clone();
        chunks.resize(
            usize::try_from(count).map_err(|_| corrupt("a file is too long"))?,
            Digest32([0; 32]),
        );
        for index in &self.changed {
            let data = files
                .read(path, index * CHUNK, CHUNK_BYTES)
                .map_err(|e| failed(path, e))?;
            let digest = store.put_chunk(&data).await?;
            if let Some(chunk) = usize::try_from(*index)
                .ok()
                .and_then(|index| chunks.get_mut(index))
            {
                *chunk = digest;
            }
        }
        let list = if chunks == self.chunks {
            self.record.chunks
        } else {
            Blob::store(store, &joined(&chunks)).await?
        };
        self.record = FileRecord {
            size: attributes.size,
            executable: attributes.executable,
            modified: attributes.modified.unwrap_or(UNIX_EPOCH).into(),
            chunks: list,
        };
        self.chunks = chunks;
        self.changed.clear();
        Ok(())
    }
}

impl CasVolume {
    /// Opens the volume of `lease` in the directory `state`, which belongs to the volume alone.
    ///
    /// A volume that was open before goes on from its last commit. A new one starts as the snapshot `base` of the store.
    ///
    /// # Errors
    ///
    /// Fails when the store has no snapshot `base`, when the lease does not hold, or when the store or the directory fails.
    pub async fn open(
        store: Arc<dyn CasLeaseStore>,
        base: Digest32,
        lease: LeaseRecord,
        state: &Path,
    ) -> FabricResult<Self> {
        let host = |e: std::io::Error| FabricError::Transport(format!("volume directory: {e}"));
        fs::create_dir_all(state).map_err(host)?;
        let head = state.join(HEAD);
        let staging = state.join("files");
        let files = DirectoryVolume::scratch(&staging);
        let committed = match fs::read(&head) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(host(error)),
        };
        let root = if let Some(bytes) = committed {
            let root = bytes
                .try_into()
                .map_err(|_| corrupt("the head has another length than a digest"))?;
            let length = Blob::ENCODED_BYTES as u64;
            let extent = store.fetch_range(Digest32(root), 0, length).await?;
            let blob = Blob::from_bytes(&extent)
                .ok_or_else(|| corrupt("the root has another length than a record's name"))?;
            // What was written after the last commit was never promised to anyone.
            if staging.exists() {
                fs::remove_dir_all(&staging).map_err(host)?;
            }
            fs::create_dir(&staging).map_err(host)?;
            Directory::load(store.as_ref(), blob, &files, "/").await?
        } else {
            store.materialise_tree(base, &staging).await?;
            Directory::scan(store.as_ref(), &files, "/").await?
        };
        let mut state = State { store, lease, root };
        state.commit(&head).await?;
        Ok(Self {
            files,
            head,
            runtime: Handle::current(),
            state: Mutex::new(state),
        })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // A panic leaves at most a change that the next commit stores.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Goes on under a renewed lease.
    ///
    /// # Errors
    ///
    /// Fails for a lease of something else.
    pub fn renew(&self, mut lease: LeaseRecord) -> FabricResult<()> {
        let mut state = self.state();
        if lease.lease_id != state.lease.lease_id {
            return Err(FabricError::Denied(
                "the lease is not that of the volume".into(),
            ));
        }
        // Each commit advances the fence, of which the renewed record may not know.
        lease.fencing_token = lease.fencing_token.max(state.lease.fencing_token);
        state.lease = lease;
        Ok(())
    }

    /// Commits every file, then stores a snapshot of the volume and returns its root.
    ///
    /// # Errors
    ///
    /// Fails when the lease does not hold any more, or when the store fails.
    pub fn snapshot(&self) -> FabricResult<Digest32> {
        let mut state = self.state();
        self.runtime.block_on(async {
            for path in state.root.changed("/") {
                state.store_file(&self.files, &path).await?;
            }
            state.commit(&self.head).await?;
            state.store.ingest_tree(&self.files.host_path("/")).await
        })
    }

    /// Runs `change` on the files and on what the next commit stores, and commits it.
    fn change(
        &self,
        change: impl FnOnce(&DirectoryVolume, &mut State) -> VolumeResult<()>,
    ) -> VolumeResult<()> {
        let mut state = self.state();
        change(&self.files, &mut state)?;
        self.runtime
            .block_on(state.commit(&self.head))
            .map_err(|e| commit_error(&e))
    }
}

/// A client learns only that its data is not durable.
fn commit_error(error: &FabricError) -> VolumeError {
    tracing::warn!(%error, "NFS volume cannot commit");
    VolumeError::Io
}

impl State {
    async fn store_file(&mut self, files: &DirectoryVolume, path: &str) -> FabricResult<()> {
        let file = self.root.file(path).map_err(|e| failed(path, e))?;
        file.store(self.store.as_ref(), files, path).await
    }

    /// Makes the volume as `root` describes it durable.
    async fn commit(&mut self, head: &Path) -> FabricResult<()> {
        let blob = self.root.store(self.store.as_ref()).await?;
        let committed = self
            .store
            .commit_extents_fenced(&self.lease, &[(0, blob.to_bytes())])
            .await?;
        self.lease.fencing_token = committed.applied_fence;
        replace(head, &committed.new_cas_root.0)
            .map_err(|e| FabricError::Transport(format!("write the head of the volume: {e}")))
    }
}

/// Durably replaces the file at `path`: after a crash it has the old content or the new.
fn replace(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let next = path.with_extension("next");
    let mut file = File::create(&next)?;
    file.write_all(content)?;
    file.sync_all()?;
    fs::rename(&next, path)?;
    path.parent()
        .map_or(Ok(()), |parent| File::open(parent)?.sync_all())
}

impl Volume for CasVolume {
    fn writable(&self) -> bool {
        true
    }

    fn space(&self) -> VolumeResult<Space> {
        self.files.space()
    }

    fn attributes(&self, path: &str) -> VolumeResult<Attributes> {
        self.files.attributes(path)
    }

    fn list(&self, path: &str) -> VolumeResult<Vec<String>> {
        self.files.list(path)
    }

    fn read(&self, path: &str, offset: u64, len: u32) -> VolumeResult<Vec<u8>> {
        self.files.read(path, offset, len)
    }

    fn write(
        &self,
        path: &str,
        offset: u64,
        data: &[u8],
        durable: bool,
    ) -> VolumeResult<Stability> {
        {
            let mut state = self.state();
            let file = state.root.file(path)?;
            self.files.write(path, offset, data, false)?;
            file.mark(offset, data.len() as u64);
        }
        if durable {
            self.commit(path)?;
            Ok(Stability::Durable)
        } else {
            Ok(Stability::Unstable)
        }
    }

    fn commit(&self, path: &str) -> VolumeResult<()> {
        let mut state = self.state();
        self.runtime
            .block_on(async {
                state.store_file(&self.files, path).await?;
                state.commit(&self.head).await
            })
            .map_err(|e| commit_error(&e))
    }

    fn create_file(&self, path: &str) -> VolumeResult<()> {
        self.change(|files, state| {
            let (parent, name) = split(path)?;
            let store = Arc::clone(&state.store);
            let empty = self.runtime.block_on(StoredFile::empty(store.as_ref()));
            let mut file = empty.map_err(|e| commit_error(&e))?;
            files.create_file(path)?;
            self.runtime
                .block_on(file.store(store.as_ref(), files, path))
                .map_err(|e| commit_error(&e))?;
            state
                .root
                .change(parent)?
                .entries
                .insert(name.to_owned(), Entry::File(file));
            Ok(())
        })
    }

    fn create_dir(&self, path: &str) -> VolumeResult<()> {
        self.change(|files, state| {
            let (parent, name) = split(path)?;
            files.create_dir(path)?;
            state
                .root
                .change(parent)?
                .entries
                .insert(name.to_owned(), Entry::Directory(Directory::default()));
            Ok(())
        })
    }

    /// As every change of attributes, one of a file is durable with the rest of that file. Those of a directory are not kept.
    fn set_attributes(&self, path: &str, change: &AttributeChange) -> VolumeResult<()> {
        self.files.set_attributes(path, change)?;
        if self.files.attributes(path)?.is_dir {
            Ok(())
        } else {
            self.commit(path)
        }
    }

    fn remove(&self, path: &str) -> VolumeResult<()> {
        self.change(|files, state| {
            let (parent, name) = split(path)?;
            files.remove(path)?;
            state.root.change(parent)?.entries.remove(name);
            Ok(())
        })
    }

    fn rename(&self, from: &str, to: &str) -> VolumeResult<()> {
        self.change(|files, state| {
            let ((from_parent, from_name), (to_parent, to_name)) = (split(from)?, split(to)?);
            files.rename(from, to)?;
            let moved = state
                .root
                .change(from_parent)?
                .entries
                .remove(from_name)
                .ok_or(VolumeError::NotFound)?;
            state
                .root
                .change(to_parent)?
                .entries
                .insert(to_name.to_owned(), moved);
            Ok(())
        })
    }
}
