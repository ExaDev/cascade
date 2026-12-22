//! Whether a daemon is running: an exclusive lock it holds on a file beside its PID file for as long as it lives.
//!
//! The number in a PID file outlives the daemon, and a reboot or a long uptime gives it to another process. The lock cannot: the system releases it when the daemon ends, however it ends. The lock is on its own file because Windows keeps other processes from reading a locked one, and `stop` has to read the PID.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};

use super::is_process_alive;

fn lock_path(pid_path: &Path) -> PathBuf {
    pid_path.with_extension("lock")
}

/// The daemon's claim to be the one running for a config directory, held until dropped.
#[derive(Debug)]
pub struct DaemonLock {
    _file: File,
}

/// Claim to be the daemon whose PID file is `pid_path`.
///
/// # Errors
///
/// Returns an error when another daemon holds the claim, or the lock file cannot be opened or locked.
pub fn acquire(pid_path: &Path) -> Result<DaemonLock> {
    let path = lock_path(pid_path);
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .with_context(|| format!("failed to open the lock file at {}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(DaemonLock { _file: file }),
        Err(TryLockError::WouldBlock) => {
            let pid =
                recorded_pid(pid_path).map_or_else(String::new, |pid| format!(" (PID {pid})"));
            anyhow::bail!("Cascade is already running{pid}. Run `cascade stop` first.")
        }
        Err(TryLockError::Error(error)) => {
            Err(error).with_context(|| format!("failed to lock {}", path.display()))
        }
    }
}

fn recorded_pid(pid_path: &Path) -> Option<u32> {
    std::fs::read_to_string(pid_path).ok()?.trim().parse().ok()
}

/// Whether `pid`, read from `pid_path`, is the running daemon's.
///
/// A daemon of a version that took no lock leaves no lock file, and for one of those the process being alive is all there is to go on.
#[must_use]
pub fn is_daemon(pid_path: &Path, pid: u32) -> bool {
    let Ok(file) = File::open(lock_path(pid_path)) else {
        return is_process_alive(pid);
    };
    // A shared attempt, so that two callers asking at once do not each take the other for the daemon.
    matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock)) && is_process_alive(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lock, not the number, says whether the daemon runs; without a lock file only the number can.
    #[test]
    fn a_live_pid_is_the_daemons_only_while_the_lock_is_held() {
        let dir = tempfile::tempdir().unwrap();
        let pid_path = dir.path().join("cascade.pid");
        let own = std::process::id();
        assert!(is_daemon(&pid_path, own), "no lock file");

        let lock = acquire(&pid_path).unwrap();
        assert!(is_daemon(&pid_path, own));
        acquire(&pid_path).unwrap_err();

        drop(lock);
        assert!(!is_daemon(&pid_path, own));
    }
}
