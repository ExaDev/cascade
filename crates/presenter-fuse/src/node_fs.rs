//! The filesystem contract that both FUSE transports serve.
//!
//! A [`NodeFs`] answers typed requests and knows nothing of `/dev/fuse` or of the ring. [`Server`] applies the rules that hold for every filesystem, so a request has one meaning whichever transport carried it.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::File;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// Permission and type bits of `st_mode`, which FUSE defines with the Linux values on every platform.
pub const S_IFMT: u32 = 0o170_000;
pub const S_IFDIR: u32 = 0o040_000;
pub const S_IFREG: u32 = 0o100_000;

/// The number of the root of every filesystem, which FUSE defines.
pub const ROOT_INODE: u64 = 1;

/// Resolve the calling process's effective UID. On Windows there is no
/// equivalent concept so the crate (which is a no-op outside Linux)
/// reports 0.
#[cfg(unix)]
#[allow(unsafe_code)]
pub(crate) fn current_uid() -> u32 {
    unsafe { libc::getuid() }
}

#[cfg(unix)]
#[allow(unsafe_code)]
pub(crate) fn current_gid() -> u32 {
    unsafe { libc::getgid() }
}

#[cfg(not(unix))]
pub(crate) const fn current_uid() -> u32 {
    0
}

#[cfg(not(unix))]
pub(crate) const fn current_gid() -> u32 {
    0
}

/// The error number a request fails with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FsError(pub i32);

pub type FsResult<T> = Result<T, FsError>;

impl From<std::io::Error> for FsError {
    fn from(error: std::io::Error) -> Self {
        Self(error.raw_os_error().unwrap_or(libc::EIO))
    }
}

/// Seconds and nanoseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Timestamp {
    pub seconds: i64,
    pub nanoseconds: u32,
}

/// Attributes of one node. `mode` holds the type bits as well as the permission bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeAttr {
    pub ino: u64,
    pub size: u64,
    /// Allocated size in units of 512 bytes.
    pub blocks: u64,
    pub accessed: Timestamp,
    pub modified: Timestamp,
    pub changed: Timestamp,
    pub mode: u32,
    pub nlink: u32,
    pub uid: u32,
    pub gid: u32,
    pub rdev: u32,
}

/// One child in a directory listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeEntry {
    pub ino: u64,
    /// Only the type bits are meaningful.
    pub mode: u32,
    pub name: std::ffi::OsString,
}

/// A time that `SETATTR` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewTime {
    Now,
    At(Timestamp),
}

/// The user and the group that something new belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    pub uid: u32,
    pub gid: u32,
}

/// The changes of one `SETATTR`; `None` leaves the attribute as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetAttr {
    pub mode: Option<u32>,
    pub uid: Option<u32>,
    pub gid: Option<u32>,
    pub size: Option<u64>,
    pub accessed: Option<NewTime>,
    pub modified: Option<NewTime>,
    /// The handle that the change was made through, if any.
    pub handle: Option<u64>,
}

/// Space and inode counts for `statfs(2)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub blocks: u64,
    pub blocks_free: u64,
    pub blocks_available: u64,
    pub files: u64,
    pub files_free: u64,
    pub block_size: u32,
    pub name_max: u32,
}

/// A filesystem addressed by node number. Node 1 is the root, and a node number never names a second node during a mount.
///
/// What a method makes belongs to its `owner`, or to the process that serves the filesystem when there is none.
///
/// A method that is not overridden answers `ENOSYS`, which tells the kernel not to ask again, except for those whose default does what a filesystem without the matching state should do.
pub trait NodeFs: Send + Sync + std::fmt::Debug {
    /// How long the kernel may reuse an attribute or a name before it asks again.
    fn time_to_live(&self) -> Duration;
    fn lookup(&self, parent: u64, name: &OsStr) -> FsResult<NodeAttr>;
    fn getattr(&self, ino: u64) -> FsResult<NodeAttr>;
    /// Children of a directory, without `.` and `..`, in any order.
    fn read_dir(&self, ino: u64) -> FsResult<Vec<NodeEntry>>;
    /// Up to `size` bytes at `offset`; fewer only at the end of the file.
    fn read(&self, ino: u64, handle: u64, offset: u64, size: u32) -> FsResult<Vec<u8>>;

    /// Open a file and return the number of the new handle.
    fn open(&self, _ino: u64, _flags: i32) -> FsResult<u64> {
        Ok(0)
    }
    /// A regular file whose content is that of the open file, which the kernel may read in place of asking for the content. It must stay the same file for as long as the node has an open handle.
    fn backing(&self, _ino: u64, _handle: u64) -> Option<Arc<File>> {
        None
    }
    fn release(&self, _ino: u64, _handle: u64) {}
    fn flush(&self, _ino: u64, _handle: u64) -> FsResult<()> {
        Ok(())
    }
    fn fsync(&self, _ino: u64, _handle: u64, _data_only: bool) -> FsResult<()> {
        Ok(())
    }
    /// The kernel dropped `count` references that earlier lookups gave it.
    fn forget(&self, _ino: u64, _count: u64) {}
    fn usage(&self) -> FsResult<Usage> {
        Ok(Usage {
            blocks: 0,
            blocks_free: 0,
            blocks_available: 0,
            files: 0,
            files_free: 0,
            block_size: 4096,
            name_max: 255,
        })
    }

    fn setattr(&self, _ino: u64, _change: &SetAttr) -> FsResult<NodeAttr> {
        Err(FsError(libc::ENOSYS))
    }
    /// A change of size was taken from the kernel. [`Self::size_change_finished`] follows once the kernel holds the answer.
    fn size_change_started(&self, _ino: u64) {}
    fn size_change_finished(&self, _ino: u64) {}
    fn write(&self, _ino: u64, _handle: u64, _offset: u64, _data: &[u8]) -> FsResult<u32> {
        Err(FsError(libc::ENOSYS))
    }
    /// Create the regular file if the name is free, and open it.
    fn create(
        &self,
        _parent: u64,
        _name: &OsStr,
        _mode: u32,
        _flags: i32,
        _owner: Option<Owner>,
    ) -> FsResult<(NodeAttr, u64)> {
        Err(FsError(libc::ENOSYS))
    }
    fn mkdir(
        &self,
        _parent: u64,
        _name: &OsStr,
        _mode: u32,
        _owner: Option<Owner>,
    ) -> FsResult<NodeAttr> {
        Err(FsError(libc::ENOSYS))
    }
    /// Make a file of the type that `mode` holds. `device` is the number of a device file as the kernel encodes it, and zero for every other type.
    fn mknod(
        &self,
        _parent: u64,
        _name: &OsStr,
        _mode: u32,
        _device: u32,
        _owner: Option<Owner>,
    ) -> FsResult<NodeAttr> {
        Err(FsError(libc::ENOSYS))
    }
    /// Give the node `ino` the further name `name`. The answer is about the same node.
    fn link(&self, _ino: u64, _parent: u64, _name: &OsStr) -> FsResult<NodeAttr> {
        // What link(2) says of a filesystem without hard links.
        Err(FsError(libc::EPERM))
    }
    /// Change the space of an open file as `fallocate(2)` does with these arguments.
    fn allocate(
        &self,
        _ino: u64,
        _handle: u64,
        _offset: u64,
        _length: u64,
        _mode: u32,
    ) -> FsResult<()> {
        Err(FsError(libc::ENOSYS))
    }
    fn unlink(&self, _parent: u64, _name: &OsStr) -> FsResult<()> {
        Err(FsError(libc::ENOSYS))
    }
    fn rmdir(&self, _parent: u64, _name: &OsStr) -> FsResult<()> {
        Err(FsError(libc::ENOSYS))
    }
    /// `flags` are those of `renameat2(2)`.
    fn rename(
        &self,
        _parent: u64,
        _name: &OsStr,
        _new_parent: u64,
        _new_name: &OsStr,
        _flags: u32,
    ) -> FsResult<()> {
        Err(FsError(libc::ENOSYS))
    }
    fn symlink(
        &self,
        _parent: u64,
        _name: &OsStr,
        _target: &OsStr,
        _owner: Option<Owner>,
    ) -> FsResult<NodeAttr> {
        Err(FsError(libc::ENOSYS))
    }
    /// The target of a symbolic link, as the bytes the kernel resolves.
    fn read_link(&self, _ino: u64) -> FsResult<Vec<u8>> {
        Err(FsError(libc::EINVAL))
    }
}

/// One request, borrowed from the buffer that the kernel filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op<'a> {
    Lookup {
        name: &'a OsStr,
    },
    GetAttr,
    SetAttr(SetAttr),
    ReadLink,
    Symlink {
        name: &'a OsStr,
        target: &'a OsStr,
        owner: Option<Owner>,
    },
    MkDir {
        name: &'a OsStr,
        mode: u32,
        owner: Option<Owner>,
    },
    MkNod {
        name: &'a OsStr,
        mode: u32,
        device: u32,
        owner: Option<Owner>,
    },
    Unlink {
        name: &'a OsStr,
    },
    RmDir {
        name: &'a OsStr,
    },
    Rename {
        name: &'a OsStr,
        new_parent: u64,
        new_name: &'a OsStr,
        flags: u32,
    },
    Open {
        flags: i32,
    },
    Create {
        name: &'a OsStr,
        mode: u32,
        flags: i32,
        owner: Option<Owner>,
    },
    Read {
        handle: u64,
        offset: u64,
        size: u32,
    },
    Write {
        handle: u64,
        offset: u64,
        data: &'a [u8],
        /// The page cache wrote the data back, on behalf of no particular caller.
        from_cache: bool,
    },
    Flush {
        handle: u64,
    },
    Fsync {
        handle: u64,
        data_only: bool,
    },
    Release {
        handle: u64,
    },
    OpenDir,
    ReadDir {
        handle: u64,
        /// Position in the stream that the listing resumes after; zero for its start.
        from: u64,
    },
    ReleaseDir {
        handle: u64,
    },
    /// Give the node `node` a further name, in the directory that the request is about.
    Link {
        node: u64,
        name: &'a OsStr,
    },
    Allocate {
        handle: u64,
        offset: u64,
        length: u64,
        mode: u32,
    },
    Usage,
    /// The request needs no action.
    Accept,
    /// The kernel must learn that the request is not served.
    Unsupported,
}

/// What a request is answered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Entry(NodeAttr),
    Attr(NodeAttr),
    Opened(u64),
    Created(NodeAttr, u64),
    Data(Vec<u8>),
    Written(u32),
    /// Children in the order of their positions.
    Children(Arc<Vec<NodeEntry>>),
    Usage(Usage),
    Done,
}

/// Whether `open(2)` flags let the handle change the content or the size of the file.
#[must_use]
pub const fn opens_for_writing(flags: i32) -> bool {
    flags & (libc::O_WRONLY | libc::O_RDWR | libc::O_TRUNC) != 0
}

/// Requests that a mount has served.
#[derive(Debug, Default)]
pub struct Traffic {
    /// Requests answered by either transport, except for those that take no answer.
    pub requests: AtomicU64,
    /// Requests answered through the ring.
    pub ring_requests: AtomicU64,
    /// Reads that this process answered, by either transport. The kernel serves the reads of a file open for passthrough without one.
    pub reads: AtomicU64,
}

/// What each open directory lists, by handle number.
///
/// A directory is listed once for each pass over it, however many requests that pass takes.
#[derive(Debug, Default)]
struct Listings {
    last_handle: u64,
    by_handle: BTreeMap<u64, Arc<Vec<NodeEntry>>>,
}

/// Answers requests from a [`NodeFs`], refusing every change on a read-only mount.
#[derive(Debug)]
pub struct Server {
    pub fs: Arc<dyn NodeFs>,
    pub read_only: bool,
    pub traffic: Arc<Traffic>,
    listings: Mutex<Listings>,
}

impl Server {
    #[must_use]
    pub fn new(fs: Arc<dyn NodeFs>, read_only: bool) -> Self {
        Self {
            fs,
            read_only,
            traffic: Arc::default(),
            listings: Mutex::default(),
        }
    }

    fn children(&self, ino: u64, handle: u64, from: u64) -> FsResult<Arc<Vec<NodeEntry>>> {
        let listed = |server: &Self| {
            let listings = server
                .listings
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            listings.by_handle.get(&handle).map(Arc::clone)
        };
        // A pass that starts again must see what changed since the last one.
        if from > 0
            && let Some(children) = listed(self)
        {
            return Ok(children);
        }
        let mut children = self.fs.read_dir(ino)?;
        children.sort_unstable_by_key(|child| child.ino);
        let children = Arc::new(children);
        self.listings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .by_handle
            .insert(handle, Arc::clone(&children));
        Ok(children)
    }

    /// Answer the request `op` on the node `ino`.
    ///
    /// # Errors
    /// Returns the error number that the kernel gives the caller.
    pub fn serve(&self, ino: u64, op: Op<'_>) -> FsResult<Reply> {
        self.traffic.requests.fetch_add(1, Ordering::Relaxed);
        if self.read_only && op.changes_the_filesystem() {
            return Err(FsError(libc::EROFS));
        }
        let fs = &self.fs;
        match op {
            Op::Lookup { name } => fs.lookup(ino, name).map(Reply::Entry),
            Op::GetAttr => fs.getattr(ino).map(Reply::Attr),
            Op::SetAttr(change) => fs.setattr(ino, &change).map(Reply::Attr),
            Op::ReadLink => fs.read_link(ino).map(Reply::Data),
            Op::Symlink {
                name,
                target,
                owner,
            } => fs.symlink(ino, name, target, owner).map(Reply::Entry),
            Op::MkDir { name, mode, owner } => fs.mkdir(ino, name, mode, owner).map(Reply::Entry),
            Op::MkNod {
                name,
                mode,
                device,
                owner,
            } => fs.mknod(ino, name, mode, device, owner).map(Reply::Entry),
            Op::Link { node, name } => fs.link(node, ino, name).map(Reply::Entry),
            Op::Allocate {
                handle,
                offset,
                length,
                mode,
            } => fs
                .allocate(ino, handle, offset, length, mode)
                .map(|()| Reply::Done),
            Op::Unlink { name } => fs.unlink(ino, name).map(|()| Reply::Done),
            Op::RmDir { name } => fs.rmdir(ino, name).map(|()| Reply::Done),
            Op::Rename {
                name,
                new_parent,
                new_name,
                flags,
            } => fs
                .rename(ino, name, new_parent, new_name, flags)
                .map(|()| Reply::Done),
            Op::Open { flags } => fs.open(ino, flags).map(Reply::Opened),
            Op::Create {
                name,
                mode,
                flags,
                owner,
            } => fs
                .create(ino, name, mode, flags, owner)
                .map(|(attr, handle)| Reply::Created(attr, handle)),
            Op::Read {
                handle,
                offset,
                size,
            } => {
                self.traffic.reads.fetch_add(1, Ordering::Relaxed);
                fs.read(ino, handle, offset, size).map(Reply::Data)
            }
            Op::Write {
                handle,
                offset,
                data,
                ..
            } => fs.write(ino, handle, offset, data).map(Reply::Written),
            Op::Flush { handle } => fs.flush(ino, handle).map(|()| Reply::Done),
            Op::Fsync { handle, data_only } => {
                fs.fsync(ino, handle, data_only).map(|()| Reply::Done)
            }
            Op::Release { handle } => {
                fs.release(ino, handle);
                Ok(Reply::Done)
            }
            Op::OpenDir => {
                let mut listings = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
                listings.last_handle += 1;
                Ok(Reply::Opened(listings.last_handle))
            }
            Op::ReadDir { handle, from } => self.children(ino, handle, from).map(Reply::Children),
            Op::ReleaseDir { handle } => {
                self.listings
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .by_handle
                    .remove(&handle);
                Ok(Reply::Done)
            }
            Op::Usage => fs.usage().map(Reply::Usage),
            Op::Accept => Ok(Reply::Done),
            Op::Unsupported => Err(FsError(libc::ENOSYS)),
        }
    }
}

impl Op<'_> {
    const fn changes_the_filesystem(&self) -> bool {
        match self {
            Self::SetAttr(_)
            | Self::Symlink { .. }
            | Self::MkDir { .. }
            | Self::Unlink { .. }
            | Self::RmDir { .. }
            | Self::Rename { .. }
            | Self::Create { .. }
            | Self::MkNod { .. }
            | Self::Link { .. }
            | Self::Allocate { .. }
            | Self::Write { .. } => true,
            Self::Open { flags } => opens_for_writing(*flags),
            _ => false,
        }
    }

    /// Whether the kernel issued the request by itself. Such a request is served before those of the same batch that a caller waits on, so that a caller never reads past a write-back or a release that the kernel had already queued.
    #[must_use]
    pub const fn is_background(&self) -> bool {
        matches!(
            self,
            Self::Write {
                from_cache: true,
                ..
            } | Self::Release { .. }
        )
    }
}

/// Position in a directory stream after the child `ino`.
///
/// It depends on the node alone, so a listing that resumes after the directory changed neither repeats nor skips a child that stayed. The positions 1 and 2 belong to `.` and `..`, and no child has the node number 1.
#[must_use]
pub const fn position_after(ino: u64) -> u64 {
    ino.saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A filesystem that would accept a change of any node.
    #[derive(Debug, Default)]
    struct Writable {
        listings: AtomicU64,
    }

    impl NodeFs for Writable {
        fn time_to_live(&self) -> Duration {
            Duration::ZERO
        }
        fn lookup(&self, _parent: u64, _name: &OsStr) -> FsResult<NodeAttr> {
            Err(FsError(libc::ENOENT))
        }
        fn getattr(&self, _ino: u64) -> FsResult<NodeAttr> {
            Err(FsError(libc::ENOENT))
        }
        fn read_dir(&self, _ino: u64) -> FsResult<Vec<NodeEntry>> {
            self.listings.fetch_add(1, Ordering::Relaxed);
            let child = |ino, name: &str| NodeEntry {
                ino,
                mode: S_IFREG,
                name: name.into(),
            };
            Ok(vec![child(9, "late"), child(2, "early")])
        }
        fn read(&self, _ino: u64, _handle: u64, _offset: u64, _size: u32) -> FsResult<Vec<u8>> {
            Ok(vec![1])
        }
        fn write(&self, _ino: u64, _handle: u64, _offset: u64, _data: &[u8]) -> FsResult<u32> {
            Ok(1)
        }
    }

    const WRITE: Op<'_> = Op::Write {
        handle: 1,
        offset: 0,
        data: b"x",
        from_cache: false,
    };

    #[test]
    fn a_read_only_mount_refuses_every_change() {
        let server = Server::new(Arc::new(Writable::default()), true);
        let name = OsStr::new("a");
        let changes = [
            WRITE,
            Op::SetAttr(SetAttr::default()),
            Op::Symlink {
                name,
                target: name,
                owner: None,
            },
            Op::MkDir {
                name,
                mode: 0,
                owner: None,
            },
            Op::MkNod {
                name,
                mode: 0,
                device: 0,
                owner: None,
            },
            Op::Link { node: 3, name },
            Op::Allocate {
                handle: 1,
                offset: 0,
                length: 1,
                mode: 0,
            },
            Op::Unlink { name },
            Op::RmDir { name },
            Op::Rename {
                name,
                new_parent: 1,
                new_name: name,
                flags: 0,
            },
            Op::Create {
                name,
                mode: 0,
                flags: 0,
                owner: None,
            },
            Op::Open {
                flags: libc::O_WRONLY,
            },
            Op::Open {
                flags: libc::O_RDWR,
            },
            Op::Open {
                flags: libc::O_RDONLY | libc::O_TRUNC,
            },
        ];
        for op in changes {
            assert_eq!(server.serve(2, op), Err(FsError(libc::EROFS)), "{op:?}");
        }
        let reading = Op::Open {
            flags: libc::O_RDONLY | libc::O_CREAT,
        };
        assert_eq!(server.serve(2, reading), Ok(Reply::Opened(0)));
        let writable = Server::new(Arc::new(Writable::default()), false);
        assert_eq!(writable.serve(2, WRITE), Ok(Reply::Written(1)));
    }

    #[test]
    fn only_what_the_kernel_issued_itself_is_background_work() {
        assert!(!WRITE.is_background());
        assert!(!Op::Flush { handle: 1 }.is_background());
        assert!(Op::Release { handle: 1 }.is_background());
        let written_back = Op::Write {
            handle: 1,
            offset: 0,
            data: b"x",
            from_cache: true,
        };
        assert!(written_back.is_background());
    }

    #[test]
    fn a_pass_over_a_directory_lists_it_once() {
        let fs = Arc::new(Writable::default());
        let server = Server::new(fs.clone(), false);
        let Ok(Reply::Opened(handle)) = server.serve(1, Op::OpenDir) else {
            panic!("a handle");
        };
        let read = |from| match server.serve(1, Op::ReadDir { handle, from }) {
            Ok(Reply::Children(children)) => [children[0].ino, children[1].ino],
            other => panic!("{other:?}"),
        };
        assert_eq!([read(0), read(3)], [[2, 9]; 2], "in the order of positions");
        assert_eq!(fs.listings.load(Ordering::Relaxed), 1);
        read(0);
        assert_eq!(fs.listings.load(Ordering::Relaxed), 2, "a new pass");

        assert_eq!(server.serve(1, Op::ReleaseDir { handle }), Ok(Reply::Done));
        assert!(server.listings.lock().unwrap().by_handle.is_empty());
    }
}
