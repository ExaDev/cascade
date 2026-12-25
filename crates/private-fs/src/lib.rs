//! Files and directories that only the owning user may read.
//!
//! The node's state database holds issued tokens and the shared-secret hash, and its identity directory holds the device's private key, so neither may be readable by another local user. On Unix every function here sets mode `0600` on files and `0700` on directories it creates, and narrows an existing file to `0600`; an existing directory is left as it is, since it may be one the operator chose (`--config`), and the files inside it are what hold secrets.
//!
//! On Windows the functions create the same files and directories but set no access control list: the node's files live under the user's profile (`%APPDATA%`), whose inherited ACL already restricts them to that user and the administrators, and a file placed elsewhere keeps the ACL it inherits there.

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

use std::fs::{DirBuilder, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;

/// The mode of a private file: read and write for the owner only.
pub const PRIVATE_FILE_MODE: u32 = 0o600;

/// The mode of a private directory: read, write and search for the owner only.
pub const PRIVATE_DIR_MODE: u32 = 0o700;

/// Create `dir` and every missing ancestor, each new one private ([`PRIVATE_DIR_MODE`] on Unix). Directories that already exist keep their mode.
///
/// # Errors
///
/// Any error creating a directory.
pub fn create_private_dir_all(dir: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(PRIVATE_DIR_MODE);
    }
    builder.create(dir)
}

/// Make sure the file at `path` exists and is private.
///
/// The file is created empty with [`PRIVATE_FILE_MODE`] when absent, an existing one is not truncated, and an existing file's mode is narrowed to [`PRIVATE_FILE_MODE`] (Unix).
///
/// Creating the file before a library opens it means it is never visible with a wider mode, even for an instant.
///
/// # Errors
///
/// Any error creating the file or changing its mode.
pub fn ensure_private_file(path: &Path) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(PRIVATE_FILE_MODE);
    }
    drop(options.open(path)?);
    restrict_file(path)
}

/// Narrow the file at `path` to [`PRIVATE_FILE_MODE`] (Unix) when it exists; do nothing when it does not.
///
/// # Errors
///
/// Any error reading or changing the file's mode other than its absence.
pub fn restrict_file_if_present(path: &Path) -> io::Result<()> {
    match restrict_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Write `contents` to the file at `path`, replacing what it held, with the file private before any byte is written.
///
/// # Errors
///
/// Any error creating, narrowing or writing the file.
pub fn write_private_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    ensure_private_file(path)?;
    let mut file = OpenOptions::new().write(true).truncate(true).open(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

#[cfg(unix)]
fn restrict_file(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let metadata = std::fs::metadata(path)?;
    if metadata.permissions().mode() & 0o777 != PRIVATE_FILE_MODE {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(PRIVATE_FILE_MODE))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn restrict_file(path: &Path) -> io::Result<()> {
    std::fs::metadata(path).map(drop)
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn new_directories_are_private_and_existing_ones_are_kept() {
        let root = tempfile::tempdir().unwrap();
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        let nested = root.path().join("a").join("b");
        create_private_dir_all(&nested).unwrap();
        assert_eq!(mode(&root.path().join("a")), PRIVATE_DIR_MODE);
        assert_eq!(mode(&nested), PRIVATE_DIR_MODE);
        assert_eq!(mode(root.path()), 0o755);
    }

    #[test]
    fn a_new_file_is_private_and_an_existing_one_is_narrowed_without_truncation() {
        let root = tempfile::tempdir().unwrap();
        let fresh = root.path().join("fresh");
        ensure_private_file(&fresh).unwrap();
        assert_eq!(mode(&fresh), PRIVATE_FILE_MODE);

        let wide = root.path().join("wide");
        std::fs::write(&wide, b"kept").unwrap();
        std::fs::set_permissions(&wide, std::fs::Permissions::from_mode(0o644)).unwrap();
        ensure_private_file(&wide).unwrap();
        assert_eq!(mode(&wide), PRIVATE_FILE_MODE);
        assert_eq!(std::fs::read(&wide).unwrap(), b"kept");
    }

    #[test]
    fn restricting_an_absent_file_is_not_an_error() {
        let root = tempfile::tempdir().unwrap();
        restrict_file_if_present(&root.path().join("absent")).unwrap();
        let present = root.path().join("present");
        std::fs::write(&present, b"").unwrap();
        std::fs::set_permissions(&present, std::fs::Permissions::from_mode(0o664)).unwrap();
        restrict_file_if_present(&present).unwrap();
        assert_eq!(mode(&present), PRIVATE_FILE_MODE);
    }

    #[test]
    fn a_written_file_is_private_and_replaced() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("key");
        std::fs::write(&path, b"a longer old value").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        write_private_file(&path, b"new").unwrap();
        assert_eq!(mode(&path), PRIVATE_FILE_MODE);
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
    }
}
