#![cfg(target_os = "linux")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Mounts real filesystems and checks which way the kernel served them.
//!
//! The tests need `/dev/fuse`, a kernel built with `CONFIG_FUSE_IO_URING` and `CONFIG_FUSE_PASSTHROUGH`, and `fuse.enable_uring=Y`. They fail where one is missing, so they are ignored by default and the CI job that provides them runs them all. Those named `privileged_` need `CAP_SYS_ADMIN` as well, which the kernel asks for before it reads a backing file.

use std::ffi::OsStr;
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, mpsc};
use std::time::Duration;

use cascade_engine::backend::NullBackend;
use cascade_engine::presenter::VfsPresenter;
use cascade_engine::types::ItemId;
use cascade_engine::vfs::VfsTree;
use cascade_presenter_fuse::FusePresenter;
use cascade_presenter_fuse::host_tree::{HostTree, HostTreeOptions};
use cascade_presenter_fuse::io_uring_recall::{
    FdPinRoute, OpenFdDescriptor, ProcessDescriptor, TaskFreezeState,
};
use cascade_presenter_fuse::live_mount::{
    CasFuseState, LiveCasFuseConfig, LiveCasFuseMount, mount_live_cas_fuse,
};
use cascade_presenter_fuse::mount::{Audience, FuseMount, MountPlan, Negotiated, detach};
use cascade_presenter_fuse::node_fs::{FsResult, NodeAttr, NodeEntry, NodeFs, SetAttr};

/// Bound on an operation that takes no measurable time unless it hangs.
const HANG: Duration = Duration::from_mins(1);

/// Larger than one request and not a multiple of a page.
const LARGE: usize = 3 * 128 * 1024 + 777;

/// Run `work` on another thread, and fail if it does not end.
fn within_bound<T: Send + 'static>(what: &str, work: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, result) = mpsc::channel();
    std::thread::spawn(move || done.send(work()));
    result
        .recv_timeout(HANG)
        .unwrap_or_else(|error| panic!("{what}: {error}"))
}

fn pattern(length: usize) -> Vec<u8> {
    (0..=250).cycle().take(length).collect()
}

/// Unmount, so that no request is still being served, and return the requests in total, the requests through the ring, and the reads.
fn counts_at_the_end(mount: LiveCasFuseMount) -> [u64; 3] {
    let traffic = Arc::clone(mount.dataplane().traffic());
    unmount(mount);
    [&traffic.requests, &traffic.ring_requests, &traffic.reads]
        .map(|counter| counter.load(Ordering::Relaxed))
}

fn mount(
    state: &Arc<CasFuseState>,
    change: impl FnOnce(&mut LiveCasFuseConfig),
) -> (tempfile::TempDir, LiveCasFuseMount) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = LiveCasFuseConfig::new(dir.path());
    change(&mut config);
    let mount = mount_live_cas_fuse(&config, Arc::clone(state)).unwrap();
    (dir, mount)
}

fn unmount(mount: LiveCasFuseMount) {
    within_bound("unmount", move || mount.unmount()).unwrap();
}

/// Use every kind of request that a writable mount serves.
fn exercise_a_writable_mount(state: &CasFuseState, root: &Path) {
    let seed = std::fs::read(root.join("seed.bin")).unwrap();
    assert!(seed == pattern(LARGE), "the seed arrives whole");

    let path = root.join("written.bin");
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    file.write_all(&pattern(LARGE)).unwrap();
    file.sync_all().unwrap();
    assert!(state.get_file("written.bin").unwrap() == pattern(LARGE));
    file.seek(SeekFrom::Start(100_000)).unwrap();
    file.write_all(b"patched").unwrap();
    file.set_len(200_000).unwrap();
    let mut expected = pattern(200_000);
    expected[100_000..100_007].copy_from_slice(b"patched");
    let mut back = Vec::new();
    file.seek(SeekFrom::Start(0)).unwrap();
    file.read_to_end(&mut back).unwrap();
    assert!(back == expected, "a file reads back as it was written");
    drop(file);
    assert!(state.get_file("written.bin").unwrap() == expected);

    let meta = std::fs::metadata(&path).unwrap();
    assert_eq!((meta.len(), meta.nlink()), (200_000, 1));
    let missing = std::fs::read(root.join("missing")).unwrap_err();
    assert_eq!(missing.raw_os_error(), Some(libc::ENOENT));
    let unsupported = std::fs::create_dir(root.join("dir")).unwrap_err();
    assert_eq!(unsupported.raw_os_error(), Some(libc::ENOSYS));

    // More children than one listing request holds.
    let expected: Vec<_> = (0..700)
        .map(|at| format!("child-with-a-long-name-{at:04}"))
        .collect();
    for name in &expected {
        state.put_file(name.as_str(), Vec::new());
    }
    let mut listed: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("child-"))
        .collect();
    listed.sort();
    assert_eq!(listed, expected);
}

fn seeded_state() -> Arc<CasFuseState> {
    let state = CasFuseState::new(true).unwrap();
    state.put_file("seed.bin", pattern(LARGE));
    Arc::new(state)
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn the_ring_serves_every_request_of_a_writable_mount() {
    let state = seeded_state();
    let (_dir, live) = mount(&state, |_| {});
    let negotiated = live.dataplane().negotiated();
    assert_eq!(
        negotiated,
        Negotiated {
            io_uring: true,
            // A recall must see every write, so a writable mount never lets the kernel use a backing file.
            passthrough: false
        }
    );
    let root = live.mount_point().to_path_buf();
    within_bound("the workload", {
        let state = Arc::clone(&state);
        move || exercise_a_writable_mount(&state, &root)
    });
    let [requests, through_ring, reads] = counts_at_the_end(live);
    assert!(reads > 0);
    assert_eq!(requests, through_ring, "/dev/fuse carried requests");
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn every_processor_reaches_the_ring() {
    let state = seeded_state();
    let (_dir, live) = mount(&state, |_| {});
    let path = live.mount_point().join("seed.bin");
    // The kernel puts a request on the queue of the processor that made it.
    let processors = std::thread::available_parallelism().unwrap().get();
    for processor in 0..processors {
        let mut reader = Command::new("timeout");
        reader.arg(HANG.as_secs().to_string());
        reader.args(["taskset", "-c", &processor.to_string(), "cat"]);
        let output = reader.arg(&path).output().unwrap();
        assert!(output.status.success(), "processor {processor}: {output:?}");
        assert!(output.stdout == pattern(LARGE), "processor {processor}");
    }
    unmount(live);
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn the_device_serves_a_mount_that_asks_for_no_ring() {
    let state = seeded_state();
    let (_dir, live) = mount(&state, |config| config.enable_io_uring = false);
    assert_eq!(live.dataplane().negotiated(), Negotiated::default());
    let root = live.mount_point().to_path_buf();
    within_bound("the workload", {
        let state = Arc::clone(&state);
        move || exercise_a_writable_mount(&state, &root)
    });
    let [requests, through_ring, _] = counts_at_the_end(live);
    assert!(requests > 0);
    assert_eq!(through_ring, 0);
}

/// The route that a recall gives the descriptor of a running reader of `ino`.
fn recall_route(state: &CasFuseState, ino: u64) -> FdPinRoute {
    let reader = ProcessDescriptor {
        pid: 11,
        state: TaskFreezeState::SafeParkedExempt,
    };
    let descriptor = OpenFdDescriptor {
        fd: 3,
        owner_pid: 11,
        inode: ino,
        posix_lock: None,
    };
    state
        .trigger_recall(&[reader], &[descriptor])
        .unwrap()
        .fd_routes[0]
        .1
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn a_recall_counts_the_writers_that_the_kernel_reports() {
    let state = seeded_state();
    let (ino, _) = state.put_file("shared.bin", b"content".to_vec());
    let (_dir, live) = mount(&state, |_| {});
    let path = live.mount_point().join("shared.bin");

    let reader = std::fs::File::open(&path).unwrap();
    assert_eq!(recall_route(&state, ino), FdPinRoute::UnfrozenPinProxy);
    let writer = OpenOptions::new().write(true).open(&path).unwrap();
    assert_eq!(recall_route(&state, ino), FdPinRoute::PerOpPin);
    drop(writer);
    // The kernel sends RELEASE after close(2) returns.
    within_bound("the release of the writer", {
        let state = Arc::clone(&state);
        move || {
            while recall_route(&state, ino) != FdPinRoute::UnfrozenPinProxy {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    });
    drop(reader);
    unmount(live);
}

/// Read one file twice at once on a read-only mount, and check that the kernel did it without this process.
fn check_passthrough(io_uring: bool) {
    let state = seeded_state();
    let (_dir, live) = mount(&state, |config| {
        config.read_only = true;
        config.enable_io_uring = io_uring;
    });
    assert_eq!(
        live.dataplane().negotiated(),
        Negotiated {
            io_uring,
            passthrough: true
        }
    );
    let path = live.mount_point().join("seed.bin");
    within_bound("reads of a backing file", {
        let path = path.clone();
        move || {
            let mut first = std::fs::File::open(&path).unwrap();
            let second = std::fs::read(&path).unwrap();
            let mut content = Vec::new();
            first.read_to_end(&mut content).unwrap();
            assert!(content == pattern(LARGE) && second == content);
        }
    });
    // A later open registers the backing file again.
    assert!(std::fs::read(&path).unwrap() == pattern(LARGE));
    let refused = OpenOptions::new().write(true).open(&path).unwrap_err();
    assert_eq!(refused.raw_os_error(), Some(libc::EROFS));

    let [requests, through_ring, reads] = counts_at_the_end(live);
    assert_eq!(reads, 0, "this process served reads");
    assert_eq!(through_ring, if io_uring { requests } else { 0 });
}

#[test]
#[ignore = "needs CAP_SYS_ADMIN; see the module documentation"]
fn privileged_the_kernel_reads_backing_files_that_the_ring_opened() {
    check_passthrough(true);
}

#[test]
#[ignore = "needs CAP_SYS_ADMIN; see the module documentation"]
fn privileged_the_kernel_reads_backing_files_that_the_device_opened() {
    check_passthrough(false);
}

#[test]
#[ignore = "needs CAP_SYS_ADMIN; see the module documentation"]
fn privileged_a_writable_mount_reads_through_this_process() {
    let state = seeded_state();
    let (_dir, live) = mount(&state, |config| config.enable_passthrough = true);
    assert!(!live.dataplane().negotiated().passthrough);
    let content = std::fs::read(live.mount_point().join("seed.bin")).unwrap();
    assert!(content == pattern(LARGE));
    let [_, _, reads] = counts_at_the_end(live);
    assert!(reads > 0);
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn the_presenter_lists_its_tree_through_the_ring() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let backend = |id| Arc::new(NullBackend::new(id));
    let mut tree = VfsTree::new(backend("root"));
    tree.mount("docs".into(), backend("docs"));
    let presenter = Arc::new(FusePresenter::with_vfs(
        ItemId::new("root", "root"),
        Arc::new(RwLock::new(tree)),
        runtime.handle().clone(),
    ));
    let dir = tempfile::tempdir().unwrap();
    runtime.block_on(presenter.start(dir.path())).unwrap();
    let root = dir.path().to_path_buf();
    let names = within_bound("a listing", move || {
        assert!(std::fs::metadata(root.join("docs")).unwrap().is_dir());
        std::fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>()
    });
    assert_eq!(names, ["docs"]);
    within_bound("stop", move || runtime.block_on(presenter.stop())).unwrap();
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn an_unmount_ends_although_a_file_is_open() {
    unmount_with_an_open_file();
}

#[test]
#[ignore = "needs CAP_SYS_ADMIN; see the module documentation"]
fn privileged_an_unmount_ends_although_a_file_is_open() {
    unmount_with_an_open_file();
}

fn unmount_with_an_open_file() {
    for io_uring in [true, false] {
        let state = seeded_state();
        let (dir, live) = mount(&state, |config| config.enable_io_uring = io_uring);
        let mut open = std::fs::File::open(live.mount_point().join("seed.bin")).unwrap();
        unmount(live);
        let failure = within_bound("a read after the unmount", move || {
            open.read(&mut [0; 16]).unwrap_err()
        });
        // A read through the page cache reports every failure to fill a page as EIO.
        assert!(
            matches!(failure.raw_os_error(), Some(libc::EIO | libc::ENOTCONN)),
            "{failure}"
        );
        // The directory below the mount is back.
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn a_change_from_outside_reaches_a_file_that_is_open() {
    for io_uring in [true, false] {
        let (root, mount_point) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let file = root.path().join("file");
        std::fs::write(&file, "before").unwrap();
        let options = HostTreeOptions {
            time_to_live: Duration::ZERO,
            symlinks: true,
        };
        let plan = MountPlan {
            mount_point: mount_point.path().to_path_buf(),
            name: "shared".to_owned(),
            read_only: false,
            audience: Audience::OwnUser,
            io_uring,
            passthrough: false,
        };
        let tree = HostTree::open(root.path(), options).unwrap();
        let mount = FuseMount::new(&plan, Arc::new(tree)).unwrap();
        assert_eq!(mount.negotiated().io_uring, io_uring);
        let path = mount_point.path().join("file");
        let seen = within_bound("reads around a change", move || {
            let mut open = std::fs::File::open(path).unwrap();
            let before = std::io::read_to_string(&mut open).unwrap();
            // The size stays, so only the time tells.
            let changed = OpenOptions::new().write(true).open(&file).unwrap();
            (&changed).write_all(b"after!").unwrap();
            let later = std::time::SystemTime::now() + Duration::from_secs(1);
            changed.set_modified(later).unwrap();
            open.seek(SeekFrom::Start(0)).unwrap();
            [before, std::io::read_to_string(&mut open).unwrap()]
        });
        assert_eq!(seen, ["before", "after!"]);
        within_bound("unmount", move || mount.unmount()).unwrap();
    }
}

/// A filesystem that notes when its files are resized.
#[derive(Debug)]
struct Noting {
    state: Arc<CasFuseState>,
    notes: Mutex<Vec<&'static str>>,
}

impl Noting {
    fn note(&self, what: &'static str) {
        self.notes.lock().unwrap().push(what);
    }
}

impl NodeFs for Noting {
    fn time_to_live(&self) -> Duration {
        self.state.time_to_live()
    }
    fn lookup(&self, parent: u64, name: &OsStr) -> FsResult<NodeAttr> {
        self.state.lookup(parent, name)
    }
    fn getattr(&self, ino: u64) -> FsResult<NodeAttr> {
        self.state.getattr(ino)
    }
    fn read_dir(&self, ino: u64) -> FsResult<Vec<NodeEntry>> {
        self.state.read_dir(ino)
    }
    fn read(&self, ino: u64, handle: u64, offset: u64, size: u32) -> FsResult<Vec<u8>> {
        self.state.read(ino, handle, offset, size)
    }
    fn setattr(&self, ino: u64, change: &SetAttr) -> FsResult<NodeAttr> {
        self.note("change");
        self.state.setattr(ino, change)
    }
    fn size_change_started(&self, _ino: u64) {
        self.note("started");
    }
    fn size_change_finished(&self, _ino: u64) {
        self.note("finished");
    }
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn a_change_of_size_is_reported_around_its_answer() {
    for io_uring in [true, false] {
        let fs = Arc::new(Noting {
            state: seeded_state(),
            notes: Mutex::default(),
        });
        let dir = tempfile::tempdir().unwrap();
        let plan = MountPlan {
            mount_point: dir.path().to_path_buf(),
            name: "noting".to_owned(),
            read_only: false,
            audience: Audience::OwnUser,
            io_uring,
            passthrough: false,
        };
        let mount = FuseMount::new(&plan, fs.clone()).unwrap();
        assert_eq!(mount.negotiated().io_uring, io_uring);
        let path = dir.path().join("seed.bin");
        within_bound("a truncation", move || {
            let file = OpenOptions::new().write(true).open(path).unwrap();
            file.set_len(5).unwrap();
        });
        within_bound("unmount", move || mount.unmount()).unwrap();
        assert_eq!(
            *fs.notes.lock().unwrap(),
            ["started", "change", "finished"],
            "io_uring: {io_uring}"
        );
    }
}

/// A filesystem whose server dies on the first lookup.
#[derive(Debug)]
struct Dying(Arc<CasFuseState>);

impl NodeFs for Dying {
    fn time_to_live(&self) -> Duration {
        Duration::ZERO
    }
    fn lookup(&self, _parent: u64, _name: &OsStr) -> FsResult<NodeAttr> {
        panic!("the server dies here on purpose");
    }
    fn getattr(&self, ino: u64) -> FsResult<NodeAttr> {
        self.0.getattr(ino)
    }
    fn read_dir(&self, ino: u64) -> FsResult<Vec<NodeEntry>> {
        self.0.read_dir(ino)
    }
    fn read(&self, ino: u64, handle: u64, offset: u64, size: u32) -> FsResult<Vec<u8>> {
        self.0.read(ino, handle, offset, size)
    }
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn a_ring_that_dies_fails_its_callers_and_leaves_no_hang() {
    let dir = tempfile::tempdir().unwrap();
    let plan = MountPlan {
        mount_point: dir.path().to_path_buf(),
        name: "dying".to_owned(),
        read_only: true,
        audience: Audience::OwnUser,
        io_uring: true,
        passthrough: false,
    };
    let mount = FuseMount::new(&plan, Arc::new(Dying(seeded_state()))).unwrap();
    assert!(mount.negotiated().io_uring);
    let path = dir.path().join("anything");
    let failure = within_bound("a request to a dead server", move || {
        std::fs::metadata(path).unwrap_err()
    });
    assert!(
        matches!(
            failure.raw_os_error(),
            Some(libc::ECONNABORTED | libc::ENOTCONN)
        ),
        "{failure}"
    );
    let ended = within_bound("unmount", move || mount.unmount());
    assert!(ended.unwrap_err().to_string().contains("panicked"));
}

/// Names the directory of [`Silent`] to the process that is to be killed, which has a ring if [`RING`] is set too.
const KILLED: &str = "CASCADE_TEST_KILLED_WHILE_IT_UNMOUNTS";
const RING: &str = "CASCADE_TEST_RING";

/// A filesystem that stops answering once `unmounts` is set, and then makes the file `asked` when the kernel asks it something.
#[derive(Debug)]
struct Silent {
    state: Arc<CasFuseState>,
    unmounts: AtomicBool,
    asked: PathBuf,
}

impl NodeFs for Silent {
    fn time_to_live(&self) -> Duration {
        Duration::ZERO
    }
    fn lookup(&self, parent: u64, name: &OsStr) -> FsResult<NodeAttr> {
        self.state.lookup(parent, name)
    }
    fn getattr(&self, ino: u64) -> FsResult<NodeAttr> {
        if self.unmounts.load(Ordering::Acquire) {
            std::fs::write(&self.asked, []).unwrap();
            loop {
                std::thread::park();
            }
        }
        self.state.getattr(ino)
    }
    fn read_dir(&self, ino: u64) -> FsResult<Vec<NodeEntry>> {
        self.state.read_dir(ino)
    }
    fn read(&self, ino: u64, handle: u64, offset: u64, size: u32) -> FsResult<Vec<u8>> {
        self.state.read(ino, handle, offset, size)
    }
}

/// The process that [`a_process_that_is_killed_while_it_unmounts_ends`] kills.
#[test]
#[ignore = "only a process of another test does this"]
fn a_silent_filesystem_is_unmounted() {
    let Some(dir) = std::env::var_os(KILLED).map(PathBuf::from) else {
        return;
    };
    let fs = Arc::new(Silent {
        state: seeded_state(),
        unmounts: AtomicBool::new(false),
        asked: dir.join("asked"),
    });
    let io_uring = std::env::var_os(RING).is_some();
    let plan = MountPlan {
        mount_point: dir.join("mount"),
        name: "silent".to_owned(),
        read_only: false,
        audience: Audience::OwnUser,
        io_uring,
        passthrough: false,
    };
    let mount = FuseMount::new(&plan, fs.clone()).unwrap();
    assert_eq!(mount.negotiated().io_uring, io_uring);
    fs.unmounts.store(true, Ordering::Release);
    mount.unmount().unwrap();
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn a_process_that_is_killed_while_it_unmounts_ends() {
    for io_uring in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("mount")).unwrap();
        let point = dir.path().canonicalize().unwrap().join("mount");
        let mut unmounts = Command::new(std::env::current_exe().unwrap());
        unmounts
            .args(["--ignored", "--exact", "a_silent_filesystem_is_unmounted"])
            .env(KILLED, dir.path());
        if io_uring {
            unmounts.env(RING, "");
        }
        let mut process = unmounts.spawn().unwrap();
        let asked = dir.path().join("asked");
        within_bound("the kernel to ask the filesystem", move || {
            while !asked.exists() {
                std::thread::sleep(Duration::from_millis(10));
            }
        });

        process.kill().unwrap();
        let (done, ended) = mpsc::channel();
        std::thread::spawn(move || done.send(process.wait()));
        let ended = ended.recv_timeout(HANG);
        // Nobody answers for the mount, and so the directory cannot be removed before this.
        detach(&point).unwrap();
        let status = ended.expect("the killed process ends").unwrap();
        assert_eq!(status.signal(), Some(libc::SIGKILL), "ring: {io_uring}");
    }
}

/// Commands of a user of the mount that leave names, kinds and modes behind for the test to check.
const GUEST_WORK: &str = "set -e
cd \"$1\"
umask 022
echo content > file
mkdir dir
ln -s file symlink
ln file hard
mkfifo pipe
fallocate -l 65536 reserved
test \"$(stat -c %i file)\" = \"$(stat -c %i hard)\"
rm file
test \"$(cat hard)\" = content
test ! -r closed";

#[test]
#[ignore = "needs CAP_SYS_ADMIN; see the module documentation"]
fn privileged_what_any_user_makes_belongs_to_that_user() {
    const USER: u32 = 12_345;
    const GROUP: u32 = 23_456;
    for io_uring in [true, false] {
        let content = tempfile::tempdir().unwrap();
        let everyone = std::fs::Permissions::from_mode(0o777);
        std::fs::set_permissions(content.path(), everyone).unwrap();
        let closed = content.path().join("closed");
        std::fs::write(&closed, b"of root").unwrap();
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o600)).unwrap();
        // The directory that a tempdir makes is closed to other users.
        let place = tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o755))
            .tempdir()
            .unwrap();
        let options = HostTreeOptions {
            time_to_live: Duration::ZERO,
            symlinks: true,
        };
        let plan = MountPlan {
            mount_point: place.path().to_path_buf(),
            name: "shared".to_owned(),
            read_only: false,
            audience: Audience::EveryUser,
            io_uring,
            passthrough: false,
        };
        let tree = HostTree::open(content.path(), options).unwrap();
        let mount = FuseMount::new(&plan, Arc::new(tree)).unwrap();
        assert_eq!(mount.negotiated().io_uring, io_uring);

        let mut work = Command::new("timeout");
        work.arg(HANG.as_secs().to_string());
        work.args(["setpriv", "--clear-groups"]);
        work.args([format!("--reuid={USER}"), format!("--regid={GROUP}")]);
        work.args(["sh", "-c", GUEST_WORK, "sh"]).arg(place.path());
        let output = work.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        within_bound("unmount", move || mount.unmount()).unwrap();

        let made = |name: &str| {
            let meta = std::fs::symlink_metadata(content.path().join(name)).unwrap();
            assert_eq!((meta.uid(), meta.gid()), (USER, GROUP), "{name}");
            meta
        };
        let modes = ["hard", "dir", "pipe"].map(|name| made(name).mode());
        assert_eq!(modes, [0o100_644, 0o040_755, 0o010_644]);
        assert!(made("symlink").is_symlink());
        assert_eq!((made("hard").nlink(), made("reserved").len()), (1, 65536));
    }
}
