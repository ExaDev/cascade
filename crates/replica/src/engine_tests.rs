use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

use chrono::TimeZone as _;

use super::*;
use crate::memory_tree::{Calls, MemoryTree};
use cascade_backend_local::preset::Preset;

const CONFLICT_AT: &str = "20261221-100000";
const DEVICE: &str = "abc1234";

fn clock() -> Clock {
    Arc::new(|| {
        chrono::Utc
            .with_ymd_and_hms(2026, 12, 21, 10, 0, 0)
            .unwrap()
    })
}

/// A replica of a fresh directory against `tree`.
struct Harness {
    dir: tempfile::TempDir,
    replica: Replica,
}

impl Harness {
    fn new(tree: &Arc<MemoryTree>) -> Self {
        Self::with(tree, Conflicts::Fork, &Preset::ALL)
    }

    fn with(tree: &Arc<MemoryTree>, conflicts: Conflicts, presets: &[Preset]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let shared: Arc<dyn SharedTree> = Arc::<MemoryTree>::clone(tree);
        let replica = Replica::new(
            Scanner::new(dir.path(), presets),
            shared,
            State::in_memory().unwrap(),
            conflicts,
            DEVICE,
            clock(),
        );
        Self { dir, replica }
    }

    fn abs(&self, path: &str) -> PathBuf {
        disk_path(self.dir.path(), path)
    }

    fn write(&self, path: &str, data: &[u8]) {
        let abs = self.abs(path);
        std::fs::create_dir_all(abs.parent().unwrap()).unwrap();
        std::fs::write(abs, data).unwrap();
    }

    fn read(&self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(self.abs(path)).ok()
    }

    /// Every regular file in the directory with its bytes, by `/`-separated path, whatever the exclusions say.
    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        walkdir::WalkDir::new(self.dir.path())
            .into_iter()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| {
                let relative = entry.path().strip_prefix(self.dir.path()).unwrap();
                (
                    tree_path(relative).unwrap(),
                    std::fs::read(entry.path()).unwrap(),
                )
            })
            .collect()
    }

    async fn sync(&mut self) -> PassReport {
        self.replica.pass(&Scope::Full).await.unwrap()
    }
}

fn shas(files: &BTreeMap<String, Vec<u8>>) -> BTreeSet<String> {
    files.values().map(|data| sha256_hex(data)).collect()
}

fn pairs(files: &BTreeMap<String, Vec<u8>>) -> BTreeSet<(String, String)> {
    files
        .iter()
        .map(|(path, data)| (path.clone(), sha256_hex(data)))
        .collect()
}

fn copy_of(path: &str) -> String {
    conflict_name(path, clock()(), DEVICE, 1)
}

#[test]
fn a_conflict_copy_is_named_for_the_stem_time_and_device_and_keeps_the_extension() {
    let at = clock()();
    assert_eq!(
        conflict_name("notes/plan.md", at, DEVICE, 1),
        format!("notes/plan.sync-conflict-{CONFLICT_AT}-{DEVICE}.md")
    );
    assert_eq!(
        conflict_name("archive.tar.gz", at, DEVICE, 2),
        format!("archive.tar.sync-conflict-{CONFLICT_AT}-{DEVICE}-2.gz")
    );
    assert_eq!(
        conflict_name(".obsidian/.hotkeys", at, DEVICE, 1),
        format!(".obsidian/.hotkeys.sync-conflict-{CONFLICT_AT}-{DEVICE}")
    );
    assert_eq!(
        conflict_name("Makefile", at, DEVICE, 1),
        format!("Makefile.sync-conflict-{CONFLICT_AT}-{DEVICE}")
    );
}

#[tokio::test]
async fn a_local_edit_reaches_the_tree() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("notes/a.md", b"first");
    let report = replica.sync().await;
    assert_eq!(report.pushed, 1);
    assert_eq!(tree.get("notes/a.md").unwrap(), b"first");
    replica.write("notes/a.md", b"second, longer");
    assert_eq!(replica.sync().await.pushed, 1);
    assert_eq!(tree.get("notes/a.md").unwrap(), b"second, longer");
    assert_eq!(replica.sync().await, PassReport::default());
}

#[tokio::test]
async fn a_remote_edit_reaches_the_directory_atomically_and_keeps_permissions() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    tree.put("notes/a.md", b"from elsewhere");
    assert_eq!(replica.sync().await.pulled, 1);
    assert_eq!(replica.read("notes/a.md").unwrap(), b"from elsewhere");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(
            replica.abs("notes/a.md"),
            std::fs::Permissions::from_mode(0o640),
        )
        .unwrap();
    }
    tree.put("notes/a.md", b"edited elsewhere");
    assert_eq!(replica.sync().await.pulled, 1);
    assert_eq!(replica.read("notes/a.md").unwrap(), b"edited elsewhere");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(replica.abs("notes/a.md"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o640);
    }
    // Nothing but the note: no temporary file was left beside it.
    assert_eq!(replica.files().keys().collect::<Vec<_>>(), ["notes/a.md"]);
    assert_eq!(replica.sync().await, PassReport::default());
}

#[tokio::test]
async fn an_edit_on_both_sides_forks_and_loses_neither() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("plan.md", b"base");
    replica.sync().await;
    replica.write("plan.md", b"local edit");
    tree.put("plan.md", b"remote edit");
    let report = replica.sync().await;
    assert_eq!(report.forked, 1);
    let copy = copy_of("plan.md");
    // The tree's version stays at the path; the local version is the copy, on both sides.
    assert_eq!(replica.read("plan.md").unwrap(), b"remote edit");
    assert_eq!(replica.read(&copy).unwrap(), b"local edit");
    assert_eq!(tree.get("plan.md").unwrap(), b"remote edit");
    assert_eq!(tree.get(&copy).unwrap(), b"local edit");
    assert_eq!(replica.sync().await, PassReport::default());
    assert_eq!(replica.replica.status().conflicts, 1);
}

#[tokio::test]
async fn identical_edits_on_both_sides_are_not_a_conflict() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("plan.md", b"base");
    replica.sync().await;
    replica.write("plan.md", b"same edit");
    tree.put("plan.md", b"same edit");
    let report = replica.sync().await;
    assert_eq!((report.matched, report.forked), (1, 0));
    assert_eq!(tree.snapshot().len(), 1);
    assert_eq!(replica.sync().await, PassReport::default());
}

#[tokio::test]
async fn a_conflict_is_held_untouched_under_reject() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::with(&tree, Conflicts::Reject, &Preset::ALL);
    replica.write("plan.md", b"base");
    replica.sync().await;
    replica.write("plan.md", b"local edit");
    tree.put("plan.md", b"remote edit");
    let report = replica.sync().await;
    assert_eq!((report.held, report.forked), (1, 0));
    assert_eq!(replica.read("plan.md").unwrap(), b"local edit");
    assert_eq!(tree.snapshot().len(), 1);
    assert_eq!(tree.get("plan.md").unwrap(), b"remote edit");
    assert_eq!(replica.replica.status().held, 1);
}

#[tokio::test]
async fn the_folder_policy_reject_overrides_a_replica_that_forks() {
    let tree = Arc::new(MemoryTree {
        conflicts: Conflicts::Reject,
        ..MemoryTree::default()
    });
    let mut replica = Harness::new(&tree);
    replica.write("plan.md", b"base");
    replica.sync().await;
    replica.write("plan.md", b"local edit");
    tree.put("plan.md", b"remote edit");
    let report = replica.sync().await;
    assert_eq!((report.held, report.forked), (1, 0));
    assert_eq!(replica.read("plan.md").unwrap(), b"local edit");
    assert_eq!(tree.snapshot().len(), 1);
}

#[tokio::test]
async fn a_local_edit_wins_over_a_remote_delete() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("a.md", b"base");
    replica.sync().await;
    replica.write("a.md", b"edited here");
    tree.remove("a.md");
    let report = replica.sync().await;
    assert_eq!(report.pushed, 1);
    assert_eq!(tree.get("a.md").unwrap(), b"edited here");
    assert_eq!(replica.read("a.md").unwrap(), b"edited here");
}

#[tokio::test]
async fn a_remote_edit_wins_over_a_local_delete() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("a.md", b"base");
    replica.sync().await;
    std::fs::remove_file(replica.abs("a.md")).unwrap();
    tree.put("a.md", b"edited elsewhere");
    let report = replica.sync().await;
    assert_eq!((report.pulled, report.removed_remote), (1, 0));
    assert_eq!(replica.read("a.md").unwrap(), b"edited elsewhere");
    assert_eq!(tree.get("a.md").unwrap(), b"edited elsewhere");
}

#[tokio::test]
async fn deletes_propagate_both_ways_when_the_deleted_version_is_the_synced_one() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("local-delete.md", b"a");
    replica.write("remote-delete.md", b"b");
    replica.sync().await;
    std::fs::remove_file(replica.abs("local-delete.md")).unwrap();
    tree.remove("remote-delete.md");
    let report = replica.sync().await;
    assert_eq!((report.removed_remote, report.removed_local), (1, 1));
    assert!(tree.snapshot().is_empty());
    assert!(replica.files().is_empty());
    assert_eq!(replica.sync().await, PassReport::default());
}

#[tokio::test]
async fn a_delete_is_not_resurrected_by_a_stale_peer_or_a_stale_listing() {
    let tree = Arc::new(MemoryTree::default());
    let mut laptop = Harness::new(&tree);
    let mut desktop = Harness::new(&tree);
    laptop.write("old.md", b"obsolete");
    laptop.sync().await;
    desktop.sync().await;
    assert_eq!(desktop.read("old.md").unwrap(), b"obsolete");

    // The laptop deletes the note while the tree's listing still shows it.
    std::fs::remove_file(laptop.abs("old.md")).unwrap();
    laptop.sync().await;
    assert!(tree.get("old.md").is_none());

    // The desktop, which has not synced since, still holds the old version: it must take the delete, not push the note back.
    desktop.sync().await;
    assert!(desktop.read("old.md").is_none());
    assert!(tree.get("old.md").is_none());
    laptop.sync().await;
    assert!(laptop.read("old.md").is_none());
}

#[tokio::test]
async fn a_listing_that_still_shows_a_deleted_version_does_not_bring_it_back() {
    let tree = Arc::new(MemoryTree {
        deletes_supported: false,
        ..MemoryTree::default()
    });
    let mut replica = Harness::new(&tree);
    replica.write("old.md", b"obsolete");
    replica.sync().await;
    std::fs::remove_file(replica.abs("old.md")).unwrap();
    // The backend cannot delete conditionally, so the tree keeps the version: the delete stays pending and is reported, and the version is never written back.
    let report = replica.sync().await;
    assert_eq!(report.pending, 1);
    assert!(report.errors[0].contains("not deleted from the tree"));
    assert!(tree.get("old.md").is_some());
    for _ in 0..3 {
        replica.sync().await;
        assert!(replica.read("old.md").is_none());
    }
    // An edit made elsewhere afterwards is a new version, and wins.
    tree.put("old.md", b"revived on purpose");
    replica.sync().await;
    assert_eq!(replica.read("old.md").unwrap(), b"revived on purpose");
}

#[tokio::test]
async fn a_delete_made_while_the_listing_lags_is_taken_once_it_catches_up() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("a.md", b"a");
    replica.sync().await;
    // A second pass learns the listing's fingerprint of the pushed version.
    replica.sync().await;
    tree.freeze_next_listing();
    tree.remove("a.md");
    // The listing still shows the synced version: nothing to do yet.
    replica.sync().await;
    assert_eq!(replica.read("a.md").unwrap(), b"a");
    let report = replica.sync().await;
    assert_eq!(report.removed_local, 1);
    assert!(replica.read("a.md").is_none());
}

#[tokio::test]
async fn an_excluded_file_never_leaves_the_directory_and_survives_a_remote_delete() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write(".env", b"TOKEN=local");
    replica.write(".obsidian/workspace.json", b"{\"layout\":1}");
    replica.write(".git/HEAD", b"ref");
    replica.write("note.md", b"n");
    // Another device put files at the same paths into the tree.
    tree.put(".env", b"TOKEN=remote");
    tree.put(".obsidian/workspace.json", b"{\"layout\":2}");
    replica.sync().await;
    assert_eq!(tree.get(".env").unwrap(), b"TOKEN=remote");
    assert_eq!(
        tree.get(".obsidian/workspace.json").unwrap(),
        b"{\"layout\":2}"
    );
    assert!(tree.get(".git/HEAD").is_none());
    assert_eq!(replica.read(".env").unwrap(), b"TOKEN=local");
    // The other device deletes them: the local files stay.
    tree.remove(".env");
    tree.remove(".obsidian/workspace.json");
    replica.sync().await;
    assert_eq!(replica.read(".env").unwrap(), b"TOKEN=local");
    assert_eq!(
        replica.read(".obsidian/workspace.json").unwrap(),
        b"{\"layout\":1}"
    );
    assert_eq!(replica.read(".git/HEAD").unwrap(), b"ref");
    assert_eq!(tree.snapshot().keys().collect::<Vec<_>>(), ["note.md"]);
}

#[tokio::test]
async fn secrets_never_cross_under_any_combination_of_presets_a_replica_names() {
    let others = Preset::ALL;
    for mask in 0..1_u32 << others.len() {
        let named: Vec<Preset> = others
            .iter()
            .enumerate()
            .filter(|(bit, _)| mask & (1 << bit) != 0)
            .map(|(_, preset)| *preset)
            .collect();
        let presets = crate::config::effective_presets(&named);
        let tree = Arc::new(MemoryTree::default());
        let mut replica = Harness::with(&tree, Conflicts::Fork, &presets);
        replica.write(".env", b"local");
        replica.write("keys/server.pem", b"local key");
        tree.put(".mcp.json", b"{\"token\":\"remote\"}");
        tree.put("keys/client_secret.json", b"remote");
        replica.sync().await;
        assert!(tree.get(".env").is_none(), "{presets:?}");
        assert!(tree.get("keys/server.pem").is_none(), "{presets:?}");
        assert!(replica.read(".mcp.json").is_none(), "{presets:?}");
        assert!(
            replica.read("keys/client_secret.json").is_none(),
            "{presets:?}"
        );
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_symlink_is_never_followed_replicated_or_written_through() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("private.md"), b"outside the replica").unwrap();
    std::os::unix::fs::symlink(outside.path().join("private.md"), replica.abs("alias.md")).unwrap();
    std::os::unix::fs::symlink(outside.path(), replica.abs("linked")).unwrap();
    replica.sync().await;
    assert!(tree.snapshot().is_empty());
    // A tree file whose local directory is a link, and one whose local path is a link, are not written.
    tree.put("linked/new.md", b"would land outside");
    tree.put("alias.md", b"would replace the link's target");
    let report = replica.sync().await;
    assert_eq!(report.skipped, 2);
    assert!(!outside.path().join("new.md").exists());
    assert_eq!(
        std::fs::read(outside.path().join("private.md")).unwrap(),
        b"outside the replica"
    );
    assert!(
        std::fs::symlink_metadata(replica.abs("alias.md"))
            .unwrap()
            .is_symlink()
    );
}

#[tokio::test]
async fn a_file_written_while_it_is_committed_is_committed_again_with_its_new_bytes() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("draft.md", b"first draft");
    let abs = replica.abs("draft.md");
    tree.during_next_commit(move || std::fs::write(abs, b"the finished text").unwrap());
    replica.sync().await;
    assert_eq!(tree.get("draft.md").unwrap(), b"first draft");
    assert_eq!(replica.sync().await.pushed, 1);
    assert_eq!(tree.get("draft.md").unwrap(), b"the finished text");
}

#[tokio::test]
async fn a_file_written_while_a_remote_version_is_fetched_is_kept() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("a.md", b"base");
    replica.sync().await;
    tree.put("a.md", b"remote edit");
    let abs = replica.abs("a.md");
    tree.during_next_read(move || std::fs::write(abs, b"local edit made meanwhile").unwrap());
    let report = replica.sync().await;
    assert_eq!(report.pulled, 0);
    assert_eq!(replica.read("a.md").unwrap(), b"local edit made meanwhile");
    replica.sync().await;
    let all = replica.files();
    let held: BTreeSet<&[u8]> = all.values().map(Vec::as_slice).collect();
    assert!(held.contains(&b"local edit made meanwhile"[..]));
    assert!(held.contains(&b"remote edit"[..]));
}

#[tokio::test]
async fn a_write_cut_short_before_its_rename_leaves_no_half_file() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    tree.put("notes/a.md", b"the whole note");
    // What a crash between writing the temporary file and renaming it leaves.
    replica.write(
        &format!("notes/{}{}-7", crate::scan::TEMP_PREFIX, std::process::id()),
        b"the wh",
    );
    let report = replica.sync().await;
    assert_eq!(report.pulled, 1);
    assert_eq!(
        replica.files(),
        BTreeMap::from([("notes/a.md".to_owned(), b"the whole note".to_vec())])
    );
    assert_eq!(tree.snapshot().len(), 1);
}

#[tokio::test]
async fn the_first_sync_of_two_diverged_directories_loses_no_byte_and_leaves_both_sides_equal() {
    let tree = Arc::new(MemoryTree::default());
    let mut laptop = Harness::new(&tree);
    laptop.write("same.md", b"identical");
    laptop.write("only-laptop.md", b"laptop only");
    laptop.write("both/diverged.md", b"laptop's version");
    laptop.sync().await;

    let mut desktop = Harness::new(&tree);
    desktop.write("same.md", b"identical");
    desktop.write("only-desktop.md", b"desktop only");
    desktop.write("both/diverged.md", b"desktop's version");
    let before: BTreeSet<String> = shas(&laptop.files())
        .union(&shas(&desktop.files()))
        .cloned()
        .collect();
    let report = desktop.sync().await;
    assert_eq!(report.removed_local + report.removed_remote, 0);
    assert_eq!(report.matched, 1);
    // The local file stays at its path; the tree's version is the copy beside it.
    assert_eq!(
        desktop.read("both/diverged.md").unwrap(),
        b"desktop's version"
    );
    assert_eq!(
        desktop.read(&copy_of("both/diverged.md")).unwrap(),
        b"laptop's version"
    );
    laptop.sync().await;
    desktop.sync().await;
    let tree_files = tree.snapshot();
    assert_eq!(pairs(&desktop.files()), pairs(&tree_files));
    assert_eq!(pairs(&laptop.files()), pairs(&tree_files));
    assert!(shas(&tree_files).is_superset(&before));
}

#[tokio::test]
async fn a_remote_write_reuses_the_name_the_file_has_on_disk() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    let decomposed = "cafe\u{301}.md";
    let composed = "caf\u{e9}.md";
    std::fs::write(replica.dir.path().join(decomposed), b"base").unwrap();
    replica.sync().await;
    assert_eq!(tree.get(composed).unwrap(), b"base");
    tree.put(composed, b"edited elsewhere");
    assert_eq!(replica.sync().await.pulled, 1);
    let names: Vec<_> = std::fs::read_dir(replica.dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(
        std::fs::read(replica.dir.path().join(decomposed)).unwrap(),
        b"edited elsewhere"
    );
}

#[tokio::test]
async fn tree_names_that_differ_only_in_case_are_not_both_written() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    tree.put("Plan.md", b"upper");
    tree.put("plan.md", b"lower");
    let report = replica.sync().await;
    assert_eq!((report.pulled, report.skipped), (1, 1));
    assert_eq!(replica.files().len(), 1);
    assert_eq!(replica.read("Plan.md").unwrap(), b"upper");
    assert_eq!(replica.replica.status().collisions, 1);
    assert_eq!(tree.snapshot().len(), 2);
    assert_eq!(replica.sync().await.pulled, 0);
}

#[tokio::test]
async fn a_watcher_batch_looks_only_below_its_paths() {
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    replica.write("a/one.md", b"1");
    replica.write("b/two.md", b"2");
    replica.sync().await;
    replica.write("a/one.md", b"one, edited");
    replica.write("b/two.md", b"two, edited");
    std::fs::remove_file(replica.abs("b/two.md")).unwrap();
    let report = replica
        .replica
        .pass(&Scope::Local(vec![PathBuf::from("a")]))
        .await
        .unwrap();
    assert_eq!(report.pushed, 1);
    assert_eq!(tree.get("a/one.md").unwrap(), b"one, edited");
    assert_eq!(tree.get("b/two.md").unwrap(), b"2");
    // A watcher's batch asks the tree only about its own paths: no listing beyond the first pass's.
    assert_eq!(Calls::get(&tree.calls.list), 1);
}

#[tokio::test]
async fn a_steady_pass_over_a_hundred_thousand_files_stats_each_once_and_reads_none() {
    const FILES: u64 = 100_000;
    let tree = Arc::new(MemoryTree::default());
    let mut replica = Harness::new(&tree);
    for index in 0..FILES {
        replica.write(&format!("d{:03}/{index}.md", index % 500), b"n");
    }
    let first = replica.sync().await;
    assert_eq!(first.pushed, FILES);
    let work = replica.replica.work();
    // The first pass reads and hashes each file once, with an lstat before and after each read beside the walk's.
    assert_eq!(work.hashes(), FILES);
    assert!(work.stats() <= 3 * FILES + 1, "{}", work.stats());
    assert_eq!(tree.calls.total(), 1 + FILES);

    // The second pass learns the listing's fingerprint of each pushed version: one version call per file, no reads.
    let (stats, hashes) = (work.stats(), work.hashes());
    let versions = tree.calls.version.load(Ordering::Relaxed);
    assert_eq!(replica.sync().await, PassReport::default());
    let work = replica.replica.work();
    assert_eq!(work.stats() - stats, FILES + 1);
    assert_eq!(work.hashes() - hashes, 0);
    assert_eq!(tree.calls.version.load(Ordering::Relaxed) - versions, FILES);

    let (stats, hashes, calls) = (work.stats(), work.hashes(), tree.calls.total());
    let steady = replica.sync().await;
    assert_eq!(steady, PassReport::default());
    let work = replica.replica.work();
    // One lstat of the root and one per file, no reads, and one listing of the tree.
    assert_eq!(work.stats() - stats, FILES + 1);
    assert_eq!(work.hashes() - hashes, 0);
    assert_eq!(tree.calls.total() - calls, 1);
}
