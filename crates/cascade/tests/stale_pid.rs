#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A PID file counts only for the daemon that wrote it. One left behind by a reboot names whatever process has been given the number since, and neither a start nor a stop may take that process for the daemon (cascade issue 264).

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Upper bound on a daemon starting or exiting: each takes well under a second on an idle machine.
const DEADLINE: Duration = Duration::from_secs(30);

/// A process that is not Cascade, or a daemon, killed when dropped.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A config directory with one local backend.
struct Home {
    dir: tempfile::TempDir,
}

impl Home {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("store")).unwrap();
        std::fs::create_dir(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/config.toml"),
            "[backends.files]\ntype = \"local\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("config/files.toml"),
            format!(
                "root_path = '{}'\nid = \"files\"\n",
                dir.path().join("store").display()
            ),
        )
        .unwrap();
        Self { dir }
    }

    fn pid_file(&self) -> PathBuf {
        self.dir.path().join("config/cascade.pid")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cascade"));
        command
            .arg("--config")
            .arg(self.dir.path().join("config"))
            .args(args)
            .env("HOME", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("xdg-config"))
            .env("XDG_CACHE_HOME", self.dir.path().join("xdg-cache"))
            .env("CASCADE_PRESENTER", "webdav")
            .env("CASCADE_WEBDAV_BIND", "127.0.0.1:0")
            .stdin(Stdio::null());
        command
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("daemon.log")).unwrap()
    }

    /// Start a daemon and wait until it has written its own PID file.
    fn start(&self) -> Running {
        let log = std::fs::File::create(self.dir.path().join("daemon.log")).unwrap();
        let mut daemon = Running(
            self.command(&["start", "--no-mount", "--no-p2p"])
                .stdout(log.try_clone().unwrap())
                .stderr(log)
                .spawn()
                .unwrap(),
        );
        let deadline = Instant::now() + DEADLINE;
        let own = daemon.0.id().to_string();
        while std::fs::read_to_string(self.pid_file()).ok().as_deref() != Some(own.as_str()) {
            let exited = daemon.0.try_wait().unwrap();
            assert!(
                exited.is_none() && Instant::now() < deadline,
                "did not start (daemon: {exited:?}):\n{}",
                self.log()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        daemon
    }
}

/// A live process that has nothing to do with Cascade.
fn unrelated() -> Running {
    Running(Command::new("sleep").arg("600").spawn().unwrap())
}

#[test]
fn a_pid_file_naming_an_unrelated_process_does_not_stop_a_start() {
    let home = Home::new();
    let other = unrelated();
    std::fs::write(home.pid_file(), other.0.id().to_string()).unwrap();

    let _daemon = home.start();
}

#[test]
fn a_second_daemon_is_refused_while_the_first_runs_and_not_after_it_is_killed() {
    let home = Home::new();
    let mut first = home.start();

    let second = home.command(&["start", "--no-mount"]).output().unwrap();
    assert!(!second.status.success());
    let error = String::from_utf8_lossy(&second.stderr);
    assert!(error.contains("already running"), "{error}");

    first.0.kill().unwrap();
    first.0.wait().unwrap();
    let _third = home.start();
}

/// The number in the file a killed daemon left is another process's by now.
#[test]
fn a_stop_does_not_signal_the_process_that_reused_a_killed_daemons_pid() {
    let home = Home::new();
    drop(home.start());
    let mut other = unrelated();
    std::fs::write(home.pid_file(), other.0.id().to_string()).unwrap();

    let stop = home.command(&["stop"]).output().unwrap();

    let printed = String::from_utf8_lossy(&stop.stdout);
    assert!(printed.contains("not running"), "{printed}");
    assert!(
        other.0.try_wait().unwrap().is_none(),
        "the unrelated process was signalled"
    );
    assert!(!home.pid_file().exists(), "the stale PID file was left");
}
