use super::*;
use crate::scan::{Scanner, Work};
use cascade_backend_local::preset::Preset;

const SETTLE: Duration = Duration::from_millis(100);

fn limits(max_paths: usize, max_events: u64) -> Limits {
    Limits {
        max_paths,
        max_events,
        settle: SETTLE,
    }
}

/// A debouncer over `root` whose start-up rescan has been taken.
fn started(root: &Path, limits: Limits) -> (Debouncer, Instant) {
    let mut debouncer = Debouncer::new(Scanner::new(root, &Preset::ALL), limits);
    let now = Instant::now();
    assert_eq!(debouncer.ready(now), Some(Batch::Rescan(Rescan::Start)));
    assert_eq!(debouncer.ready(now), None);
    (debouncer, now)
}

fn paths(root: &Path, names: &[&str]) -> RawEvent {
    RawEvent::Paths(names.iter().map(|name| root.join(name)).collect())
}

fn batch(names: &[&str]) -> Batch {
    Batch::Paths(names.iter().map(PathBuf::from).collect())
}

#[test]
fn the_first_batch_is_a_rescan_at_once() {
    let dir = tempfile::tempdir().unwrap();
    started(dir.path(), Limits::default());
}

#[test]
fn a_batch_is_handed_over_only_once_events_settle() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(100, 1_000));
    debouncer.record(paths(dir.path(), &["a.md"]), start);
    assert_eq!(debouncer.deadline(), Some(start + SETTLE));
    assert_eq!(debouncer.ready(start + SETTLE / 2), None);
    // A second event restarts the quiet period.
    debouncer.record(paths(dir.path(), &["b.md"]), start + SETTLE / 2);
    assert_eq!(debouncer.ready(start + SETTLE), None);
    assert_eq!(
        debouncer.ready(start + SETTLE / 2 + SETTLE),
        Some(batch(&["a.md", "b.md"]))
    );
    assert_eq!(debouncer.deadline(), None);
    assert_eq!(debouncer.ready(start + SETTLE * 10), None);
}

#[test]
fn the_halves_of_an_atomic_save_land_in_one_batch_and_a_walk_finds_the_saved_file() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(100, 1_000));
    std::fs::write(dir.path().join(".note.md.tmp"), b"new body").unwrap();
    debouncer.record(paths(dir.path(), &[".note.md.tmp"]), start);
    std::fs::rename(dir.path().join(".note.md.tmp"), dir.path().join("note.md")).unwrap();
    debouncer.record(paths(dir.path(), &[".note.md.tmp", "note.md"]), start);
    let Some(Batch::Paths(batch)) = debouncer.ready(start + SETTLE) else {
        panic!("expected a batch of paths");
    };
    assert_eq!(batch.len(), 2);
    let scanner = Scanner::new(dir.path(), &Preset::ALL);
    let scan = scanner
        .scan_within(&batch.into_iter().collect::<Vec<_>>(), &Work::default())
        .unwrap();
    assert_eq!(scan.files.keys().collect::<Vec<_>>(), ["note.md"]);
}

#[test]
fn a_directory_rename_names_both_directories_and_a_walk_finds_the_files_at_the_new_one() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("old").join("sub")).unwrap();
    std::fs::write(dir.path().join("old").join("sub").join("a.md"), b"a").unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(100, 1_000));
    std::fs::rename(dir.path().join("old"), dir.path().join("new")).unwrap();
    debouncer.record(paths(dir.path(), &["old", "new"]), start);
    // Events below a directory already in the batch take no place of their own.
    debouncer.record(paths(dir.path(), &["new/sub/a.md"]), start);
    assert_eq!(debouncer.pending_paths(), 2);
    let Some(Batch::Paths(batch)) = debouncer.ready(start + SETTLE) else {
        panic!("expected a batch of paths");
    };
    let scan = Scanner::new(dir.path(), &[])
        .scan_within(&batch.into_iter().collect::<Vec<_>>(), &Work::default())
        .unwrap();
    assert_eq!(scan.files.keys().collect::<Vec<_>>(), ["new/sub/a.md"]);
}

#[test]
fn a_burst_beyond_the_path_bound_becomes_one_rescan_and_holds_no_more_paths() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(1_000, 1_000_000));
    let mut most_held = 0;
    for index in 0..5_000 {
        debouncer.record(paths(dir.path(), &[&format!("notes/{index}.md")]), start);
        most_held = most_held.max(debouncer.pending_paths());
    }
    assert_eq!(most_held, 1_000);
    assert_eq!(debouncer.pending_paths(), 0);
    assert_eq!(debouncer.ready(start), None);
    assert_eq!(
        debouncer.ready(start + SETTLE),
        Some(Batch::Rescan(Rescan::Overflow))
    );
    assert_eq!(debouncer.ready(start + SETTLE * 2), None);
}

#[test]
fn a_stream_that_never_pauses_is_cut_into_batches_by_event_count() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10_000, 500));
    let mut batches = 0;
    let mut now = start;
    for index in 0..2_000 {
        now += SETTLE / 10;
        debouncer.record(paths(dir.path(), &[&format!("{index}.md")]), now);
        if let Some(Batch::Paths(paths)) = debouncer.ready(now) {
            assert_eq!(paths.len(), 500);
            batches += 1;
        }
    }
    assert_eq!(batches, 4);
}

#[test]
fn events_for_excluded_paths_never_make_a_batch() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    for _ in 0..100 {
        debouncer.record(
            paths(
                dir.path(),
                &[
                    ".git/index",
                    ".git/objects/ab/cdef",
                    ".claude/settings.local.json",
                    ".obsidian/cache/index",
                    ".trash/old.md",
                    "app/node_modules/dep/index.js",
                    ".cascade-replica-1-2",
                ],
            ),
            start,
        );
    }
    assert_eq!(debouncer.pending_paths(), 0);
    assert_eq!(debouncer.ready(start + SETTLE), None);
    assert_eq!(debouncer.deadline(), None);
}

#[test]
fn a_path_outside_the_root_is_ignored_and_the_root_itself_means_rescan() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    debouncer.record(paths(elsewhere.path(), &["a.md"]), start);
    assert_eq!(debouncer.ready(start + SETTLE), None);
    debouncer.record(RawEvent::Paths(vec![dir.path().to_path_buf()]), start);
    assert_eq!(
        debouncer.ready(start + SETTLE),
        Some(Batch::Rescan(Rescan::Overflow))
    );
}

#[test]
fn an_event_at_the_canonical_root_counts() {
    let dir = tempfile::tempdir().unwrap();
    let canonical = std::fs::canonicalize(dir.path()).unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    debouncer.record(RawEvent::Paths(vec![canonical.join("a.md")]), start);
    assert_eq!(debouncer.ready(start + SETTLE), Some(batch(&["a.md"])));
}

#[test]
fn a_watcher_overflow_or_error_asks_for_a_rescan() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    debouncer.record(paths(dir.path(), &["a.md"]), start);
    debouncer.record(RawEvent::Overflow, start);
    assert_eq!(
        debouncer.ready(start + SETTLE),
        Some(Batch::Rescan(Rescan::Overflow))
    );
    debouncer.record(RawEvent::Error("watch limit".to_owned()), start + SETTLE);
    assert_eq!(
        debouncer.ready(start + SETTLE * 2),
        Some(Batch::Rescan(Rescan::WatcherError(
            "watch limit".to_owned()
        )))
    );
}

#[tokio::test(start_paused = true)]
async fn a_poll_source_rescans_at_start_and_then_each_interval() {
    let mut source = PollSource::new(Duration::from_secs(30));
    assert_eq!(source.next().await, Batch::Rescan(Rescan::Start));
    let started = Instant::now();
    assert_eq!(source.next().await, Batch::Rescan(Rescan::Poll));
    assert_eq!(Instant::now() - started, Duration::from_secs(30));
}

#[tokio::test]
async fn the_platform_watcher_reports_a_write_below_the_root() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("notes")).unwrap();
    let mut source =
        NotifySource::start(Scanner::new(dir.path(), &Preset::ALL), Limits::default()).unwrap();
    assert_eq!(source.next().await, Batch::Rescan(Rescan::Start));
    std::fs::write(dir.path().join("notes").join("a.md"), b"a").unwrap();
    // The bound only stops a broken watcher from hanging the suite; the assertion is on what was reported.
    let reported = tokio::time::timeout(Duration::from_mins(1), async {
        loop {
            match source.next().await {
                Batch::Paths(paths) if paths.iter().any(|path| path.starts_with("notes")) => {
                    return true;
                }
                // A watcher may also report the root's creation or an overflow before the write; a rescan covers the write as well.
                Batch::Rescan(_) => return true,
                Batch::Paths(_) => {}
            }
        }
    })
    .await
    .unwrap();
    assert!(reported);
}

#[test]
fn a_directory_named_like_an_excluded_file_is_still_walked() {
    // A rename into place reports only the directory; dropping it because a preset excludes a file of that name would lose every note inside.
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("staging").join("Secret Santa")).unwrap();
    std::fs::write(
        dir.path()
            .join("staging")
            .join("Secret Santa")
            .join("gifts.md"),
        b"list",
    )
    .unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    std::fs::rename(
        dir.path().join("staging").join("Secret Santa"),
        dir.path().join("Secret Santa"),
    )
    .unwrap();
    debouncer.record(paths(dir.path(), &["Secret Santa"]), start);
    let Some(Batch::Paths(batch)) = debouncer.ready(start + SETTLE) else {
        panic!("the directory's event must make a batch");
    };
    let scan = Scanner::new(dir.path(), &Preset::ALL)
        .scan_within(&batch.into_iter().collect::<Vec<_>>(), &Work::default())
        .unwrap();
    assert_eq!(
        scan.files.keys().collect::<Vec<_>>(),
        ["Secret Santa/gifts.md"]
    );
}

#[test]
fn events_whose_last_name_a_preset_excludes_are_left_to_the_walk() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    debouncer.record(paths(dir.path(), &[".env", ".trash"]), start);
    assert_eq!(debouncer.pending_paths(), 2);
}

#[test]
fn a_shutdown_takes_what_is_held_without_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let (mut debouncer, start) = started(dir.path(), limits(10, 1_000));
    assert_eq!(debouncer.take_now(), None);
    debouncer.record(paths(dir.path(), &["a.md"]), start);
    assert_eq!(debouncer.ready(start), None);
    assert_eq!(debouncer.take_now(), Some(batch(&["a.md"])));
    assert_eq!(debouncer.take_now(), None);
}

#[test]
fn a_poll_source_drains_to_a_rescan() {
    let mut source = PollSource::new(Duration::from_secs(30));
    assert_eq!(source.drain(), Some(Batch::Rescan(Rescan::Poll)));
}
