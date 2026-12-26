#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Acceptance tests for a file no store target has room for, over real P2P
//! nodes: its blocks are spread over the stores so that each has `min_copies`
//! holders, every node reads it back whole, it stays readable when a store is
//! lost, and none of it takes a store over its capacity.

#[path = "../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::path::Path;
use std::sync::Arc;

use cascade_backend_composite::{
    CompositeBackend, CompositeConfig, FixedPolicy, IDLE_PASSES_BEFORE_PROMOTION, ReconcileReport,
    ResolvedScope,
};
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::backend::Backend;
use cascade_engine::replication::{ReplicationPolicy, Target};
use cascade_engine::types::FileId;
use p2p_harness::{Mesh, Node, assert_eventually};
use sha2::{Digest, Sha256};

/// The size-adaptive block size of the files here.
const BLOCK: u64 = 128 * 1024;

/// Blocks of the file.
const BLOCKS: u64 = 12;

/// The file's length: its last block is short.
const LEN: u64 = BLOCKS * BLOCK - 1000;

/// What each store has room for: less than the file, and among three stores
/// more than two copies of it.
const CAPACITY: u64 = 9 * BLOCK;

const PATH: &str = "models/big.bin";

/// Bytes with no two blocks alike.
fn content(len: u64) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut out = Vec::new();
    while (out.len() as u64) < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.extend_from_slice(&state.to_le_bytes());
    }
    out.truncate(usize::try_from(len).unwrap());
    out
}

fn machine(name: &str, node: &Node, role: TargetRole, capacity: Option<u64>) -> Target {
    Target {
        name: name.into(),
        class: TargetClass::Fast,
        role,
        zone: None,
        capacity,
        device: Some(node.id()),
    }
}

fn composite(
    node: &Node,
    targets: &[Target],
    policy: &ReplicationPolicy,
    extra: Vec<(String, Arc<dyn Backend>)>,
) -> CompositeBackend {
    let mut children: Vec<(String, Arc<dyn Backend>)> = vec![("mesh".into(), node.backend.clone())];
    children.extend(extra);
    CompositeBackend::new(CompositeConfig {
        id: "all".into(),
        display_name: "All".into(),
        children,
        targets: targets.to_vec(),
        policy: Arc::new(FixedPolicy(ResolvedScope {
            replication: policy.clone(),
            ..ResolvedScope::default()
        })),
    })
    .unwrap()
}

fn two_copies() -> ReplicationPolicy {
    ReplicationPolicy {
        min_copies: 2,
        ..ReplicationPolicy::default()
    }
}

/// A writer that is only a cache, with room for nothing once its files have
/// their copies, and stores `a`, `b`, `c`, each of `capacity`.
async fn cluster(capacity: u64, stores: &[&str]) -> (Mesh, Vec<Target>) {
    let names: Vec<&str> = std::iter::once("writer")
        .chain(stores.iter().copied())
        .collect();
    let mesh = Mesh::new(&names).await;
    let targets = names
        .iter()
        .zip(&mesh.nodes)
        .map(|(name, node)| {
            if *name == "writer" {
                machine(name, node, TargetRole::Cache, Some(1))
            } else {
                machine(name, node, TargetRole::Store, Some(capacity))
            }
        })
        .collect();
    (mesh, targets)
}

async fn write(writer: &CompositeBackend, path: &str, data: &[u8]) {
    writer
        .upload(Path::new(path), data, &FileId("all:root".into()))
        .await
        .unwrap();
}

async fn learnt(nodes: &[Node], path: &str) {
    for node in nodes {
        assert_eventually("every node to learn the row", || async {
            node.has(path).await
        })
        .await;
    }
}

/// A placement pass on each composite in turn, with every report.
async fn pass(composites: &[&CompositeBackend]) -> Vec<ReconcileReport> {
    let mut reports = Vec::new();
    for composite in composites {
        reports.push(composite.reconcile().await.unwrap());
    }
    reports
}

/// Passes on every composite until none reports a short file, then the last
/// reports. The pass that ends it is one all of them agree in.
async fn settle(composites: &[&CompositeBackend]) -> Vec<ReconcileReport> {
    let mut last = Vec::new();
    for _ in 0..6 {
        last = pass(composites).await;
        if last
            .iter()
            .all(|r| r.replication.under_replicated_files == 0)
        {
            return last;
        }
    }
    panic!("still short of copies: {last:?}");
}

/// How many of `stores` hold each block of `path`.
fn copies_per_block(stores: &[Node], path: &str, blocks: u64) -> Vec<usize> {
    let mut copies = vec![0; usize::try_from(blocks).unwrap()];
    for store in stores {
        for block in store.held_blocks(path) {
            copies[block] += 1;
        }
    }
    copies
}

async fn read_sha(composite: &CompositeBackend, path: &str) -> [u8; 32] {
    let entry = composite.metadata(Path::new(path)).await.unwrap();
    Sha256::digest(composite.download(&entry).await.unwrap()).into()
}

fn assert_within_capacity(stores: &[Node]) {
    for (store, name) in stores.iter().zip(["a", "b", "c", "d"]) {
        let bytes = store.stored_bytes();
        assert!(
            bytes <= CAPACITY,
            "{name} stores {bytes} bytes over its capacity of {CAPACITY}"
        );
    }
}

/// With three stores each smaller than a file, the file is stored with two
/// copies of every block and no store holding all of it; every node reads it
/// back; further passes change nothing; and with the writer gone it is still
/// read back whole after any one store is lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_larger_than_every_store_is_kept_in_two_copies() {
    let data = content(LEN);
    let expected: [u8; 32] = Sha256::digest(&data).into();
    for lost in 1..=3 {
        let (mut mesh, targets) = cluster(CAPACITY, &["a", "b", "c"]).await;
        let composites: Vec<CompositeBackend> = mesh
            .nodes
            .iter()
            .map(|node| composite(node, &targets, &two_copies(), Vec::new()))
            .collect();
        let all: Vec<&CompositeBackend> = composites.iter().collect();
        write(all[0], PATH, &data).await;
        learnt(&mesh.nodes, PATH).await;
        let reports = settle(&all).await;

        let stores = &mesh.nodes[1..];
        let copies = copies_per_block(stores, PATH, BLOCKS);
        assert!(
            copies.iter().all(|c| *c >= 2),
            "copies per block {copies:?}"
        );
        for store in stores {
            assert!(!store.holds_blocks(PATH), "a store holds the whole file");
        }
        assert_within_capacity(stores);
        for report in &reports {
            let status = &report.replication;
            assert_eq!((status.met_min_copies, status.split_files), (1, 1));
            assert_eq!(status.under_replicated, []);
        }
        for (composite, name) in all.iter().zip(["writer", "a", "b", "c"]) {
            let holdings = composite.path_holdings(Path::new(PATH)).await.unwrap();
            assert_eq!(holdings.complete_holders(), 0, "{name}: {holdings:?}");
            assert!(holdings.fewest_copies() >= 2, "{name}: {holdings:?}");
            assert!(!holdings.degraded(), "{name}: {holdings:?}");
        }

        // The writer drops its blocks once the stores have their copies.
        pass(&all).await;
        assert!(mesh.nodes[0].held_blocks(PATH).is_empty());

        for composite in &all {
            assert_eq!(read_sha(composite, PATH).await, expected);
        }
        assert_within_capacity(stores);

        // A store with its share and no more owes nothing: it is not taken
        // for stuck, and nothing more is fetched, dropped or given to others.
        let before: Vec<Vec<usize>> = stores.iter().map(|s| s.held_blocks(PATH)).collect();
        for _ in 0..IDLE_PASSES_BEFORE_PROMOTION + 2 {
            for report in pass(&all[1..]).await {
                assert_eq!(report.prefetched_bytes, 0, "{report:?}");
                assert!(report.failed_files.is_empty(), "{report:?}");
                assert_eq!(report.replication.stalled_targets, []);
                assert_eq!(report.replication.promoted_files, 0);
                assert_eq!(report.replication.under_replicated_files, 0);
            }
        }
        let after: Vec<Vec<usize>> = stores.iter().map(|s| s.held_blocks(PATH)).collect();
        assert_eq!(after, before);

        mesh.kill(0).await;
        mesh.kill(lost).await;
        for (index, composite) in all.iter().enumerate().skip(1) {
            if index != lost {
                assert_eq!(read_sha(composite, PATH).await, expected);
            }
        }
        // Two stores of nine blocks cannot hold two copies of twelve: what is
        // missing is reported, and they still hold the file between them.
        let survivors: Vec<&CompositeBackend> = all
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != 0 && *index != lost)
            .map(|(_, composite)| *composite)
            .collect();
        for _ in 0..3 {
            pass(&survivors).await;
        }
        assert_within_capacity(&mesh.nodes[1..]);
        for report in pass(&survivors).await {
            let [short] = &report.replication.under_replicated[..] else {
                panic!("expected one short file: {report:?}")
            };
            assert_eq!(short.fewest_copies, 1, "{short:?}");
        }
        for composite in survivors {
            assert_eq!(read_sha(composite, PATH).await, expected);
        }
    }
}

/// With a fourth store the blocks a lost one held get their second copy again
/// from the survivors, though no node ever has the whole file.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_lost_stores_blocks_are_copied_again_elsewhere() {
    let data = content(LEN);
    let expected: [u8; 32] = Sha256::digest(&data).into();
    let (mut mesh, targets) = cluster(CAPACITY, &["a", "b", "c", "d"]).await;
    let composites: Vec<CompositeBackend> = mesh
        .nodes
        .iter()
        .map(|node| composite(node, &targets, &two_copies(), Vec::new()))
        .collect();
    let all: Vec<&CompositeBackend> = composites.iter().collect();
    write(all[0], PATH, &data).await;
    learnt(&mesh.nodes, PATH).await;
    settle(&all).await;
    pass(&all[..1]).await;
    mesh.kill(0).await;
    mesh.kill(1).await;
    let kept: Vec<Vec<usize>> = mesh.nodes[2..]
        .iter()
        .map(|s| s.held_blocks(PATH))
        .collect();
    settle(&all[2..]).await;
    let stores = &mesh.nodes[2..];
    let copies = copies_per_block(stores, PATH, BLOCKS);
    assert!(
        copies.iter().all(|c| *c >= 2),
        "copies per block {copies:?}"
    );
    for (store, kept) in stores.iter().zip(&kept) {
        let now = store.held_blocks(PATH);
        assert!(kept.iter().all(|block| now.contains(block)));
    }
    assert_within_capacity(stores);
    for composite in &all[2..] {
        assert_eq!(read_sha(composite, PATH).await, expected);
    }
}

/// A store child that must hold a file is given all of it though no machine
/// has it whole, by one that reads what it lacks and keeps none of that.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_store_child_gets_a_whole_copy_of_a_split_file() {
    let data = content(LEN);
    let (mut mesh, mut targets) = cluster(CAPACITY, &["a", "b", "c"]).await;
    let vault_dir = tempfile::tempdir().unwrap();
    let vault: Arc<dyn Backend> = Arc::from(
        cascade_backend_local::create_backend(&toml::Value::Table(
            toml::toml! { root_path = (vault_dir.path().to_str().unwrap()) id = "vault" },
        ))
        .unwrap(),
    );
    targets.push(Target {
        name: "vault".into(),
        class: TargetClass::Slow,
        role: TargetRole::Store,
        zone: None,
        capacity: None,
        device: None,
    });
    let policy = ReplicationPolicy {
        min_copies: 3,
        must_hold: vec!["vault".into()],
        ..ReplicationPolicy::default()
    };
    // The writer cannot reach the vault, so a store has to fill it.
    let writer = composite(&mesh.nodes[0], &targets, &two_copies(), Vec::new());
    write(&writer, "big.bin", &data).await;
    learnt(&mesh.nodes, "big.bin").await;
    let stores: Vec<CompositeBackend> = mesh.nodes[1..]
        .iter()
        .map(|node| {
            let children = vec![("vault".to_owned(), vault.clone())];
            composite(node, &targets, &policy, children)
        })
        .collect();
    let stores: Vec<&CompositeBackend> = stores.iter().collect();
    settle(&stores).await;
    mesh.kill(0).await;
    assert_within_capacity(&mesh.nodes[1..]);
    let entry = vault.metadata(Path::new("big.bin")).await.unwrap();
    assert_eq!(vault.download(&entry).await.unwrap(), data);
    let status = pass(&stores).await.remove(0).replication;
    assert_eq!((status.met_min_copies, status.split_files), (1, 1));
}

/// A store asked to read a file it has no room for keeps none of the blocks
/// it fetches, and the read succeeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_store_reads_a_file_it_has_no_room_for() {
    let data = content(LEN);
    let (mesh, targets) = cluster(CAPACITY, &["a"]).await;
    let writer = composite(&mesh.nodes[0], &targets, &two_copies(), Vec::new());
    let store = composite(&mesh.nodes[1], &targets, &two_copies(), Vec::new());
    write(&writer, PATH, &data).await;
    learnt(&mesh.nodes, PATH).await;
    let entry = store.metadata(Path::new(PATH)).await.unwrap();
    assert_eq!(store.download(&entry).await.unwrap(), data);
    assert_eq!(mesh.nodes[1].stored_bytes(), 0);
}

/// One store has no room for the large files, which fit whole on the other
/// two, and takes its share of the small ones. It owes nothing of the large
/// ones, so it is never taken for stuck.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_store_too_small_for_some_files_still_gets_the_others() {
    const LARGE: u64 = 3;
    const SMALL: u64 = 12;
    let (mesh, mut targets) = cluster(CAPACITY, &["a", "b", "c"]).await;
    for target in &mut targets[2..] {
        target.capacity = None;
    }
    let composites: Vec<CompositeBackend> = mesh
        .nodes
        .iter()
        .map(|node| composite(node, &targets, &two_copies(), Vec::new()))
        .collect();
    let all: Vec<&CompositeBackend> = composites.iter().collect();
    let data = content(LARGE * LEN + SMALL * 1000);
    let (large, small) = data.split_at(usize::try_from(LARGE * LEN).unwrap());
    let mut last = String::new();
    for (index, body) in large.chunks(usize::try_from(LEN).unwrap()).enumerate() {
        write(all[0], &format!("large-{index}"), body).await;
    }
    for (index, body) in small.chunks(1000).enumerate() {
        last = format!("small-{index}");
        write(all[0], &last, body).await;
    }
    learnt(&mesh.nodes, &last).await;
    settle(&all).await;
    for _ in 0..IDLE_PASSES_BEFORE_PROMOTION + 3 {
        for report in pass(&all).await {
            assert_eq!(report.replication.stalled_targets, []);
            assert_eq!(report.replication.promoted_files, 0);
            assert_eq!(report.replication.split_files, 0);
            assert_eq!(report.replication.under_replicated_files, 0);
        }
    }
    let on_a = (0..SMALL)
        .filter(|i| mesh.nodes[1].holds_blocks(&format!("small-{i}")))
        .count();
    assert!(on_a > 0, "a holds none of the small files");
    for index in 0..LARGE {
        let path = format!("large-{index}");
        assert_eq!(mesh.nodes[1].held_blocks(&path).len(), 0);
        assert!(mesh.nodes[2].holds_blocks(&path) && mesh.nodes[3].holds_blocks(&path));
    }
}
