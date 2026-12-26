//! The commit primitive on the local backend.
//!
//! A file's [`ContentVersion`] is the SHA-256 of its content with its
//! modification time, so rewriting a file with the same bytes is still a new
//! version. Commits (and fence advances) on one root are serialised by an
//! exclusive lock on `.cascade-cache/commit.lock`, which holds between every
//! process running a local backend on that root. The new content is written
//! to a temporary file under `.cascade-cache/commit-tmp/` and moved into
//! place: hard-linked for create-if-absent, so the filesystem itself refuses
//! a file that appeared meanwhile, and renamed over the old file for
//! replace-if-version, so a reader never sees a partial file.
//!
//! The lock binds cascade processes only. Another program writing the file
//! directly takes no lock, so a write it makes between this commit's check
//! and its rename is overwritten; a scope that needs a single writer keeps
//! other programs out of it.
//!
//! The highest fencing token per fence scope is kept in
//! `.cascade-cache/fences.json`, read and rewritten under the same lock.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Context;
use cascade_engine::commit::{CommitError, ContentVersion, Fence, FencingToken, Precondition};
use cascade_engine::content::Content;
use cascade_engine::digest::{ContentDigest, DigestKind};
use sha2::Digest;
use tokio::io::AsyncWriteExt as _;

/// The directory under the backend root holding the commit lock, the fence
/// record and commit temporaries. The tree walk skips it.
const CACHE_DIR: &str = ".cascade-cache";

/// Holds the root's commit lock until dropped.
pub struct CommitLock {
    _file: File,
    cache: PathBuf,
}

impl CommitLock {
    /// Take the root's commit lock, waiting for any other holder.
    pub fn acquire(root: &Path) -> anyhow::Result<Self> {
        let cache = root.join(CACHE_DIR);
        std::fs::create_dir_all(cache.join("commit-tmp"))?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(cache.join("commit.lock"))?;
        file.lock()?;
        Ok(Self { _file: file, cache })
    }

    /// Refuse `fence` if this root has seen a higher token for its scope,
    /// otherwise record its token as the highest.
    pub fn admit_fence(&self, fence: &Fence) -> anyhow::Result<()> {
        let path = self.cache.join("fences.json");
        let mut fences: BTreeMap<String, u64> = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error.into()),
        };
        if let Some(&highest) = fences.get(&fence.scope)
            && fence.token.0 < highest
        {
            return Err(CommitError::StaleFence {
                scope: fence.scope.clone(),
                presented: fence.token,
                highest: FencingToken(highest),
            }
            .into());
        }
        fences.insert(fence.scope.clone(), fence.token.0);
        let temp = self.temp_path("fences");
        std::fs::write(&temp, serde_json::to_vec(&fences)?)?;
        std::fs::rename(&temp, &path)?;
        Ok(())
    }

    fn temp_path(&self, kind: &str) -> PathBuf {
        temp_path(&self.cache, kind)
    }
}

/// A name under `cache`'s `commit-tmp/` that no other writer, in this process or another, is using.
fn temp_path(cache: &Path, kind: &str) -> PathBuf {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    cache.join("commit-tmp").join(format!(
        "{kind}-{}-{nanos}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ))
}

/// Content written to a temporary file under the root, waiting for a commit to move it into place. The file is removed when this is dropped, unless the commit moved it.
pub struct StagedContent {
    path: PathBuf,
    sha256: String,
}

impl StagedContent {
    /// Move the staged content to `abs` if `precondition` holds there. Takes the root's lock, so no cascade commit lands between the check and the move.
    pub fn place(
        &self,
        _held: &CommitLock,
        abs: &Path,
        relative: &str,
        precondition: &Precondition,
    ) -> anyhow::Result<()> {
        let actual = content_version(abs)?;
        let expected = match precondition {
            Precondition::CreateIfAbsent => None,
            Precondition::ReplaceIfVersion(expected) => Some(expected.clone()),
        };
        if actual != expected {
            return Err(CommitError::PreconditionFailed {
                path: PathBuf::from(relative),
                expected,
                actual,
            }
            .into());
        }
        if let Some(parent) = abs.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = &self.path;
        let placed: anyhow::Result<()> = match precondition {
            Precondition::CreateIfAbsent => {
                let linked = std::fs::hard_link(temp, abs);
                std::fs::remove_file(temp)?;
                match linked {
                    Ok(()) => Ok(()),
                    // Another program created the file after the check.
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                        Err(CommitError::PreconditionFailed {
                            path: PathBuf::from(relative),
                            expected: None,
                            actual: content_version(abs)?,
                        }
                        .into())
                    }
                    Err(error) => Err(error.into()),
                }
            }
            Precondition::ReplaceIfVersion(_) => Ok(std::fs::rename(temp, abs)?),
        };
        placed?;
        sync_parent(abs)
    }

    /// The hex SHA-256 of the staged content.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

impl Drop for StagedContent {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.path)
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!(%error, path = %self.path.display(), "could not remove a staged commit");
        }
    }
}

/// Make the name at `abs` survive a power loss: the content is synced before it is moved into place, but the move is durable only once the directory that records it is synced too.
///
/// # Errors
///
/// Any I/O error opening or syncing the directory.
#[cfg(unix)]
fn sync_parent(abs: &Path) -> anyhow::Result<()> {
    let parent = abs
        .parent()
        .with_context(|| format!("{} has no parent directory", abs.display()))?;
    File::open(parent)
        .and_then(|directory| directory.sync_all())
        .with_context(|| format!("sync {}", parent.display()))
}

/// Windows offers no directory sync through the standard library.
#[cfg(not(unix))]
fn sync_parent(_abs: &Path) -> anyhow::Result<()> {
    Ok(())
}

/// Write `content` to a temporary file under `root`, a piece at a time and before the commit lock is taken, so that a large write neither holds the content in memory nor the lock while it is copied.
///
/// # Errors
///
/// Any I/O error reading the content or writing the file.
pub async fn stage(root: &Path, content: Content<'_>) -> anyhow::Result<StagedContent> {
    let cache = root.join(CACHE_DIR);
    tokio::fs::create_dir_all(cache.join("commit-tmp")).await?;
    let mut staged = StagedContent {
        path: temp_path(&cache, "content"),
        sha256: String::new(),
    };
    let mut file = tokio::fs::File::create(&staged.path).await?;
    let mut hasher = sha2::Sha256::new();
    let (mut offset, mut buf) = (0, Vec::new());
    loop {
        let piece = content.piece(offset, DIGEST_CHUNK, &mut buf).await?;
        if piece.is_empty() {
            break;
        }
        hasher.update(piece);
        file.write_all(piece).await?;
        offset += piece.len() as u64;
    }
    file.sync_all().await?;
    staged.sha256 = hex::encode(hasher.finalize());
    Ok(staged)
}

/// Remove the file at `abs` if it holds `expected`. Call it holding the root's [`CommitLock`], so no cascade commit lands between the check and the removal.
///
/// # Errors
///
/// [`CommitError::PreconditionFailed`] when the file holds another version or nothing, or any I/O error.
pub fn remove_if_version(
    abs: &Path,
    relative: &str,
    expected: &ContentVersion,
) -> anyhow::Result<()> {
    let actual = content_version(abs)?;
    if actual.as_ref() != Some(expected) {
        return Err(CommitError::PreconditionFailed {
            path: PathBuf::from(relative),
            expected: Some(expected.clone()),
            actual,
        }
        .into());
    }
    std::fs::remove_file(abs)?;
    Ok(())
}

/// The [`ContentDigest`] of the file at `abs` as it is now, the SHA-256 of its
/// bytes read in chunks; `None` when nothing is there or a directory is, since
/// a directory has no content.
///
/// # Errors
///
/// Any I/O error other than nothing being at `abs`.
pub fn content_digest(abs: &Path) -> anyhow::Result<Option<ContentDigest>> {
    match std::fs::metadata(abs) {
        Ok(metadata) if metadata.is_dir() => return Ok(None),
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(anyhow::Error::from(error).context(format!("stat {}", abs.display())));
        }
    }
    let file = File::open(abs).with_context(|| format!("open {}", abs.display()))?;
    let value = sha256_of_file(file).with_context(|| format!("read {}", abs.display()))?;
    Ok(Some(ContentDigest::new(DigestKind::Sha256, value)))
}

/// The SHA-256 of what `file` holds from its current position, read in pieces so that its length costs no memory.
///
/// # Errors
///
/// Any I/O error reading.
pub fn sha256_of_file(mut file: File) -> std::io::Result<[u8; 32]> {
    let mut hasher = sha2::Sha256::new();
    let mut chunk = vec![0_u8; DIGEST_CHUNK];
    loop {
        let read = file.read(&mut chunk)?;
        let Some(data) = chunk.get(..read).filter(|data| !data.is_empty()) else {
            return Ok(hasher.finalize().into());
        };
        hasher.update(data);
    }
}

/// How many bytes of a file or staged content are held at once.
const DIGEST_CHUNK: usize = 1 << 20;

/// The version of the file at `abs`, `None` when nothing is there.
///
/// # Errors
///
/// A directory at `abs`, or any I/O error other than the file not existing.
pub fn content_version(abs: &Path) -> anyhow::Result<Option<ContentVersion>> {
    let hash = match File::open(abs).and_then(sha256_of_file) {
        Ok(hash) => hash,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(anyhow::Error::from(error).context(format!("read {}", abs.display())));
        }
    };
    let modified = std::fs::metadata(abs)?
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)?;
    Ok(Some(ContentVersion::new(format!(
        "{}@{}.{:09}",
        hex::encode(hash),
        modified.as_secs(),
        modified.subsec_nanos()
    ))))
}
