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
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::Context;
use cascade_engine::commit::{CommitError, ContentVersion, Fence, FencingToken, Precondition};
use cascade_engine::digest::{ContentDigest, DigestHasher, DigestKind};
use sha2::Digest;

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

    /// Write `data` at `abs` if `precondition` holds there.
    pub fn write(
        &self,
        abs: &Path,
        relative: &str,
        data: &[u8],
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
        let temp = self.temp_path("content");
        let mut file = File::create(&temp)?;
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        match precondition {
            Precondition::CreateIfAbsent => {
                let linked = std::fs::hard_link(&temp, abs);
                std::fs::remove_file(&temp)?;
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
            Precondition::ReplaceIfVersion(_) => Ok(std::fs::rename(&temp, abs)?),
        }
    }

    fn temp_path(&self, kind: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        self.cache
            .join("commit-tmp")
            .join(format!("{kind}-{}-{nanos}", std::process::id()))
    }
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
    let mut file = File::open(abs).with_context(|| format!("open {}", abs.display()))?;
    let mut hasher = DigestHasher::new(DigestKind::Sha256);
    let mut chunk = vec![0_u8; DIGEST_CHUNK];
    loop {
        let read = file
            .read(&mut chunk)
            .with_context(|| format!("read {}", abs.display()))?;
        let Some(data) = chunk.get(..read).filter(|data| !data.is_empty()) else {
            return Ok(Some(hasher.finish()));
        };
        hasher.update(data);
    }
}

/// How many bytes [`content_digest`] reads at a time.
const DIGEST_CHUNK: usize = 1 << 20;

/// The version of the file at `abs`, `None` when nothing is there.
///
/// # Errors
///
/// A directory at `abs`, or any I/O error other than the file not existing.
pub fn content_version(abs: &Path) -> anyhow::Result<Option<ContentVersion>> {
    let data = match std::fs::read(abs) {
        Ok(data) => data,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(anyhow::Error::from(error).context(format!("read {}", abs.display())));
        }
    };
    let modified = std::fs::metadata(abs)?
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)?;
    let mut hasher = sha2::Sha256::new();
    hasher.update(&data);
    Ok(Some(ContentVersion::new(format!(
        "{}@{}.{:09}",
        hex::encode(hasher.finalize()),
        modified.as_secs(),
        modified.subsec_nanos()
    ))))
}
