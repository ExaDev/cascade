//! Mounts a [`NodeFs`] on Linux, over `io_uring` where the kernel offers it and over `/dev/fuse` otherwise.
//!
//! `fuser` mounts the filesystem and negotiates the connection. It also carries the requests that the kernel never sends through a ring, such as `FORGET`, and every request of a mount without one. Release 0.17 is the last that lets a filesystem ask for `FUSE_OVER_IO_URING` without serving the ring itself.

use std::ffi::OsStr;
use std::io;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use fuser::{
    BackingId, Errno, FileAttr, FileHandle, FileType, Filesystem, FopenFlags, Generation, INodeNo,
    InitFlags, KernelConfig, LockOwner, OpenFlags, RenameFlags, ReplyAttr, ReplyCreate, ReplyData,
    ReplyDirectory, ReplyEmpty, ReplyEntry, ReplyOpen, ReplyStatfs, ReplyWrite, Request, TimeOrNow,
    WriteFlags,
};

use rustix::mount::UnmountFlags;

use crate::connection::{self, Connection};
use crate::node_fs::{
    FsError, FsResult, NewTime, NodeAttr, NodeFs, Op, Owner, Reply, S_IFDIR, S_IFMT, S_IFREG,
    Server, SetAttr, Timestamp, Traffic, position_after,
};
use crate::passthrough::Backings;
use crate::uring::{Ring, RingServer, is_disconnect};
use crate::wire;

/// Largest read or write that the kernel sends in one request.
const MAX_TRANSFER: u32 = 128 * 1024;
/// Pages in a request when the server negotiates no other count (`FUSE_DEFAULT_MAX_PAGES_PER_REQ`).
const DEFAULT_MAX_PAGES: usize = 32;

/// How to mount a filesystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountPlan {
    pub mount_point: PathBuf,
    /// The source that the mount table shows.
    pub name: String,
    pub read_only: bool,
    pub audience: Audience,
    /// Serve requests from an `io_uring` ring when the kernel offers it.
    pub io_uring: bool,
    /// Let the kernel read the files that have a backing file by itself. It takes effect on a read-only mount only, since a recall must see every write, and needs `CAP_SYS_ADMIN`.
    pub passthrough: bool,
}

/// Who may reach a mount. The kernel checks the modes of its files as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    /// The user of this process.
    OwnUser,
    /// Every user of this host. A user other than root may allow that only where `/etc/fuse.conf` says so.
    EveryUser,
}

/// What the kernel and this process agreed on for a mount.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Negotiated {
    pub io_uring: bool,
    pub passthrough: bool,
}

/// A mounted filesystem. Dropping it unmounts.
#[derive(Debug)]
pub struct FuseMount {
    mount_point: PathBuf,
    session: Option<fuser::BackgroundSession>,
    connection: Option<Connection>,
    ring: Option<JoinHandle<io::Result<()>>>,
    traffic: Arc<Traffic>,
    negotiated: Negotiated,
}

impl FuseMount {
    /// Mount `fs` as `plan` says.
    ///
    /// # Errors
    /// Fails when the mount fails, or when the kernel offers a ring and then refuses it.
    pub fn new(plan: &MountPlan, fs: Arc<dyn NodeFs>) -> io::Result<Self> {
        let mount_point = plan.mount_point.canonicalize()?;
        let server = Arc::new(Server::new(fs, plan.read_only));
        let traffic = Arc::clone(&server.traffic);
        let ring = plan.io_uring.then(prepare_ring).flatten();
        let outcome = Arc::new(OnceLock::new());
        let adapter = Adapter {
            server: Arc::clone(&server),
            wanted: Negotiated {
                io_uring: ring.is_some(),
                passthrough: plan.passthrough && plan.read_only,
            },
            negotiated: Arc::clone(&outcome),
            backings: Mutex::new(Backings::new()),
        };

        let mut config = fuser::Config::default();
        config.mount_options = vec![
            fuser::MountOption::FSName(plan.name.clone()),
            fuser::MountOption::DefaultPermissions,
        ];
        if plan.read_only {
            config.mount_options.push(fuser::MountOption::RO);
        }
        config.acl = match plan.audience {
            Audience::OwnUser => fuser::SessionACL::Owner,
            Audience::EveryUser => fuser::SessionACL::All,
        };
        // This returns once the kernel has the answer to its INIT request, and unmounts again if the session is dropped.
        let session = fuser::Session::new(adapter, &mount_point, &config)?;
        let connection = Connection::of(&mount_point)?;
        let negotiated = outcome.get().copied().unwrap_or_default();
        let ring = match ring {
            Some(ring) if negotiated.io_uring => {
                let server = RingServer {
                    ring,
                    device: Arc::new(session.as_fd().try_clone_to_owned()?),
                    server,
                    passthrough: negotiated.passthrough,
                    connection: connection.try_clone()?,
                };
                Some(start_ring(server)?)
            }
            _ => None,
        };
        Ok(Self {
            mount_point,
            session: Some(session.spawn()?),
            connection: Some(connection),
            ring,
            traffic,
            negotiated,
        })
    }

    /// What the kernel agreed to.
    #[must_use]
    pub const fn negotiated(&self) -> Negotiated {
        self.negotiated
    }

    /// Requests served so far.
    #[must_use]
    pub const fn traffic(&self) -> &Arc<Traffic> {
        &self.traffic
    }

    /// Drop what the page cache and the attribute cache hold of the node `ino`.
    ///
    /// # Errors
    /// Fails when the connection has gone. A node that the kernel does not know is not an error.
    pub fn invalidate(&self, ino: u64) -> io::Result<()> {
        let Some(session) = &self.session else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        match session.notifier().inval_inode(INodeNo(ino), 0, 0) {
            Err(error) if error.raw_os_error() == Some(libc::ENOENT) => Ok(()),
            result => result,
        }
    }

    /// Unmount, and wait for the threads that served the mount.
    ///
    /// What the page cache still holds is written back first. Files that are open then fail: a mount that waited for them to be closed would never end while a process keeps one.
    ///
    /// # Errors
    /// Fails when the filesystem is still mounted, or when a serving thread or the write-back failed. In the last two cases the mount has ended.
    pub fn unmount(mut self) -> io::Result<()> {
        self.end()
    }

    fn end(&mut self) -> io::Result<()> {
        let (Some(session), Some(connection)) = (self.session.take(), self.connection.take())
        else {
            return Ok(());
        };
        let written_back = write_back(&self.mount_point);
        // Only `fusermount3` may unmount for an ordinary user, and dropping the session runs it. An aborted connection tells the session that nothing is left to unmount.
        let detached = rustix::mount::unmount(&self.mount_point, UnmountFlags::DETACH).is_ok();
        if detached {
            connection.abort();
        }
        let reader = reader_of(session);
        if !detached {
            connection.abort();
        }
        if connection::number_of(&self.mount_point)? == Some(connection.number) {
            return Err(io::Error::other(format!(
                "{} is still mounted",
                self.mount_point.display()
            )));
        }
        let read = reader
            .join()
            .map_err(|_| io::Error::other("the FUSE device thread panicked"))?;
        if let Some(ring) = self.ring.take() {
            ring.join()
                .map_err(|_| io::Error::other("the FUSE ring thread panicked"))??;
        }
        match read {
            Err(error) if !error.raw_os_error().is_some_and(is_disconnect) => Err(error),
            _ => written_back,
        }
    }
}

/// Take down a FUSE mount that a process left behind on the canonical path `mount_point`. A path without one is left as it is.
///
/// # Errors
/// Fails when the filesystem is still mounted.
pub fn detach(mount_point: &Path) -> io::Result<()> {
    if connection::number_of(mount_point)?.is_none()
        || rustix::mount::unmount(mount_point, UnmountFlags::DETACH).is_ok()
    {
        return Ok(());
    }
    // An ordinary user may not unmount, and this program does it for the user who mounted.
    let mut unmount = Command::new("fusermount3");
    unmount.args(["-u", "-z", "--"]).arg(mount_point);
    succeed(unmount, "cannot unmount", mount_point)
}

/// The thread that reads `/dev/fuse`. The rest of the session is dropped, which unmounts.
fn reader_of(session: fuser::BackgroundSession) -> JoinHandle<io::Result<()>> {
    let fuser::BackgroundSession { guard, .. } = session;
    guard
}

/// Have the kernel send every write that its page cache holds back.
///
/// Another process waits for that. This one answers for the mount, and a killed thread that waits for an answer ends only once it has one. If that thread were one of this process, neither would ever come: the kernel fails what waits once the process is gone, and that would wait for the thread.
fn write_back(mount_point: &Path) -> io::Result<()> {
    let mut sync = Command::new("sync");
    sync.args(["--file-system", "--"]).arg(mount_point);
    succeed(sync, "cannot write back", mount_point)
}

/// Run `command`, and fail with `failure`, `mount_point` and what it printed if it does.
fn succeed(mut command: Command, failure: &str, mount_point: &Path) -> io::Result<()> {
    let output = command.output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "{failure} {}: {}",
        mount_point.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}

impl Drop for FuseMount {
    fn drop(&mut self) {
        if let Err(error) = self.end() {
            tracing::warn!(%error, "cannot unmount a FUSE filesystem");
        }
    }
}

/// A ring for a mount, or `None` where this process may not have one, in which case `/dev/fuse` serves the mount.
fn prepare_ring() -> Option<Ring> {
    let page_size = rustix::param::page_size();
    let payload = (DEFAULT_MAX_PAGES * page_size).max(MAX_TRANSFER as usize);
    match Ring::prepare(payload) {
        Ok(ring) => Some(ring),
        Err(error) => {
            tracing::info!(%error, "io_uring is not available; /dev/fuse serves the mount");
            None
        }
    }
}

fn start_ring(server: RingServer) -> io::Result<JoinHandle<io::Result<()>>> {
    let (ready, started) = sync_channel(1);
    let thread = std::thread::Builder::new()
        .name("fuse-ring".to_owned())
        .spawn(move || {
            server.run(&ready).inspect_err(|error| {
                tracing::error!(%error, "the FUSE ring failed, and its connection is aborted");
            })
        })?;
    started
        .recv()
        .map_err(|_| io::Error::other("the FUSE ring thread panicked"))??;
    Ok(thread)
}

/// Serves requests that arrive through `/dev/fuse`.
#[derive(Debug)]
struct Adapter {
    server: Arc<Server>,
    wanted: Negotiated,
    negotiated: Arc<OnceLock<Negotiated>>,
    backings: Mutex<Backings<BackingId>>,
}

const fn errno(FsError(number): FsError) -> i32 {
    number
}

fn system_time(time: Timestamp) -> SystemTime {
    let whole = Duration::from_secs(time.seconds.unsigned_abs());
    let base = if time.seconds < 0 {
        SystemTime::UNIX_EPOCH - whole
    } else {
        SystemTime::UNIX_EPOCH + whole
    };
    base + Duration::from_nanos(u64::from(time.nanoseconds))
}

fn new_time(time: TimeOrNow) -> NewTime {
    let TimeOrNow::SpecificTime(time) = time else {
        return NewTime::Now;
    };
    let timestamp = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => Timestamp {
            seconds: i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
            nanoseconds: after.subsec_nanos(),
        },
        Err(before) => {
            let before = before.duration();
            // The nanoseconds count forwards from the second before.
            let borrowed = u32::from(before.subsec_nanos() > 0);
            Timestamp {
                seconds: i64::try_from(before.as_secs())
                    .map_or(i64::MIN, |seconds| -seconds - i64::from(borrowed)),
                nanoseconds: borrowed * 1_000_000_000 - before.subsec_nanos(),
            }
        }
    };
    NewTime::At(timestamp)
}

/// Whoever made the request, to whom what it makes belongs.
fn caller(request: &Request) -> Owner {
    Owner {
        uid: request.uid(),
        gid: request.gid(),
    }
}

const fn file_type(mode: u32) -> FileType {
    match mode & S_IFMT {
        S_IFDIR => FileType::Directory,
        S_IFREG => FileType::RegularFile,
        libc::S_IFLNK => FileType::Symlink,
        libc::S_IFIFO => FileType::NamedPipe,
        libc::S_IFSOCK => FileType::Socket,
        libc::S_IFCHR => FileType::CharDevice,
        _ => FileType::BlockDevice,
    }
}

fn file_attr(attr: &NodeAttr) -> FileAttr {
    FileAttr {
        ino: INodeNo(attr.ino),
        size: attr.size,
        blocks: attr.blocks,
        atime: system_time(attr.accessed),
        mtime: system_time(attr.modified),
        ctime: system_time(attr.changed),
        crtime: SystemTime::UNIX_EPOCH,
        kind: file_type(attr.mode),
        // The mask leaves twelve bits.
        perm: (attr.mode & 0o7777) as u16,
        nlink: attr.nlink,
        uid: attr.uid,
        gid: attr.gid,
        rdev: attr.rdev,
        blksize: wire::BLOCK_SIZE,
        flags: 0,
    }
}

/// Answer `$reply` with `$answer` when the result has the shape `$pattern`, and with its error otherwise. A [`Server`] gives each operation one shape.
macro_rules! answer {
    ($result:expr, $reply:ident, $pattern:pat => $answer:expr) => {
        match $result {
            Ok($pattern) => $answer,
            Ok(_) => $reply.error(Errno::EIO),
            Err(error) => $reply.error(Errno::from_i32(errno(error))),
        }
    };
}

impl Adapter {
    fn serve(&self, ino: INodeNo, op: Op<'_>) -> FsResult<Reply> {
        self.server.serve(u64::from(ino), op)
    }

    fn ttl(&self) -> Duration {
        self.server.fs.time_to_live()
    }
}

impl Filesystem for Adapter {
    fn init(&mut self, _req: &Request, config: &mut KernelConfig) -> io::Result<()> {
        // The ring entries have room for this much. The kernel may offer less read-ahead, and then keeps its own limit.
        if config.set_max_write(MAX_TRANSFER).is_err() {
            return Err(io::Error::other(
                "the kernel refuses the size of a transfer",
            ));
        }
        let _ = config.set_max_readahead(MAX_TRANSFER);
        // Something else than the mount may change a file that is open, and then its time tells the kernel to drop what it has cached of the content. Every kernel that this mounts on can do that.
        let _ = config.add_capabilities(InitFlags::FUSE_AUTO_INVAL_DATA);
        let io_uring = self.wanted.io_uring
            && config
                .add_capabilities(InitFlags::FUSE_OVER_IO_URING)
                .is_ok();
        let passthrough = self.wanted.passthrough
            && config.add_capabilities(InitFlags::FUSE_PASSTHROUGH).is_ok()
            && config.set_max_stack_depth(1).is_ok();
        let negotiated = Negotiated {
            io_uring,
            passthrough,
        };
        tracing::info!(?negotiated, "FUSE connection initialised");
        self.negotiated
            .set(negotiated)
            .map_err(|_| io::Error::other("a second INIT request"))
    }

    fn lookup(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEntry) {
        answer!(self.serve(parent, Op::Lookup { name }), reply,
            Reply::Entry(attr) => reply.entry(&self.ttl(), &file_attr(&attr), Generation(0)));
    }

    fn forget(&self, _req: &Request, ino: INodeNo, count: u64) {
        self.server.fs.forget(u64::from(ino), count);
    }

    fn getattr(&self, _req: &Request, ino: INodeNo, _fh: Option<FileHandle>, reply: ReplyAttr) {
        answer!(self.serve(ino, Op::GetAttr), reply,
            Reply::Attr(attr) => reply.attr(&self.ttl(), &file_attr(&attr)));
    }

    fn setattr(
        &self,
        _req: &Request,
        ino: INodeNo,
        mode: Option<u32>,
        uid: Option<u32>,
        gid: Option<u32>,
        size: Option<u64>,
        accessed: Option<TimeOrNow>,
        modified: Option<TimeOrNow>,
        _ctime: Option<SystemTime>,
        handle: Option<FileHandle>,
        _crtime: Option<SystemTime>,
        _chgtime: Option<SystemTime>,
        _bkuptime: Option<SystemTime>,
        _flags: Option<fuser::BsdFileFlags>,
        reply: ReplyAttr,
    ) {
        let change = SetAttr {
            mode,
            uid,
            gid,
            size,
            accessed: accessed.map(new_time),
            modified: modified.map(new_time),
            handle: handle.map(u64::from),
        };
        let resized = size.map(|_| u64::from(ino));
        if let Some(ino) = resized {
            self.server.fs.size_change_started(ino);
        }
        answer!(self.serve(ino, Op::SetAttr(change)), reply,
            Reply::Attr(attr) => reply.attr(&self.ttl(), &file_attr(&attr)));
        if let Some(ino) = resized {
            self.server.fs.size_change_finished(ino);
        }
    }

    fn readlink(&self, _req: &Request, ino: INodeNo, reply: ReplyData) {
        answer!(self.serve(ino, Op::ReadLink), reply, Reply::Data(target) => reply.data(&target));
    }

    fn symlink(
        &self,
        req: &Request,
        parent: INodeNo,
        name: &OsStr,
        target: &Path,
        reply: ReplyEntry,
    ) {
        let target = target.as_os_str();
        let owner = Some(caller(req));
        answer!(self.serve(parent, Op::Symlink { name, target, owner }), reply,
            Reply::Entry(attr) => reply.entry(&self.ttl(), &file_attr(&attr), Generation(0)));
    }

    fn mknod(
        &self,
        req: &Request,
        parent: INodeNo,
        name: &OsStr,
        mode: u32,
        umask: u32,
        rdev: u32,
        reply: ReplyEntry,
    ) {
        let op = Op::MkNod {
            name,
            mode: mode & !umask,
            device: rdev,
            owner: Some(caller(req)),
        };
        answer!(self.serve(parent, op), reply,
            Reply::Entry(attr) => reply.entry(&self.ttl(), &file_attr(&attr), Generation(0)));
    }

    fn link(
        &self,
        _req: &Request,
        ino: INodeNo,
        new_parent: INodeNo,
        name: &OsStr,
        reply: ReplyEntry,
    ) {
        let node = u64::from(ino);
        answer!(self.serve(new_parent, Op::Link { node, name }), reply,
            Reply::Entry(attr) => reply.entry(&self.ttl(), &file_attr(&attr), Generation(0)));
    }

    fn fallocate(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        offset: u64,
        length: u64,
        mode: i32,
        reply: ReplyEmpty,
    ) {
        let op = Op::Allocate {
            handle: u64::from(handle),
            offset,
            length,
            mode: mode.cast_unsigned(),
        };
        answer!(self.serve(ino, op), reply, Reply::Done => reply.ok());
    }

    fn mkdir(
        &self,
        req: &Request,
        parent: INodeNo,
        name: &OsStr,
        mode: u32,
        umask: u32,
        reply: ReplyEntry,
    ) {
        let mode = mode & !umask;
        let owner = Some(caller(req));
        answer!(self.serve(parent, Op::MkDir { name, mode, owner }), reply,
            Reply::Entry(attr) => reply.entry(&self.ttl(), &file_attr(&attr), Generation(0)));
    }

    fn unlink(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEmpty) {
        answer!(self.serve(parent, Op::Unlink { name }), reply, Reply::Done => reply.ok());
    }

    fn rmdir(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEmpty) {
        answer!(self.serve(parent, Op::RmDir { name }), reply, Reply::Done => reply.ok());
    }

    fn rename(
        &self,
        _req: &Request,
        parent: INodeNo,
        name: &OsStr,
        new_parent: INodeNo,
        new_name: &OsStr,
        flags: RenameFlags,
        reply: ReplyEmpty,
    ) {
        let op = Op::Rename {
            name,
            new_parent: u64::from(new_parent),
            new_name,
            flags: flags.bits(),
        };
        answer!(self.serve(parent, op), reply, Reply::Done => reply.ok());
    }

    fn open(&self, _req: &Request, ino: INodeNo, flags: OpenFlags, reply: ReplyOpen) {
        let result = self.serve(ino, Op::Open { flags: flags.0 });
        answer!(result, reply, Reply::Opened(handle) => {
            let node = u64::from(ino);
            let passthrough = self.negotiated.get().is_some_and(|agreed| agreed.passthrough);
            let mut backings = self.backings.lock().unwrap_or_else(PoisonError::into_inner);
            let backing = passthrough.then(|| {
                backings.acquire(node, handle, || {
                    let file = self.server.fs.backing(node, handle);
                    reply.open_backing(&*file.ok_or(io::ErrorKind::Unsupported)?)
                })
            });
            match backing {
                Some(Ok(backing)) => {
                    reply.opened_passthrough(FileHandle(handle), FopenFlags::empty(), backing);
                }
                Some(Err(error)) => {
                    tracing::debug!(%error, node, "a file is read through this process");
                    reply.opened(FileHandle(handle), FopenFlags::empty());
                }
                None => reply.opened(FileHandle(handle), FopenFlags::empty()),
            }
        });
    }

    fn create(
        &self,
        req: &Request,
        parent: INodeNo,
        name: &OsStr,
        mode: u32,
        umask: u32,
        flags: i32,
        reply: ReplyCreate,
    ) {
        let mode = mode & !umask;
        let op = Op::Create {
            name,
            mode,
            flags,
            owner: Some(caller(req)),
        };
        answer!(self.serve(parent, op), reply,
        Reply::Created(attr, handle) => reply.created(
            &self.ttl(),
            &file_attr(&attr),
            Generation(0),
            FileHandle(handle),
            FopenFlags::empty(),
        ));
    }

    fn read(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        offset: u64,
        size: u32,
        _flags: OpenFlags,
        _lock_owner: Option<LockOwner>,
        reply: ReplyData,
    ) {
        let handle = u64::from(handle);
        answer!(self.serve(ino, Op::Read { handle, offset, size }), reply,
            Reply::Data(data) => reply.data(&data));
    }

    fn write(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        offset: u64,
        data: &[u8],
        write_flags: WriteFlags,
        _flags: OpenFlags,
        _lock_owner: Option<LockOwner>,
        reply: ReplyWrite,
    ) {
        let op = Op::Write {
            handle: u64::from(handle),
            offset,
            data,
            from_cache: write_flags.contains(WriteFlags::FUSE_WRITE_CACHE),
        };
        answer!(self.serve(ino, op), reply, Reply::Written(size) => reply.written(size));
    }

    fn flush(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        _lock_owner: LockOwner,
        reply: ReplyEmpty,
    ) {
        let handle = u64::from(handle);
        answer!(self.serve(ino, Op::Flush { handle }), reply, Reply::Done => reply.ok());
    }

    fn release(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        _flags: OpenFlags,
        _lock_owner: Option<LockOwner>,
        _flush: bool,
        reply: ReplyEmpty,
    ) {
        let handle = u64::from(handle);
        self.backings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .release(u64::from(ino), handle);
        answer!(self.serve(ino, Op::Release { handle }), reply, Reply::Done => reply.ok());
    }

    fn fsync(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        data_only: bool,
        reply: ReplyEmpty,
    ) {
        let handle = u64::from(handle);
        answer!(self.serve(ino, Op::Fsync { handle, data_only }), reply, Reply::Done => reply.ok());
    }

    fn opendir(&self, _req: &Request, ino: INodeNo, _flags: OpenFlags, reply: ReplyOpen) {
        answer!(self.serve(ino, Op::OpenDir), reply,
            Reply::Opened(handle) => reply.opened(FileHandle(handle), FopenFlags::empty()));
    }

    fn releasedir(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        _flags: OpenFlags,
        reply: ReplyEmpty,
    ) {
        let handle = u64::from(handle);
        answer!(self.serve(ino, Op::ReleaseDir { handle }), reply, Reply::Done => reply.ok());
    }

    fn readdir(
        &self,
        _req: &Request,
        ino: INodeNo,
        handle: FileHandle,
        from: u64,
        mut reply: ReplyDirectory,
    ) {
        answer!(self.serve(ino, Op::ReadDir { handle: u64::from(handle), from }), reply, Reply::Children(children) => {
            let dots = [(1, "."), (2, "..")];
            let mut full = dots.iter().any(|&(position, name)| {
                position > from && reply.add(ino, position, FileType::Directory, name)
            });
            for child in children.iter() {
                let position = position_after(child.ino);
                if full {
                    break;
                }
                if position > from {
                    full = reply.add(INodeNo(child.ino), position, file_type(child.mode), &child.name);
                }
            }
            reply.ok();
        });
    }

    fn statfs(&self, _req: &Request, ino: INodeNo, reply: ReplyStatfs) {
        answer!(self.serve(ino, Op::Usage), reply, Reply::Usage(usage) => reply.statfs(
            usage.blocks,
            usage.blocks_free,
            usage.blocks_available,
            usage.files,
            usage.files_free,
            usage.block_size,
            usage.name_max,
            usage.block_size,
        ));
    }

    fn destroy(&mut self) {
        tracing::info!(
            reads = self.server.traffic.reads.load(Ordering::Relaxed),
            "FUSE filesystem destroyed"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_before_and_after_the_epoch_survive_a_round_trip() {
        for (seconds, nanoseconds) in [(0, 0), (12, 34), (-1, 0), (-2, 999_999_999)] {
            let time = Timestamp {
                seconds,
                nanoseconds,
            };
            let through = new_time(TimeOrNow::SpecificTime(system_time(time)));
            assert_eq!(through, NewTime::At(time));
        }
    }
}
