//! Test module for `run.rs`, declared from there so it stays a child module.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::collections::BTreeMap;
use std::sync::Mutex;

use cascade_engine::digest::{DigestHasher, DigestKind};

use super::super::progress::{Progress, ProgressInterval};
use super::*;

/// Reports that go nowhere, for the tests that do not look at progress.
#[must_use]
pub fn unwatched() -> ProgressReports<'static> {
    ProgressReports {
        interval: ProgressInterval::default(),
        send: Box::new(|_| {}),
    }
}

/// A shared tree held in memory.
#[derive(Default)]
struct Memory {
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    writes: Mutex<u64>,
}

impl Memory {
    fn holding(files: &[(&str, &[u8])]) -> Arc<Self> {
        let memory = Self::default();
        for (rel, data) in files {
            memory
                .files
                .lock()
                .unwrap()
                .insert((*rel).to_string(), data.to_vec());
        }
        Arc::new(memory)
    }

    fn paths(&self) -> Vec<String> {
        self.files.lock().unwrap().keys().cloned().collect()
    }

    fn writes(&self) -> u64 {
        *self.writes.lock().unwrap()
    }
}

#[async_trait]
impl Remote for Memory {
    async fn probe(&self, rel: &str, source: &Path, _size: u64) -> Result<Probe> {
        let local = std::fs::read(source)?;
        Ok(match self.files.lock().unwrap().get(rel) {
            None => Probe::Absent,
            Some(stored) if *stored == local => Probe::Same,
            Some(_) => Probe::Different,
        })
    }

    async fn put_new(&self, rel: &str, source: &Path, _size: u64) -> Result<Put> {
        let data = std::fs::read(source)?;
        let mut files = self.files.lock().unwrap();
        if files.contains_key(rel) {
            return Ok(Put::Exists);
        }
        files.insert(rel.to_string(), data);
        *self.writes.lock().unwrap() += 1;
        Ok(Put::Created)
    }
}

fn source(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (rel, data) in files {
        std::fs::create_dir_all(dir.path().join(rel).parent().unwrap()).unwrap();
        std::fs::write(dir.path().join(rel), data).unwrap();
    }
    dir
}

async fn adopt(
    remote: &Arc<Memory>,
    origin: &str,
    dir: &tempfile::TempDir,
    write: bool,
) -> RunReport {
    let remote: Arc<dyn Remote> = remote.clone();
    run_adoption(
        remote,
        origin,
        dir.path(),
        &[Preset::Secrets, Preset::Regenerable],
        4,
        write,
        unwatched(),
        &herald::cancellation().1,
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn new_files_are_stored_at_their_own_path() {
    let remote = Memory::holding(&[]);
    let dir = source(&[("a/one.txt", b"one"), ("two.txt", b"two")]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!((report.added, report.identical, report.variants), (2, 0, 0));
    assert_eq!(report.bytes_stored, 6);
    assert_eq!(remote.paths(), ["a/one.txt", "two.txt"]);
}

#[tokio::test]
async fn a_path_holding_the_same_bytes_is_left_alone() {
    let remote = Memory::holding(&[("two.txt", b"two")]);
    let dir = source(&[("two.txt", b"two")]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!((report.added, report.identical, report.variants), (0, 1, 0));
    assert_eq!(remote.writes(), 0);
}

#[tokio::test]
async fn a_path_holding_different_bytes_is_never_overwritten() {
    let remote = Memory::holding(&[("two.txt", b"theirs")]);
    let dir = source(&[("two.txt", b"mine")]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!((report.added, report.identical, report.variants), (0, 0, 1));
    assert_eq!(
        remote.files.lock().unwrap()["two.txt"],
        b"theirs",
        "the other host's bytes must survive"
    );
    assert_eq!(
        remote.files.lock().unwrap()[".hosts/alpha/two.txt"],
        b"mine"
    );
}

#[tokio::test]
async fn adopting_twice_changes_nothing_the_second_time() {
    let remote = Memory::holding(&[("two.txt", b"theirs")]);
    let dir = source(&[("two.txt", b"mine"), ("new.txt", b"new")]);
    adopt(&remote, "alpha", &dir, true).await;
    let writes = remote.writes();
    let again = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!((again.added, again.identical, again.variants), (0, 2, 0));
    assert_eq!(remote.writes(), writes);
}

#[tokio::test]
async fn two_hosts_adopting_the_same_path_keep_both_versions() {
    let remote = Memory::holding(&[]);
    adopt(&remote, "alpha", &source(&[("p/f", b"from alpha")]), true).await;
    adopt(&remote, "beta", &source(&[("p/f", b"from beta")]), true).await;
    assert_eq!(remote.files.lock().unwrap()["p/f"], b"from alpha");
    assert_eq!(
        remote.files.lock().unwrap()[".hosts/beta/p/f"],
        b"from beta"
    );
}

#[tokio::test]
async fn a_dry_run_reports_the_same_outcomes_and_writes_nothing() {
    let remote = Memory::holding(&[("two.txt", b"theirs"), ("same.txt", b"same")]);
    let dir = source(&[
        ("two.txt", b"mine"),
        ("same.txt", b"same"),
        ("new.txt", b"n"),
    ]);
    let report = adopt(&remote, "alpha", &dir, false).await;
    assert_eq!((report.added, report.identical, report.variants), (1, 1, 1));
    assert_eq!(remote.writes(), 0);
    assert_eq!(remote.paths(), ["same.txt", "two.txt"]);
}

#[tokio::test]
async fn credentials_and_regenerable_directories_are_never_stored() {
    let remote = Memory::holding(&[]);
    let dir = source(&[
        ("repo/.env", b"KEY=value"),
        ("repo/node_modules/x/index.js", b"x"),
        ("repo/main.rs", b"fn main() {}"),
    ]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!(report.added, 1);
    assert_eq!(remote.paths(), ["repo/main.rs"]);
}

#[tokio::test]
async fn a_file_that_changes_between_runs_is_stored_beside_its_earlier_variants() {
    // Names with an extension, without one, and with only a leading dot.
    for (rel, tagged) in [
        ("d/two.txt", "d/two.adopt-{}.txt"),
        ("index", "index.adopt-{}"),
        (".env.d/.keep", ".env.d/.keep.adopt-{}"),
    ] {
        let remote = Memory::holding(&[(rel, b"theirs")]);
        for data in [b"first".as_slice(), b"second", b"third"] {
            let report = adopt(&remote, "alpha", &source(&[(rel, data)]), true).await;
            assert!(report.failed.is_empty(), "{:?}", report.failed);
            assert_eq!(report.variants, 1);
        }
        let stored = remote.files.lock().unwrap().clone();
        assert_eq!(stored[rel], b"theirs");
        assert_eq!(stored[&format!(".hosts/alpha/{rel}")], b"first");
        for data in [b"second".as_slice(), b"third"] {
            let mut hasher = DigestHasher::new(DigestKind::Sha256);
            hasher.update(data);
            let digest = hasher.finish().to_string();
            let hex = digest.strip_prefix("sha-256=").unwrap();
            let path = format!(".hosts/alpha/{}", tagged.replace("{}", &hex[..16]));
            assert_eq!(
                stored.get(&path).map(Vec::as_slice),
                Some(data),
                "{path}: {:?}",
                stored.keys()
            );
        }
        // Each content is found where it was stored, so nothing more is written.
        for data in [b"first".as_slice(), b"third"] {
            let again = adopt(&remote, "alpha", &source(&[(rel, data)]), true).await;
            assert_eq!(
                (again.identical, again.variants),
                (1, 0),
                "{:?}",
                again.failed
            );
        }
        assert_eq!(remote.writes(), 3);
    }
}

#[tokio::test]
async fn an_origin_that_could_leave_the_hosts_directory_is_refused() {
    let remote: Arc<dyn Remote> = Memory::holding(&[]);
    let dir = source(&[("a", b"a")]);
    for origin in ["", "..", "a/b", "x y"] {
        let result = run_adoption(
            remote.clone(),
            origin,
            dir.path(),
            &[],
            1,
            true,
            unwatched(),
            &herald::cancellation().1,
        )
        .await;
        assert!(result.is_err(), "origin {origin:?} must be refused");
    }
}

#[tokio::test]
async fn a_source_path_inside_the_variant_directory_is_refused() {
    let remote = Memory::holding(&[]);
    let dir = source(&[(".hosts/other/f", b"x"), ("ok.txt", b"ok")]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!(report.added, 1);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].0, ".hosts/other/f");
}

/// A node whose tree has not yet received a file a peer already stored: the create-only write is refused because the path is taken, while the node's own listing still says it is absent.
struct Lagging {
    inner: Memory,
    probes_before_visible: Mutex<u32>,
}

#[async_trait]
impl Remote for Lagging {
    async fn probe(&self, rel: &str, source: &Path, size: u64) -> Result<Probe> {
        let hidden = {
            let mut left = self.probes_before_visible.lock().unwrap();
            let hidden = *left > 0;
            *left = left.saturating_sub(1);
            hidden
        };
        if hidden {
            return Ok(Probe::Absent);
        }
        self.inner.probe(rel, source, size).await
    }

    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put> {
        self.inner.put_new(rel, source, size).await
    }
}

#[tokio::test]
async fn a_path_that_replication_has_not_yet_shown_is_probed_again_before_giving_up() {
    let remote = Lagging {
        inner: Arc::try_unwrap(Memory::holding(&[("two.txt", b"theirs")]))
            .ok()
            .unwrap(),
        probes_before_visible: Mutex::new(2),
    };
    let dir = source(&[("two.txt", b"theirs")]);
    let outcome = adopt_file(
        &remote,
        "alpha",
        "two.txt",
        &dir.path().join("two.txt"),
        6,
        true,
    )
    .await
    .unwrap();
    assert_eq!(outcome, Outcome::Identical);
}

#[tokio::test]
async fn a_path_that_never_becomes_visible_fails_after_bounded_attempts() {
    let remote = Lagging {
        inner: Arc::try_unwrap(Memory::holding(&[("two.txt", b"theirs")]))
            .ok()
            .unwrap(),
        probes_before_visible: Mutex::new(u32::MAX),
    };
    let dir = source(&[("two.txt", b"theirs")]);
    let error = adopt_file(
        &remote,
        "alpha",
        "two.txt",
        &dir.path().join("two.txt"),
        6,
        true,
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("two.txt"), "{error:#}");
}

struct Down;

#[async_trait]
impl Remote for Down {
    async fn ready(&self) -> Result<()> {
        bail!("cannot reach the shared tree")
    }

    async fn probe(&self, _rel: &str, _source: &Path, _size: u64) -> Result<Probe> {
        unreachable!("an adoption must not probe a remote that is not ready")
    }

    async fn put_new(&self, _rel: &str, _source: &Path, _size: u64) -> Result<Put> {
        unreachable!("an adoption must not write to a remote that is not ready")
    }
}

#[tokio::test]
async fn an_unready_remote_stops_the_adoption_before_any_file_is_tried() {
    let dir = source(&[("a", b"a")]);
    let remote: Arc<dyn Remote> = Arc::new(Down);
    let error = run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        2,
        true,
        unwatched(),
        &herald::cancellation().1,
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("cannot reach"), "{error:#}");
}

#[tokio::test]
async fn a_source_file_named_like_the_variant_directory_is_refused() {
    let remote = Memory::holding(&[]);
    let dir = source(&[
        (".hosts", b"a file where the variants would go"),
        ("ok.txt", b"ok"),
    ]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!(report.added, 1);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].0, ".hosts");
}

#[tokio::test]
async fn the_report_counts_what_the_exclusions_left_out() {
    let remote = Memory::holding(&[]);
    let dir = source(&[
        ("repo/.env", b"KEY=value"),
        ("repo/node_modules/x/index.js", b"x"),
        ("repo/main.rs", b"fn main() {}"),
    ]);
    let report = adopt(&remote, "alpha", &dir, true).await;
    assert_eq!((report.skipped_dirs, report.skipped_files), (1, 1));
}

/// Progress is reported after every `files` finished files, counting each outcome against the totals the walk found.
#[tokio::test]
async fn progress_is_reported_every_n_files_against_the_totals() {
    let remote: Arc<dyn Remote> = Memory::holding(&[("b.txt", b"bb")]);
    let dir = source(&[
        ("a.txt", b"a"),
        ("b.txt", b"bb"),
        ("c.txt", b"ccc"),
        ("d.txt", b"dddd"),
        ("e.txt", b"eeeee"),
    ]);
    let mut seen: Vec<Progress> = Vec::new();
    run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        1,
        true,
        ProgressReports {
            interval: ProgressInterval {
                files: 2,
                period: std::time::Duration::from_hours(1),
            },
            send: Box::new(|progress| seen.push(*progress)),
        },
        &herald::cancellation().1,
    )
    .await
    .unwrap();
    let done: Vec<(u64, u64)> = seen.iter().map(|p| (p.files_done, p.bytes_done)).collect();
    assert_eq!(done, [(2, 3), (4, 10)]);
    let last = &seen[1];
    assert_eq!((last.files_total, last.bytes_total), (5, 15));
    assert_eq!(
        (last.added, last.identical, last.variants, last.failed),
        (3, 1, 0, 0)
    );
}

/// A remote that takes `pause` over every probe, as a slow store does.
struct Slow {
    inner: Arc<Memory>,
    pause: std::time::Duration,
}

#[async_trait]
impl Remote for Slow {
    async fn probe(&self, rel: &str, source: &Path, size: u64) -> Result<Probe> {
        tokio::time::sleep(self.pause).await;
        self.inner.probe(rel, source, size).await
    }

    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put> {
        self.inner.put_new(rel, source, size).await
    }
}

/// While no file finishes, progress is still reported once the period passes, so a slow or stalled run is visible.
#[tokio::test]
async fn progress_is_reported_after_the_period_while_files_are_slow() {
    let period = std::time::Duration::from_millis(20);
    let remote: Arc<dyn Remote> = Arc::new(Slow {
        inner: Memory::holding(&[]),
        pause: period * 10,
    });
    let dir = source(&[("a.txt", b"a")]);
    let mut seen: Vec<Progress> = Vec::new();
    run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        1,
        true,
        ProgressReports {
            interval: ProgressInterval {
                files: 1000,
                period,
            },
            send: Box::new(|progress| seen.push(*progress)),
        },
        &herald::cancellation().1,
    )
    .await
    .unwrap();
    assert!(
        seen.iter().any(|p| p.files_done == 0),
        "no report while the only file was in flight: {seen:?}"
    );
}

#[tokio::test]
async fn a_zero_progress_period_is_refused() {
    let remote: Arc<dyn Remote> = Memory::holding(&[]);
    let dir = source(&[("a", b"a")]);
    let reports = ProgressReports {
        interval: ProgressInterval {
            files: 1,
            period: std::time::Duration::ZERO,
        },
        send: Box::new(|_| {}),
    };
    let error = run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        1,
        true,
        reports,
        &herald::cancellation().1,
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("period"), "{error:#}");
}

#[tokio::test]
async fn a_cancelled_run_starts_no_further_file_and_says_so() {
    let remote = Memory::holding(&[]);
    let dir = source(&[("a.txt", b"a"), ("b.txt", b"b")]);
    let (stop, cancel) = herald::cancellation();
    stop.send(true).unwrap();
    let report = run_adoption(
        remote.clone(),
        "alpha",
        dir.path(),
        &[],
        4,
        true,
        unwatched(),
        &cancel,
    )
    .await
    .unwrap();
    assert!(report.cancelled);
    assert_eq!(report.added, 0);
    assert!(remote.paths().is_empty());
}

/// A tree that answers the run's opening readiness check, cannot be reached for the next `outage` requests, then behaves as [`Memory`].
struct Restarting {
    tree: Arc<Memory>,
    outage: u64,
    requests: Mutex<u64>,
    probes: Mutex<u64>,
}

impl Restarting {
    /// Count a request, and fail it while the outage lasts.
    fn answer(&self) -> Result<()> {
        let mut requests = self.requests.lock().unwrap();
        *requests += 1;
        if *requests > 1 && *requests - 1 <= self.outage {
            return Err(Unreachable("connection refused".to_owned()).into());
        }
        Ok(())
    }
}

#[async_trait]
impl Remote for Restarting {
    async fn ready(&self) -> Result<()> {
        self.answer()
    }

    async fn probe(&self, rel: &str, source: &Path, size: u64) -> Result<Probe> {
        *self.probes.lock().unwrap() += 1;
        self.answer()?;
        self.tree.probe(rel, source, size).await
    }

    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put> {
        self.tree.put_new(rel, source, size).await
    }
}

async fn adopt_through(remote: Arc<Restarting>, dir: &tempfile::TempDir) -> RunReport {
    run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        1,
        true,
        unwatched(),
        &herald::cancellation().1,
    )
    .await
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_restarting_server_is_waited_for() {
    let remote = Arc::new(Restarting {
        tree: Memory::holding(&[]),
        outage: 5,
        requests: Mutex::new(0),
        probes: Mutex::new(0),
    });
    let dir = source(&[("one.txt", b"one"), ("two.txt", b"two")]);
    let report = adopt_through(Arc::clone(&remote), &dir).await;
    assert_eq!(report.added, 2);
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(report.unreachable, None);
}

/// A machine that sleeps, or a tunnel that has to be opened again, is away far longer than a restart.
#[tokio::test(start_paused = true)]
async fn an_outage_of_half_an_hour_is_waited_out() {
    let remote = Arc::new(Restarting {
        tree: Memory::holding(&[]),
        // Each pause is followed by a refused probe and a refused look at the server, and the pauses reach a minute.
        outage: 70,
        requests: Mutex::new(0),
        probes: Mutex::new(0),
    });
    let dir = source(&[("one.txt", b"one")]);
    let started = tokio::time::Instant::now();
    let report = adopt_through(Arc::clone(&remote), &dir).await;
    assert!(
        started.elapsed() > Duration::from_mins(29),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(report.added, 1);
    assert_eq!(report.unreachable, None);
}

#[tokio::test(start_paused = true)]
async fn a_server_that_stays_away_stops_the_run_without_failing_the_rest() {
    let remote = Arc::new(Restarting {
        tree: Memory::holding(&[]),
        outage: u64::MAX,
        requests: Mutex::new(0),
        probes: Mutex::new(0),
    });
    let dir = source(&[("one.txt", b"one"), ("two.txt", b"two")]);
    let report = adopt_through(Arc::clone(&remote), &dir).await;
    assert_eq!(report.added, 0);
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert!(report.unreachable.is_some());
    // One file was tried, once and then after each pause; the other was never started.
    assert_eq!(
        *remote.probes.lock().unwrap(),
        unreachable_pauses().count() as u64 + 1
    );
}

/// A tree that answers everything except the upload of one file.
struct Swallows {
    tree: Arc<Memory>,
}

#[async_trait]
impl Remote for Swallows {
    async fn probe(&self, rel: &str, source: &Path, size: u64) -> Result<Probe> {
        self.tree.probe(rel, source, size).await
    }

    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put> {
        if rel == "big.bin" {
            return Err(Unreachable("operation timed out".to_owned()).into());
        }
        self.tree.put_new(rel, source, size).await
    }
}

#[tokio::test(start_paused = true)]
async fn a_file_never_answered_by_a_live_server_fails_alone() {
    let remote = Arc::new(Swallows {
        tree: Memory::holding(&[]),
    });
    let dir = source(&[("big.bin", b"big"), ("one.txt", b"one")]);
    let report = run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        1,
        true,
        unwatched(),
        &herald::cancellation().1,
    )
    .await
    .unwrap();
    assert_eq!(report.added, 1);
    assert_eq!(report.unreachable, None);
    let [(rel, reason)] = &report.failed[..] else {
        panic!("{:?}", report.failed)
    };
    assert_eq!(rel, "big.bin");
    assert!(reason.contains("operation timed out"), "{reason}");
}
