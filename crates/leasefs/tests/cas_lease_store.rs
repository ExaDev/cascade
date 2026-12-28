//! The chunk, tree, fsync-epoch and swap contract of `fabric_traits::CasLeaseStore`, run through the trait object.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use cascade_leasefs::LocalCasLeaseStore;
use fabric_schema::clock::{BootTime, LeaseTimingPolicy};
use fabric_schema::identity::HostId;
use fabric_schema::lease::{Digest32, FencingToken, LeaseRecord, TargetKind};
use fabric_schema::tree::{CAS_CHUNK_BYTES, MerkleTree, TreeDiff, TreeFileEntry};
use fabric_traits::{CasLeaseStore, FabricError};
use tempfile::TempDir;

const PAGE: u64 = CAS_CHUNK_BYTES as u64;
const UNKNOWN: Digest32 = Digest32([0x5a; 32]);

fn open(dir: &Path) -> Box<dyn CasLeaseStore> {
    Box::new(LocalCasLeaseStore::open(dir, LeaseTimingPolicy::default()).unwrap())
}

/// A new store at `store` in a directory of its own.
fn store() -> (Box<dyn CasLeaseStore>, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    (open(&dir.path().join("store")), dir)
}

fn digest(data: &[u8]) -> Digest32 {
    Digest32(*blake3::hash(data).as_bytes())
}

fn write(root: &Path, relative: &str, content: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// Every file under `dir` with its content.
fn files_under(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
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

/// The file in the store at `dir` that holds `content`.
fn file_holding(dir: &Path, content: &[u8]) -> PathBuf {
    let mut files = files_under(&dir.join("store")).into_iter();
    files.find(|(_, held)| held == content).unwrap().0
}

fn lease() -> LeaseRecord {
    let now = BootTime::now();
    LeaseRecord {
        lease_id: [1; 16],
        target_kind: TargetKind::Volume,
        owner_host_id: HostId([2; 32]),
        membership_epoch: 1,
        lease_ttl_ms: 10_000,
        fencing_token: FencingToken::new(1, 1),
        issued_at_boot: now,
        deadline_boot: now.saturating_add_ms(10_000),
        local_epoch_e_expiry_ms: 10_000,
        extra: BTreeMap::new(),
    }
}

#[tokio::test]
async fn chunks_are_addressed_by_their_blake3_digest() {
    let (store, _dir) = store();
    let data = vec![7u8; CAS_CHUNK_BYTES];
    let expected = digest(&data);
    assert!(!store.has_chunk(expected).await.unwrap());
    let absent = store.get_chunk(expected).await;
    assert!(matches!(absent, Err(FabricError::NotFound(_))));

    assert_eq!(store.put_chunk(&data).await.unwrap(), expected);
    assert_eq!(store.put_chunk(&data).await.unwrap(), expected);
    assert!(store.has_chunk(expected).await.unwrap());
    assert_eq!(store.get_chunk(expected).await.unwrap(), data);

    let oversized = vec![7u8; CAS_CHUNK_BYTES + 1];
    assert!(store.put_chunk(&oversized).await.is_err());
    assert!(!store.has_chunk(digest(&oversized)).await.unwrap());
}

#[tokio::test]
async fn a_corrupted_chunk_is_never_returned() {
    let (store, dir) = store();
    let digest = store.put_chunk(b"intact").await.unwrap();
    fs::write(file_holding(dir.path(), b"intact"), b"damage").unwrap();
    assert!(store.get_chunk(digest).await.is_err());
}

#[tokio::test]
async fn a_tree_round_trips_under_the_root_every_store_gives_it() {
    let source = tempfile::tempdir().unwrap();
    let multi_chunk: Vec<u8> = (0..=250u8).cycle().take(CAS_CHUNK_BYTES * 2 + 3).collect();
    let files: [(&str, &[u8]); 3] = [
        ("empty", b""),
        ("nested/deep/data.bin", &multi_chunk),
        ("run.sh", b"#!/bin/sh\n"),
    ];
    let mut expected = MerkleTree::default();
    for (path, content) in files {
        write(source.path(), path, content);
        let entry = TreeFileEntry {
            size_bytes: content.len() as u64,
            executable: cfg!(unix) && path == "run.sh",
            file_digest: digest(content),
            chunks: content.chunks(CAS_CHUNK_BYTES).map(digest).collect(),
        };
        expected.files.insert(path.to_owned(), entry);
    }
    #[cfg(unix)]
    set_mode(&source.path().join("run.sh"), 0o755);

    let (store, dir) = store();
    let root = store.ingest_tree(source.path()).await.unwrap();
    assert_eq!(root, expected.encode_with_root().unwrap().1);

    let target = dir.path().join("parent/out");
    write(&target, "stale", b"left over from an earlier snapshot");
    store.materialise_tree(root, &target).await.unwrap();
    for (path, content) in files {
        assert_eq!(fs::read(target.join(path)).unwrap(), content, "{path}");
    }
    let stale = target.join("stale").exists();
    assert!(!stale, "the target was merged into, not replaced");
    let siblings = fs::read_dir(dir.path().join("parent")).unwrap().count();
    assert_eq!(siblings, 1, "something was left beside the target");
    assert_eq!(store.ingest_tree(&target).await.unwrap(), root);
}

#[tokio::test]
async fn a_tree_that_cannot_be_materialised_leaves_the_target_alone() {
    let source = tempfile::tempdir().unwrap();
    write(source.path(), "file", b"needed");
    let (store, dir) = store();
    let root = store.ingest_tree(source.path()).await.unwrap();
    let target = dir.path().join("out");
    write(&target, "kept", b"kept");

    let unknown = store.materialise_tree(UNKNOWN, &target).await;
    assert!(matches!(unknown, Err(FabricError::NotFound(_))));
    assert!(target.join("kept").exists());

    fs::remove_file(file_holding(dir.path(), b"needed")).unwrap();
    assert!(store.materialise_tree(root, &target).await.is_err());
    assert!(target.join("kept").exists());
}

#[tokio::test]
async fn a_directory_that_is_not_there_has_no_tree() {
    let (store, dir) = store();
    let missing = store.ingest_tree(&dir.path().join("missing")).await;
    assert!(matches!(missing, Err(FabricError::NotFound(_))));
}

#[cfg(unix)]
#[tokio::test]
async fn ingesting_a_directory_linked_into_itself_ends_in_an_error() {
    let source = tempfile::tempdir().unwrap();
    write(source.path(), "file", b"content");
    std::os::unix::fs::symlink(source.path(), source.path().join("again")).unwrap();
    let (store, _dir) = store();
    let ingested = store.ingest_tree(source.path()).await;
    assert!(matches!(ingested, Err(FabricError::InvalidState(_))));
}

#[tokio::test]
async fn tree_diff_lists_added_modified_and_removed_files() {
    let source = tempfile::tempdir().unwrap();
    let root = source.path();
    let (store, _dir) = store();
    write(root, "changed", b"before");
    write(root, "kept", b"same");
    write(root, "removed", b"12");
    write(root, "tool", b"tool");
    #[cfg(unix)]
    set_mode(&root.join("tool"), 0o644);
    let base = store.ingest_tree(root).await.unwrap();

    write(root, "changed", b"after!!");
    write(root, "added", b"123");
    fs::remove_file(root.join("removed")).unwrap();
    #[cfg(unix)]
    set_mode(&root.join("tool"), 0o755);
    let next = store.ingest_tree(root).await.unwrap();

    let paths = |list: &[&str]| -> Vec<String> { list.iter().map(ToString::to_string).collect() };
    let (modified, mode_bytes) = if cfg!(unix) {
        (paths(&["changed", "tool"]), 4)
    } else {
        (paths(&["changed"]), 0)
    };
    let expected = TreeDiff {
        added: paths(&["added"]),
        modified,
        removed: paths(&["removed"]),
        bytes_changed: 7 + 3 + 2 + mode_bytes,
    };
    assert_eq!(store.diff_trees(base, next).await.unwrap(), expected);
    let same = store.diff_trees(base, base).await.unwrap();
    assert_eq!(same, TreeDiff::default());
    assert!(store.diff_trees(base, UNKNOWN).await.is_err());
}

#[tokio::test]
async fn trees_reconcile_by_path() {
    let (store, dir) = store();
    let (below, above) = (dir.path().join("below"), dir.path().join("above"));
    write(&below, "kept", b"below");
    write(&below, "src/main", b"below");
    write(&above, "src/main", b"above");
    write(&above, "src/skipped.log", b"above");
    write(&above, "other", b"above");
    let base = store.ingest_tree(&below).await.unwrap();
    let overlay = store.ingest_tree(&above).await.unwrap();

    let (include, exclude) = (["src/*".to_owned()], ["*.log".to_owned()]);
    let report = store
        .reconcile_merkle(base, overlay, &include, &exclude)
        .await
        .unwrap();
    assert_eq!(report.merged_files, 1);
    write(&below, "src/main", b"above");
    let expected = store.ingest_tree(&below).await.unwrap();
    assert_eq!(report.new_cas_root, expected);

    let commit = store.commit_extents_fenced(&lease(), &[(0, vec![1])]).await;
    let volume = commit.unwrap().new_cas_root;
    for (base, overlay) in [(base, volume), (volume, overlay)] {
        let mixed = store.reconcile_merkle(base, overlay, &[], &[]).await;
        assert!(mixed.is_err(), "a tree was reconciled with a volume");
    }
}

#[tokio::test]
async fn a_double_star_names_a_directory_and_all_below_it() {
    let (store, dir) = store();
    let (below, above) = (dir.path().join("below"), dir.path().join("above"));
    write(&below, "kept", b"below");
    let files = ["notes.tmp", "src/deep/main", "src2/main", "target/out"];
    for file in files {
        write(&above, file, b"above");
    }
    let base = store.ingest_tree(&below).await.unwrap();
    let overlay = store.ingest_tree(&above).await.unwrap();

    let cases: [(&[&str], &[&str], &[&str]); 4] = [
        (&["**"], &[], &files),
        (&["src/**"], &[], &["src/deep/main"]),
        (&["target/out/**"], &[], &["target/out"]),
        (&[], &["target/**", "src/**"], &["notes.tmp", "src2/main"]),
    ];
    let owned = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
    for (include, exclude, expected) in cases {
        let report = store
            .reconcile_merkle(base, overlay, &owned(include), &owned(exclude))
            .await
            .unwrap();
        let mut added = store
            .diff_trees(base, report.new_cas_root)
            .await
            .unwrap()
            .added;
        added.sort();
        assert_eq!(
            added,
            owned(expected),
            "include {include:?}, exclude {exclude:?}"
        );
    }
}

#[tokio::test]
async fn fsync_epoch_only_rises_and_a_commit_raises_it() {
    let (store, _dir) = store();
    let start = store.latest_fsync_epoch().await.unwrap();
    let advanced = store.advance_fsync_epoch().await.unwrap();
    assert!(advanced > start);
    assert_eq!(store.latest_fsync_epoch().await.unwrap(), advanced);

    let commit = store.commit_extents_fenced(&lease(), &[(0, vec![1])]).await;
    commit.unwrap();
    assert!(store.latest_fsync_epoch().await.unwrap() > advanced);
}

#[tokio::test]
async fn fsync_epoch_survives_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let advanced = open(dir.path()).advance_fsync_epoch().await.unwrap();
    let reopened = open(dir.path()).latest_fsync_epoch().await.unwrap();
    assert_eq!(reopened, advanced);
}

#[tokio::test]
async fn swap_pages_read_back_until_discarded() {
    let (a, b) = ([0xa; 16], [0xb; 16]);
    let page = |fill: u8| vec![fill; CAS_CHUNK_BYTES];
    let (store, _dir) = store();
    let epoch = store.latest_fsync_epoch().await.unwrap();
    let three = [page(1), page(2), page(3)].concat();
    store.write_swap_extent(a, PAGE, &three).await.unwrap();
    store.write_swap_extent(b, PAGE, &page(9)).await.unwrap();
    let read = store.read_swap_extent(a, 0, 5 * PAGE).await.unwrap();
    assert!(read == [page(0), three, page(0)].concat());

    store.write_swap_extent(a, PAGE, &page(4)).await.unwrap();
    store.discard_swap_extent(a, 2 * PAGE, PAGE).await.unwrap();
    let read = store.read_swap_extent(a, PAGE, 3 * PAGE).await.unwrap();
    assert!(read == [page(4), page(0), page(3)].concat());
    let other = store.read_swap_extent(b, PAGE, PAGE).await.unwrap();
    assert!(other == page(9), "devices are separate");

    let after = store.latest_fsync_epoch().await.unwrap();
    assert_eq!(after, epoch, "swap moved the fsync epoch");
    let stored = store.has_chunk(digest(&page(9))).await.unwrap();
    assert!(!stored, "swap reached the store of chunks");

    for (offset, len) in [(1, PAGE), (0, PAGE - 1), (u64::MAX - PAGE + 1, PAGE)] {
        let read = store.read_swap_extent(a, offset, len).await;
        assert!(read.is_err(), "read {offset}+{len}");
        let discarded = store.discard_swap_extent(a, offset, len).await;
        assert!(discarded.is_err(), "discard {offset}+{len}");
    }
    assert!(store.write_swap_extent(a, 0, &[1, 2, 3]).await.is_err());
}

#[tokio::test]
async fn guest_memory_reaches_neither_the_disk_nor_a_debug_print() {
    let dir = tempfile::tempdir().unwrap();
    let store = LocalCasLeaseStore::open(dir.path(), LeaseTimingPolicy::default()).unwrap();
    let files = files_under(dir.path());
    let page = vec![0xabu8; CAS_CHUNK_BYTES];
    let swap: &dyn CasLeaseStore = &store;
    swap.write_swap_extent([1; 16], 0, &page).await.unwrap();
    assert_eq!(files_under(dir.path()), files);
    let printed = format!("{store:?}");
    assert!(!printed.contains(&format!("{0}, {0}", 0xab)), "{printed}");
}

/// Commits `writes` above `fence`, which it advances, and returns the new root.
async fn commit(
    store: &dyn CasLeaseStore,
    fence: &mut FencingToken,
    writes: &[(u64, Vec<u8>)],
) -> Digest32 {
    // Granted anew each time, so that a slow disk does not outlast it.
    let lease = LeaseRecord {
        fencing_token: *fence,
        ..lease()
    };
    let commit = store.commit_extents_fenced(&lease, writes).await.unwrap();
    *fence = commit.applied_fence;
    commit.new_cas_root
}

/// How often the manifests of the store in `dir` name one of `chunks`: the extents that all commits together have written, as no manifest goes away.
fn extents_written(dir: &Path, chunks: &BTreeSet<[u8; 32]>) -> usize {
    files_under(&dir.join("manifests"))
        .values()
        .map(|manifest| {
            manifest
                .windows(32)
                .filter(|bytes| chunks.contains(*bytes))
                .count()
        })
        .sum()
}

/// A page that no other `number` has.
fn page(number: usize) -> Vec<u8> {
    let mut page = vec![0xa5; CAS_CHUNK_BYTES];
    page[..8].copy_from_slice(&(number as u64).to_le_bytes());
    page
}

fn chunks(pages: std::ops::Range<usize>) -> BTreeSet<[u8; 32]> {
    pages.map(|number| digest(&page(number)).0).collect()
}

#[tokio::test]
async fn commits_of_one_range_write_only_that_range() {
    const COMMITS: usize = 32;
    let dir = tempfile::tempdir().unwrap();
    let (store, mut fence) = (open(dir.path()), FencingToken::new(1, 1));
    for number in 0..COMMITS {
        commit(store.as_ref(), &mut fence, &[(0, page(number))]).await;
    }
    assert_eq!(extents_written(dir.path(), &chunks(0..COMMITS)), COMMITS);
}

#[tokio::test]
async fn a_commit_of_one_page_does_not_write_the_rest_of_a_large_volume_again() {
    const VOLUME: usize = 64;
    const COMMITS: usize = 16;
    let dir = tempfile::tempdir().unwrap();
    let (store, mut fence) = (open(dir.path()), FencingToken::new(1, 1));
    let volume = (0..VOLUME).flat_map(page).collect();
    commit(store.as_ref(), &mut fence, &[(0, volume)]).await;
    for number in VOLUME..VOLUME + COMMITS {
        commit(store.as_ref(), &mut fence, &[(PAGE, page(number))]).await;
    }
    assert_eq!(
        extents_written(dir.path(), &chunks(0..VOLUME + COMMITS)),
        VOLUME + COMMITS
    );
}

/// Each extent is written once for its commit, and again only into a layer of twice the size.
#[tokio::test]
async fn commits_of_new_pages_write_each_extent_a_logarithmic_number_of_times() {
    const COMMITS: usize = 64;
    let dir = tempfile::tempdir().unwrap();
    let (store, mut fence) = (open(dir.path()), FencingToken::new(1, 1));
    for number in 0..COMMITS {
        let write = (number as u64 * PAGE, page(number));
        commit(store.as_ref(), &mut fence, &[write]).await;
    }
    let written = extents_written(dir.path(), &chunks(0..COMMITS));
    let most = COMMITS * (COMMITS.ilog2() as usize + 1);
    assert!(
        (COMMITS..=most).contains(&written),
        "{COMMITS} commits wrote {written} extents, more than {most}"
    );
}

/// Writes at any offset and of any length, several to a commit, against a plain buffer.
#[tokio::test]
async fn every_root_keeps_the_content_of_its_commit() {
    const LENGTH: u64 = 6 * PAGE;
    const COMMITS: u64 = 48;
    let dir = tempfile::tempdir().unwrap();
    let (store, mut fence) = (open(dir.path()), FencingToken::new(1, 1));
    // SplitMix64 from a fixed seed, so that a failure repeats.
    let mut seed = 0_u64;
    let mut below = |bound: u64| {
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % bound
    };
    let mut content = vec![0; usize::try_from(LENGTH).unwrap()];
    let mut snapshots = Vec::new();
    for _ in 0..COMMITS {
        let writes: Vec<(u64, Vec<u8>)> = (0..=below(3))
            .map(|_| {
                let start = below(LENGTH);
                let longest = [PAGE / 4, 2 * PAGE][usize::try_from(below(2)).unwrap()];
                let length = 1 + below(longest.min(LENGTH - start));
                let byte = u8::try_from(1 + below(255)).unwrap();
                (start, vec![byte; usize::try_from(length).unwrap()])
            })
            .collect();
        for (start, bytes) in &writes {
            let start = usize::try_from(*start).unwrap();
            content[start..start + bytes.len()].copy_from_slice(bytes);
        }
        let root = commit(store.as_ref(), &mut fence, &writes).await;
        snapshots.push((root, content.clone()));
    }
    drop(store);
    let store = open(dir.path());
    for (number, (root, content)) in snapshots.iter().enumerate() {
        let read = store.fetch_range(*root, 0, LENGTH).await.unwrap();
        assert!(read == *content, "the root of commit {number} has changed");
    }
}

/// Each store stands for a process of the host.
#[tokio::test]
async fn a_store_goes_by_the_fences_and_epochs_that_another_left() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (open(dir.path()), open(dir.path()));
    let lease_id = [7; 16];
    first
        .advance_fence(lease_id, FencingToken::new(2, 1))
        .await
        .unwrap();
    let stale = second
        .advance_fence(lease_id, FencingToken::new(1, 9))
        .await;
    assert!(matches!(stale, Err(FabricError::StaleFence { .. })));

    for epoch in [1, 3] {
        assert_eq!(first.advance_fsync_epoch().await.unwrap(), epoch);
        assert_eq!(second.latest_fsync_epoch().await.unwrap(), epoch);
        assert_eq!(second.advance_fsync_epoch().await.unwrap(), epoch + 1);
    }
}
