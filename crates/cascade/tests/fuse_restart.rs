#![cfg(target_os = "linux")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A daemon killed while it serves a FUSE mount leaves that mount behind, disconnected. The next start takes it down and mounts again (cascade issue 263).
//!
//! Needs `/dev/fuse` and `fusermount3`, as the presenter under test does.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

/// Upper bound on a daemon mounting or exiting: each takes well under a second on an idle machine.
const DEADLINE: Duration = Duration::from_secs(30);

/// A config directory with one local backend holding `hello.txt`, and the directory to mount on.
struct Home {
    dir: tempfile::TempDir,
    mount: PathBuf,
}

impl Home {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir(root.join("store")).unwrap();
        std::fs::write(root.join("store/hello.txt"), "hello").unwrap();
        std::fs::create_dir(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/config.toml"),
            "[backends.files]\ntype = \"local\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("config/files.toml"),
            format!(
                "root_path = '{}'\nid = \"files\"\n",
                root.join("store").display()
            ),
        )
        .unwrap();
        let mount = root.join("mount");
        Self { dir, mount }
    }

    fn start(&self) -> Daemon {
        let log = std::fs::File::create(self.dir.path().join("daemon.log")).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_cascade"))
            .arg("--config")
            .arg(self.dir.path().join("config"))
            .args(["start", "--no-p2p", "--mount-point"])
            .arg(&self.mount)
            .env("HOME", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("xdg-config"))
            .env("XDG_CACHE_HOME", self.dir.path().join("xdg-cache"))
            .env_remove("CASCADE_PRESENTER")
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap();
        Daemon {
            child,
            mount: self.mount.clone(),
        }
    }

    /// Wait until the daemon's mount serves the file.
    fn await_mounted(&self, daemon: &mut Daemon) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if is_fuse_mount(&self.mount)
                && std::fs::read_to_string(self.mount.join("files/hello.txt"))
                    .is_ok_and(|content| content == "hello")
            {
                return;
            }
            let exited = daemon.child.try_wait().unwrap();
            assert!(
                exited.is_none() && Instant::now() < deadline,
                "not mounted (daemon: {exited:?}):\n{}",
                std::fs::read_to_string(self.dir.path().join("daemon.log")).unwrap()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// A running daemon, killed and unmounted when dropped so that a failed assertion leaves no mount behind.
struct Daemon {
    child: Child,
    mount: PathBuf,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(Some(status)) if status.success()) {
            return;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = Command::new("fusermount3")
            .args(["-u", "-z"])
            .arg(&self.mount)
            .stderr(Stdio::null())
            .status();
    }
}

fn is_fuse_mount(path: &Path) -> bool {
    let target = path.to_str().unwrap();
    std::fs::read_to_string("/proc/self/mountinfo")
        .unwrap()
        .lines()
        .any(|line| line.split(' ').nth(4) == Some(target) && line.contains(" - fuse"))
}

#[test]
fn a_killed_fuse_daemon_starts_again_over_its_disconnected_mount() {
    let home = Home::new();
    let mut first = home.start();
    home.await_mounted(&mut first);

    first.child.kill().unwrap();
    first.child.wait().unwrap();
    assert!(is_fuse_mount(&home.mount), "the kill took the mount down");
    let left = std::fs::read_dir(&home.mount).unwrap_err();
    assert_eq!(
        left.raw_os_error(),
        Some(nix::errno::Errno::ENOTCONN as i32),
        "{left}"
    );

    let mut second = home.start();
    home.await_mounted(&mut second);

    let pid = Pid::from_raw(i32::try_from(second.child.id()).unwrap());
    kill(pid, Signal::SIGTERM).unwrap();
    let deadline = Instant::now() + DEADLINE;
    while second.child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "did not stop");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!is_fuse_mount(&home.mount), "left mounted after a stop");
}
