//! Named volumes of a store, and overlays that show the volume below as it is at each read.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cascade_leasefs::{BaseView, LocalCasLeaseStore, MAX_OVERLAY_DEPTH};
use fabric_schema::clock::LeaseTimingPolicy;
use fabric_schema::lease::Digest32;
use fabric_schema::tree::CAS_CHUNK_BYTES;
use fabric_traits::{CasLeaseStore, FabricError};
use tempfile::TempDir;

/// Longer than any wake of a watcher takes, and only waited out by a test that fails.
const PATIENCE: Duration = Duration::from_secs(60);

fn open(dir: &TempDir) -> LocalCasLeaseStore {
    LocalCasLeaseStore::open(dir.path().join("store"), LeaseTimingPolicy::default()).unwrap()
}

fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (relative, content) in files {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

async fn tree_of(store: &LocalCasLeaseStore, files: &[(&str, &str)]) -> Digest32 {
    let source = tempfile::tempdir().unwrap();
    write_files(source.path(), files);
    store.ingest_tree(source.path()).await.unwrap()
}

async fn publish(store: &LocalCasLeaseStore, name: &str, files: &[(&str, &str)]) {
    let root = tree_of(store, files).await;
    store.publish_volume(name, root).unwrap();
}

/// Makes the files of the overlay `name` those in `files`.
async fn write_overlay(store: &LocalCasLeaseStore, name: &str, files: &[(&str, &str)]) {
    let seen = store.volume_view(name).snapshot().unwrap();
    let now = tree_of(store, files).await;
    store.commit_overlay(name, seen, now, &[], &[]).unwrap();
}

/// Every file of the volume `name` with its content.
fn shown(store: &LocalCasLeaseStore, name: &str) -> BTreeMap<String, String> {
    let view = store.volume_view(name);
    let tree = view.tree().unwrap();
    let mut files = BTreeMap::new();
    for (path, entry) in &tree.files {
        // A look at one path finds what the whole tree has there.
        assert_eq!(view.lookup(path).unwrap().as_ref(), Some(entry));
        let content = view.read(path, 0, u64::MAX).unwrap();
        files.insert(path.clone(), String::from_utf8(content).unwrap());
    }
    files
}

fn files(expected: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = |(path, content): &(&str, &str)| ((*path).to_owned(), (*content).to_owned());
    expected.iter().map(owned).collect()
}

/// Every file under `dir` with its content.
fn stored(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let content = fs::read(&path).unwrap();
                found.insert(path, content);
            }
        }
    }
    found
}

#[tokio::test]
async fn a_live_overlay_shows_each_publication_of_the_volume_below_and_a_snapshot_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "a", &[("kept", "1"), ("gone", "1")]).await;
    store
        .create_overlay("live", "a", BaseView::LiveLower)
        .unwrap();
    store
        .create_overlay("still", "a", BaseView::Snapshot)
        .unwrap();
    let live = store.volume_view("live");
    assert_eq!(live.read("kept", 0, 1).unwrap(), b"1");

    publish(&store, "a", &[("kept", "2"), ("new", "2")]).await;
    // The view that has read the file before too.
    assert_eq!(live.read("kept", 0, 1).unwrap(), b"2");
    let gone = live.read("gone", 0, 1);
    assert!(matches!(gone, Err(FabricError::NotFound(_))));
    assert_eq!(shown(&store, "live"), files(&[("kept", "2"), ("new", "2")]));
    let still = files(&[("gone", "1"), ("kept", "1")]);
    assert_eq!(shown(&store, "still"), still);
}

#[tokio::test]
async fn an_overlay_keeps_what_it_changed_over_the_volume_below_and_changes_nothing_there() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    let below = [("deleted", "a"), ("same", "a"), ("written", "a")];
    publish(&store, "a", &below).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let of_b = [("made", "b"), ("same", "a"), ("written", "b")];
    write_overlay(&store, "b", &of_b).await;
    assert_eq!(shown(&store, "b"), files(&of_b));
    assert_eq!(shown(&store, "a"), files(&below));

    let below = [
        ("deleted", "A"),
        ("made", "A"),
        ("same", "A"),
        ("written", "A"),
    ];
    publish(&store, "a", &below).await;
    let of_b = files(&[("made", "b"), ("same", "A"), ("written", "b")]);
    assert_eq!(shown(&store, "b"), of_b);
    assert_eq!(store.volume_view("b").lookup("deleted").unwrap(), None);

    // A path that comes back is no longer deleted.
    let of_b = [("deleted", "b"), ("same", "A")];
    write_overlay(&store, "b", &of_b).await;
    assert_eq!(shown(&store, "b"), files(&of_b));
}

#[tokio::test]
async fn a_file_of_an_overlay_takes_the_place_of_a_directory_below_and_the_other_way_round() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "a", &[("other", "a")]).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let of_b = [("dir/file", "b"), ("file", "b"), ("other", "a")];
    write_overlay(&store, "b", &of_b).await;

    let below = [("dir", "a"), ("file-2", "a"), ("file/below", "a")];
    publish(&store, "a", &below).await;
    let of_b = files(&[("dir/file", "b"), ("file", "b"), ("file-2", "a")]);
    assert_eq!(shown(&store, "b"), of_b);
    let view = store.volume_view("b");
    assert_eq!(view.lookup("dir").unwrap(), None);
    assert_eq!(view.lookup("file/below").unwrap(), None);
}

#[tokio::test]
async fn an_overlay_keeps_only_the_changes_that_the_globs_admit() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "a", &[("src/old", "a"), ("target/old", "a")]).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let seen = store.volume_view("b").snapshot().unwrap();
    let written = [("notes", "b"), ("src/log", "b"), ("src/new", "b")];
    let now = tree_of(&store, &written).await;
    let (include, exclude) = (["src/**".to_owned()], ["*log".to_owned()]);
    let seen = store
        .commit_overlay("b", seen, now, &include, &exclude)
        .unwrap();
    let of_b = files(&[("src/new", "b"), ("target/old", "a")]);
    assert_eq!(shown(&store, "b"), of_b);
    // What was not kept is still a change of the user.
    let left = store.diff_trees(seen, now).await.unwrap();
    assert_eq!(left.added, ["notes", "src/log"]);
    assert_eq!(left.removed, ["target/old"]);
    assert!(left.modified.is_empty());
}

/// A reader leaves nothing behind that the writer of the volume below would have to look for, so it cannot revoke or delay it.
#[tokio::test]
async fn a_read_through_a_live_overlay_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "a", &[("file", "a")]).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let before = stored(dir.path());
    let _subscription = store.subscribe_volume("b").unwrap();
    assert_eq!(shown(&store, "b"), files(&[("file", "a")]));
    assert_eq!(stored(dir.path()), before);
}

#[tokio::test]
async fn live_overlays_lie_on_one_another_up_to_the_depth_limit_and_no_more() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "0", &[("file", "a")]).await;
    for depth in 1..=MAX_OVERLAY_DEPTH {
        let (name, below) = (depth.to_string(), (depth - 1).to_string());
        store
            .create_overlay(&name, &below, BaseView::LiveLower)
            .unwrap();
    }
    let deepest = MAX_OVERLAY_DEPTH.to_string();
    let refused = store.create_overlay("deeper", &deepest, BaseView::LiveLower);
    assert!(matches!(refused, Err(FabricError::Denied(why)) if why.contains("max_overlay_depth")));
    let absent = store.volume_view("deeper").tree();
    assert!(matches!(absent, Err(FabricError::NotFound(_))));

    // A snapshot has nothing below it that could change, so live overlays can lie on it again.
    store
        .create_overlay("copy", &deepest, BaseView::Snapshot)
        .unwrap();
    store
        .create_overlay("on the copy", "copy", BaseView::LiveLower)
        .unwrap();
    assert_eq!(shown(&store, "on the copy"), files(&[("file", "a")]));
}

/// What a read through the deepest stack costs: a record of each volume to see whether it changed, each tree once, and only the chunks that hold the bytes.
#[tokio::test]
async fn a_read_through_the_deepest_stack_loads_each_tree_once_and_only_its_own_chunks() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    let (x, y) = ("x".repeat(CAS_CHUNK_BYTES), "y".repeat(CAS_CHUNK_BYTES));
    let large = format!("{x}{y}{x}");
    publish(&store, "0", &[("large", &large)]).await;
    for depth in 1..=MAX_OVERLAY_DEPTH {
        let (name, below) = (depth.to_string(), (depth - 1).to_string());
        store
            .create_overlay(&name, &below, BaseView::LiveLower)
            .unwrap();
        let own: Vec<_> = (1..=depth).map(|layer| format!("of-{layer}")).collect();
        let mut written: Vec<_> = own.iter().map(|path| (path.as_str(), "own")).collect();
        written.push(("large", &large));
        write_overlay(&store, &name, &written).await;
    }
    let volumes = u64::from(MAX_OVERLAY_DEPTH) + 1;
    let chunk = CAS_CHUNK_BYTES as u64;
    let view = store.volume_view(&MAX_OVERLAY_DEPTH.to_string());

    assert_eq!(view.read("large", chunk - 1, 2).unwrap(), b"xy");
    let reads = view.reads();
    let counted = (reads.records, reads.trees, reads.chunks);
    assert_eq!(counted, (volumes, volumes, 2));
    assert_eq!(reads.chunk_bytes, 2 * chunk);

    assert_eq!(view.read("large", chunk, 1).unwrap(), b"y");
    let reads = view.reads();
    let counted = (reads.records, reads.trees, reads.chunks);
    assert_eq!(counted, (2 * volumes, volumes, 3));

    // Of a stack in which the lowest volume changed, only that one is loaded again.
    publish(&store, "0", &[("large", "short")]).await;
    assert_eq!(view.read("large", 0, u64::MAX).unwrap(), b"short");
    let reads = view.reads();
    let counted = (reads.records, reads.trees, reads.chunks);
    assert_eq!(counted, (3 * volumes, volumes + 1, 4));
}

#[tokio::test]
async fn a_subscription_wakes_for_a_change_of_any_volume_below_by_any_store() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "a", &[("file", "1")]).await;
    publish(&store, "unrelated", &[]).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    store.create_overlay("c", "b", BaseView::LiveLower).unwrap();
    let mut subscription = store.subscribe_volume("c").unwrap();

    // Another process of the host has a store of its own on the same directory.
    let other = open(&dir);
    let (woken, ()) = tokio::join!(
        tokio::time::timeout(PATIENCE, subscription.changed()),
        publish(&other, "a", &[("file", "2")])
    );
    woken.unwrap().unwrap();
    assert_eq!(store.volume_view("c").read("file", 0, 1).unwrap(), b"2");

    // Neither what it reported already nor a volume that does not show through ends the wait.
    publish(&other, "unrelated", &[("file", "3")]).await;
    let quiet = tokio::time::timeout(Duration::from_millis(500), subscription.changed()).await;
    assert!(quiet.is_err());
}

/// Each store stands for a process of the host.
#[tokio::test]
async fn no_change_is_lost_when_two_stores_change_one_overlay_at_a_time() {
    const CHANGES: usize = 20;
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    publish(&store, "a", &[]).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let seen = store.volume_view("b").snapshot().unwrap();
    let mut changes = Vec::new();
    for writer in ["x", "y"] {
        let mut roots = Vec::new();
        for change in 0..CHANGES {
            let path = format!("{writer}/{change}");
            roots.push(tree_of(&store, &[(path.as_str(), writer)]).await);
        }
        changes.push((open(&dir), roots));
    }
    std::thread::scope(|scope| {
        for (store, roots) in &changes {
            scope.spawn(move || {
                for root in roots {
                    store.commit_overlay("b", seen, *root, &[], &[]).unwrap();
                }
            });
        }
    });
    assert_eq!(shown(&store, "b").len(), 2 * CHANGES);
}

#[tokio::test]
async fn a_directory_follows_the_volume_where_its_user_changed_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    let below = [
        ("both", "1"),
        ("dir/gone", "1"),
        ("mine", "1"),
        ("removed", "1"),
        ("theirs", "1"),
    ];
    publish(&store, "a", &below).await;
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let work = dir.path().join("work");
    let view = store.volume_view("b");
    let seen = view.snapshot().unwrap();
    store.materialise_tree(seen, &work).await.unwrap();

    write_files(&work, &[("both", "me"), ("made", "me"), ("mine", "me")]);
    fs::remove_file(work.join("removed")).unwrap();
    let below = [
        ("both", "2"),
        ("dir", "2"),
        ("made", "2"),
        ("mine", "1"),
        ("new/file", "2"),
        ("removed", "2"),
        ("theirs", "2"),
    ];
    publish(&store, "a", &below).await;
    let (seen, brought) = view.refresh_directory(&work, seen).unwrap();
    assert_eq!(brought.removed, ["dir/gone"]);
    assert_eq!(brought.modified, ["theirs"]);
    assert_eq!(brought.added, ["dir", "new/file"]);

    let now = store.ingest_tree(&work).await.unwrap();
    store.commit_overlay("b", seen, now, &[], &[]).unwrap();
    let of_b = files(&[
        ("both", "me"),
        ("dir", "2"),
        ("made", "me"),
        ("mine", "me"),
        ("new/file", "2"),
        ("theirs", "2"),
    ]);
    assert_eq!(shown(&store, "b"), of_b);

    // Only what the user changed is in the overlay, so the rest goes on following the volume below.
    publish(&store, "a", &[("mine", "3"), ("theirs", "3")]).await;
    let of_b = files(&[
        ("both", "me"),
        ("made", "me"),
        ("mine", "me"),
        ("theirs", "3"),
    ]);
    assert_eq!(shown(&store, "b"), of_b);
}

#[tokio::test]
async fn a_volume_is_published_from_a_known_tree_and_an_overlay_not_at_all() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir);
    let unknown = store.publish_volume("a", Digest32([0x5a; 32]));
    assert!(matches!(unknown, Err(FabricError::NotFound(_))));
    let root = tree_of(&store, &[("file", "a")]).await;
    assert_eq!(store.publish_volume("a", root).unwrap(), 1);
    assert_eq!(store.publish_volume("a", root).unwrap(), 2);
    let missing = store.create_overlay("b", "absent", BaseView::LiveLower);
    assert!(matches!(missing, Err(FabricError::NotFound(_))));
    store.create_overlay("b", "a", BaseView::LiveLower).unwrap();
    let again = store.create_overlay("b", "a", BaseView::LiveLower);
    assert!(matches!(again, Err(FabricError::AlreadyExists(_))));
    let published = store.publish_volume("b", root);
    assert!(matches!(published, Err(FabricError::InvalidState(_))));
    let committed = store.commit_overlay("a", root, root, &[], &[]);
    assert!(matches!(committed, Err(FabricError::InvalidState(_))));

    // A volume outlives the store that made it.
    drop(store);
    assert_eq!(shown(&open(&dir), "b"), files(&[("file", "a")]));
}
