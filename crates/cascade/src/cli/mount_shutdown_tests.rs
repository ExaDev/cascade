use std::sync::Mutex;

use super::*;

/// Backends are closed only once the presenter has answered its requests in flight, however much longer than [`SHUTDOWN_GRACE`] that takes.
#[tokio::test(start_paused = true)]
async fn backends_close_after_a_drain_longer_than_the_other_steps_get() {
    let dir = tempfile::tempdir().unwrap();
    let pid_path = dir.path().join("cascade.pid");
    let drain = Duration::from_mins(1);
    write_pid_file(&pid_path, drain).unwrap();
    let steps = Mutex::new(Vec::new());

    finish_shutdown(
        &pid_path,
        None,
        drain,
        async {
            tokio::time::sleep(SHUTDOWN_GRACE * 10).await;
            steps.lock().unwrap().push("drained");
        },
        async { steps.lock().unwrap().push("closed") },
    )
    .await
    .unwrap();

    assert_eq!(*steps.lock().unwrap(), ["drained", "closed"]);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// `cascade stop` waits for as long as the daemon it stops says its teardown can take, which grows with what it may be draining.
#[cfg(unix)]
#[test]
fn a_stop_waits_as_long_as_the_daemon_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let pid_path = dir.path().join("cascade.pid");
    assert_eq!(
        recorded_stop_timeout(&pid_path),
        stop_timeout(Duration::ZERO)
    );

    let drain = drain_grace(4 << 30);
    write_pid_file(&pid_path, drain).unwrap();

    assert_eq!(recorded_stop_timeout(&pid_path), stop_timeout(drain));
    assert!(recorded_stop_timeout(&pid_path) > shutdown_bound(drain));
}
