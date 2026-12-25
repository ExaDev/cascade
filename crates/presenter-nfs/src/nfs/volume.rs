//! What an NFS server exports, independent of what stores it.

use std::time::SystemTime;

/// Why a volume refused an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeError {
    NotFound,
    Exists,
    NotDirectory,
    IsDirectory,
    NotEmpty,
    Invalid,
    Forbidden,
    ReadOnly,
    NoSpace,
    Io,
}

pub type VolumeResult<T> = Result<T, VolumeError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attributes {
    pub is_dir: bool,
    pub size: u64,
    pub executable: bool,
    /// Differs whenever the content or the attributes do. A client keeps cached data for as long as it sees the same value.
    pub change: u64,
    /// `None` when the store records no time.
    pub modified: Option<SystemTime>,
}

/// Attributes to set. `None` leaves an attribute as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AttributeChange {
    pub size: Option<u64>,
    pub executable: Option<bool>,
    pub modified: Option<SystemTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub total: u64,
    pub free: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stability {
    /// A crash may lose the data until [`Volume::commit`] returns.
    Unstable,
    Durable,
}

/// A tree of files and directories.
///
/// A path starts with `/`, separates names with one `/` and has no `.` or `..`; `/` is the root. Every change except a [`Stability::Unstable`] write is durable when the method returns.
///
/// The methods block, and an implementation may need the Tokio runtime of the caller.
pub trait Volume: Send + Sync + std::fmt::Debug {
    fn writable(&self) -> bool;
    fn space(&self) -> VolumeResult<Space>;
    fn attributes(&self, path: &str) -> VolumeResult<Attributes>;
    /// The names in a directory.
    fn list(&self, path: &str) -> VolumeResult<Vec<String>>;
    /// At most `len` bytes from `offset`, and fewer only at the end of the file.
    fn read(&self, path: &str, offset: u64, len: u32) -> VolumeResult<Vec<u8>>;
    /// Writes to an existing file. With `durable`, the result is [`Stability::Durable`].
    fn write(&self, path: &str, offset: u64, data: &[u8], durable: bool)
    -> VolumeResult<Stability>;
    /// Makes every earlier write to the file durable.
    fn commit(&self, path: &str) -> VolumeResult<()>;
    /// Creates an empty file, or fails with [`VolumeError::Exists`].
    fn create_file(&self, path: &str) -> VolumeResult<()>;
    fn create_dir(&self, path: &str) -> VolumeResult<()>;
    /// Applies `change`, except for attributes that the store does not record.
    fn set_attributes(&self, path: &str, change: &AttributeChange) -> VolumeResult<()>;
    /// Removes a file or an empty directory.
    fn remove(&self, path: &str) -> VolumeResult<()>;
    /// Moves `from` to `to`, replacing a file or an empty directory there.
    fn rename(&self, from: &str, to: &str) -> VolumeResult<()>;
}

/// The path of `name` in the directory `parent`.
#[must_use]
pub fn child_path(parent: &str, name: &str) -> String {
    if parent == "/" {
        format!("/{name}")
    } else {
        format!("{parent}/{name}")
    }
}

/// The directory that holds `path`, or `None` for the root.
#[must_use]
pub fn parent_path(path: &str) -> Option<&str> {
    match path.rsplit_once('/')? {
        ("", "") => None,
        ("", _) => Some("/"),
        (parent, _) => Some(parent),
    }
}
