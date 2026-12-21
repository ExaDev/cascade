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

const DIRS: [DirState; 4] = [
    DirState::Missing,
    DirState::NotADirectory,
    DirState::Empty,
    DirState::NonEmpty,
];

#[test]
fn decide_covers_every_observation() {
    assert_eq!(decide(Observation::Mounted), Decision::Healthy);
    assert_eq!(
        decide(Observation::OtherMount),
        Decision::Refuse(Refusal::MountedElsewhere)
    );
    for dir in DIRS {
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
    for permanent in [
        Refusal::DirMissing,
        Refusal::DirNotADirectory,
        Refusal::DirNotEmpty,
        Refusal::MountedElsewhere,
        Refusal::MountNotVisible,
    ] {
        assert!(!permanent.is_transient(), "{permanent:?}");
    }
}

#[test]
fn check_mode_only_differs_from_repair_for_an_unmounted_empty_directory() {
    assert_eq!(
        decide_for(Mode::Check, Observation::Mounted),
        Decision::Healthy
    );
    assert_eq!(
        decide_for(Mode::Check, Observation::OtherMount),
        Decision::Refuse(Refusal::MountedElsewhere)
    );
    for dir in DIRS {
        for endpoint_reachable in [true, false] {
            let observation = unmounted(dir, endpoint_reachable);
            let check = decide_for(Mode::Check, observation);
            assert_ne!(check, Decision::Mount, "check mode must never mount");
            if dir == DirState::Empty {
                assert_eq!(check, Decision::Refuse(Refusal::NotMounted));
            } else {
                assert_eq!(check, decide_for(Mode::Repair, observation));
            }
        }
    }
}

#[test]
fn spec_accepts_localhost_and_rewrites_only_127_0_0_1() {
    for url in [URL, "http://127.0.0.1:4321/shared/"] {
        let built = WatchSpec::new(url, &absolute("project")).unwrap();
        assert_eq!(built.url().as_str(), URL, "{url}");
    }
    // A URL without a port uses the http default and is accepted.
    assert!(WatchSpec::new("http://localhost/shared/", &absolute("project")).is_ok());
}

#[test]
fn spec_rejects_every_unsafe_input() {
    let dir = absolute("project");
    let bad_urls = [
        "https://localhost:4321/shared/",
        "http://localhost:4321/shared",
        "http://user:secret@localhost:4321/shared/",
        "http://localhost:4321/shared/?q=1",
        "http://localhost:4321/shared/#frag",
        "http://example.com:4321/shared/",
        "http://192.168.0.5:4321/shared/",
        // Other loopback addresses and IPv6 would be silently retargeted by a rewrite to localhost.
        "http://127.0.0.2:4321/shared/",
        "http://[::1]:4321/shared/",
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

#[cfg(unix)]
#[test]
fn spec_rejects_a_directory_that_is_not_utf8() {
    use std::os::unix::ffi::OsStrExt as _;
    let dir = PathBuf::from("/").join(std::ffi::OsStr::from_bytes(b"consumers/\xff"));
    assert!(WatchSpec::new(URL, &dir).is_err());
}

#[test]
fn spec_normalises_the_directory_so_spellings_of_one_directory_agree() {
    let plain = WatchSpec::new(URL, &absolute("project")).unwrap();
    let mut with_slash = absolute("project").into_os_string();
    with_slash.push(std::path::MAIN_SEPARATOR_STR);
    let spellings = [
        PathBuf::from(with_slash),
        absolute("").join(".").join("project"),
        absolute("project").join("."),
    ];
    for spelling in spellings {
        assert_eq!(
            WatchSpec::new(URL, &spelling).unwrap().dir(),
            plain.dir(),
            "{}",
            spelling.display()
        );
    }
}

fn parsed(url: &str) -> Url {
    Url::parse(url).unwrap()
}

#[test]
fn mount_table_matches_only_the_expected_webdav_mount_at_the_exact_point() {
    let table = "\
/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)\n\
http://localhost:4321/shared/ on /consumers/project (webdav, nodev, noexec, nosuid, mounted by someone)\n\
http://localhost:4321/shared/ on /consumers/my (odd) dir (webdav, nodev)\n\
http://localhost:9999/other/ on /consumers/stale (webdav, nodev)\n\
/dev/disk9s1 on /consumers/plain (apfs, local)\n";
    let url = parsed(URL);
    let entry = |dir: &str| table_entry(table, Path::new(dir), &url);
    assert_eq!(entry("/consumers/project"), TableEntry::Expected);
    assert_eq!(entry("/consumers/my (odd) dir"), TableEntry::Expected);
    // A different endpoint or a different filesystem type at the path is another mount.
    assert_eq!(entry("/consumers/stale"), TableEntry::Other);
    assert_eq!(entry("/consumers/plain"), TableEntry::Other);
    // Nothing is mounted at a parent, a child or a prefix of the path.
    for absent in [
        "/consumers",
        "/consumers/project/sub",
        "/consumers/proj",
        "/elsewhere",
    ] {
        assert_eq!(entry(absent), TableEntry::Absent, "{absent}");
    }
    assert_eq!(
        table_entry("", Path::new("/consumers/project"), &url),
        TableEntry::Absent
    );
}

#[test]
fn mount_table_comparison_tolerates_case_and_separator_spelling() {
    let table = "http://localhost:4321/shared/ on /Users/me/Project (webdav, nodev)\n";
    let url = parsed(URL);
    for spelling in [
        "/Users/me/Project",
        "/users/me/project",
        "/Users/ME/PROJECT/",
        "/Users/me/./Project",
    ] {
        assert_eq!(
            table_entry(table, Path::new(spelling), &url),
            TableEntry::Expected,
            "{spelling}"
        );
    }
}

#[test]
fn a_mount_of_the_expected_endpoint_wins_over_a_stacked_other_mount() {
    let table = "\
/dev/disk9s1 on /consumers/project (apfs, local)\n\
http://localhost:4321/shared/ on /consumers/project (webdav, nodev)\n";
    assert_eq!(
        table_entry(table, Path::new("/consumers/project"), &parsed(URL)),
        TableEntry::Expected
    );
}

#[cfg(unix)]
#[tokio::test]
async fn comparable_resolves_a_symlinked_parent_but_keeps_the_final_component() {
    let root = tempfile::TempDir::new().unwrap();
    let real = root.path().canonicalize().unwrap().join("real");
    std::fs::create_dir(&real).unwrap();
    let link = root.path().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    // The final component need not exist: it is never looked up.
    assert_eq!(
        comparable(&link.join("Project")).await.unwrap(),
        real.join("Project")
    );
}

#[tokio::test]
async fn inspecting_a_directory_reports_what_it_holds() {
    let root = tempfile::TempDir::new().unwrap();
    let dir = root.path().join("dir");
    assert_eq!(inspect_dir(&dir).await.unwrap(), DirState::Missing);
    std::fs::create_dir(&dir).unwrap();
    assert_eq!(inspect_dir(&dir).await.unwrap(), DirState::Empty);
    std::fs::write(dir.join("kept.txt"), "data").unwrap();
    assert_eq!(inspect_dir(&dir).await.unwrap(), DirState::NonEmpty);
    let file = root.path().join("file");
    std::fs::write(&file, "data").unwrap();
    assert_eq!(inspect_dir(&file).await.unwrap(), DirState::NotADirectory);
}

// Windows reports a path below a file as not found, so only Unix reports it as not a directory.
#[cfg(unix)]
#[tokio::test]
async fn a_path_below_a_file_is_not_a_directory() {
    let root = tempfile::TempDir::new().unwrap();
    let file = root.path().join("file");
    std::fs::write(&file, "data").unwrap();
    assert_eq!(
        inspect_dir(&file.join("below")).await.unwrap(),
        DirState::NotADirectory
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_symbolic_link_is_not_a_directory() {
    let root = tempfile::TempDir::new().unwrap();
    let target = root.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let link = root.path().join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert_eq!(inspect_dir(&link).await.unwrap(), DirState::NotADirectory);
}

#[tokio::test]
async fn blocking_work_that_outlives_its_limit_is_reported_and_not_awaited() {
    let error = bounded_blocking("a stuck read", Duration::from_millis(50), || {
        std::thread::sleep(Duration::from_secs(30));
    })
    .await
    .unwrap_err();
    assert!(error.downcast_ref::<TimedOut>().is_some());
    assert!(format!("{error:#}").contains("a stuck read did not finish within"));
}

#[tokio::test]
async fn blocking_work_that_finishes_returns_its_value() {
    let value = bounded_blocking("a quick sum", Duration::from_secs(10), || 2 + 2)
        .await
        .unwrap();
    assert_eq!(value, 4);
}

#[cfg(unix)]
#[tokio::test]
async fn a_bounded_command_that_outlives_its_limit_is_reported_not_awaited() {
    let error = run_bounded("/bin/sleep", &["30"], Duration::from_millis(100))
        .await
        .unwrap_err();
    assert!(error.downcast_ref::<TimedOut>().is_some());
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
async fn a_mount_that_reports_success_but_is_not_visible_is_a_permanent_refusal() {
    for after in [unmounted(DirState::Empty, true), Observation::OtherMount] {
        let host = FakeHost::new([unmounted(DirState::Empty, true), after]);
        let error = run_once(&host, &spec(), Mode::Repair).await.unwrap_err();
        let refusal = error.downcast_ref::<Refused>().expect("a refusal");
        assert_eq!(refusal.reason(), Refusal::MountNotVisible);
        assert!(!refusal.reason().is_transient());
        assert_eq!(host.mounts(), 1);
    }
}

#[tokio::test]
async fn watch_does_not_stack_mounts_when_a_mount_is_not_visible() {
    let host = FakeHost::new([unmounted(DirState::Empty, true)]);
    let error = watch(&host, &spec(), Duration::ZERO, None)
        .await
        .unwrap_err();
    assert_eq!(
        error.downcast_ref::<Refused>().unwrap().reason(),
        Refusal::MountNotVisible
    );
    assert_eq!(host.mounts(), 1, "a second attempt would stack mounts");
}

#[tokio::test]
async fn a_failed_or_stalled_mount_surfaces_the_error() {
    let host = FakeHost::failing_mount([unmounted(DirState::Empty, true)], "mount_webdav stalled");
    let error = run_once(&host, &spec(), Mode::Repair).await.unwrap_err();
    assert!(format!("{error:#}").contains("mount_webdav stalled"));
}

#[tokio::test]
async fn it_never_mounts_over_files_another_mount_or_without_an_endpoint() {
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
        (Observation::OtherMount, Refusal::MountedElsewhere),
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
    for endpoint_reachable in [true, false] {
        let host = FakeHost::new([unmounted(DirState::Empty, endpoint_reachable)]);
        let error = run_once(&host, &spec(), Mode::Check).await.unwrap_err();
        assert!(
            format!("{error:#}").contains("unmounted empty directory"),
            "{endpoint_reachable}"
        );
        assert_eq!(
            error.downcast_ref::<Refused>().unwrap().reason(),
            Refusal::NotMounted
        );
        assert_eq!(host.mounts(), 0);
    }
}

#[tokio::test]
async fn check_mode_names_a_directory_that_holds_files_or_another_mount() {
    for (observation, reason) in [
        (unmounted(DirState::NonEmpty, true), Refusal::DirNotEmpty),
        (unmounted(DirState::Missing, false), Refusal::DirMissing),
        (Observation::OtherMount, Refusal::MountedElsewhere),
    ] {
        let host = FakeHost::new([observation]);
        let error = run_once(&host, &spec(), Mode::Check).await.unwrap_err();
        assert_eq!(error.downcast_ref::<Refused>().unwrap().reason(), reason);
        assert_eq!(host.mounts(), 0);
    }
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
    for observation in [
        unmounted(DirState::NonEmpty, true),
        unmounted(DirState::Missing, true),
        unmounted(DirState::NotADirectory, true),
        Observation::OtherMount,
    ] {
        let host = FakeHost::new([observation]);
        let error = watch(&host, &spec(), Duration::ZERO, None)
            .await
            .unwrap_err();
        assert!(
            !error
                .downcast_ref::<Refused>()
                .unwrap()
                .reason()
                .is_transient()
        );
        assert_eq!(host.mounts(), 0);
    }
}

#[tokio::test]
async fn watch_with_zero_rounds_does_nothing() {
    let host = FakeHost::new([unmounted(DirState::Empty, true)]);
    watch(&host, &spec(), Duration::ZERO, Some(0))
        .await
        .unwrap();
    assert_eq!(host.mounts(), 0);
}

#[test]
fn support_is_reported_for_the_platform_it_was_built_for() {
    assert_eq!(ensure_supported().is_ok(), cfg!(target_os = "macos"));
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn the_system_host_sees_the_root_filesystem_as_another_mount() {
    // `/` is mounted, but it is not a webdav mount of the endpoint.
    let spec = WatchSpec::new(URL, Path::new("/")).unwrap();
    assert_eq!(
        SystemHost.observe(&spec).await.unwrap(),
        Observation::OtherMount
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

#[test]
fn a_mountpoint_inside_a_harness_session_directory_is_named() {
    let home = absolute("home");
    for root in HARNESS_SESSION_ROOTS {
        let inside = home.join(root).join("project");
        assert_eq!(
            harness_session_root(&inside, &home),
            Some(*root),
            "{}",
            inside.display()
        );
        assert_eq!(harness_session_root(&home.join(root), &home), Some(*root));
    }
}

#[test]
fn other_directories_are_not_harness_session_directories() {
    let home = absolute("home");
    for outside in [
        home.join("Developer.cascade"),
        home.join(".claude"),
        home.join(".claude/projects-archive"),
        home.join(".cascade/mounts/history"),
        absolute("elsewhere").join(".claude/projects/project"),
    ] {
        assert_eq!(
            harness_session_root(&outside, &home),
            None,
            "{}",
            outside.display()
        );
    }
}

#[test]
fn a_watch_over_a_harness_session_directory_is_refused_with_the_reason() {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let dir = home.join(".claude/projects/some-project");
    let error = WatchSpec::new(URL, &dir).unwrap_err().to_string();
    assert!(error.contains(".claude/projects"), "{error}");
    assert!(error.contains("scans"), "{error}");
}
