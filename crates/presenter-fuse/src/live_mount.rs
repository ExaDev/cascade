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
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::inode::ROOT_INODE;
use crate::io_uring_recall::{
    FdPinRoute, FuseIoUringConfig, IoUringRecallController, IoUringRecallError, OpenFdDescriptor,
    ProcessDescriptor, QueuedFuseOp, RecallQuiesceReport, TaskFreezeState,
};
use crate::node_fs::{
    FsError, FsResult, NodeAttr, NodeEntry, NodeFs, Owner, S_IFDIR, S_IFREG, SetAttr, Timestamp,
    Usage, opens_for_writing,
};
use crate::ops::{current_gid, current_uid};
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
    /// Refuse every change. Only then may the kernel read content without this process, since a recall must see each write.
    pub read_only: bool,
    /// Let the kernel read content by itself. See [`Self::read_only`]: a writable mount never does.
    pub enable_passthrough: bool,
    /// Serve requests from an `io_uring` ring when the kernel offers it.
    pub enable_io_uring: bool,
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
            enable_io_uring: true,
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
                next_fh: 1,
                writable_handles: BTreeMap::new(),
            }),
        })
    }

    fn lock(&self) -> MutexGuard<'_, CasFuseInner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Record a handle that `OPEN` or `CREATE` gave on `ino` and return its number, which no other handle has had. `writable` is whether it can change the content or the size of the file.
    pub fn open_handle(&self, ino: u64, writable: bool) -> u64 {
        let mut guard = self.lock();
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
        let mut guard = self.lock();
        if let Some(ino) = guard.writable_handles.remove(&fh) {
            guard.recall.writers_mut(ino).open_wr_handles -= 1;
        }
    }

    /// Insert or replace a root-level CAS object and return its `(inode, blake3_digest)`.
    pub fn put_file(&self, name: impl Into<String>, data: Vec<u8>) -> (u64, [u8; 32]) {
        let name = name.into();
        let digest = *blake3::hash(&data).as_bytes();
        let mut guard = self.lock();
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
        let guard = self.lock();
        let ino = guard.name_to_ino.get(name)?;
        guard.files.get(ino).map(|entry| entry.data.clone())
    }

    /// Return the live BLAKE3 digest for a filename in [`CasFuseState`].
    #[must_use]
    pub fn digest_of(&self, name: &str) -> Option<[u8; 32]> {
        let guard = self.lock();
        let ino = guard.name_to_ino.get(name)?;
        guard.files.get(ino).map(|entry| entry.blake3_digest)
    }

    /// Enqueue a background or foreground operation onto the `io_uring` recall controller.
    pub fn enqueue_recall_op(&self, op: QueuedFuseOp) -> Result<(), IoUringRecallError> {
        let mut guard = self.lock();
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
        let mut guard = self.lock();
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
        let mut guard = self.lock();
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
        let mut guard = self.lock();
        guard.recall.quiesce_and_recall(tasks, open_fds)
    }

    /// Current monotonic recall / `INC_EPOCH` counter.
    #[must_use]
    pub fn recall_epoch(&self) -> u64 {
        let guard = self.lock();
        guard.recall.recall_epoch()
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

impl CasFuseInner {
    fn attr(&self, ino: u64) -> FsResult<NodeAttr> {
        self.files
            .get(&ino)
            .map(file_attr)
            .ok_or(FsError(libc::ENOENT))
    }

    fn file_mut(&mut self, ino: u64) -> FsResult<&mut CasFileEntry> {
        self.files.get_mut(&ino).ok_or(FsError(libc::ENOENT))
    }
}

fn node_attr(ino: u64, mode: u32, nlink: u32, size: u64) -> NodeAttr {
    NodeAttr {
        ino,
        size,
        blocks: size.div_ceil(512),
        accessed: Timestamp::default(),
        modified: Timestamp::default(),
        changed: Timestamp::default(),
        mode,
        nlink,
        uid: current_uid(),
        gid: current_gid(),
        rdev: 0,
    }
}

fn file_attr(entry: &CasFileEntry) -> NodeAttr {
    let size = u64::try_from(entry.data.len()).unwrap_or(u64::MAX);
    node_attr(
        entry.ino,
        S_IFREG | u32::from(entry.mode),
        entry.nlink,
        size,
    )
}

/// The permission bits that a file keeps.
fn permissions(mode: u32) -> FsResult<u16> {
    u16::try_from(mode & 0o777).map_err(|_| FsError(libc::EINVAL))
}

fn root_name(parent: u64, name: &OsStr) -> FsResult<&str> {
    if parent != ROOT_INODE {
        return Err(FsError(libc::ENOTDIR));
    }
    // Names are kept as UTF-8, so no other name exists.
    name.to_str().ok_or(FsError(libc::ENOENT))
}

impl NodeFs for CasFuseState {
    /// The content of a mount can be recalled at any time, so the kernel keeps nothing.
    fn time_to_live(&self) -> Duration {
        Duration::ZERO
    }

    fn lookup(&self, parent: u64, name: &OsStr) -> FsResult<NodeAttr> {
        let name = root_name(parent, name)?;
        let inner = self.lock();
        let ino = inner.name_to_ino.get(name).ok_or(FsError(libc::ENOENT))?;
        inner.attr(*ino)
    }

    fn getattr(&self, ino: u64) -> FsResult<NodeAttr> {
        if ino == ROOT_INODE {
            return Ok(node_attr(ROOT_INODE, S_IFDIR | 0o755, 2, 0));
        }
        self.lock().attr(ino)
    }

    fn read_dir(&self, ino: u64) -> FsResult<Vec<NodeEntry>> {
        if ino != ROOT_INODE {
            return Err(FsError(libc::ENOTDIR));
        }
        let inner = self.lock();
        let children = inner.files.values().map(|entry| NodeEntry {
            ino: entry.ino,
            mode: S_IFREG,
            name: entry.name.clone().into(),
        });
        Ok(children.collect())
    }

    fn open(&self, ino: u64, flags: i32) -> FsResult<u64> {
        self.lock().attr(ino)?;
        Ok(self.open_handle(ino, opens_for_writing(flags)))
    }

    /// A sealed memory file that holds the content.
    #[cfg(target_os = "linux")]
    fn backing(&self, ino: u64, _handle: u64) -> Option<Arc<std::fs::File>> {
        let data = self.lock().files.get(&ino)?.data.clone();
        sealed_file(&data)
            .inspect_err(|error| tracing::warn!(%error, ino, "cannot back a file with memory"))
            .ok()
            .map(Arc::new)
    }

    fn release(&self, _ino: u64, handle: u64) {
        self.release_handle(handle);
    }

    fn read(&self, ino: u64, _handle: u64, offset: u64, size: u32) -> FsResult<Vec<u8>> {
        let inner = self.lock();
        let entry = inner.files.get(&ino).ok_or(FsError(libc::ENOENT))?;
        let clamp =
            |at: u64| usize::try_from(at).map_or(entry.data.len(), |at| at.min(entry.data.len()));
        let range = clamp(offset)..clamp(offset.saturating_add(u64::from(size)));
        entry
            .data
            .get(range)
            .map(<[u8]>::to_vec)
            .ok_or(FsError(libc::EIO))
    }

    fn write(&self, ino: u64, _handle: u64, offset: u64, data: &[u8]) -> FsResult<u32> {
        let written = u32::try_from(data.len()).map_err(|_| FsError(libc::EINVAL))?;
        let start = usize::try_from(offset).map_err(|_| FsError(libc::EFBIG))?;
        let end = start.checked_add(data.len()).ok_or(FsError(libc::EFBIG))?;
        let mut inner = self.lock();
        let entry = inner.file_mut(ino)?;
        if end > entry.data.len() {
            entry.data.resize(end, 0);
        }
        entry
            .data
            .get_mut(start..end)
            .ok_or(FsError(libc::EIO))?
            .copy_from_slice(data);
        entry.blake3_digest = *blake3::hash(&entry.data).as_bytes();
        Ok(written)
    }

    fn create(
        &self,
        parent: u64,
        name: &OsStr,
        mode: u32,
        flags: i32,
        _owner: Option<Owner>,
    ) -> FsResult<(NodeAttr, u64)> {
        let name = root_name(parent, name).map_err(|_| FsError(libc::EINVAL))?;
        let mode = permissions(mode)?;
        let attr = {
            let mut inner = self.lock();
            let ino = if let Some(&existing) = inner.name_to_ino.get(name) {
                existing
            } else {
                let ino = inner.next_ino;
                inner.next_ino = inner.next_ino.saturating_add(1);
                inner.name_to_ino.insert(name.to_owned(), ino);
                inner.files.insert(
                    ino,
                    CasFileEntry {
                        ino,
                        name: name.to_owned(),
                        data: Vec::new(),
                        blake3_digest: *blake3::hash(&[]).as_bytes(),
                        nlink: 1,
                        mode,
                    },
                );
                ino
            };
            inner.attr(ino)?
        };
        Ok((attr, self.open_handle(attr.ino, opens_for_writing(flags))))
    }

    fn setattr(&self, ino: u64, change: &SetAttr) -> FsResult<NodeAttr> {
        if ino == ROOT_INODE {
            return self.getattr(ino);
        }
        let mut inner = self.lock();
        let entry = inner.file_mut(ino)?;
        if let Some(size) = change.size {
            let size = usize::try_from(size).map_err(|_| FsError(libc::EFBIG))?;
            entry.data.resize(size, 0);
            entry.blake3_digest = *blake3::hash(&entry.data).as_bytes();
        }
        if let Some(mode) = change.mode {
            entry.mode = permissions(mode)?;
        }
        inner.attr(ino)
    }

    fn size_change_started(&self, ino: u64) {
        self.lock().recall.writers_mut(ino).setattr_size_in_flight += 1;
    }

    fn size_change_finished(&self, ino: u64) {
        self.lock().recall.writers_mut(ino).setattr_size_in_flight -= 1;
    }

    fn usage(&self) -> FsResult<Usage> {
        Ok(Usage {
            blocks: 1024,
            blocks_free: 1024,
            blocks_available: 1024,
            files: 1024,
            files_free: 1024,
            block_size: 4096,
            name_max: 255,
        })
    }
}

/// A file in memory that holds `data` and that nobody can change any more.
#[cfg(target_os = "linux")]
fn sealed_file(data: &[u8]) -> std::io::Result<std::fs::File> {
    use rustix::fs::{MemfdFlags, SealFlags, fcntl_add_seals, memfd_create};
    use std::io::Write;

    let flags = MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING;
    let mut file = std::fs::File::from(memfd_create(c"cascade-content", flags)?);
    file.write_all(data)?;
    let seals = SealFlags::WRITE | SealFlags::SHRINK | SealFlags::GROW | SealFlags::SEAL;
    fcntl_add_seals(&file, seals)?;
    Ok(file)
}

/// Active Linux FUSE mount that unmounts cleanly on drop or [`Self::unmount`].
#[derive(Debug)]
pub struct LiveCasFuseMount {
    mount_point: PathBuf,
    #[cfg(target_os = "linux")]
    mount: crate::mount::FuseMount,
}

impl LiveCasFuseMount {
    /// Return the mounted directory path.
    #[must_use]
    pub fn mount_point(&self) -> &Path {
        &self.mount_point
    }

    /// The mount itself, with what the kernel agreed to and the requests it served.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub const fn dataplane(&self) -> &crate::mount::FuseMount {
        &self.mount
    }

    /// Unmount, and wait for the threads that served the mount.
    #[cfg(target_os = "linux")]
    pub fn unmount(self) -> anyhow::Result<()> {
        self.mount.unmount()?;
        Ok(())
    }

    /// Unmount fails on non-Linux hosts.
    #[cfg(not(target_os = "linux"))]
    pub fn unmount(self) -> anyhow::Result<()> {
        anyhow::bail!("live /dev/fuse unmount is only supported on Linux")
    }
}

/// Mount a live Linux FUSE CAS filesystem backed by [`CasFuseState`].
#[cfg(target_os = "linux")]
pub fn mount_live_cas_fuse(
    config: &LiveCasFuseConfig,
    state: Arc<CasFuseState>,
) -> anyhow::Result<LiveCasFuseMount> {
    std::fs::create_dir_all(&config.mount_point)?;
    let plan = crate::mount::MountPlan {
        mount_point: config.mount_point.clone(),
        name: config.fs_name.clone(),
        read_only: config.read_only,
        audience: crate::mount::Audience::OwnUser,
        io_uring: config.enable_io_uring,
        passthrough: config.enable_passthrough,
    };
    Ok(LiveCasFuseMount {
        mount_point: config.mount_point.clone(),
        mount: crate::mount::FuseMount::new(&plan, state)?,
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

    #[test]
    fn a_change_of_size_counts_until_the_kernel_holds_the_answer() {
        let state = CasFuseState::new(true).unwrap();
        let (ino, _) = state.put_file("shared.bin", vec![1; 16]);
        state.size_change_started(ino);
        assert_eq!(route_of_running_reader(&state, ino), FdPinRoute::PerOpPin);
        state.size_change_finished(ino);
        assert_eq!(
            route_of_running_reader(&state, ino),
            FdPinRoute::UnfrozenPinProxy
        );
    }

    #[test]
    fn files_are_read_and_written_by_range() {
        let state = CasFuseState::new(true).unwrap();
        let (made, handle) = state
            .create(ROOT_INODE, OsStr::new("a"), 0o640, libc::O_RDWR, None)
            .unwrap();
        assert_eq!(made.mode, S_IFREG | 0o640);
        assert_eq!(state.write(made.ino, handle, 2, b"xyz"), Ok(3));
        assert_eq!(state.read(made.ino, handle, 0, 4), Ok(b"\0\0xy".to_vec()));
        assert_eq!(state.read(made.ino, handle, 4, 100), Ok(b"z".to_vec()));
        assert_eq!(state.read(made.ino, handle, 5, 100), Ok(Vec::new()));
        assert_eq!(state.read(made.ino, handle, u64::MAX, 100), Ok(Vec::new()));
        let cut = SetAttr {
            size: Some(3),
            ..SetAttr::default()
        };
        assert_eq!(state.setattr(made.ino, &cut).unwrap().size, 3);
        assert_eq!(state.get_file("a").unwrap(), b"\0\0x");
        assert_eq!(
            state.digest_of("a").unwrap(),
            *blake3::hash(b"\0\0x").as_bytes()
        );
    }
}
