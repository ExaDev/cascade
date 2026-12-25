//! A directory of this host, served as a filesystem.
//!
//! Every path is walked from an open descriptor of the root without following a symbolic link, so a link in the tree never leads a request out of it, not even one that another process puts there while the request runs.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::FileExt;
use std::path::{Component, Path};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rustix::fd::OwnedFd;
use rustix::fs::{
    AtFlags, Dir, FileType, Gid, Mode, OFlags, RawMode, Stat, Timespec, Timestamps, Uid,
};

use crate::inode::ROOT_INODE;
use crate::node_fs::{
    FsError, FsResult, NewTime, NodeAttr, NodeEntry, NodeFs, S_IFREG, SetAttr, Timestamp, Usage,
};

/// How to open a directory on the way to a file. Linux needs no permission to list it.
#[cfg(target_os = "linux")]
const STEP_ACCESS: OFlags = OFlags::PATH;
#[cfg(not(target_os = "linux"))]
const STEP_ACCESS: OFlags = OFlags::RDONLY;

const STEP: OFlags = STEP_ACCESS
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// Device and inode number, which tell whether a name still leads to the same file.
type Identity = (u64, u64);

#[derive(Debug)]
struct Node {
    parent: u64,
    name: OsString,
    /// `None` until the node was looked up: a listing gives a node its number only.
    identity: Option<Identity>,
    /// References that the kernel holds.
    lookups: u64,
    /// Whether the name still leads to the node.
    linked: bool,
}

#[derive(Debug)]
struct Nodes {
    last_ino: u64,
    last_handle: u64,
    by_ino: BTreeMap<u64, Node>,
    by_name: BTreeMap<(u64, OsString), u64>,
    open: BTreeMap<u64, (u64, Arc<File>)>,
}

impl Nodes {
    /// The node called `name`, made if there is none.
    fn number(&mut self, parent: u64, name: &OsStr) -> u64 {
        let key = (parent, name.to_owned());
        if let Some(&ino) = self.by_name.get(&key) {
            return ino;
        }
        self.last_ino += 1;
        self.by_ino.insert(
            self.last_ino,
            Node {
                parent,
                name: name.to_owned(),
                identity: None,
                lookups: 0,
                linked: true,
            },
        );
        self.by_name.insert(key, self.last_ino);
        self.last_ino
    }

    /// Give the kernel a reference to the node called `name`, which is the file `identity`. A name that led to another file gets a new node.
    fn look_up(&mut self, parent: u64, name: &OsStr, identity: Identity) -> u64 {
        let known = self.by_name.get(&(parent, name.to_owned()));
        let replaced = known
            .and_then(|ino| self.by_ino.get(ino))
            .and_then(|node| node.identity)
            .is_some_and(|before| before != identity);
        if replaced {
            self.unlink(parent, name);
        }
        let ino = self.number(parent, name);
        if let Some(node) = self.by_ino.get_mut(&ino) {
            node.identity = Some(identity);
            node.lookups += 1;
        }
        ino
    }

    fn unlink(&mut self, parent: u64, name: &OsStr) {
        if let Some(ino) = self.by_name.remove(&(parent, name.to_owned()))
            && let Some(node) = self.by_ino.get_mut(&ino)
        {
            node.linked = false;
            self.drop_if_unused(ino);
        }
    }

    fn drop_if_unused(&mut self, ino: u64) {
        let unused = self
            .by_ino
            .get(&ino)
            .is_some_and(|node| !node.linked && node.lookups == 0);
        if unused && !self.open.values().any(|(opened, _)| *opened == ino) {
            self.by_ino.remove(&ino);
        }
    }

    /// Lead the name `to` to the node that `from` leads to.
    fn rename(&mut self, from: (u64, &OsStr), to: (u64, &OsStr)) {
        self.unlink(to.0, to.1);
        if let Some(ino) = self.by_name.remove(&(from.0, from.1.to_owned())) {
            self.link(ino, to);
        }
    }

    fn exchange(&mut self, one: (u64, &OsStr), other: (u64, &OsStr)) {
        let first = self.by_name.remove(&(one.0, one.1.to_owned()));
        let second = self.by_name.remove(&(other.0, other.1.to_owned()));
        for (ino, place) in [(first, other), (second, one)] {
            if let Some(ino) = ino {
                self.link(ino, place);
            }
        }
    }

    fn link(&mut self, ino: u64, (parent, name): (u64, &OsStr)) {
        self.by_name.insert((parent, name.to_owned()), ino);
        if let Some(node) = self.by_ino.get_mut(&ino) {
            node.parent = parent;
            name.clone_into(&mut node.name);
        }
    }

    /// The names that lead from the root to the node `ino`.
    fn path(&self, mut ino: u64) -> FsResult<Vec<OsString>> {
        let mut names = Vec::new();
        while ino != ROOT_INODE {
            let node = self.by_ino.get(&ino).filter(|node| node.linked);
            let node = node.ok_or(FsError(libc::ESTALE))?;
            names.push(node.name.clone());
            ino = node.parent;
        }
        names.reverse();
        Ok(names)
    }

    fn opened(&self, handle: u64) -> FsResult<Arc<File>> {
        let (_, file) = self.open.get(&handle).ok_or(FsError(libc::EBADF))?;
        Ok(Arc::clone(file))
    }
}

/// How a [`HostTree`] presents its directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostTreeOptions {
    /// How long the kernel may reuse what it learned. It must be zero when anything but the mount changes the directory.
    pub time_to_live: Duration,
    /// Let a symbolic link be created.
    pub symlinks: bool,
}

/// Serves the content of one directory.
#[derive(Debug)]
pub struct HostTree {
    root: OwnedFd,
    options: HostTreeOptions,
    nodes: Mutex<Nodes>,
}

/// The attributes of the node `ino`, from what `stat(2)` says of its file. The fields of that have other widths on other systems, and none of their values is out of range here.
#[allow(
    clippy::useless_conversion,
    clippy::unnecessary_cast,
    clippy::unnecessary_fallible_conversions
)]
fn attr_of(ino: u64, stat: &Stat) -> NodeAttr {
    let time = |seconds, nanoseconds| Timestamp {
        seconds,
        nanoseconds: u32::try_from(nanoseconds).unwrap_or_default(),
    };
    NodeAttr {
        ino,
        size: u64::try_from(stat.st_size).unwrap_or_default(),
        blocks: u64::try_from(stat.st_blocks).unwrap_or_default(),
        accessed: time(stat.st_atime, stat.st_atime_nsec),
        modified: time(stat.st_mtime, stat.st_mtime_nsec),
        changed: time(stat.st_ctime, stat.st_ctime_nsec),
        mode: u32::from(stat.st_mode),
        nlink: u32::try_from(stat.st_nlink).unwrap_or(u32::MAX),
        uid: stat.st_uid,
        gid: stat.st_gid,
        rdev: u32::try_from(stat.st_rdev).unwrap_or_default(),
    }
}

// The types depend on the system, and any distinct number names a device.
#[allow(
    trivial_numeric_casts,
    clippy::unnecessary_cast,
    clippy::cast_sign_loss
)]
const fn identity_of(stat: &Stat) -> Identity {
    (stat.st_dev as u64, stat.st_ino as u64)
}

fn stat_of(file: &File) -> io::Result<Stat> {
    Ok(rustix::fs::fstat(file)?)
}

fn look(dir: &OwnedFd, name: &OsStr) -> io::Result<Stat> {
    Ok(rustix::fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?)
}

/// Set the permission bits of what `name` leads to, without following it.
#[cfg(target_os = "linux")]
fn set_mode(dir: &OwnedFd, name: &OsStr, mode: Mode) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let file = rustix::fs::openat(dir, name, flags, Mode::empty())?;
    // fchmod(2) takes no descriptor opened with O_PATH, and fchmodat(2) no flag. This name leads to the open file itself.
    let path = format!("/proc/self/fd/{}", file.as_raw_fd());
    Ok(rustix::fs::chmod(path, mode)?)
}

/// Set the permission bits of what `name` leads to, without following it.
#[cfg(not(target_os = "linux"))]
fn set_mode(dir: &OwnedFd, name: &OsStr, mode: Mode) -> io::Result<()> {
    Ok(rustix::fs::chmodat(
        dir,
        name,
        mode,
        AtFlags::SYMLINK_NOFOLLOW,
    )?)
}

#[allow(trivial_numeric_casts, clippy::unnecessary_cast)] // The width of a mode depends on the system.
const fn permissions(mode: u32) -> Mode {
    // The mask leaves twelve bits, which every type for a mode has room for.
    Mode::from_raw_mode((mode & 0o7777) as RawMode)
}

fn timespec(time: Option<NewTime>) -> Timespec {
    let nanoseconds = |special| Timespec {
        tv_sec: 0,
        tv_nsec: special,
    };
    match time {
        None => nanoseconds(rustix::fs::UTIME_OMIT),
        Some(NewTime::Now) => nanoseconds(rustix::fs::UTIME_NOW),
        Some(NewTime::At(time)) => Timespec {
            tv_sec: time.seconds,
            tv_nsec: time.nanoseconds.into(),
        },
    }
}

impl HostTree {
    /// Serve the directory `root`, which may itself be reached through a symbolic link.
    ///
    /// # Errors
    /// Fails when `root` is not a directory that this process may list.
    pub fn open(root: &Path, options: HostTreeOptions) -> io::Result<Self> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        Ok(Self {
            root: rustix::fs::open(root, flags, Mode::empty())?,
            options,
            nodes: Mutex::new(Nodes {
                last_ino: ROOT_INODE,
                last_handle: 0,
                by_ino: BTreeMap::new(),
                by_name: BTreeMap::new(),
                open: BTreeMap::new(),
            }),
        })
    }

    fn nodes(&self) -> MutexGuard<'_, Nodes> {
        self.nodes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The node at a path relative to the root, if the kernel or a listing ever asked for it.
    #[must_use]
    pub fn node_at(&self, path: &Path) -> Option<u64> {
        let nodes = self.nodes();
        path.components().try_fold(ROOT_INODE, |ino, part| {
            let Component::Normal(name) = part else {
                return None;
            };
            nodes.by_name.get(&(ino, name.to_owned())).copied()
        })
    }

    /// The directory that holds the node, or `None` for the root and for a node that no name leads to.
    #[must_use]
    pub fn parent(&self, ino: u64) -> Option<u64> {
        let nodes = self.nodes();
        let node = nodes.by_ino.get(&ino).filter(|node| node.linked)?;
        Some(node.parent)
    }

    fn walk(&self, names: &[OsString]) -> FsResult<OwnedFd> {
        let mut dir = self.root.try_clone()?;
        for name in names {
            dir = rustix::fs::openat(&dir, name.as_os_str(), STEP, Mode::empty())
                .map_err(io::Error::from)?;
        }
        Ok(dir)
    }

    fn directory(&self, ino: u64) -> FsResult<OwnedFd> {
        let path = self.nodes().path(ino)?;
        self.walk(&path)
    }

    /// The directory that holds the node `ino`, and its name there. The root is its own `.`.
    fn place(&self, ino: u64) -> FsResult<(OwnedFd, OsString)> {
        let mut path = self.nodes().path(ino)?;
        let name = path.pop().unwrap_or_else(|| ".".into());
        Ok((self.walk(&path)?, name))
    }

    /// Look at the node, and check that its name still leads to it.
    fn look_at(&self, ino: u64) -> FsResult<Stat> {
        let (dir, name) = self.place(ino)?;
        let stat = look(&dir, &name)?;
        let expected = self.nodes().by_ino.get(&ino).and_then(|node| node.identity);
        if expected.is_some_and(|identity| identity != identity_of(&stat)) {
            return Err(FsError(libc::ESTALE));
        }
        Ok(stat)
    }

    fn entry(&self, parent: u64, name: &OsStr, stat: &Stat) -> NodeAttr {
        let ino = self.nodes().look_up(parent, name, identity_of(stat));
        attr_of(ino, stat)
    }

    fn insert_open(&self, ino: u64, file: File) -> u64 {
        let mut nodes = self.nodes();
        nodes.last_handle += 1;
        let handle = nodes.last_handle;
        nodes.open.insert(handle, (ino, Arc::new(file)));
        handle
    }

    fn file(&self, handle: u64) -> FsResult<Arc<File>> {
        self.nodes().opened(handle)
    }
}

/// The part of `open(2)` flags that the file of this host is opened with. The kernel resolves appending into offsets itself.
fn host_flags(flags: i32) -> OFlags {
    let access = match flags & (libc::O_WRONLY | libc::O_RDWR) {
        libc::O_WRONLY => OFlags::WRONLY,
        libc::O_RDWR => OFlags::RDWR,
        _ => OFlags::RDONLY,
    };
    let truncate = if flags & libc::O_TRUNC == 0 {
        OFlags::empty()
    } else {
        OFlags::TRUNC
    };
    // Without NONBLOCK, a pipe that took the place of a file would hold up the server.
    access | truncate | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC
}

impl NodeFs for HostTree {
    fn time_to_live(&self) -> Duration {
        self.options.time_to_live
    }

    fn lookup(&self, parent: u64, name: &OsStr) -> FsResult<NodeAttr> {
        let stat = look(&self.directory(parent)?, name)?;
        Ok(self.entry(parent, name, &stat))
    }

    fn getattr(&self, ino: u64) -> FsResult<NodeAttr> {
        match self.look_at(ino) {
            Ok(stat) => Ok(attr_of(ino, &stat)),
            // A file without a name lives on while it is open.
            Err(FsError(libc::ESTALE | libc::ENOENT)) => {
                let file = self
                    .nodes()
                    .open
                    .values()
                    .find_map(|(opened, file)| (*opened == ino).then(|| Arc::clone(file)));
                let file = file.ok_or(FsError(libc::ESTALE))?;
                Ok(attr_of(ino, &stat_of(&file)?))
            }
            Err(error) => Err(error),
        }
    }

    fn read_dir(&self, ino: u64) -> FsResult<Vec<NodeEntry>> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let dir = rustix::fs::openat(&self.directory(ino)?, ".", flags, Mode::empty())
            .map_err(io::Error::from)?;
        let mut children = Vec::new();
        for entry in Dir::new(dir).map_err(io::Error::from)? {
            let entry = entry.map_err(io::Error::from)?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if name == "." || name == ".." {
                continue;
            }
            children.push(NodeEntry {
                ino: self.nodes().number(ino, name),
                mode: match entry.file_type() {
                    // The type is a hint, which the lookup of the name corrects.
                    FileType::Unknown => S_IFREG,
                    #[allow(clippy::useless_conversion)]
                    // The width of a mode depends on the system.
                    known => u32::from(known.as_raw_mode()),
                },
                name: name.to_owned(),
            });
        }
        Ok(children)
    }

    fn open(&self, ino: u64, flags: i32) -> FsResult<u64> {
        let (dir, name) = self.place(ino)?;
        let file = rustix::fs::openat(&dir, name, host_flags(flags), Mode::empty())
            .map_err(io::Error::from)?;
        Ok(self.insert_open(ino, file.into()))
    }

    fn backing(&self, _ino: u64, handle: u64) -> Option<Arc<File>> {
        self.file(handle).ok()
    }

    fn release(&self, ino: u64, handle: u64) {
        let mut nodes = self.nodes();
        nodes.open.remove(&handle);
        nodes.drop_if_unused(ino);
    }

    fn forget(&self, ino: u64, count: u64) {
        let mut nodes = self.nodes();
        if let Some(node) = nodes.by_ino.get_mut(&ino) {
            node.lookups = node.lookups.saturating_sub(count);
            nodes.drop_if_unused(ino);
        }
    }

    fn read(&self, _ino: u64, handle: u64, offset: u64, size: u32) -> FsResult<Vec<u8>> {
        let file = self.file(handle)?;
        let mut data = vec![0; usize::try_from(size).map_err(|_| FsError(libc::EINVAL))?];
        let mut filled = 0;
        while let Some(rest) = data.get_mut(filled..).filter(|rest| !rest.is_empty()) {
            match file.read_at(rest, offset + filled as u64) {
                Ok(0) => break,
                Ok(read) => filled += read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error.into()),
            }
        }
        data.truncate(filled);
        Ok(data)
    }

    fn write(&self, _ino: u64, handle: u64, offset: u64, data: &[u8]) -> FsResult<u32> {
        self.file(handle)?.write_all_at(data, offset)?;
        u32::try_from(data.len()).map_err(|_| FsError(libc::EINVAL))
    }

    fn fsync(&self, _ino: u64, handle: u64, data_only: bool) -> FsResult<()> {
        let file = self.file(handle)?;
        let synced = if data_only {
            file.sync_data()
        } else {
            file.sync_all()
        };
        Ok(synced?)
    }

    fn create(
        &self,
        parent: u64,
        name: &OsStr,
        mode: u32,
        flags: i32,
    ) -> FsResult<(NodeAttr, u64)> {
        let dir = self.directory(parent)?;
        let open = |extra| {
            rustix::fs::openat(&dir, name, host_flags(flags) | extra, permissions(mode))
                .map(File::from)
                .map_err(io::Error::from)
        };
        let file = match open(OFlags::CREATE | OFlags::EXCL) {
            Ok(file) => {
                // The umask of this process has no say in the files of the mount.
                rustix::fs::fchmod(&file, permissions(mode)).map_err(io::Error::from)?;
                file
            }
            Err(error)
                if error.kind() == io::ErrorKind::AlreadyExists && flags & libc::O_EXCL == 0 =>
            {
                open(OFlags::empty())?
            }
            Err(error) => return Err(error.into()),
        };
        let attr = self.entry(parent, name, &stat_of(&file)?);
        Ok((attr, self.insert_open(attr.ino, file)))
    }

    fn mkdir(&self, parent: u64, name: &OsStr, mode: u32) -> FsResult<NodeAttr> {
        let dir = self.directory(parent)?;
        rustix::fs::mkdirat(&dir, name, permissions(mode)).map_err(io::Error::from)?;
        set_mode(&dir, name, permissions(mode))?;
        Ok(self.entry(parent, name, &look(&dir, name)?))
    }

    fn unlink(&self, parent: u64, name: &OsStr) -> FsResult<()> {
        rustix::fs::unlinkat(&self.directory(parent)?, name, AtFlags::empty())
            .map_err(io::Error::from)?;
        self.nodes().unlink(parent, name);
        Ok(())
    }

    fn rmdir(&self, parent: u64, name: &OsStr) -> FsResult<()> {
        rustix::fs::unlinkat(&self.directory(parent)?, name, AtFlags::REMOVEDIR)
            .map_err(io::Error::from)?;
        self.nodes().unlink(parent, name);
        Ok(())
    }

    fn rename(
        &self,
        parent: u64,
        name: &OsStr,
        new_parent: u64,
        new_name: &OsStr,
        flags: u32,
    ) -> FsResult<()> {
        let (from, to) = (self.directory(parent)?, self.directory(new_parent)?);
        let flags = rename_flags(flags).ok_or(FsError(libc::EINVAL))?;
        rustix::fs::renameat_with(&from, name, &to, new_name, flags).map_err(io::Error::from)?;
        let mut nodes = self.nodes();
        if flags.contains(rustix::fs::RenameFlags::EXCHANGE) {
            nodes.exchange((parent, name), (new_parent, new_name));
        } else if (parent, name) != (new_parent, new_name) {
            nodes.rename((parent, name), (new_parent, new_name));
        }
        Ok(())
    }

    fn symlink(&self, parent: u64, name: &OsStr, target: &OsStr) -> FsResult<NodeAttr> {
        if !self.options.symlinks {
            // What symlink(2) says of a filesystem without them.
            return Err(FsError(libc::EPERM));
        }
        let dir = self.directory(parent)?;
        rustix::fs::symlinkat(target, &dir, name).map_err(io::Error::from)?;
        Ok(self.entry(parent, name, &look(&dir, name)?))
    }

    fn read_link(&self, ino: u64) -> FsResult<Vec<u8>> {
        let (dir, name) = self.place(ino)?;
        let target = rustix::fs::readlinkat(&dir, name, Vec::new()).map_err(io::Error::from)?;
        Ok(OsString::from_vec(target.into_bytes()).into_vec())
    }

    fn setattr(&self, ino: u64, change: &SetAttr) -> FsResult<NodeAttr> {
        let opened = change.handle.map(|handle| self.file(handle)).transpose()?;
        if let Some(size) = change.size {
            if let Some(file) = &opened {
                file.set_len(size)?;
            } else {
                let handle = self.open(ino, libc::O_WRONLY)?;
                let resized = self.file(handle).and_then(|file| Ok(file.set_len(size)?));
                self.release(ino, handle);
                resized?;
            }
        }
        if let Some(mode) = change.mode {
            let (dir, name) = self.place(ino)?;
            set_mode(&dir, &name, permissions(mode))?;
        }
        if change.uid.is_some() || change.gid.is_some() {
            let (dir, name) = self.place(ino)?;
            let (uid, gid) = (change.uid.map(Uid::from_raw), change.gid.map(Gid::from_raw));
            rustix::fs::chownat(&dir, name, uid, gid, AtFlags::SYMLINK_NOFOLLOW)
                .map_err(io::Error::from)?;
        }
        if change.accessed.is_some() || change.modified.is_some() {
            let times = Timestamps {
                last_access: timespec(change.accessed),
                last_modification: timespec(change.modified),
            };
            if let Some(file) = &opened {
                rustix::fs::futimens(file, &times).map_err(io::Error::from)?;
            } else {
                let (dir, name) = self.place(ino)?;
                rustix::fs::utimensat(&dir, name, &times, AtFlags::SYMLINK_NOFOLLOW)
                    .map_err(io::Error::from)?;
            }
        }
        self.getattr(ino)
    }

    fn usage(&self) -> FsResult<Usage> {
        let stat = rustix::fs::fstatvfs(&self.root).map_err(io::Error::from)?;
        Ok(Usage {
            blocks: stat.f_blocks,
            blocks_free: stat.f_bfree,
            blocks_available: stat.f_bavail,
            files: stat.f_files,
            files_free: stat.f_ffree,
            block_size: u32::try_from(stat.f_frsize).map_err(|_| FsError(libc::EOVERFLOW))?,
            name_max: u32::try_from(stat.f_namemax).map_err(|_| FsError(libc::EOVERFLOW))?,
        })
    }
}

/// The flags of `renameat2(2)`, which FUSE passes on with their Linux values.
const fn rename_flags(flags: u32) -> Option<rustix::fs::RenameFlags> {
    match flags {
        0 => Some(rustix::fs::RenameFlags::empty()),
        1 => Some(rustix::fs::RenameFlags::NOREPLACE),
        2 => Some(rustix::fs::RenameFlags::EXCHANGE),
        _ => None,
    }
}

#[cfg(test)]
#[path = "host_tree_tests.rs"]
mod tests;
