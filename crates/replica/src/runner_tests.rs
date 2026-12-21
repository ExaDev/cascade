use std::sync::Arc;

use cascade_backend_local::preset::Preset;
use cascade_config::Conflicts;
use chrono::TimeZone as _;

use super::*;
use crate::memory_tree::MemoryTree;
use crate::scan::Scanner;
use crate::state::State;
use crate::tree::SharedTree;
use crate::watch::PollSource;

const POLL: Duration = Duration::from_secs(30);

fn replica(dir: &Path, tree: &Arc<MemoryTree>) -> Replica {
    let shared: Arc<dyn SharedTree> = Arc::<MemoryTree>::clone(tree);
    Replica::new(
        Scanner::new(dir, &Preset::ALL),
        shared,
        State::in_memory().unwrap(),
        Conflicts::Fork,
        "abc1234",
        Arc::new(|| {
            chrono::Utc
                .with_ymd_and_hms(2026, 12, 21, 10, 0, 0)
                .unwrap()
        }),
    )
}

#[tokio::test(start_paused = true)]
async fn a_replica_syncs_at_start_and_flushes_a_late_change_on_shutdown() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let status_path = state.path().join("status.json");
    let tree = Arc::new(MemoryTree::default());
    std::fs::write(dir.path().join("early.md"), b"before start").unwrap();
    let (stop, stopped) = watch::channel(false);
    let task = tokio::spawn(run(
        replica(dir.path(), &tree),
        Box::new(PollSource::new(Duration::from_hours(1))),
        POLL,
        stopped,
        status_path.clone(),
    ));
    // The start-up rescan carries the file written before start; a bounded number of yields lets the runner's first pass run without the test hanging if it never does.
    for _ in 0..1_000 {
        if tree.get("early.md").is_some() {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert!(
        tree.get("early.md").is_some(),
        "the start-up pass did not run"
    );
    // A change made after the last pass and before the stop is flushed by the shutdown pass.
    std::fs::write(dir.path().join("late.md"), b"just before stop").unwrap();
    stop.send(true).unwrap();
    task.await.unwrap();
    assert_eq!(tree.get("late.md").unwrap(), b"just before stop");
    let status = read_status(&status_path).unwrap();
    assert_eq!(status.tracked, 2);
    assert!(status.passes >= 2);
}

#[tokio::test(start_paused = true)]
async fn a_change_in_the_folder_is_pulled_on_the_next_poll() {
    let dir = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let tree = Arc::new(MemoryTree::default());
    let (stop, stopped) = watch::channel(false);
    let task = tokio::spawn(run(
        replica(dir.path(), &tree),
        Box::new(PollSource::new(Duration::from_hours(1))),
        POLL,
        stopped,
        state.path().join("status.json"),
    ));
    tokio::task::yield_now().await;
    tree.put("remote.md", b"made elsewhere");
    // Two poll intervals of paused time, a second at a time: the change must be pulled within them.
    for _ in 0..2 * POLL.as_secs() {
        if dir.path().join("remote.md").exists() {
            break;
        }
        tokio::time::advance(Duration::from_secs(1)).await;
    }
    assert_eq!(
        std::fs::read(dir.path().join("remote.md")).unwrap(),
        b"made elsewhere"
    );
    stop.send(true).unwrap();
    task.await.unwrap();
}
