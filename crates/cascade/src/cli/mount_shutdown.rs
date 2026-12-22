//! The daemon's way down: waiting for the stop signal, the teardown that follows it, and `cascade stop`, which has to outwait that teardown before it escalates.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context as _, Result};
use cascade_presenter_webdav::server::{DEFAULT_MAX_PUT_BODY_BYTES, drain_grace};

use super::super::CliContext;
#[cfg(unix)]
use super::super::{daemon_lock, is_process_alive};
use super::{load_main_config, unmount_path, webdav_max_put_body_bytes};
#[cfg(unix)]
use super::{read_text_file, resolve_mount_path_from_config};

/// Upper bound on each step of the teardown other than draining requests in flight: unmounting, and closing the backends.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

/// How much longer than [`shutdown_bound`] a supervisor waits, for the signal to arrive and the process to be reaped.
const STOP_MARGIN: Duration = Duration::from_secs(2);

/// The longest the teardown of a daemon that drains requests for up to `drain` takes: the unmount, the drain with [`SHUTDOWN_GRACE`] over it, and closing the backends.
const fn shutdown_bound(drain: Duration) -> Duration {
    drain.saturating_add(SHUTDOWN_GRACE.saturating_mul(3))
}

/// How long to wait after `SIGTERM` before `SIGKILL`, for a daemon that drains requests for up to `drain`.
const fn stop_timeout(drain: Duration) -> Duration {
    shutdown_bound(drain).saturating_add(STOP_MARGIN)
}

/// [`stop_timeout`] for a daemon started from this environment, for the service definition that will run one.
///
/// # Errors
///
/// Returns an error when `CASCADE_WEBDAV_MAX_PUT_BYTES` is set to something that is not a positive number of bytes.
pub fn daemon_stop_timeout() -> Result<Duration> {
    let limit = webdav_max_put_body_bytes(
        std::env::var("CASCADE_WEBDAV_MAX_PUT_BYTES")
            .ok()
            .as_deref(),
    )?;
    Ok(stop_timeout(drain_grace(
        limit.unwrap_or(DEFAULT_MAX_PUT_BODY_BYTES),
    )))
}

/// Where the daemon whose PID file is `pid_path` records how long `cascade stop` is to wait for it.
fn stop_timeout_path(pid_path: &Path) -> PathBuf {
    pid_path.with_extension("stop-timeout")
}

/// Write the current process ID to the PID file, and beside it how long a stop is to wait for a daemon that drains requests for up to `drain`: the body limit that bounds it is the daemon's own, which `cascade stop` cannot see.
pub(super) fn write_pid_file(pid_path: &Path, drain: Duration) -> Result<()> {
    std::fs::write(pid_path, std::process::id().to_string())
        .with_context(|| format!("failed to write PID file at {}", pid_path.display()))?;
    let path = stop_timeout_path(pid_path);
    std::fs::write(&path, stop_timeout(drain).as_secs().to_string())
        .with_context(|| format!("failed to write the stop timeout at {}", path.display()))
}

/// Remove the files [`write_pid_file`] wrote.
fn remove_pid_file(pid_path: &Path) {
    let _ = std::fs::remove_file(pid_path);
    let _ = std::fs::remove_file(stop_timeout_path(pid_path));
}

/// Park until the process is asked to shut down.
///
/// On Unix this resolves on `SIGINT` (Ctrl+C) **or** `SIGTERM`. `SIGTERM` is
/// what `cascade stop`, launchd, and systemd send to stop the daemon; catching
/// it lets the caller run its graceful unmount-and-cleanup path rather than
/// being terminated abruptly with the mount left stale. On non-Unix platforms
/// `SIGTERM` has no equivalent, so only Ctrl+C is awaited.
#[cfg(unix)]
async fn wait_for_shutdown_signal() -> std::io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        _ = interrupt.recv() => {}
        _ = terminate.recv() => {}
    }
    Ok(())
}

/// Park until the process is asked to shut down (Ctrl+C on non-Unix platforms,
/// which have no `SIGTERM` equivalent).
#[cfg(not(unix))]
async fn wait_for_shutdown_signal() -> std::io::Result<()> {
    tokio::signal::ctrl_c().await
}

/// Run the configured replicas on the backends the started presenter serves until the shutdown signal, then let them take their last pass before the presenter's teardown closes those backends.
///
/// A replica that cannot start is logged and the mount keeps running: its entry was checked before anything was mounted, so what fails here is the runtime (its state database, the device identity).
pub(super) async fn run_replicas_until_shutdown(
    ctx: &CliContext,
    backends: &[cascade_engine::backend::MountedBackend],
) -> Result<()> {
    let replicas = load_main_config(&ctx.config_dir).and_then(|config| {
        super::super::replica_daemon::Replicas::spawn(&ctx.config_dir, &config, backends)
    });
    let signalled = wait_for_shutdown_signal().await;
    match replicas {
        Ok(replicas) => replicas.finish().await,
        Err(error) => tracing::error!("replicas did not start: {error:#}"),
    }
    signalled?;
    Ok(())
}

/// Run the post-signal teardown: unmount, stop the presenter (which answers its requests in flight, for up to `drain`), then close the backends.
///
/// The OS unmount is a blocking subprocess (`diskutil`/`umount`/`net use`), so it runs on a blocking thread rather than a runtime worker: unmounting a self-hosted mount makes the kernel client issue its final requests to the in-process presenter server, which must stay responsive to answer them, and occupying a worker with the blocking call can wedge that exchange. Every step is bounded. An unmount or a close that outlasts [`SHUTDOWN_GRACE`] makes the daemon remove its PID file and force an exit rather than hang with an unkillable process and a stale mount, which the next `cascade start` reclaims and `cascade stop` also clears once the process is gone.
pub(super) async fn finish_shutdown(
    pid_path: &Path,
    mount_path: Option<PathBuf>,
    drain: Duration,
    stop_presenter: impl Future<Output = ()>,
    close: impl Future<Output = ()>,
) -> Result<()> {
    let unmounted = match mount_path {
        Some(mount_path) => {
            let unmount = tokio::task::spawn_blocking(move || unmount_path(&mount_path));
            tokio::time::timeout(SHUTDOWN_GRACE, unmount).await.is_ok()
        }
        None => true,
    };
    // The presenter bounds its own drain; this bound only catches one that hangs.
    let stopped = tokio::time::timeout(drain.saturating_add(SHUTDOWN_GRACE), stop_presenter)
        .await
        .is_ok();
    let closed = tokio::time::timeout(SHUTDOWN_GRACE, close).await.is_ok();
    remove_pid_file(pid_path);

    if !(unmounted && stopped && closed) {
        tracing::warn!(
            unmounted,
            stopped,
            closed,
            "graceful shutdown timed out; forcing exit"
        );
        std::process::exit(0);
    }

    tracing::info!("Cascade stopped.");
    Ok(())
}

/// The stop timeout the daemon recorded, or that of a daemon with nothing to drain when it recorded none.
#[cfg(unix)]
fn recorded_stop_timeout(pid_path: &Path) -> Duration {
    std::fs::read_to_string(stop_timeout_path(pid_path))
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .map_or_else(|| stop_timeout(Duration::ZERO), Duration::from_secs)
}

/// Poll until the process with `pid` is gone or `grace` elapses.
///
/// Returns `true` if the process exited within the grace period. The number of
/// polls is derived from `grace / poll` so the timing is expressed once, in the
/// caller's units, rather than as a magic iteration count.
#[cfg(unix)]
fn wait_for_pid_exit(pid: u32, grace: std::time::Duration, poll: std::time::Duration) -> bool {
    let polls = grace.as_millis().div_ceil(poll.as_millis().max(1));
    for _ in 0..polls {
        if !is_process_alive(pid) {
            return true;
        }
        std::thread::sleep(poll);
    }
    !is_process_alive(pid)
}

/// Stop the Cascade daemon.
#[cfg(unix)]
pub fn stop(ctx: &CliContext) -> anyhow::Result<()> {
    if !ctx.pid_path.exists() {
        println!("Cascade is not running.");
        return Ok(());
    }

    let raw = read_text_file(&ctx.pid_path, "PID file")?;
    let pid_u32: u32 = raw.trim().parse().with_context(|| {
        format!(
            "invalid PID in {}: {:?}",
            ctx.pid_path.display(),
            raw.trim()
        )
    })?;
    let pid_signed =
        i32::try_from(pid_u32).with_context(|| format!("PID {pid_u32} overflows i32"))?;
    let pid = nix::unistd::Pid::from_raw(pid_signed);

    if !daemon_lock::is_daemon(&ctx.pid_path, pid_u32) {
        // The daemon that wrote the file is gone, and the number may be another process's by now.
        remove_pid_file(&ctx.pid_path);
        println!("Cascade is not running.");
        return Ok(());
    }

    match nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGTERM) {
        Ok(()) => {}
        Err(nix::errno::Errno::ESRCH) => {
            // Process no longer exists — clean up stale PID file.
            let _ = std::fs::remove_file(&ctx.pid_path);
            println!("Cascade is not running.");
            return Ok(());
        }
        Err(e) => {
            return Err(anyhow::anyhow!(
                "failed to send SIGTERM to PID {pid_u32}: {e}"
            ));
        }
    }

    // Wait for the daemon to exit after SIGTERM. It bounds its own teardown, and records how long that can take with requests in flight.
    let poll = std::time::Duration::from_millis(500);
    let term_grace = recorded_stop_timeout(&ctx.pid_path);
    let prompt = stop_timeout(Duration::ZERO);
    let mut exited = wait_for_pid_exit(pid_u32, term_grace.min(prompt), poll);
    if !exited && term_grace > prompt {
        println!(
            "Waiting up to {}s for requests in flight to finish.",
            term_grace.as_secs()
        );
        exited = wait_for_pid_exit(pid_u32, term_grace.saturating_sub(prompt), poll);
    }

    if !exited {
        // The SIGTERM grace elapsed — escalate to SIGKILL so `stop` actually
        // stops the daemon rather than reporting success and leaving an orphan
        // (the Windows path force-kills here too). SIGKILL cannot be caught, so
        // all that remains is to wait for the kernel to reap the process.
        eprintln!(
            "Warning: PID {pid_u32} did not exit within {}s of SIGTERM; sending SIGKILL.",
            term_grace.as_secs()
        );
        match nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGKILL) {
            Ok(()) | Err(nix::errno::Errno::ESRCH) => {}
            Err(e) => {
                return Err(anyhow::anyhow!("failed to SIGKILL PID {pid_u32}: {e}"));
            }
        }
        let kill_grace = std::time::Duration::from_secs(2);
        exited = wait_for_pid_exit(pid_u32, kill_grace, poll);
        if !exited {
            eprintln!("Warning: PID {pid_u32} still present after SIGKILL.");
        }
    }

    remove_pid_file(&ctx.pid_path);

    // Clean up a stale mount only now the daemon is gone, so this never races
    // the daemon's own unmount. A graceful exit has already unmounted; this
    // covers the SIGKILL case, where it could not.
    let mount_path = resolve_mount_path_from_config(&ctx.config_dir);
    if mount_path.is_dir()
        && let Err(e) = unmount_path(&mount_path)
    {
        tracing::debug!(error = %e, "unmount after stop failed (may already be unmounted)");
    }

    println!("Cascade stopped.");
    Ok(())
}

#[cfg(test)]
#[path = "mount_shutdown_tests.rs"]
mod tests;
