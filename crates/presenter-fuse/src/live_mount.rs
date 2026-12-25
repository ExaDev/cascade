#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! Live Linux `/dev/fuse` CAS mount daemon (`CONFIG_FUSE_IO_URING`, `FUSE_PASSTHROUGH`,
//! split `virtio-pmem`/`virtio-fs` DAX planning, and recall quiesce wiring).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::io_uring_recall::{
    FdPinRoute, FuseIoUringConfig, IoUringRecallController, IoUringRecallError, OpenFdDescriptor,
    ProcessDescriptor, QueuedFuseOp, RecallQuiesceReport, TaskFreezeState,
};
use crate::split_dax::{DaxBacking, SplitDaxError, SplitDaxManager};

/// Detected Linux kernel and `/dev/fuse` host dataplane capabilities.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct LinuxFuseCapabilities {
    pub is_linux: bool,
    pub dev_fuse_present: bool,
    pub fusermount3_present: bool,
    pub kernel_release: String,
    pub kernel_at_least_6_17: bool,
    pub config_fuse_io_uring: bool,
    pub config_fuse_passthrough: bool,
    pub config_erofs_fs: bool,
    pub host_page_size: u32,
}

/// Parse `<major>.<minor>[...]` kernel release strings against the `>= 6.17` baseline.
#[must_use]
pub fn parse_kernel_at_least_6_17(release: &str) -> bool {
    let mut parts = release.trim().split(['.', '-']);
    let Some(maj_str) = parts.next() else {
        return false;
    };
    let Some(min_str) = parts.next() else {
        return false;
    };
    let Ok(major) = maj_str.parse::<u32>() else {
        return false;
    };
    let Ok(minor) = min_str.parse::<u32>() else {
        return false;
    };
    major > 6 || (major == 6 && minor >= 17)
}

/// Probe Linux kernel FUSE, `io_uring`, `FUSE_PASSTHROUGH`, and EROFS host capabilities.
#[cfg(target_os = "linux")]
#[must_use]
pub fn probe_linux_fuse_capabilities() -> LinuxFuseCapabilities {
    let dev_fuse_present = Path::new("/dev/fuse").exists();
    let fusermount3_present = Path::new("/usr/bin/fusermount3").exists()
        || Path::new("/bin/fusermount3").exists()
        || std::env::var_os("PATH").is_some_and(|path_var| {
            std::env::split_paths(&path_var).any(|dir| dir.join("fusermount3").exists())
        });

    let kernel_release = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map_or_else(|_| "unknown".to_string(), |s| s.trim().to_string());
    let kernel_at_least_6_17 = parse_kernel_at_least_6_17(&kernel_release);

    let config_path = format!("/boot/config-{kernel_release}");
    let cfg_text = std::fs::read_to_string(&config_path).unwrap_or_default();
    let config_fuse_io_uring = cfg_text.lines().any(|l| l == "CONFIG_FUSE_IO_URING=y");
    let config_fuse_passthrough = cfg_text.lines().any(|l| l == "CONFIG_FUSE_PASSTHROUGH=y");
    let config_erofs_fs = cfg_text
        .lines()
        .any(|l| l == "CONFIG_EROFS_FS=y" || l == "CONFIG_EROFS_FS=m");

    LinuxFuseCapabilities {
        is_linux: true,
        dev_fuse_present,
        fusermount3_present,
        kernel_release,
        kernel_at_least_6_17,
        config_fuse_io_uring,
        config_fuse_passthrough,
        config_erofs_fs,
        host_page_size: 4096,
    }
}

/// Probe Linux kernel FUSE, `io_uring`, `FUSE_PASSTHROUGH`, and EROFS host capabilities.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn probe_linux_fuse_capabilities() -> LinuxFuseCapabilities {
    LinuxFuseCapabilities {
        is_linux: false,
        dev_fuse_present: false,
        fusermount3_present: false,
        kernel_release: std::env::consts::OS.to_string(),
        kernel_at_least_6_17: false,
        config_fuse_io_uring: false,
        config_fuse_passthrough: false,
        config_erofs_fs: false,
        host_page_size: 4096,
    }
}

/// Resolved split-DAX and `io_uring`/passthrough dataplane plan for a Linux FUSE mount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitDaxMountPlan {
    pub backing: DaxBacking,
    pub use_io_uring_rw: bool,
    pub use_passthrough_ro: bool,
    pub require_strict_flushes: bool,
}

/// Build the split-DAX + `CONFIG_FUSE_IO_URING` + `FUSE_PASSTHROUGH` mount plan.
#[must_use]
pub const fn build_split_dax_mount_plan(
    extent_bytes: u64,
    dax_window_max: u64,
    caps: &LinuxFuseCapabilities,
) -> SplitDaxMountPlan {
    let dax_available = caps.is_linux && (caps.config_erofs_fs || dax_window_max > 0);
    let backing = SplitDaxManager::select_backing(extent_bytes, dax_available, dax_window_max);
    SplitDaxMountPlan {
        backing,
        use_io_uring_rw: caps.is_linux && caps.config_fuse_io_uring,
        use_passthrough_ro: caps.is_linux && caps.config_fuse_passthrough,
        require_strict_flushes: true,
    }
}

/// Configuration for [`mount_live_cas_fuse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveCasFuseConfig {
    pub mount_point: PathBuf,
    pub fs_name: String,
    pub read_only: bool,
    pub enable_passthrough: bool,
    pub enable_io_uring_recall: bool,
    pub dax_window_max: u64,
}

impl LiveCasFuseConfig {
    /// Construct a default read-write CAS FUSE mount configuration at `mount_point`.
    pub fn new(mount_point: impl Into<PathBuf>) -> Self {
        Self {
            mount_point: mount_point.into(),
            fs_name: "fabric-cas".to_string(),
            read_only: false,
            enable_passthrough: true,
            enable_io_uring_recall: true,
            dax_window_max: 64 * 1024 * 1024,
        }
    }
}

/// Snapshot metadata for a regular file exposed by [`CasFuseState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CasFileEntry {
    pub ino: u64,
    pub name: String,
    pub data: Vec<u8>,
    pub blake3_digest: [u8; 32],
    pub nlink: u32,
    pub mode: u16,
}

#[derive(Debug)]
struct CasFuseInner {
    next_ino: u64,
    files: BTreeMap<u64, CasFileEntry>,
    name_to_ino: BTreeMap<String, u64>,
    recall: IoUringRecallController,
    dax: SplitDaxManager,
    negotiated_passthrough: bool,
    next_fh: u64,
    /// The inode of each open handle that can write, by handle number.
    writable_handles: BTreeMap<u64, u64>,
}

/// Thread-safe CAS backing store and recall coordinator driving [`LiveCasFuseMount`].
#[derive(Debug)]
pub struct CasFuseState {
    inner: Mutex<CasFuseInner>,
}

impl CasFuseState {
    /// Create a new CAS FUSE state backed by [`IoUringRecallController`] and [`SplitDaxManager`].
    pub fn new(io_uring_enabled: bool) -> Result<Self, IoUringRecallError> {
        let recall = IoUringRecallController::new(FuseIoUringConfig {
            config_fuse_io_uring: io_uring_enabled,
            ..FuseIoUringConfig::default()
        })?;
        Ok(Self {
            inner: Mutex::new(CasFuseInner {
                next_ino: 2,
                files: BTreeMap::new(),
                name_to_ino: BTreeMap::new(),
                recall,
                dax: SplitDaxManager::new(),
                negotiated_passthrough: false,
                next_fh: 1,
                writable_handles: BTreeMap::new(),
            }),
        })
    }

    /// Record a handle that `OPEN` or `CREATE` gave on `ino` and return its number, which no other handle has had. `writable` is whether it can change the content or the size of the file.
    pub fn open_handle(&self, ino: u64, writable: bool) -> u64 {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let fh = guard.next_fh;
        guard.next_fh = guard.next_fh.saturating_add(1);
        if writable {
            guard.writable_handles.insert(fh, ino);
            guard.recall.writers_mut(ino).open_wr_handles += 1;
        }
        fh
    }

    /// End the handle `fh` on its `RELEASE`, which the kernel sends once the last descriptor and the last mapping of it have gone.
    pub fn release_handle(&self, fh: u64) {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(ino) = guard.writable_handles.remove(&fh) {
            guard.recall.writers_mut(ino).open_wr_handles -= 1;
        }
    }

    /// Insert or replace a root-level CAS object and return its `(inode, blake3_digest)`.
    pub fn put_file(&self, name: impl Into<String>, data: Vec<u8>) -> (u64, [u8; 32]) {
        let name = name.into();
        let digest = *blake3::hash(&data).as_bytes();
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(&ino) = guard.name_to_ino.get(&name) {
            if let Some(entry) = guard.files.get_mut(&ino) {
                entry.data = data;
                entry.blake3_digest = digest;
            }
            return (ino, digest);
        }
        let ino = guard.next_ino;
        guard.next_ino = guard.next_ino.saturating_add(1);
        guard.name_to_ino.insert(name.clone(), ino);
        guard.files.insert(
            ino,
            CasFileEntry {
                ino,
                name,
                data,
                blake3_digest: digest,
                nlink: 1,
                mode: 0o644,
            },
        );
        (ino, digest)
    }

    /// Read a stored CAS file payload by filename.
    #[must_use]
    pub fn get_file(&self, name: &str) -> Option<Vec<u8>> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ino = guard.name_to_ino.get(name)?;
        guard.files.get(ino).map(|entry| entry.data.clone())
    }

    /// Return the live BLAKE3 digest for a filename in [`CasFuseState`].
    #[must_use]
    pub fn digest_of(&self, name: &str) -> Option<[u8; 32]> {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ino = guard.name_to_ino.get(name)?;
        guard.files.get(ino).map(|entry| entry.blake3_digest)
    }

    /// Enqueue a background or foreground operation onto the `io_uring` recall controller.
    pub fn enqueue_recall_op(&self, op: QueuedFuseOp) -> Result<(), IoUringRecallError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.recall.enqueue(op)
    }

    /// Register a DAX / `MAP_PRIVATE` pin for `digest` with `SplitDaxManager`.
    pub fn register_dax_mapping(
        &self,
        digest: [u8; 32],
        byte_len: u64,
        page_size_bytes: u32,
        dax_available: bool,
        dax_window_max: u64,
    ) -> DaxBacking {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .dax
            .register_and_mmap(
                digest,
                byte_len,
                page_size_bytes,
                dax_available,
                dax_window_max,
            )
            .backing
    }

    /// Unlink a DAX extent; returns `false` if pinned by `active_map_count > 0`.
    pub fn unlink_dax_mapping(&self, digest: &[u8; 32]) -> Result<bool, SplitDaxError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.dax.unlink(digest)
    }

    /// Execute `IoUringRecallController::quiesce_and_recall` and record POSIX lock routes.
    ///
    /// # Errors
    /// Returns [`IoUringRecallError::UnparkedExiting`] while an exiting task is not parked.
    pub fn trigger_recall(
        &self,
        tasks: &[ProcessDescriptor],
        open_fds: &[OpenFdDescriptor],
    ) -> Result<RecallQuiesceReport, IoUringRecallError> {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.recall.quiesce_and_recall(tasks, open_fds)
    }

    /// Current monotonic recall / `INC_EPOCH` counter.
    #[must_use]
    pub fn recall_epoch(&self) -> u64 {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.recall.recall_epoch()
    }

    /// Whether the Linux kernel offered `FUSE_PASSTHROUGH` during `FUSE_INIT`.
    #[must_use]
    pub fn negotiated_passthrough(&self) -> bool {
        let guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.negotiated_passthrough
    }

    /// Return a deterministic default freeze classification helper for a single writer PID.
    #[must_use]
    pub fn default_writer_recall(
        &self,
        pid: u32,
        ino: u64,
    ) -> (Vec<ProcessDescriptor>, Vec<OpenFdDescriptor>) {
        let _ = FdPinRoute::PerOpPin;
        (
            vec![ProcessDescriptor {
                pid,
                state: TaskFreezeState::RunnableUser,
            }],
            vec![OpenFdDescriptor {
                fd: 3,
                owner_pid: pid,
                inode: ino,
                posix_lock: Some((0, 4096)),
            }],
        )
    }
}

/// Active Linux `/dev/fuse` mount handle that unmounts cleanly on drop or [`Self::unmount`].
#[derive(Debug)]
pub struct LiveCasFuseMount {
    mount_point: PathBuf,
    #[cfg(target_os = "linux")]
    session: Option<fuser::BackgroundSession>,
}

impl LiveCasFuseMount {
    /// Return the mounted directory path.
    #[must_use]
    pub fn mount_point(&self) -> &Path {
        &self.mount_point
    }

    /// Unmount the live FUSE session and join its background thread cleanly.
    #[cfg(target_os = "linux")]
    pub fn unmount(mut self) -> anyhow::Result<()> {
        if let Some(bg) = self.session.take() {
            bg.umount_and_join()?;
        }
        Ok(())
    }

    /// Unmount fails on non-Linux hosts.
    #[cfg(not(target_os = "linux"))]
    pub fn unmount(self) -> anyhow::Result<()> {
        anyhow::bail!("live /dev/fuse unmount is only supported on Linux")
    }
}

#[cfg(target_os = "linux")]
impl Drop for LiveCasFuseMount {
    fn drop(&mut self) {
        if let Some(bg) = self.session.take() {
            let _ = bg.umount_and_join();
        }
    }
}

/// Mount a live Linux `/dev/fuse` CAS filesystem backed by [`CasFuseState`].
#[cfg(target_os = "linux")]
pub fn mount_live_cas_fuse(
    config: &LiveCasFuseConfig,
    state: Arc<CasFuseState>,
) -> anyhow::Result<LiveCasFuseMount> {
    std::fs::create_dir_all(&config.mount_point)?;
    let fs = linux::LiveCasFuseFs {
        state,
        read_only: config.read_only,
        enable_passthrough: config.enable_passthrough,
    };
    let mut fuser_cfg = fuser::Config::default();
    let mut options = vec![
        fuser::MountOption::FSName(config.fs_name.clone()),
        fuser::MountOption::DefaultPermissions,
    ];
    if config.read_only {
        options.push(fuser::MountOption::RO);
    }
    fuser_cfg.mount_options = options;
    let session = fuser::spawn_mount2(fs, &config.mount_point, &fuser_cfg)?;
    Ok(LiveCasFuseMount {
        mount_point: config.mount_point.clone(),
        session: Some(session),
    })
}

/// Mounting `/dev/fuse` returns a clear platform error outside Linux.
#[cfg(not(target_os = "linux"))]
pub fn mount_live_cas_fuse(
    _config: &LiveCasFuseConfig,
    _state: Arc<CasFuseState>,
) -> anyhow::Result<LiveCasFuseMount> {
    anyhow::bail!("live /dev/fuse mount requires Linux")
}

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::OsStr;
    use std::os::unix::fs::MetadataExt;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use fuser::{
        Errno, FileAttr as FuseFileAttr, FileHandle, FileType, Filesystem, FopenFlags, Generation,
        INodeNo, InitFlags, KernelConfig, LockOwner, OpenFlags, ReplyAttr, ReplyCreate, ReplyData,
        ReplyDirectory, ReplyEmpty, ReplyEntry, ReplyOpen, ReplyStatfs, ReplyWrite, Request,
        TimeOrNow, WriteFlags,
    };

    use super::{CasFileEntry, CasFuseState};
    use crate::inode::ROOT_INODE;

    const NO_CACHE_TTL: Duration = Duration::from_secs(0);

    pub(super) struct LiveCasFuseFs {
        pub(super) state: Arc<CasFuseState>,
        pub(super) read_only: bool,
        pub(super) enable_passthrough: bool,
    }

    /// Whether `open(2)` flags let the handle change the content or the size of the file.
    const fn opens_for_writing(flags: i32) -> bool {
        flags & libc::O_ACCMODE != libc::O_RDONLY || flags & libc::O_TRUNC != 0
    }

    fn current_uid_gid() -> (u32, u32) {
        std::fs::metadata("/proc/self").map_or((0, 0), |meta| (meta.uid(), meta.gid()))
    }

    fn root_attr() -> FuseFileAttr {
        let (uid, gid) = current_uid_gid();
        FuseFileAttr {
            ino: INodeNo(ROOT_INODE),
            size: 0,
            blocks: 0,
            atime: UNIX_EPOCH,
            mtime: UNIX_EPOCH,
            ctime: UNIX_EPOCH,
            crtime: UNIX_EPOCH,
            kind: FileType::Directory,
            perm: 0o755,
            nlink: 2,
            uid,
            gid,
            rdev: 0,
            blksize: 4096,
            flags: 0,
        }
    }

    fn file_attr(entry: &CasFileEntry) -> FuseFileAttr {
        let (uid, gid) = current_uid_gid();
        let size = u64::try_from(entry.data.len()).unwrap_or(u64::MAX);
        FuseFileAttr {
            ino: INodeNo(entry.ino),
            size,
            blocks: size.div_ceil(512),
            atime: UNIX_EPOCH,
            mtime: UNIX_EPOCH,
            ctime: UNIX_EPOCH,
            crtime: UNIX_EPOCH,
            kind: FileType::RegularFile,
            perm: entry.mode,
            nlink: entry.nlink,
            uid,
            gid,
            rdev: 0,
            blksize: 4096,
            flags: 0,
        }
    }

    impl Filesystem for LiveCasFuseFs {
        fn init(&mut self, _req: &Request, config: &mut KernelConfig) -> std::io::Result<()> {
            let offered = config.capabilities().contains(InitFlags::FUSE_PASSTHROUGH);
            if self.enable_passthrough && offered {
                let _ = config.add_capabilities(InitFlags::FUSE_PASSTHROUGH);
                let _ = config.set_max_stack_depth(1);
            }
            let mut guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.negotiated_passthrough = offered;
            Ok(())
        }

        fn lookup(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEntry) {
            if u64::from(parent) != ROOT_INODE {
                reply.error(Errno::ENOENT);
                return;
            }
            let name_str = name.to_string_lossy();
            let guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(&ino) = guard.name_to_ino.get(name_str.as_ref()) else {
                reply.error(Errno::ENOENT);
                return;
            };
            let Some(entry) = guard.files.get(&ino) else {
                reply.error(Errno::ENOENT);
                return;
            };
            let attr = file_attr(entry);
            reply.entry(&NO_CACHE_TTL, &attr, Generation(0));
        }

        fn getattr(&self, _req: &Request, ino: INodeNo, _fh: Option<FileHandle>, reply: ReplyAttr) {
            let ino_u64 = u64::from(ino);
            if ino_u64 == ROOT_INODE {
                reply.attr(&NO_CACHE_TTL, &root_attr());
                return;
            }
            let guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(entry) = guard.files.get(&ino_u64) else {
                reply.error(Errno::ENOENT);
                return;
            };
            let attr = file_attr(entry);
            reply.attr(&NO_CACHE_TTL, &attr);
        }

        fn readdir(
            &self,
            _req: &Request,
            ino: INodeNo,
            _fh: FileHandle,
            offset: u64,
            mut reply: ReplyDirectory,
        ) {
            if u64::from(ino) != ROOT_INODE {
                reply.error(Errno::ENOTDIR);
                return;
            }
            let guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if offset == 0 {
                let _ = reply.add(INodeNo(ROOT_INODE), 1, FileType::Directory, ".");
            }
            if offset <= 1 {
                let _ = reply.add(INodeNo(ROOT_INODE), 2, FileType::Directory, "..");
            }
            let mut next_off = 2u64;
            for entry in guard.files.values() {
                next_off = next_off.saturating_add(1);
                if next_off <= offset {
                    continue;
                }
                if reply.add(
                    INodeNo(entry.ino),
                    next_off,
                    FileType::RegularFile,
                    &entry.name,
                ) {
                    reply.ok();
                    return;
                }
            }
            reply.ok();
        }

        fn open(&self, _req: &Request, ino: INodeNo, flags: OpenFlags, reply: ReplyOpen) {
            let ino_u64 = u64::from(ino);
            let known = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .files
                .contains_key(&ino_u64);
            if known {
                let fh = self.state.open_handle(ino_u64, opens_for_writing(flags.0));
                reply.opened(FileHandle(fh), FopenFlags::empty());
            } else {
                reply.error(Errno::ENOENT);
            }
        }

        fn create(
            &self,
            _req: &Request,
            parent: INodeNo,
            name: &OsStr,
            mode: u32,
            _umask: u32,
            flags: i32,
            reply: ReplyCreate,
        ) {
            if self.read_only {
                reply.error(Errno::EROFS);
                return;
            }
            if u64::from(parent) != ROOT_INODE {
                reply.error(Errno::ENOENT);
                return;
            }
            let name_str = name.to_string_lossy().to_string();
            let mut guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let ino = if let Some(&existing) = guard.name_to_ino.get(&name_str) {
                existing
            } else {
                let ino = guard.next_ino;
                guard.next_ino = guard.next_ino.saturating_add(1);
                let digest = *blake3::hash(&[]).as_bytes();
                let perm = u16::try_from(mode & 0o777).unwrap_or(0o644);
                guard.name_to_ino.insert(name_str.clone(), ino);
                guard.files.insert(
                    ino,
                    CasFileEntry {
                        ino,
                        name: name_str,
                        data: Vec::new(),
                        blake3_digest: digest,
                        nlink: 1,
                        mode: if perm == 0 { 0o644 } else { perm },
                    },
                );
                ino
            };
            let Some(entry) = guard.files.get(&ino) else {
                reply.error(Errno::EIO);
                return;
            };
            let attr = file_attr(entry);
            drop(guard);
            let fh = self.state.open_handle(ino, opens_for_writing(flags));
            reply.created(
                &NO_CACHE_TTL,
                &attr,
                Generation(0),
                FileHandle(fh),
                FopenFlags::empty(),
            );
        }

        fn read(
            &self,
            _req: &Request,
            ino: INodeNo,
            _fh: FileHandle,
            offset: u64,
            size: u32,
            _flags: OpenFlags,
            _lock_owner: Option<LockOwner>,
            reply: ReplyData,
        ) {
            let ino_u64 = u64::from(ino);
            let guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(entry) = guard.files.get(&ino_u64) else {
                reply.error(Errno::ENOENT);
                return;
            };
            let start = usize::try_from(offset).unwrap_or(usize::MAX);
            if start >= entry.data.len() {
                reply.data(&[]);
                return;
            }
            let max_len = usize::try_from(size).unwrap_or(usize::MAX);
            let end = start.saturating_add(max_len).min(entry.data.len());
            let slice = entry.data.get(start..end).unwrap_or(&[]);
            reply.data(slice);
        }

        fn write(
            &self,
            _req: &Request,
            ino: INodeNo,
            _fh: FileHandle,
            offset: u64,
            data: &[u8],
            _write_flags: WriteFlags,
            _flags: OpenFlags,
            _lock_owner: Option<LockOwner>,
            reply: ReplyWrite,
        ) {
            if self.read_only {
                reply.error(Errno::EROFS);
                return;
            }
            let ino_u64 = u64::from(ino);
            let Ok(start) = usize::try_from(offset) else {
                reply.error(Errno::EFBIG);
                return;
            };
            let Some(end) = start.checked_add(data.len()) else {
                reply.error(Errno::EFBIG);
                return;
            };
            let mut guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(entry) = guard.files.get_mut(&ino_u64) else {
                reply.error(Errno::ENOENT);
                return;
            };
            if end > entry.data.len() {
                entry.data.resize(end, 0);
            }
            let Some(target) = entry.data.get_mut(start..end) else {
                reply.error(Errno::EIO);
                return;
            };
            target.copy_from_slice(data);
            entry.blake3_digest = *blake3::hash(&entry.data).as_bytes();
            let written = u32::try_from(data.len()).unwrap_or(u32::MAX);
            reply.written(written);
        }

        fn setattr(
            &self,
            _req: &Request,
            ino: INodeNo,
            mode: Option<u32>,
            _uid: Option<u32>,
            _gid: Option<u32>,
            size: Option<u64>,
            _atime: Option<TimeOrNow>,
            _mtime: Option<TimeOrNow>,
            _ctime: Option<SystemTime>,
            _fh: Option<FileHandle>,
            _crtime: Option<SystemTime>,
            _chgtime: Option<SystemTime>,
            _bkuptime: Option<SystemTime>,
            _flags: Option<fuser::BsdFileFlags>,
            reply: ReplyAttr,
        ) {
            let ino_u64 = u64::from(ino);
            if ino_u64 == ROOT_INODE {
                reply.attr(&NO_CACHE_TTL, &root_attr());
                return;
            }
            if self.read_only && (size.is_some() || mode.is_some()) {
                reply.error(Errno::EROFS);
                return;
            }
            let mut guard = self
                .state
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(entry) = guard.files.get_mut(&ino_u64) else {
                reply.error(Errno::ENOENT);
                return;
            };
            if let Some(m) = mode {
                let perm = u16::try_from(m & 0o777).unwrap_or(entry.mode);
                if perm != 0 {
                    entry.mode = perm;
                }
            }
            if let Some(new_size) = size {
                let Ok(len) = usize::try_from(new_size) else {
                    reply.error(Errno::EFBIG);
                    return;
                };
                entry.data.resize(len, 0);
                entry.blake3_digest = *blake3::hash(&entry.data).as_bytes();
            }
            let attr = file_attr(entry);
            reply.attr(&NO_CACHE_TTL, &attr);
        }

        fn flush(
            &self,
            _req: &Request,
            _ino: INodeNo,
            _fh: FileHandle,
            _lock_owner: LockOwner,
            reply: ReplyEmpty,
        ) {
            reply.ok();
        }

        fn release(
            &self,
            _req: &Request,
            _ino: INodeNo,
            fh: FileHandle,
            _flags: OpenFlags,
            _lock_owner: Option<LockOwner>,
            _flush: bool,
            reply: ReplyEmpty,
        ) {
            self.state.release_handle(u64::from(fh));
            reply.ok();
        }

        fn fsync(
            &self,
            _req: &Request,
            _ino: INodeNo,
            _fh: FileHandle,
            _datasync: bool,
            reply: ReplyEmpty,
        ) {
            reply.ok();
        }

        fn statfs(&self, _req: &Request, _ino: INodeNo, reply: ReplyStatfs) {
            reply.statfs(1024, 1024, 1024, 1024, 1024, 4096, 255, 4096);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::opens_for_writing;

        #[test]
        fn write_access_and_truncation_open_for_writing() {
            assert!(!opens_for_writing(libc::O_RDONLY | libc::O_CREAT));
            assert!(opens_for_writing(libc::O_WRONLY));
            assert!(opens_for_writing(libc::O_RDWR));
            assert!(opens_for_writing(libc::O_RDONLY | libc::O_TRUNC));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The route a recall gives a running task that reads `ino`.
    fn route_of_running_reader(state: &CasFuseState, ino: u64) -> FdPinRoute {
        let reader = ProcessDescriptor {
            pid: 11,
            state: TaskFreezeState::SafeParkedExempt,
        };
        let fd = OpenFdDescriptor {
            fd: 3,
            owner_pid: 11,
            inode: ino,
            posix_lock: None,
        };
        state.trigger_recall(&[reader], &[fd]).unwrap().fd_routes[0].1
    }

    #[test]
    fn a_handle_that_can_write_counts_until_its_release() {
        let state = CasFuseState::new(true).unwrap();
        let (ino, _) = state.put_file("shared.bin", vec![1; 16]);

        let reader = state.open_handle(ino, false);
        assert_eq!(
            route_of_running_reader(&state, ino),
            FdPinRoute::UnfrozenPinProxy
        );
        let (first, second) = (state.open_handle(ino, true), state.open_handle(ino, true));
        state.release_handle(first);
        state.release_handle(reader);
        assert_eq!(
            route_of_running_reader(&state, ino),
            FdPinRoute::PerOpPin,
            "one writer is left"
        );
        state.release_handle(second);
        assert_eq!(
            route_of_running_reader(&state, ino),
            FdPinRoute::UnfrozenPinProxy
        );
    }
}
