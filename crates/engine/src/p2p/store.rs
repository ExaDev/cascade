//! Content-addressed block store.
//!
//! Blocks are stored under `~/.config/cascade/blocks/` using a sharded
//! directory layout: `blocks/{hash_prefix}/{hash}.blk` where `hash_prefix`
//! is the first two hex characters of the SHA-256 digest.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use tokio::io::AsyncWriteExt;

use crate::p2p::block::{BlockHash, FileBlocks, split_data};

/// Default root directory for block storage.
const BLOCKS_DIR_NAME: &str = "blocks";

/// Content-addressed block store.
///
/// Stores blocks on disk in a sharded directory layout and maintains an
/// in-memory index mapping file IDs to their block descriptions.
#[derive(Debug)]
pub struct BlockStore {
    root: PathBuf,
    /// The bytes the stored blocks take, once counted; see
    /// [`Self::tracked_bytes`].
    tracked: std::sync::Mutex<Option<u64>>,
}

/// Directory under the blocks root where blocks are written before being
/// moved into place; see [`BlockStore::store_block`].
const PARTIAL_DIR_NAME: &str = "partial";

/// Age past which a partial block is taken to be from an interrupted write.
///
/// Writing one block takes a fraction of a second, so an hour leaves a wide
/// margin over a write still in progress.
pub const STALE_PARTIAL_AGE: std::time::Duration = std::time::Duration::from_hours(1);

/// Remove partial blocks in `partial_dir` older than [`STALE_PARTIAL_AGE`].
///
/// Best effort: an entry that cannot be read or removed (renamed meanwhile,
/// not a file, no permission) is logged and left, and the sweep goes on; a
/// leftover file costs only disk space, and the next open tries it again.
fn sweep_partial_blocks(partial_dir: &Path) {
    let entries = match std::fs::read_dir(partial_dir) {
        Ok(entries) => entries,
        Err(e) => {
            tracing::warn!(
                target: "cascade::p2p",
                dir = %partial_dir.display(),
                error = %e,
                "could not list partial blocks to clean up",
            );
            return;
        }
    };
    for entry in entries {
        let swept = entry.and_then(|entry| {
            let stale = entry
                .metadata()?
                .modified()?
                .elapsed()
                .is_ok_and(|age| age >= STALE_PARTIAL_AGE);
            if stale {
                std::fs::remove_file(entry.path())?;
            }
            Ok(())
        });
        if let Err(e) = swept {
            tracing::warn!(
                target: "cascade::p2p",
                dir = %partial_dir.display(),
                error = %e,
                "could not clean up a partial block",
            );
        }
    }
}

/// Write `data` to `temp`, sync it, and move it to `path`.
async fn write_then_move(temp: &Path, path: &Path, data: &[u8]) -> Result<()> {
    let mut file = tokio::fs::File::create(temp).await?;
    file.write_all(data).await?;
    file.sync_all().await?;
    drop(file);
    tokio::fs::rename(temp, path).await?;
    Ok(())
}

impl BlockStore {
    /// Create a new block store rooted at the given directory.
    ///
    /// The directory is created if it does not exist. This is a
    /// synchronous one-off — the per-block read/write paths remain
    /// async and unaffected.
    ///
    /// Partly written blocks left by a write that was interrupted (the
    /// process stopped mid-write) are removed here once they are older than
    /// [`STALE_PARTIAL_AGE`], so a block being written by another open store
    /// on the same directory is left alone.
    pub fn new(root: &Path) -> Result<Self> {
        let blocks_dir = root.join(BLOCKS_DIR_NAME);
        let partial_dir = blocks_dir.join(PARTIAL_DIR_NAME);
        std::fs::create_dir_all(&partial_dir)
            .with_context(|| format!("creating blocks directory {}", blocks_dir.display()))?;
        sweep_partial_blocks(&partial_dir);
        Ok(Self {
            root: blocks_dir,
            tracked: std::sync::Mutex::new(None),
        })
    }

    /// Return the default root path (`~/.config/cascade/`).
    pub fn default_root() -> Result<PathBuf> {
        let config_dir = dirs_sys::config_dir()?;
        Ok(config_dir.join("cascade"))
    }

    /// Store a block. Data is written to disk keyed by its SHA-256 hash.
    /// If a block with the same hash already exists, this is a no-op.
    ///
    /// The data is written to a temporary file beside the block and renamed
    /// into place once complete and synced, so a block's path exists only
    /// with the whole block behind it: [`Self::has_block`] and
    /// [`Self::get_block`] never see a partly written block, whether a
    /// concurrent write is under way or one was cut short.
    pub async fn store_block(&self, hash: &BlockHash, data: &[u8]) -> Result<()> {
        static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let path = self.block_path(hash);
        if path.exists() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        // Unique per process and per write, so concurrent writers of one
        // block never share a temporary file.
        let temp = self.root.join(PARTIAL_DIR_NAME).join(format!(
            "{hash}.{}.{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed),
        ));
        let written = write_then_move(&temp, &path, data).await;
        if written.is_err() {
            // Best effort: the write's own error is the one to report, and a
            // temporary file that cannot be removed now is removed by the
            // next store opened on this directory.
            let _ = tokio::fs::remove_file(&temp).await;
        }
        written.with_context(|| format!("storing block {hash}"))?;
        self.track(|bytes| bytes.saturating_add(data.len() as u64));
        Ok(())
    }

    /// Retrieve a block by hash. Returns `None` if not found.
    pub async fn get_block(&self, hash: &BlockHash) -> Result<Option<Vec<u8>>> {
        let path = self.block_path(hash);
        if !path.exists() {
            return Ok(None);
        }
        let data = tokio::fs::read(&path).await?;
        Ok(Some(data))
    }

    /// Check whether a block exists in the store.
    #[must_use]
    pub fn has_block(&self, hash: &BlockHash) -> bool {
        self.block_path(hash).exists()
    }

    /// Split file data into blocks and store each one. Returns the
    /// [`FileBlocks`] describing the file's block structure.
    pub async fn index_data(&self, data: &[u8]) -> Result<FileBlocks> {
        let file_blocks = split_data(data);
        for block_data in data.chunks(file_blocks.block_size as usize) {
            let hash = BlockHash::from_data(block_data);
            self.store_block(&hash, block_data).await?;
        }
        Ok(file_blocks)
    }

    /// Reassemble a file from its blocks. Reads each block from disk and
    /// concatenates them in order. Returns the reassembled bytes.
    pub async fn reassemble(&self, blocks: &FileBlocks) -> Result<Vec<u8>> {
        let capacity = usize::try_from(blocks.size)
            .map_err(|_| anyhow::anyhow!("file size too large for allocation on this platform"))?;
        let mut output = Vec::with_capacity(capacity);
        for hash in &blocks.blocks {
            let data = self
                .get_block(hash)
                .await?
                .ok_or_else(|| anyhow::anyhow!("missing block {hash}"))?;
            output.extend_from_slice(&data);
        }
        Ok(output)
    }

    /// Delete a block from the store. Used for cleanup/eviction.
    pub async fn remove_block(&self, hash: &BlockHash) -> Result<()> {
        let path = self.block_path(hash);
        if path.exists() {
            let bytes = tokio::fs::metadata(&path).await?.len();
            tokio::fs::remove_file(&path).await?;
            self.track(|tracked| tracked.saturating_sub(bytes));
        }
        Ok(())
    }

    /// Bytes the stored blocks take on disk, not counting blocks still being
    /// written.
    ///
    /// # Errors
    ///
    /// The block directories cannot be listed.
    pub fn stored_bytes(&self) -> Result<u64> {
        let mut total = 0u64;
        for shard in std::fs::read_dir(&self.root)
            .with_context(|| format!("listing {}", self.root.display()))?
        {
            let shard = shard?;
            if !shard.file_type()?.is_dir() || shard.file_name() == PARTIAL_DIR_NAME {
                continue;
            }
            for block in std::fs::read_dir(shard.path())? {
                total = total.saturating_add(block?.metadata()?.len());
            }
        }
        Ok(total)
    }

    /// [`Self::stored_bytes`], setting the running count
    /// [`Self::tracked_bytes`] answers from.
    ///
    /// # Errors
    ///
    /// The block directories cannot be listed.
    pub fn recount_bytes(&self) -> Result<u64> {
        let bytes = self.stored_bytes()?;
        *self.lock_tracked() = Some(bytes);
        Ok(bytes)
    }

    /// Bytes the stored blocks take on disk, by a running count: the blocks
    /// are listed once, and each block stored or removed through this store
    /// adjusts the figure from then on. What another open store on the same
    /// directory does is not seen until [`Self::recount_bytes`].
    ///
    /// # Errors
    ///
    /// The block directories cannot be listed.
    pub fn tracked_bytes(&self) -> Result<u64> {
        let tracked = *self.lock_tracked();
        tracked.map_or_else(|| self.recount_bytes(), Ok)
    }

    fn track(&self, change: impl FnOnce(u64) -> u64) {
        let mut tracked = self.lock_tracked();
        *tracked = tracked.map(change);
    }

    fn lock_tracked(&self) -> std::sync::MutexGuard<'_, Option<u64>> {
        self.tracked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Bytes free to this process on the disk the block store is on.
    ///
    /// # Errors
    ///
    /// The disk's free space cannot be read.
    pub fn free_bytes(&self) -> Result<u64> {
        fs2::available_space(&self.root)
            .with_context(|| format!("reading free space under {}", self.root.display()))
    }

    /// Return the on-disk path for a block hash.
    fn block_path(&self, hash: &BlockHash) -> PathBuf {
        let hex = hash.to_string();
        // The hex string is always 64 ASCII characters (32 bytes × 2 hex chars).
        // Taking the first 2 bytes is always valid.
        let prefix = hex.get(..2).unwrap_or("xx");
        self.root.join(prefix).join(format!("{hex}.blk"))
    }
}

/// Platform-agnostic config directory resolution. Avoids pulling in the
/// `dirs` crate for a single function.
mod dirs_sys {
    use std::path::PathBuf;

    pub fn config_dir() -> Result<PathBuf, anyhow::Error> {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            let home = std::env::var("HOME").map_err(|_| anyhow::anyhow!("HOME not set"))?;
            Ok(PathBuf::from(home).join("Library/Application Support"))
        }

        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            std::env::var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|_| {
                    let home =
                        std::env::var("HOME").map_err(|_| anyhow::anyhow!("HOME not set"))?;
                    Ok(PathBuf::from(home).join(".config"))
                })
        }

        #[cfg(target_os = "windows")]
        {
            std::env::var("APPDATA")
                .map(PathBuf::from)
                .map_err(|_| anyhow::anyhow!("APPDATA not set"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A write that fails after its temporary file exists (here, moving it
    /// into a shard directory that cannot be written) leaves no temporary
    /// file behind.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_write_leaves_no_partial_block() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();
        let partial = dir.path().join(BLOCKS_DIR_NAME).join(PARTIAL_DIR_NAME);
        let data = b"cannot land";
        let hash = BlockHash::from_data(data);
        let shard = store.block_path(&hash).parent().unwrap().to_path_buf();
        std::fs::create_dir_all(&shard).unwrap();
        std::fs::set_permissions(&shard, std::fs::Permissions::from_mode(0o555)).unwrap();
        let stored = store.store_block(&hash, data).await;
        std::fs::set_permissions(&shard, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(stored.is_err(), "the move into a read-only shard fails");
        assert_eq!(
            std::fs::read_dir(&partial).unwrap().count(),
            0,
            "no temporary file is left"
        );
        assert!(!store.has_block(&hash));
    }

    /// An entry in the partial directory the sweep cannot remove (here a
    /// stale directory) is logged and left; the store still opens and the
    /// other stale files are still removed.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_partial_entry_that_cannot_be_removed_does_not_stop_the_store() {
        let dir = tempfile::tempdir().unwrap();
        drop(BlockStore::new(dir.path()).unwrap());
        let partial = dir.path().join(BLOCKS_DIR_NAME).join(PARTIAL_DIR_NAME);
        let odd = partial.join("not-a-file");
        let stale = partial.join("stale");
        std::fs::create_dir(&odd).unwrap();
        std::fs::write(&stale, b"half").unwrap();
        let old = std::time::SystemTime::now() - STALE_PARTIAL_AGE * 2;
        std::fs::File::open(&odd)
            .unwrap()
            .set_modified(old)
            .unwrap();
        std::fs::File::options()
            .write(true)
            .open(&stale)
            .unwrap()
            .set_modified(old)
            .unwrap();
        assert!(BlockStore::new(dir.path()).is_ok(), "the store opens");
        assert!(odd.exists());
        assert!(!stale.exists(), "the sweep went on past the odd entry");
    }

    /// Partial blocks left by an interrupted write are removed when a store
    /// is next opened; a recent one, possibly still being written by another
    /// store, is kept.
    #[tokio::test]
    async fn an_interrupted_write_is_cleaned_up_on_open() {
        let dir = tempfile::tempdir().unwrap();
        drop(BlockStore::new(dir.path()).unwrap());
        let partial = dir.path().join(BLOCKS_DIR_NAME).join(PARTIAL_DIR_NAME);
        let stale = partial.join("stale");
        let fresh = partial.join("fresh");
        std::fs::write(&stale, b"half").unwrap();
        std::fs::write(&fresh, b"half").unwrap();
        let old = std::time::SystemTime::now() - STALE_PARTIAL_AGE * 2;
        std::fs::File::options()
            .write(true)
            .open(&stale)
            .unwrap()
            .set_modified(old)
            .unwrap();
        drop(BlockStore::new(dir.path()).unwrap());
        assert!(!stale.exists(), "the interrupted write is removed");
        assert!(fresh.exists(), "a write that may be in progress is kept");
    }

    /// A reader polling for a block while it is being stored sees either no
    /// block or the whole of it, never a part.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_block_being_stored_is_never_read_in_part() {
        const ROUNDS: usize = 20;
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(BlockStore::new(dir.path()).unwrap());
        for round in 0..ROUNDS {
            let data: Vec<u8> = (0..8 * 1024 * 1024)
                .map(|i: usize| u8::try_from((i + round) % 251).unwrap())
                .collect();
            let hash = BlockHash::from_data(&data);
            let writer = {
                let store = store.clone();
                let data = data.clone();
                tokio::spawn(async move { store.store_block(&hash, &data).await.unwrap() })
            };
            loop {
                if let Some(read) = store.get_block(&hash).await.unwrap() {
                    assert_eq!(read.len(), data.len(), "round {round} read a partial block");
                    break;
                }
                tokio::task::yield_now().await;
            }
            writer.await.unwrap();
        }
    }

    #[tokio::test]
    async fn store_and_retrieve_block() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        let data = b"hello block store";
        let hash = BlockHash::from_data(data);

        store.store_block(&hash, data).await.unwrap();
        let retrieved = store.get_block(&hash).await.unwrap().unwrap();
        assert_eq!(retrieved, data);
    }

    #[tokio::test]
    async fn duplicate_store_is_noop() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        let data = b"duplicate";
        let hash = BlockHash::from_data(data);

        store.store_block(&hash, data).await.unwrap();
        store.store_block(&hash, data).await.unwrap();

        let retrieved = store.get_block(&hash).await.unwrap().unwrap();
        assert_eq!(retrieved, data);
    }

    #[tokio::test]
    async fn missing_block_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        let hash = BlockHash::from_data(b"nonexistent");
        let result = store.get_block(&hash).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn has_block_check() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        let data = b"check me";
        let hash = BlockHash::from_data(data);

        assert!(!store.has_block(&hash));
        store.store_block(&hash, data).await.unwrap();
        assert!(store.has_block(&hash));
    }

    #[tokio::test]
    async fn index_and_reassemble_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        // Create data spanning multiple blocks.
        let original = vec![0xAA; 128 * 1024 * 3 + 512];
        let file_blocks = store.index_data(&original).await.unwrap();

        assert_eq!(file_blocks.size, original.len() as u64);
        assert_eq!(file_blocks.block_count(), 4);

        let reassembled = store.reassemble(&file_blocks).await.unwrap();
        assert_eq!(reassembled, original);
    }

    #[tokio::test]
    async fn block_path_sharding() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        let data = b"shard test";
        let hash = BlockHash::from_data(data);
        let path = store.block_path(&hash);

        let hex = hash.to_string();
        assert_eq!(
            path,
            dir.path()
                .join("blocks")
                .join(&hex[..2])
                .join(format!("{hex}.blk"))
        );
    }

    /// The running count follows what is stored and removed, a block stored
    /// twice counting once.
    #[tokio::test]
    async fn the_running_count_matches_the_blocks_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();
        let blocks: Vec<Vec<u8>> = (1..5u8).map(|i| vec![i; usize::from(i) * 100]).collect();
        store
            .store_block(&BlockHash::from_data(&blocks[0]), &blocks[0])
            .await
            .unwrap();
        assert_eq!(store.tracked_bytes().unwrap(), 100);
        for block in blocks.iter().chain(&blocks) {
            store
                .store_block(&BlockHash::from_data(block), block)
                .await
                .unwrap();
        }
        assert_eq!(store.tracked_bytes().unwrap(), 1000);
        store
            .remove_block(&BlockHash::from_data(&blocks[3]))
            .await
            .unwrap();
        assert_eq!(store.tracked_bytes().unwrap(), 600);
        assert_eq!(store.stored_bytes().unwrap(), 600);
    }

    #[tokio::test]
    async fn remove_block() {
        let dir = tempfile::tempdir().unwrap();
        let store = BlockStore::new(dir.path()).unwrap();

        let data = b"to be removed";
        let hash = BlockHash::from_data(data);

        store.store_block(&hash, data).await.unwrap();
        assert!(store.has_block(&hash));

        store.remove_block(&hash).await.unwrap();
        assert!(!store.has_block(&hash));
    }
}
