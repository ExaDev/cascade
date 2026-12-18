//! Platform-aware durability primitives for `cascade-leasefs`.
//!
//! Uses `fcntl(..., F_FULLFSYNC)` via safe `rustix` wrappers on macOS APFS so
//! hardware write caches are flushed across power loss, falling back to `sync_all()`
//! only when an underlying filesystem reports `Unsupported` or `InvalidInput`.

use std::fs::File;
use std::io;
use std::path::Path;

/// Durability mechanism active on the current host operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurabilityBackend {
    /// macOS APFS / HFS+ `F_FULLFSYNC` physical media barrier.
    ApfsFullFsync,
    /// POSIX `fsync()` via `File::sync_all` on Unix hosts.
    PosixFsync,
    /// Platform standard `File::sync_all` flush (for example Windows).
    StandardSyncAll,
}

/// Return the active [`DurabilityBackend`] selected at compile time for this host OS.
#[cfg(target_os = "macos")]
#[must_use]
pub const fn host_durability_backend() -> DurabilityBackend {
    DurabilityBackend::ApfsFullFsync
}

/// Return the active [`DurabilityBackend`] selected at compile time for this host OS.
#[cfg(all(unix, not(target_os = "macos")))]
#[must_use]
pub const fn host_durability_backend() -> DurabilityBackend {
    DurabilityBackend::PosixFsync
}

/// Return the active [`DurabilityBackend`] selected at compile time for this host OS.
#[cfg(not(unix))]
#[must_use]
pub const fn host_durability_backend() -> DurabilityBackend {
    DurabilityBackend::StandardSyncAll
}

/// Durably flush file data and metadata to non-volatile storage.
pub fn sync_file_durable(file: &File) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        match rustix::fs::fcntl_fullfsync(file).map_err(io::Error::from) {
            Ok(()) => Ok(()),
            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
                ) =>
            {
                file.sync_all()
            }
            Err(err) => Err(err),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        file.sync_all()
    }
}

/// Durably flush directory entries (for example after an atomic `rename`).
#[cfg(unix)]
pub fn sync_dir_durable(dir: &Path) -> io::Result<()> {
    let dir_file = match File::open(dir) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied => return Ok(()),
        Err(err) => return Err(err),
    };
    match sync_file_durable(&dir_file) {
        Ok(()) => Ok(()),
        Err(err)
            if matches!(
                err.kind(),
                io::ErrorKind::Unsupported
                    | io::ErrorKind::InvalidInput
                    | io::ErrorKind::PermissionDenied
            ) =>
        {
            Ok(())
        }
        Err(err) => Err(err),
    }
}

/// Durably flush directory entries (no-op on platforms without directory-descriptor `fsync`).
#[cfg(not(unix))]
pub const fn sync_dir_durable(_dir: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
mod tests {
    use std::fs::OpenOptions;
    use std::io::Write;

    use super::*;

    #[test]
    fn durability_backend_matches_target_os_and_flushes_files_and_dirs() {
        #[cfg(target_os = "macos")]
        assert_eq!(host_durability_backend(), DurabilityBackend::ApfsFullFsync);
        #[cfg(all(unix, not(target_os = "macos")))]
        assert_eq!(host_durability_backend(), DurabilityBackend::PosixFsync);
        #[cfg(not(unix))]
        assert_eq!(
            host_durability_backend(),
            DurabilityBackend::StandardSyncAll
        );

        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("wal.bin");
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&file_path)
            .unwrap();
        f.write_all(b"durable-apfs-test").unwrap();
        sync_file_durable(&f).unwrap();
        sync_dir_durable(dir.path()).unwrap();
    }
}
