//! Mounts the server with the NFS client of the operating system and uses it as a program does.
//!
//! The tests need a macOS or Linux host, `python3`, and `sudo` without a password, so they are ignored by default. The `nfs-kernel-client` job in `.github/workflows/ci.yml` runs them:
//!
//! ```text
//! cargo test -p cascade-presenter-nfs --test kernel_client -- --ignored --test-threads=1
//! ```
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock, mpsc};
use std::time::Duration;

use cascade_engine::backend::Backend;
use cascade_engine::vfs::VfsTree;
use cascade_presenter_nfs::nfs::context::NfsContext;
use cascade_presenter_nfs::nfs::directory_volume::DirectoryVolume;
use cascade_presenter_nfs::nfs::engine_volume::EngineVolume;
use cascade_presenter_nfs::nfs::server::NfsServer;
use cascade_presenter_nfs::nfs::volume::{
    AttributeChange, Attributes, Space, Stability, Volume, VolumeError, VolumeResult,
};
use tempfile::TempDir;

/// How long the steps of one test may take. A client waits for ever for a server that does not answer, so the test must not wait for the client.
const PATIENCE: Duration = Duration::from_mins(2);

/// A server for one volume, on a runtime of its own, so that the test may block.
struct Server {
    runtime: tokio::runtime::Runtime,
    server: NfsServer,
}

impl Server {
    fn start(volume: Arc<dyn Volume>) -> Self {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let server = runtime
            .block_on(NfsServer::start_volume(
                "127.0.0.1:0".parse().unwrap(),
                volume,
            ))
            .unwrap();
        Self { runtime, server }
    }

    /// Mounts the server `mounts` times, each mount a separate client, and runs `test` with the mount points.
    fn with_mounts(self, mounts: usize, test: impl FnOnce(&[PathBuf]) + Send + 'static) {
        let port = self.server.local_addr.port();
        let points: Vec<TempDir> = (0..mounts).map(|_| tempfile::tempdir().unwrap()).collect();
        let paths: Vec<PathBuf> = points
            .iter()
            .map(|point| point.path().canonicalize().unwrap())
            .collect();
        let (done, finished) = mpsc::channel();
        let steps = {
            let paths = paths.clone();
            std::thread::spawn(move || {
                for path in &paths {
                    mount(port, path);
                    assert_version_4(path);
                }
                test(&paths);
                done.send(()).unwrap();
            })
        };
        let result = finished.recv_timeout(PATIENCE);
        for path in &paths {
            // The mount may be missing, when the test failed before it.
            let output = sudo(&["umount", "-f", path.to_str().unwrap()]);
            eprintln!("umount: {}", String::from_utf8_lossy(&output.stderr));
        }
        match result {
            Err(mpsc::RecvTimeoutError::Timeout) => panic!("the client did not finish in time"),
            // The thread ended without a word: its panic is the failure of the test.
            Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => steps.join().unwrap(),
        }
        self.runtime.block_on(self.server.stop()).unwrap();
        self.runtime.shutdown_background();
    }
}

fn sudo(command: &[&str]) -> Output {
    Command::new("sudo")
        .arg("-n")
        .args(command)
        .output()
        .unwrap()
}

fn mount(port: u16, path: &Path) {
    let path = path.to_str().unwrap();
    let output = if cfg!(target_os = "macos") {
        let options = format!("vers=4,resvport,port={port}");
        sudo(&["/sbin/mount_nfs", "-o", &options, "127.0.0.1:/", path])
    } else {
        // Two mounts of one server otherwise share their cache.
        let options = format!("vers=4.0,proto=tcp,port={port},nosharecache");
        sudo(&["mount", "-t", "nfs4", "-o", &options, "127.0.0.1:/", path])
    };
    assert!(
        output.status.success(),
        "mount: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_version_4(path: &Path) {
    let output = Command::new("nfsstat").arg("-m").output().unwrap();
    let mounts = String::from_utf8_lossy(&output.stdout).into_owned();
    let mount = &mounts[mounts.find(path.to_str().unwrap()).unwrap_or_else(|| {
        panic!("{} is not mounted:\n{mounts}", path.display());
    })..];
    let version = mount.find("vers=").unwrap();
    assert!(mount[version..].starts_with("vers=4"), "{mount}");
}

/// Bytes in which every 8-byte word differs, so that a misplaced or repeated block shows.
fn pattern(len: usize) -> Vec<u8> {
    (0_u64..)
        .flat_map(|word| word.wrapping_mul(0x9e37_79b9_7f4a_7c15).to_be_bytes())
        .take(len)
        .collect()
}

fn names(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

/// What every volume must do, seen through a mount. `backing` is where its files are.
fn use_files(mount: &Path, backing: &Path) {
    let content = pattern(3 * 1024 * 1024 + 17);
    fs::write(mount.join("large"), &content).unwrap();
    assert_eq!(fs::read(backing.join("large")).unwrap(), content);
    assert_eq!(fs::read(mount.join("large")).unwrap(), content);

    // Overwrite, extend past the end, and shorten.
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(mount.join("large"))
        .unwrap();
    file.seek(SeekFrom::Start(1_000_001)).unwrap();
    file.write_all(b"replaced").unwrap();
    file.seek(SeekFrom::Start(4 * 1024 * 1024)).unwrap();
    file.write_all(b"end").unwrap();
    drop(file);
    let mut expected = content;
    expected[1_000_001..1_000_009].copy_from_slice(b"replaced");
    expected.resize(4 * 1024 * 1024, 0);
    expected.extend_from_slice(b"end");
    assert_eq!(fs::read(backing.join("large")).unwrap(), expected);
    OpenOptions::new()
        .write(true)
        .open(mount.join("large"))
        .unwrap()
        .set_len(5)
        .unwrap();
    assert_eq!(fs::read(backing.join("large")).unwrap(), expected[..5]);

    let error = File::create_new(mount.join("large")).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    let error = File::open(mount.join("absent")).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);

    // Directories, with more entries than one READDIR returns.
    fs::create_dir(mount.join("dir")).unwrap();
    let mut expected: Vec<String> = (0..300).map(|n| format!("a-long-name-{n:04}")).collect();
    for name in &expected {
        File::create_new(mount.join("dir").join(name)).unwrap();
    }
    expected.sort_unstable();
    assert_eq!(names(&mount.join("dir")), expected);
    assert!(fs::remove_dir(mount.join("dir")).is_err());

    // A file that is open keeps working when it or its directory moves.
    let mut open = OpenOptions::new()
        .write(true)
        .open(mount.join("dir").join(&expected[0]))
        .unwrap();
    fs::rename(mount.join("dir"), mount.join("moved")).unwrap();
    open.write_all(b"late").unwrap();
    drop(open);
    assert_eq!(
        fs::read(backing.join("moved").join(&expected[0])).unwrap(),
        b"late"
    );
    fs::remove_dir_all(mount.join("moved")).unwrap();
    fs::remove_file(mount.join("large")).unwrap();
    assert_eq!(names(mount), Vec::<String>::new());
    assert!(!backing.join("moved").exists() && !backing.join("large").exists());
}

fn engine_volume(directory: &Path) -> EngineVolume {
    let config = toml::from_str(&format!("root_path = {:?}", directory.to_str().unwrap())).unwrap();
    let backend: Arc<dyn Backend> =
        Arc::from(cascade_backend_local::create_backend(&config).unwrap());
    let context = NfsContext::new(Arc::new(RwLock::new(VfsTree::new(backend))));
    EngineVolume::new(Arc::new(context), true)
}

#[test]
#[ignore = "mounts a file system"]
fn a_program_can_use_the_files_of_a_directory() {
    let backing = tempfile::tempdir().unwrap();
    let path = backing.path().to_owned();
    Server::start(Arc::new(DirectoryVolume::new(&path, true)))
        .with_mounts(1, move |mounts| use_files(&mounts[0], &path));
}

#[test]
#[ignore = "mounts a file system"]
fn a_program_can_use_the_files_of_the_engine() {
    let backing = tempfile::tempdir().unwrap();
    let path = backing.path().to_owned();
    Server::start(Arc::new(engine_volume(&path)))
        .with_mounts(1, move |mounts| use_files(&mounts[0], &path));
}

/// Close-to-open: an open that follows a close on another client reads what that client wrote, however recently this one read the file, and although neither the size nor the name changed.
#[test]
#[ignore = "mounts a file system"]
fn an_open_sees_what_another_client_closed() {
    let backing = tempfile::tempdir().unwrap();
    Server::start(Arc::new(DirectoryVolume::new(backing.path(), true))).with_mounts(2, |mounts| {
        let [one, two] = [0, 1].map(|mount| mounts[mount].join("file"));
        for round in 0..20 {
            let (writer, reader) = if round % 2 == 0 {
                (&one, &two)
            } else {
                (&two, &one)
            };
            let content = format!("round {round:04}");
            fs::write(writer, &content).unwrap();
            assert_eq!(fs::read_to_string(reader).unwrap(), content);
        }
    });
}

/// A process that takes a lock and holds it until its input closes.
struct LockHolder(Child);

/// Runs `call` in a Python process that has `path` open as `file`. Prints `locked`, or `busy` when the lock is held elsewhere.
fn lock_process(path: &Path, call: &str) -> (Child, String) {
    let script = format!(
        "import fcntl, sys\n\
         file = open(sys.argv[1], 'r+b')\n\
         try:\n    {call}\n    print('locked', flush=True)\n\
         except BlockingIOError:\n    print('busy', flush=True)\n\
         sys.stdin.read()\n"
    );
    let mut child = Command::new("python3")
        .args(["-c", &script, path.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut answer = [0; 5];
    let stdout = child.stdout.as_mut().unwrap();
    stdout.read_exact(&mut answer[..4]).unwrap();
    let answer = String::from_utf8_lossy(&answer[..4]).into_owned();
    (child, answer)
}

impl LockHolder {
    fn take(path: &Path, call: &str) -> Self {
        let (child, answer) = lock_process(path, call);
        assert_eq!(answer, "lock", "{call}");
        Self(child)
    }

    /// Ends the process, which releases its lock.
    fn release(mut self) {
        drop(self.0.stdin.take());
        assert!(self.0.wait().unwrap().success());
    }
}

fn can_lock(path: &Path, call: &str) -> bool {
    let (child, answer) = lock_process(path, call);
    LockHolder(child).release();
    match answer.as_str() {
        "lock" => true,
        "busy" => false,
        other => panic!("{call}: {other}"),
    }
}

/// `fcntl` locks bytes 100 to 199 and `flock` the whole file. The two clients share nothing but the server, so only it can tell one of the other's lock.
#[test]
#[ignore = "mounts a file system"]
fn advisory_locks_hold_between_clients() {
    let backing = tempfile::tempdir().unwrap();
    Server::start(Arc::new(DirectoryVolume::new(backing.path(), true))).with_mounts(2, |mounts| {
        let [one, two] = [0, 1].map(|mount| mounts[mount].join("file"));
        fs::write(&one, pattern(400)).unwrap();
        let range = |kind: &str, length: u64, start: u64| {
            format!("fcntl.lockf(file, fcntl.{kind} | fcntl.LOCK_NB, {length}, {start})")
        };

        let held = LockHolder::take(&one, &range("LOCK_EX", 100, 100));
        for (start, length, free) in [
            (0, 100, true),
            (0, 101, false),
            (150, 1, false),
            (199, 5, false),
            (200, 0, true),
            (0, 0, false),
        ] {
            let result = can_lock(&two, &range("LOCK_EX", length, start));
            assert_eq!(result, free, "{length} bytes from {start}");
        }
        assert!(!can_lock(&two, &range("LOCK_SH", 1, 150)));
        held.release();
        assert!(can_lock(&two, &range("LOCK_EX", 100, 100)));

        let shared = LockHolder::take(&two, &range("LOCK_SH", 100, 100));
        assert!(can_lock(&one, &range("LOCK_SH", 100, 100)));
        assert!(!can_lock(&one, &range("LOCK_EX", 100, 100)));
        shared.release();

        let whole = "fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)";
        let held = LockHolder::take(&one, whole);
        assert!(!can_lock(&two, whole));
        held.release();
        assert!(can_lock(&two, whole));
    });
}

/// A directory that knows which files have data that a crash may lose, and can refuse to make data durable.
#[derive(Debug)]
struct CommitLog {
    directory: DirectoryVolume,
    writes: AtomicUsize,
    unstable: Mutex<BTreeSet<String>>,
    refuse: AtomicBool,
}

impl Volume for CommitLog {
    fn writable(&self) -> bool {
        self.directory.writable()
    }
    fn space(&self) -> VolumeResult<Space> {
        self.directory.space()
    }
    fn attributes(&self, path: &str) -> VolumeResult<Attributes> {
        self.directory.attributes(path)
    }
    fn list(&self, path: &str) -> VolumeResult<Vec<String>> {
        self.directory.list(path)
    }
    fn read(&self, path: &str, offset: u64, len: u32) -> VolumeResult<Vec<u8>> {
        self.directory.read(path, offset, len)
    }
    fn write(
        &self,
        path: &str,
        offset: u64,
        data: &[u8],
        durable: bool,
    ) -> VolumeResult<Stability> {
        if durable && self.refuse.load(Ordering::SeqCst) {
            return Err(VolumeError::Io);
        }
        self.writes.fetch_add(1, Ordering::SeqCst);
        let stability = self.directory.write(path, offset, data, durable)?;
        if stability == Stability::Unstable {
            self.unstable.lock().unwrap().insert(path.to_owned());
        }
        Ok(stability)
    }
    fn commit(&self, path: &str) -> VolumeResult<()> {
        if self.refuse.load(Ordering::SeqCst) {
            return Err(VolumeError::Io);
        }
        self.directory.commit(path)?;
        self.unstable.lock().unwrap().remove(path);
        Ok(())
    }
    fn create_file(&self, path: &str) -> VolumeResult<()> {
        self.directory.create_file(path)
    }
    fn create_dir(&self, path: &str) -> VolumeResult<()> {
        self.directory.create_dir(path)
    }
    fn set_attributes(&self, path: &str, change: &AttributeChange) -> VolumeResult<()> {
        self.directory.set_attributes(path, change)
    }
    fn remove(&self, path: &str) -> VolumeResult<()> {
        self.directory.remove(path)
    }
    fn rename(&self, from: &str, to: &str) -> VolumeResult<()> {
        self.directory.rename(from, to)
    }
}

/// `fsync(2)` returns when the volume has made the file durable, and fails when the volume cannot.
#[test]
#[ignore = "mounts a file system"]
fn fsync_makes_the_file_durable_or_fails() {
    let backing = tempfile::tempdir().unwrap();
    let volume = Arc::new(CommitLog {
        directory: DirectoryVolume::new(backing.path(), true),
        writes: AtomicUsize::new(0),
        unstable: Mutex::new(BTreeSet::new()),
        refuse: AtomicBool::new(false),
    });
    let path = backing.path().to_owned();
    Server::start(volume.clone()).with_mounts(1, move |mounts| {
        // `File::sync_all` is F_FULLFSYNC on macOS, which is a different request from fsync(2).
        let fsync = |file: &File| rustix::fs::fsync(file);
        // More than one WRITE holds: a client may ask for a single one to be durable and send no COMMIT.
        let content = pattern(8 * 1024 * 1024);
        let mut file = File::create_new(mounts[0].join("file")).unwrap();
        file.write_all(&content).unwrap();
        fsync(&file).unwrap();
        assert!(volume.writes.load(Ordering::SeqCst) > 0);
        assert_eq!(*volume.unstable.lock().unwrap(), BTreeSet::new());
        assert_eq!(fs::read(path.join("file")).unwrap(), content);

        volume.refuse.store(true, Ordering::SeqCst);
        file.write_all(&content).unwrap();
        assert!(fsync(&file).is_err());
        volume.refuse.store(false, Ordering::SeqCst);
    });
}
