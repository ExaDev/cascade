//! A directory of this host as a [`Volume`].

use std::fs::{self, File, FileTimes, Metadata, OpenOptions, Permissions};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::ErrorKind;
use std::os::unix::fs::{FileExt, MetadataExt, PermissionsExt};
use std::path::PathBuf;

use super::volume::{
    AttributeChange, Attributes, Space, Stability, Volume, VolumeError, VolumeResult, parent_path,
};

/// Exports a directory. A write is unstable until it is committed, which waits until the drive has it: [`File::sync_all`] is `F_FULLFSYNC` on macOS.
///
/// A symbolic link, device, socket or pipe in the directory is neither listed nor found, so no path leaves the directory.
#[derive(Debug)]
pub struct DirectoryVolume {
    root: PathBuf,
    writable: bool,
    /// Whether the drive keeps what the methods of [`Volume`] promise to keep.
    durable: bool,
}

impl From<std::io::Error> for VolumeError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::AlreadyExists => Self::Exists,
            ErrorKind::NotADirectory => Self::NotDirectory,
            ErrorKind::IsADirectory => Self::IsDirectory,
            ErrorKind::DirectoryNotEmpty => Self::NotEmpty,
            ErrorKind::InvalidInput | ErrorKind::InvalidFilename => Self::Invalid,
            ErrorKind::PermissionDenied => Self::Forbidden,
            ErrorKind::ReadOnlyFilesystem => Self::ReadOnly,
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Self::NoSpace,
            _ => Self::Io,
        }
    }
}

fn is_exported(metadata: &Metadata) -> bool {
    metadata.is_dir() || metadata.is_file()
}

impl DirectoryVolume {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, writable: bool) -> Self {
        Self {
            root: root.into(),
            writable,
            durable: true,
        }
    }

    /// The working copy of a volume that is durable elsewhere, for which waiting for the drive gains nothing.
    pub(crate) fn scratch(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            writable: true,
            durable: false,
        }
    }

    fn sync(&self, file: &File) -> VolumeResult<()> {
        if self.durable {
            file.sync_all()?;
        }
        Ok(())
    }

    /// Where the file at `path` is on this host.
    #[must_use]
    pub fn host_path(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }

    fn metadata(&self, path: &str) -> VolumeResult<Metadata> {
        let metadata = fs::symlink_metadata(self.host_path(path))?;
        // The root itself may be a link.
        if path == "/" {
            return Ok(fs::metadata(&self.root)?);
        }
        if is_exported(&metadata) {
            Ok(metadata)
        } else {
            Err(VolumeError::NotFound)
        }
    }

    /// Makes the entries of the directory that holds `path` durable.
    fn sync_parent(&self, path: &str) -> VolumeResult<()> {
        let parent = parent_path(path).ok_or(VolumeError::Invalid)?;
        self.sync(&File::open(self.host_path(parent))?)
    }
}

impl Volume for DirectoryVolume {
    fn writable(&self) -> bool {
        self.writable
    }

    fn space(&self) -> VolumeResult<Space> {
        let space = rustix::fs::statvfs(&self.root).map_err(std::io::Error::from)?;
        Ok(Space {
            total: space.f_blocks.saturating_mul(space.f_frsize),
            free: space.f_bavail.saturating_mul(space.f_frsize),
        })
    }

    fn attributes(&self, path: &str) -> VolumeResult<Attributes> {
        let metadata = self.metadata(path)?;
        let mut change = DefaultHasher::new();
        (
            metadata.ino(),
            metadata.size(),
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        )
            .hash(&mut change);
        Ok(Attributes {
            is_dir: metadata.is_dir(),
            size: metadata.len(),
            executable: metadata.is_dir() || metadata.permissions().mode() & 0o100 != 0,
            change: change.finish(),
            modified: Some(metadata.modified()?),
        })
    }

    fn list(&self, path: &str) -> VolumeResult<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(self.host_path(path))? {
            let entry = entry?;
            // An entry that went meanwhile is not in the directory.
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            // NFS names are UTF-8.
            if let (true, Ok(name)) = (is_exported(&metadata), entry.file_name().into_string()) {
                names.push(name);
            }
        }
        Ok(names)
    }

    fn read(&self, path: &str, offset: u64, len: u32) -> VolumeResult<Vec<u8>> {
        let file = File::open(self.host_path(path))?;
        let left = file.metadata()?.len().saturating_sub(offset);
        let wanted = usize::try_from(left.min(u64::from(len))).map_err(|_| VolumeError::Invalid)?;
        let mut data = vec![0; wanted];
        let mut filled = 0;
        while let Some(rest) = data.get_mut(filled..).filter(|rest| !rest.is_empty()) {
            let at = offset + u64::try_from(filled).map_err(|_| VolumeError::Invalid)?;
            match file.read_at(rest, at)? {
                0 => break,
                read => filled += read,
            }
        }
        data.truncate(filled);
        Ok(data)
    }

    fn write(
        &self,
        path: &str,
        offset: u64,
        data: &[u8],
        durable: bool,
    ) -> VolumeResult<Stability> {
        let file = OpenOptions::new().write(true).open(self.host_path(path))?;
        file.write_all_at(data, offset)?;
        if durable {
            self.sync(&file)?;
            Ok(Stability::Durable)
        } else {
            Ok(Stability::Unstable)
        }
    }

    fn commit(&self, path: &str) -> VolumeResult<()> {
        self.sync(&File::open(self.host_path(path))?)
    }

    fn create_file(&self, path: &str) -> VolumeResult<()> {
        File::create_new(self.host_path(path))?;
        self.sync_parent(path)
    }

    fn create_dir(&self, path: &str) -> VolumeResult<()> {
        fs::create_dir(self.host_path(path))?;
        self.sync_parent(path)
    }

    fn set_attributes(&self, path: &str, change: &AttributeChange) -> VolumeResult<()> {
        let host_path = self.host_path(path);
        if let Some(size) = change.size {
            OpenOptions::new()
                .write(true)
                .open(&host_path)?
                .set_len(size)?;
        }
        let file = File::open(&host_path)?;
        if let Some(executable) = change.executable
            && !file.metadata()?.is_dir()
        {
            let mode = if executable { 0o755 } else { 0o644 };
            file.set_permissions(Permissions::from_mode(mode))?;
        }
        if let Some(modified) = change.modified {
            file.set_times(FileTimes::new().set_modified(modified))?;
        }
        self.sync(&file)
    }

    fn remove(&self, path: &str) -> VolumeResult<()> {
        let host_path = self.host_path(path);
        if self.metadata(path)?.is_dir() {
            fs::remove_dir(host_path)?;
        } else {
            fs::remove_file(host_path)?;
        }
        self.sync_parent(path)
    }

    fn rename(&self, from: &str, to: &str) -> VolumeResult<()> {
        fs::rename(self.host_path(from), self.host_path(to))?;
        self.sync_parent(from)?;
        self.sync_parent(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_out_of_the_directory_is_neither_listed_nor_found() {
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret"), "x").unwrap();
        let inside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), inside.path().join("link")).unwrap();
        fs::write(inside.path().join("file"), "data").unwrap();
        let volume = DirectoryVolume::new(inside.path(), true);
        assert_eq!(volume.list("/"), Ok(vec!["file".to_owned()]));
        assert_eq!(volume.attributes("/link"), Err(VolumeError::NotFound));
    }

    #[test]
    fn a_read_ends_at_the_end_of_the_file() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("file"), "0123456789").unwrap();
        let volume = DirectoryVolume::new(directory.path(), true);
        assert_eq!(volume.read("/file", 8, 100), Ok(b"89".to_vec()));
        assert_eq!(volume.read("/file", 10, 1), Ok(Vec::new()));
        assert_eq!(volume.read("/file", u64::MAX, 1), Ok(Vec::new()));
    }

    #[test]
    fn attributes_that_a_client_sets_are_kept() {
        let directory = tempfile::tempdir().unwrap();
        let volume = DirectoryVolume::new(directory.path(), true);
        volume.create_file("/file").unwrap();
        let before = volume.attributes("/file").unwrap();
        let time = std::time::UNIX_EPOCH + std::time::Duration::new(1_000_000, 0);
        let change = AttributeChange {
            size: Some(7),
            executable: Some(true),
            modified: Some(time),
        };
        volume.set_attributes("/file", &change).unwrap();
        let after = volume.attributes("/file").unwrap();
        assert_eq!(
            (after.size, after.executable, after.modified),
            (7, true, Some(time))
        );
        assert_ne!(after.change, before.change);
    }
}
