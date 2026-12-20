//! Test module for `mount_watch.rs`, declared from there via
//! `#[cfg(test)] #[path = "mount_watch_tests.rs"] mod tests;` so it stays a
//! child module with access to the parent's private items.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

const URL: &str = "http://localhost:4321/shared/";

/// An absolute directory path on every platform (`/x` is not absolute on Windows).
fn absolute(name: &str) -> PathBuf {
    std::env::temp_dir().join("consumers").join(name)
}

fn spec() -> WatchSpec {
    WatchSpec::new(URL, &absolute("project")).unwrap()
}

fn unmounted(dir: DirState, endpoint_reachable: bool) -> Observation {
    Observation::Unmounted {
        dir,
        endpoint_reachable,
    }
}

/// A host that replays scripted observations and counts mount attempts.
struct FakeHost {
    observations: Mutex<VecDeque<Observation>>,
    mounts: AtomicUsize,
    mount_error: Option<&'static str>,
}

impl FakeHost {
    fn new(script: impl IntoIterator<Item = Observation>) -> Self {
        Self {
            observations: Mutex::new(script.into_iter().collect()),
            mounts: AtomicUsize::new(0),
            mount_error: None,
        }
    }

    fn failing_mount(script: impl IntoIterator<Item = Observation>, error: &'static str) -> Self {
        Self {
            mount_error: Some(error),
            ..Self::new(script)
        }
    }

    fn mounts(&self) -> usize {
        self.mounts.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl MountHost for FakeHost {
    async fn observe(&self, _spec: &WatchSpec) -> Result<Observation> {
        let mut script = self.observations.lock().unwrap();
        // The last scripted observation repeats once the script runs out.
        let next = if script.len() > 1 {
            script.pop_front()
        } else {
            script.front().copied()
        };
        next.context("the scripted observations ran out")
    }

    async fn mount(&self, _spec: &WatchSpec) -> Result<()> {
        self.mounts.fetch_add(1, Ordering::SeqCst);
        self.mount_error
            .map_or(Ok(()), |message| Err(anyhow::anyhow!(message)))
    }
}

#[test]
fn decide_covers_every_observation() {
    let dirs = [
        DirState::Missing,
        DirState::NotADirectory,
        DirState::Empty,
        DirState::NonEmpty,
    ];
    assert_eq!(decide(Observation::Mounted), Decision::Healthy);
    for dir in dirs {
        for endpoint_reachable in [true, false] {
            let expected = match (dir, endpoint_reachable) {
                (DirState::Missing, _) => Decision::Refuse(Refusal::DirMissing),
                (DirState::NotADirectory, _) => Decision::Refuse(Refusal::DirNotADirectory),
                (DirState::NonEmpty, _) => Decision::Refuse(Refusal::DirNotEmpty),
                (DirState::Empty, true) => Decision::Mount,
                (DirState::Empty, false) => Decision::Refuse(Refusal::EndpointUnreachable),
            };
            assert_eq!(
                decide(unmounted(dir, endpoint_reachable)),
                expected,
                "{dir:?} {endpoint_reachable}"
            );
        }
    }
}

#[test]
fn only_an_unreachable_endpoint_or_a_missing_mount_is_transient() {
    assert!(Refusal::EndpointUnreachable.is_transient());
    assert!(Refusal::NotMounted.is_transient());
    assert!(!Refusal::DirMissing.is_transient());
    assert!(!Refusal::DirNotADirectory.is_transient());
    assert!(!Refusal::DirNotEmpty.is_transient());
}

#[test]
fn spec_accepts_localhost_and_rewrites_numeric_loopback_to_localhost() {
    for url in [
        URL,
        "http://127.0.0.1:4321/shared/",
        "http://[::1]:4321/shared/",
    ] {
        let built = WatchSpec::new(url, &absolute("project")).unwrap();
        assert_eq!(built.url().as_str(), URL, "{url}");
    }
}

#[test]
fn spec_rejects_every_unsafe_input() {
    let dir = absolute("project");
    let bad_urls = [
        "https://localhost:4321/shared/",
        "http://localhost/shared/",
        "http://localhost:4321/shared",
        "http://user:secret@localhost:4321/shared/",
        "http://localhost:4321/shared/?q=1",
        "http://localhost:4321/shared/#frag",
        "http://example.com:4321/shared/",
        "http://192.168.0.5:4321/shared/",
        "not a url",
    ];
    for url in bad_urls {
        assert!(
            WatchSpec::new(url, &dir).is_err(),
            "{url} should be rejected"
        );
    }
    assert!(WatchSpec::new(URL, Path::new("relative/project")).is_err());
    assert!(WatchSpec::new(URL, &absolute("..").join("etc")).is_err());
}

#[test]
fn mount_table_matches_the_exact_mount_point() {
    let table = "\
/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)\n\
http://localhost:4321/shared/ on /consumers/project (webdav, nodev, noexec, nosuid, mounted by someone)\n\
http://localhost:4321/other/ on /consumers/my (odd) dir (webdav, nodev)\n";
    assert!(mounted_at(table, Path::new("/consumers/project")));
    assert!(mounted_at(table, Path::new("/consumers/my (odd) dir")));
    assert!(!mounted_at(table, Path::new("/consumers")));
    assert!(!mounted_at(table, Path::new("/consumers/project/sub")));
    assert!(!mounted_at(table, Path::new("/consumers/proj")));
    assert!(!mounted_at("", Path::new("/consumers/project")));
}

#[tokio::test]
async fn a_present_mount_is_left_alone() {
    let host = FakeHost::new([Observation::Mounted]);
    let outcome = run_once(&host, &spec(), Mode::Repair).await.unwrap();
    assert_eq!(outcome, Outcome::Healthy);
    assert_eq!(host.mounts(), 0);
}

#[tokio::test]
async fn a_dropped_mount_is_mounted_again_exactly_once_and_verified() {
    let host = FakeHost::new([unmounted(DirState::Empty, true), Observation::Mounted]);
    let outcome = run_once(&host, &spec(), Mode::Repair).await.unwrap();
    assert_eq!(outcome, Outcome::Remounted);
    assert_eq!(host.mounts(), 1);
}

#[tokio::test]
async fn a_mount_that_reports_success_but_is_absent_is_an_error() {
    let host = FakeHost::new([unmounted(DirState::Empty, true)]);
    let error = run_once(&host, &spec(), Mode::Repair).await.unwrap_err();
    assert!(format!("{error:#}").contains("still not a mount point"));
    assert_eq!(host.mounts(), 1);
}

#[tokio::test]
async fn a_failed_or_stalled_mount_surfaces_the_error() {
    let host = FakeHost::failing_mount([unmounted(DirState::Empty, true)], "mount_webdav stalled");
    let error = run_once(&host, &spec(), Mode::Repair).await.unwrap_err();
    assert!(format!("{error:#}").contains("mount_webdav stalled"));
}

#[tokio::test]
async fn it_never_mounts_over_files_or_without_an_endpoint() {
    let cases = [
        (unmounted(DirState::NonEmpty, true), Refusal::DirNotEmpty),
        (
            unmounted(DirState::NotADirectory, true),
            Refusal::DirNotADirectory,
        ),
        (unmounted(DirState::Missing, true), Refusal::DirMissing),
        (
            unmounted(DirState::Empty, false),
            Refusal::EndpointUnreachable,
        ),
    ];
    for (observation, reason) in cases {
        let host = FakeHost::new([observation]);
        let error = run_once(&host, &spec(), Mode::Repair).await.unwrap_err();
        let refusal = error.downcast_ref::<Refused>().expect("a refusal");
        assert_eq!(refusal.reason(), reason);
        assert_eq!(host.mounts(), 0, "{reason:?} must not mount");
    }
}

#[tokio::test]
async fn check_mode_fails_on_an_unmounted_empty_directory_without_mounting() {
    let host = FakeHost::new([unmounted(DirState::Empty, true)]);
    let error = run_once(&host, &spec(), Mode::Check).await.unwrap_err();
    assert!(format!("{error:#}").contains("unmounted empty directory"));
    assert_eq!(
        error.downcast_ref::<Refused>().unwrap().reason(),
        Refusal::NotMounted
    );
    assert_eq!(host.mounts(), 0);
}

#[tokio::test]
async fn check_mode_passes_when_mounted() {
    let host = FakeHost::new([Observation::Mounted]);
    assert_eq!(
        run_once(&host, &spec(), Mode::Check).await.unwrap(),
        Outcome::Healthy
    );
}

#[tokio::test]
async fn watch_retries_a_transient_problem_and_recovers() {
    // Down endpoint, then a dropped mount that remounts, then healthy.
    let host = FakeHost::new([
        unmounted(DirState::Empty, false),
        unmounted(DirState::Empty, true),
        Observation::Mounted,
    ]);
    watch(&host, &spec(), Duration::ZERO, Some(3))
        .await
        .unwrap();
    assert_eq!(host.mounts(), 1);
}

#[tokio::test]
async fn watch_keeps_retrying_a_failing_mount_without_giving_up_silently() {
    let host = FakeHost::failing_mount([unmounted(DirState::Empty, true)], "mount_webdav failed");
    watch(&host, &spec(), Duration::ZERO, Some(4))
        .await
        .unwrap();
    assert_eq!(host.mounts(), 4);
}

#[tokio::test]
async fn watch_stops_with_an_error_on_a_problem_waiting_cannot_cure() {
    let host = FakeHost::new([unmounted(DirState::NonEmpty, true)]);
    let error = watch(&host, &spec(), Duration::ZERO, None)
        .await
        .unwrap_err();
    assert_eq!(
        error.downcast_ref::<Refused>().unwrap().reason(),
        Refusal::DirNotEmpty
    );
    assert_eq!(host.mounts(), 0);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_system_host_sees_the_root_filesystem_as_mounted() {
    let spec = WatchSpec::new(URL, Path::new("/")).unwrap();
    assert_eq!(
        SystemHost.observe(&spec).await.unwrap(),
        Observation::Mounted
    );
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_system_host_reports_an_empty_unmounted_directory_and_a_closed_endpoint() {
    let dir = tempfile::TempDir::new().unwrap();
    // Port 1 is never served, so the endpoint does not answer.
    let spec = WatchSpec::new("http://localhost:1/shared/", dir.path()).unwrap();
    assert_eq!(
        SystemHost.observe(&spec).await.unwrap(),
        unmounted(DirState::Empty, false)
    );
    std::fs::write(dir.path().join("kept.txt"), "data").unwrap();
    assert_eq!(
        SystemHost.observe(&spec).await.unwrap(),
        unmounted(DirState::NonEmpty, false)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_bounded_command_that_outlives_its_limit_is_reported_not_awaited() {
    let error = run_bounded("/bin/sleep", &["30"], Duration::from_millis(100))
        .await
        .unwrap_err();
    assert!(format!("{error:#}").contains("did not finish within"));
}

#[cfg(unix)]
#[tokio::test]
async fn a_bounded_command_that_finishes_returns_its_output() {
    let output = run_bounded("/bin/echo", &["mounted"], Duration::from_secs(10))
        .await
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "mounted");
}
