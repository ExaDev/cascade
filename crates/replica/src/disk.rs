//! Writing into the replicated directory without ever leaving a half file, writing through a symbolic link, or replacing an edit the pass did not see.

use std::io::{ErrorKind, Write as _};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::scan::{Stamp, TEMP_PREFIX, Work};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// What must still be at the target when a write or a removal lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// Nothing: the pass found the path empty.
    Absent,
    /// A regular file with this stamp: the version the pass read or last synced.
    File(Stamp),
}

/// Why a write or removal did not land.
#[derive(Debug, thiserror::Error)]
pub enum DiskError {
    /// The target is not what the pass saw: it was edited, created or removed since.
    #[error("{} changed since it was read", .0.display())]
    Moved(PathBuf),
    /// The target, or a directory above it, is a symbolic link or not a directory, so the write would leave the replica or replace something that is not a file.
    #[error("{} is reached through a symbolic link or a non-directory", .0.display())]
    Blocked(PathBuf),
    /// An I/O error.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// What stands at `abs` now, judged without following a symbolic link.
fn current(abs: &Path, work: &Work) -> Result<Option<std::fs::Metadata>, DiskError> {
    match work.lstat(abs) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Whether what stands at `abs` is what `expect` says.
fn holds(abs: &Path, expect: Expect, work: &Work) -> Result<bool, DiskError> {
    let metadata = current(abs, work)?;
    Ok(match (expect, metadata) {
        (Expect::Absent, None) => true,
        (Expect::File(stamp), Some(metadata)) => {
            metadata.is_file() && Stamp::of(&metadata)? == stamp
        }
        _ => false,
    })
}

/// Make every directory from `root` down to `relative`'s parent, refusing to pass through anything that is not a real directory.
fn make_parents(root: &Path, relative: &Path, work: &Work) -> Result<PathBuf, DiskError> {
    let mut directory = root.to_path_buf();
    let Some(parent) = relative.parent() else {
        return Ok(directory);
    };
    for component in parent.components() {
        let Component::Normal(name) = component else {
            return Err(DiskError::Blocked(relative.to_path_buf()));
        };
        directory.push(name);
        match current(&directory, work)? {
            Some(metadata) if metadata.is_dir() => {}
            Some(_) => return Err(DiskError::Blocked(relative.to_path_buf())),
            None => match std::fs::create_dir(&directory) {
                Ok(()) => {}
                // Made by another writer between the check and the call: judge what is there now.
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    if !current(&directory, work)?.is_some_and(|metadata| metadata.is_dir()) {
                        return Err(DiskError::Blocked(relative.to_path_buf()));
                    }
                }
                Err(error) => return Err(error.into()),
            },
        }
    }
    Ok(directory)
}

/// Write `data` at `relative` below `root` atomically, if the target still is what `expect` says, returning the stamp of the file written.
///
/// The bytes go to a temporary file named with [`TEMP_PREFIX`] in the target's directory, are flushed to disk, take the permissions of the regular file they replace, and are renamed over the target. A crash at any point leaves either the old file or the new one at the target, and at most a temporary file no walk reports.
///
/// # Errors
///
/// [`DiskError::Moved`] when the target is not what `expect` says just before the rename, [`DiskError::Blocked`] when it or a directory above it is a symbolic link or not a directory, or an I/O error.
pub fn write_atomic(
    root: &Path,
    relative: &Path,
    data: &[u8],
    expect: Expect,
    work: &Work,
) -> Result<Stamp, DiskError> {
    let directory = make_parents(root, relative, work)?;
    let Some(name) = relative.file_name() else {
        return Err(DiskError::Blocked(relative.to_path_buf()));
    };
    let target = directory.join(name);
    let existing = current(&target, work)?;
    if existing
        .as_ref()
        .is_some_and(|metadata| !metadata.is_file())
    {
        return Err(DiskError::Blocked(relative.to_path_buf()));
    }
    if !holds(&target, expect, work)? {
        return Err(DiskError::Moved(relative.to_path_buf()));
    }
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temporary = directory.join(format!("{TEMP_PREFIX}{}-{sequence}", std::process::id()));
    let written = write_and_rename(
        &temporary,
        &target,
        relative,
        data,
        existing.as_ref(),
        expect,
        work,
    );
    if written.is_err()
        && let Err(error) = std::fs::remove_file(&temporary)
        && error.kind() != ErrorKind::NotFound
    {
        tracing::warn!(path = %temporary.display(), %error, "could not remove a temporary file");
    }
    written
}

/// Write `data` to `temporary`, flush it, give it the permissions of `existing`, and rename it over `target` if `target` still is what `expect` says.
fn write_and_rename(
    temporary: &Path,
    target: &Path,
    relative: &Path,
    data: &[u8],
    existing: Option<&std::fs::Metadata>,
    expect: Expect,
    work: &Work,
) -> Result<Stamp, DiskError> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)?;
    file.write_all(data)?;
    file.sync_all()?;
    if let Some(metadata) = existing {
        file.set_permissions(metadata.permissions())?;
    }
    let stamp = Stamp::of(&file.metadata()?)?;
    drop(file);
    // The last check before the rename: an edit or a new file that landed since the pass looked is kept, and the pass's write is abandoned for the next pass to judge as a conflict.
    if !holds(target, expect, work)? {
        return Err(DiskError::Moved(relative.to_path_buf()));
    }
    std::fs::rename(temporary, target)?;
    Ok(stamp)
}

/// Remove the file at `relative` below `root` if it still has `stamp`.
///
/// # Errors
///
/// [`DiskError::Moved`] when it was edited or removed since, or an I/O error.
pub fn remove_if(root: &Path, relative: &Path, stamp: Stamp, work: &Work) -> Result<(), DiskError> {
    let target = root.join(relative);
    if !holds(&target, Expect::File(stamp), work)? {
        return Err(DiskError::Moved(relative.to_path_buf()));
    }
    std::fs::remove_file(&target)?;
    Ok(())
}

/// Move the file at `from` to `to`, both below `root`, if `from` still has `stamp` and nothing is at `to`.
///
/// # Errors
///
/// [`DiskError::Moved`] when `from` changed or `to` is taken, [`DiskError::Blocked`] when `to`'s directory cannot be reached without a symbolic link, or an I/O error.
pub fn rename_if(
    root: &Path,
    from: &Path,
    to: &Path,
    stamp: Stamp,
    work: &Work,
) -> Result<(), DiskError> {
    let directory = make_parents(root, to, work)?;
    let Some(name) = to.file_name() else {
        return Err(DiskError::Blocked(to.to_path_buf()));
    };
    let target = directory.join(name);
    if !holds(&root.join(from), Expect::File(stamp), work)? {
        return Err(DiskError::Moved(from.to_path_buf()));
    }
    if !holds(&target, Expect::Absent, work)? {
        return Err(DiskError::Moved(to.to_path_buf()));
    }
    std::fs::rename(root.join(from), target)?;
    Ok(())
}

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
