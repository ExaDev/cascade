#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Acceptance tests for replication through the composite backend over real
//! P2P nodes: copies reach `min_copies` and are repaired when a store goes
//! away, `must_hold` lands a full copy on a slow target while reads prefer a
//! fast one, a cold cache streams only the blocks it reads, and a cache never
//! evicts a copy the policy still needs. Every assertion counts bytes or
//! blocks, never elapsed time.

#[path = "../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::path::Path;
use std::sync::Arc;

use cascade_backend_composite::IDLE_PASSES_BEFORE_PROMOTION;
use cascade_backend_composite::{CompositeBackend, CompositeConfig, FixedPolicy, ResolvedScope};
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::backend::Backend;
use cascade_engine::holdings::{HoldState, MAX_LISTED_UNDER_REPLICATED};
use cascade_engine::replication::{ReplicationPolicy, Target};
use cascade_engine::types::FileId;
use p2p_harness::{Mesh, Node, assert_eventually, link, trust_all};
use sha2::{Digest, Sha256};

/// Content unique to file `index`, so content-addressed blocks never dedupe
/// across files and every copy counted is a real copy.
fn content(index: u64, len: usize) -> Vec<u8> {
    let mut state = index.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut out = Vec::with_capacity(len + 8);
    while out.len() < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.extend_from_slice(&state.to_le_bytes());
    }
    out.truncate(len);
    out
}

fn machine(
    name: &str,
    node: &Node,
    class: TargetClass,
    role: TargetRole,
    capacity: Option<u64>,
) -> Target {
    Target {
        name: name.into(),
        class,
        role,
        zone: None,
        capacity,
        device: Some(node.id()),
    }
}

fn policy(min_copies: u32, must_hold: &[&str]) -> Arc<FixedPolicy> {
    Arc::new(FixedPolicy(ResolvedScope {
        replication: ReplicationPolicy {
            min_copies,
            min_zones: 1,
            max_copies: None,
            must_hold: must_hold.iter().map(|s| (*s).to_owned()).collect(),
        },
        ..ResolvedScope::default()
    }))
}

fn composite(
    node: &Node,
    targets: &[Target],
    policy: Arc<FixedPolicy>,
    extra: Vec<(String, Arc<dyn Backend>)>,
) -> CompositeBackend {
    let mut children: Vec<(String, Arc<dyn Backend>)> = vec![("mesh".into(), node.backend.clone())];
    children.extend(extra);
    CompositeBackend::new(CompositeConfig {
        id: "all".into(),
        display_name: "All".into(),
        children,
        targets: targets.to_vec(),
        policy,
    })
    .unwrap()
}

fn name(index: u64) -> String {
    format!("f{index:03}")
}

async fn write_all(writer: &CompositeBackend, files: u64, len: usize) {
    for index in 0..files {
        writer
            .upload(
                Path::new(&name(index)),
                &content(index, len),
                &FileId("all:root".into()),
            )
            .await
            .unwrap();
    }
}

/// Run a placement pass on each composite until `done` holds.
async fn settle<F, Fut>(what: &str, composites: &[&CompositeBackend], done: F)
where
    F: Fn() -> Fut + Sync,
    Fut: std::future::Future<Output = bool> + Send,
{
    assert_eventually(what, || async {
        for c in composites {
            c.reconcile().await.unwrap();
        }
        done().await
    })
    .await;
}

/// The distinct targets holding every block of `path`, from the union of
/// `stores`' answers to the verification query (cascade issue 57): each node
/// reports its own blocks and the copies other machines confirmed to it, so a
/// copy two nodes report is counted once.
async fn complete_holders(stores: &[&CompositeBackend], path: &str) -> usize {
    let mut complete = std::collections::BTreeSet::new();
    for store in stores {
        if let Ok(holdings) = store.path_holdings(Path::new(path)).await {
            complete.extend(
                holdings
                    .holders
                    .into_iter()
                    .filter(|h| h.state == HoldState::Complete && !h.cache)
                    .map(|h| h.holder),
            );
        }
    }
    complete.len()
}

/// The three-store scenario with a writer that is only a cache: every file
/// gets `min_copies = 2` complete holders among the stores, each store holds
/// only its share, and once the writer and then one store are gone the other
/// two repair every file to two copies between them. Run with `files` files
/// of `len` bytes; the scaled CI form is [`scaled_three_store_scenario`].
async fn three_store_scenario(files: u64, len: usize, verify_every_read: bool) {
    let mut mesh = Mesh::new(&["writer", "a", "b", "c"]).await;
    let [writer_node, a, b, c] = &mesh.nodes[..] else {
        unreachable!()
    };
    let targets = vec![
        machine(
            "writer",
            writer_node,
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
        machine("a", a, TargetClass::Fast, TargetRole::Store, None),
        machine("b", b, TargetClass::Fast, TargetRole::Store, None),
        machine("c", c, TargetClass::Fast, TargetRole::Store, None),
    ];
    let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
    let stores: Vec<CompositeBackend> = [a, b, c]
        .iter()
        .map(|node| composite(node, &targets, policy(2, &[]), Vec::new()))
        .collect();
    let store_refs: Vec<&CompositeBackend> = stores.iter().collect();
    write_all(&writer, files, len).await;
    for (node, label) in [(a, "a"), (b, "b"), (c, "c")] {
        assert_eventually(&format!("{label} to learn every row"), || async {
            for i in 0..files {
                if !node.has(&name(i)).await {
                    return false;
                }
            }
            true
        })
        .await;
    }
    settle(
        "every file to have two complete store holders",
        &store_refs,
        || async {
            for i in 0..files {
                if complete_holders(&store_refs, &name(i)).await < 2 {
                    return false;
                }
            }
            true
        },
    )
    .await;
    let nodes = [a, b, c];
    let total_files = usize::try_from(files).unwrap();
    for (node, label) in nodes.iter().zip(["a", "b", "c"]) {
        let held = (0..files).filter(|i| node.holds_blocks(&name(*i))).count();
        // Two copies over three stores is two thirds of the files each; a
        // store holding every file means placement did not spread the load.
        assert!(
            held < total_files,
            "{label} holds {held} of {files} files: no spread"
        );
        assert!(
            held * 3 >= total_files,
            "{label} holds {held} of {files} files: under its share"
        );
    }
    for i in 0..files {
        let oracle = nodes.iter().filter(|n| n.holds_blocks(&name(i))).count();
        assert!(
            oracle >= 2,
            "{} has {oracle} complete store copies",
            name(i)
        );
    }
    if verify_every_read {
        for (node, label) in [(writer_node, "writer"), (a, "a"), (b, "b"), (c, "c")] {
            for i in 0..files {
                let entry = node.backend.metadata(Path::new(&name(i))).await.unwrap();
                let read = node.backend.download(&entry).await.unwrap();
                assert_eq!(
                    Sha256::digest(&read),
                    Sha256::digest(content(i, len)),
                    "{label} read {} back wrong",
                    name(i)
                );
            }
        }
    }

    mesh.kill(0).await;
    mesh.kill(3).await;
    let survivors = &store_refs[..2];
    let [_, a, b, _] = &mesh.nodes[..] else {
        unreachable!()
    };
    settle(
        "every file repaired to two copies on a and b",
        survivors,
        || async { (0..files).all(|i| a.holds_blocks(&name(i)) && b.holds_blocks(&name(i))) },
    )
    .await;
    for i in 0..files {
        assert_eq!(
            complete_holders(survivors, &name(i)).await,
            2,
            "{}",
            name(i)
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_copies_over_three_stores_and_repair_after_a_store_goes() {
    three_store_scenario(30, 300 * 1024, false).await;
}

/// The scaled CI form of the three-host acceptance scenario: 100 files of
/// 16 MiB, the same policy and checks, every file read back by SHA-256 on
/// every node. The full form (100 files of 1 GB on three hosts) runs on the
/// fleet.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
#[ignore = "runs in CI's composite-scale job, built with --release"]
async fn scaled_three_store_scenario() {
    three_store_scenario(100, 16 * 1024 * 1024, true).await;
}

/// `must_hold` puts a full copy on the slow target, and a cold reader then
/// takes the file from the fast holder and next to nothing from the slow one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn must_hold_lands_on_the_slow_target_and_reads_prefer_the_fast_one() {
    const LEN: usize = 4 * 1024 * 1024;
    let mut mesh = Mesh::new(&["writer", "x", "y", "reader"]).await;
    // Name the node whose device id sorts higher fast, so a fetch that
    // ignored the preference (peers are otherwise tried in id order) would go
    // to the slow one and fail this test.
    let (fast, slow) = if mesh.nodes[1].id() > mesh.nodes[2].id() {
        (1, 2)
    } else {
        (2, 1)
    };
    let targets = vec![
        machine(
            "writer",
            &mesh.nodes[0],
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
        machine(
            "fast",
            &mesh.nodes[fast],
            TargetClass::Fast,
            TargetRole::Store,
            None,
        ),
        machine(
            "slow",
            &mesh.nodes[slow],
            TargetClass::Slow,
            TargetRole::Store,
            None,
        ),
        machine(
            "reader",
            &mesh.nodes[3],
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
    ];
    let rule = || policy(2, &["slow"]);
    let writer = composite(&mesh.nodes[0], &targets, rule(), Vec::new());
    let fast_store = composite(&mesh.nodes[fast], &targets, rule(), Vec::new());
    let slow_store = composite(&mesh.nodes[slow], &targets, rule(), Vec::new());
    let reader = composite(&mesh.nodes[3], &targets, rule(), Vec::new());
    write_all(&writer, 1, LEN).await;
    let path = name(0);
    let (fast_node, slow_node) = (&mesh.nodes[fast], &mesh.nodes[slow]);
    settle(
        "both stores to hold the file",
        &[&fast_store, &slow_store],
        || async { fast_node.holds_blocks(&path) && slow_node.holds_blocks(&path) },
    )
    .await;
    mesh.kill(0).await;
    let entry = reader.metadata(Path::new(&path)).await.unwrap();
    let before_fast = mesh.link_bytes(3, fast);
    let before_slow = mesh.link_bytes(3, slow);
    let read = reader.download(&entry).await.unwrap();
    assert_eq!(read, content(0, LEN));
    let from_fast = mesh.link_bytes(3, fast) - before_fast;
    let from_slow = mesh.link_bytes(3, slow) - before_slow;
    assert!(
        from_fast >= LEN as u64,
        "fast link carried {from_fast} of {LEN} bytes"
    );
    assert!(
        from_slow * 64 < LEN as u64,
        "slow link carried {from_slow} bytes of a {LEN}-byte read"
    );
}

/// A cold cache streams only the blocks a read covers: bytes it stores and
/// bytes on its link stay within two blocks of the bytes read, and a
/// placement pass on a cache fetches nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cold_cache_streams_only_the_blocks_it_reads() {
    const LEN: usize = 16 * 1024 * 1024;
    const READ: u32 = 300 * 1024;
    let mesh = Mesh::new(&["store", "cache"]).await;
    let targets = vec![
        machine(
            "store",
            &mesh.nodes[0],
            TargetClass::Fast,
            TargetRole::Store,
            None,
        ),
        machine(
            "cache",
            &mesh.nodes[1],
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
    ];
    let store = composite(&mesh.nodes[0], &targets, policy(1, &[]), Vec::new());
    let cache = composite(&mesh.nodes[1], &targets, policy(1, &[]), Vec::new());
    write_all(&store, 1, LEN).await;
    let path = name(0);
    let cache_node = &mesh.nodes[1];
    assert_eventually("the cache to learn the row", || async {
        cache_node.has(&path).await
    })
    .await;
    cache.reconcile().await.unwrap();
    let idle = cache.path_holdings(Path::new(&path)).await.unwrap();
    assert_eq!(
        idle.holders[0].held_blocks, 0,
        "a placement pass on a cache fetched blocks"
    );
    let before = mesh.link_bytes(0, 1);
    let entry = cache.metadata(Path::new(&path)).await.unwrap();
    let read = cache
        .read_range(&entry, 5 * 1024 * 1024 + 7, READ)
        .await
        .unwrap();
    assert_eq!(read.len(), READ as usize);
    let block = u64::from(cascade_engine::p2p::block::block_size_for_file(LEN as u64));
    let holdings = cache.path_holdings(Path::new(&path)).await.unwrap();
    let stored = holdings.holders[0].held_blocks * block;
    let wire = mesh.link_bytes(0, 1) - before;
    let budget = u64::from(READ) + 2 * block;
    // Stored bytes over bytes read: at most (read + two blocks) / read.
    assert!(
        stored <= budget,
        "cache stored {stored} bytes for a {READ}-byte read, over the {budget}-byte budget"
    );
    assert!(
        wire <= budget + 64 * 1024,
        "link carried {wire} bytes for a {READ}-byte read"
    );
    assert_eq!(holdings.holders[0].state, HoldState::Streaming);
}

/// A cache over its capacity drops what another target confirmably holds and
/// keeps a file it holds the only readable blocks of.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cache_evicts_only_what_another_target_still_holds() {
    const LEN: usize = 512 * 1024;
    let mut mesh = Mesh::new(&["store", "cache"]).await;
    let vault_dir = tempfile::tempdir().unwrap();
    let vault: Arc<dyn Backend> = Arc::from(
        cascade_backend_local::create_backend(&toml::Value::Table(
            toml::toml! { root_path = (vault_dir.path().to_str().unwrap()) id = "vault" },
        ))
        .unwrap(),
    );
    let targets = vec![
        machine(
            "store",
            &mesh.nodes[0],
            TargetClass::Fast,
            TargetRole::Store,
            None,
        ),
        machine(
            "cache",
            &mesh.nodes[1],
            TargetClass::Fast,
            TargetRole::Cache,
            Some(1),
        ),
        Target {
            name: "vault".into(),
            class: TargetClass::Slow,
            role: TargetRole::Store,
            zone: None,
            capacity: None,
            device: None,
        },
    ];
    let store = composite(&mesh.nodes[0], &targets[..2], policy(1, &[]), Vec::new());
    let cache = composite(
        &mesh.nodes[1],
        &targets,
        policy(1, &["vault"]),
        vec![("vault".into(), vault.clone())],
    );
    write_all(&store, 4, LEN).await;
    let cache_node = &mesh.nodes[1];
    assert_eventually("the cache to learn every row", || async {
        cache_node.has(&name(3)).await
    })
    .await;
    // Read three files whole and one in part, then lose the store.
    for i in 0..3 {
        let entry = cache.metadata(Path::new(&name(i))).await.unwrap();
        cache.download(&entry).await.unwrap();
    }
    let partial = cache.metadata(Path::new(&name(3))).await.unwrap();
    cache.read_range(&partial, 0, 1024).await.unwrap();
    mesh.kill(0).await;
    let cache_node = &mesh.nodes[1];
    let report = cache.reconcile().await.unwrap();
    assert_eq!(report.uploaded_files, 3, "{report:?}");
    assert_eq!(report.evicted_files, 3, "{report:?}");
    for i in 0..3 {
        assert!(
            !cache_node.holds_blocks(&name(i)),
            "{} still cached",
            name(i)
        );
        let entry = vault.metadata(Path::new(&name(i))).await.unwrap();
        assert_eq!(vault.download(&entry).await.unwrap(), content(i, LEN));
    }
    let kept = cache.path_holdings(Path::new(&name(3))).await.unwrap();
    assert!(
        kept.holders[0].held_blocks > 0,
        "the only readable blocks of {} were evicted",
        name(3)
    );
    assert!(
        kept.degraded(),
        "{} has no complete copy left and must report degraded",
        name(3)
    );
}

/// One pass on each of `composites`, returning the last one's report.
async fn pass(composites: &[&CompositeBackend]) -> cascade_backend_composite::ReconcileReport {
    let mut last = None;
    for c in composites {
        last = Some(c.reconcile().await.unwrap());
    }
    last.unwrap()
}

/// The paths a report lists under `min_copies`, sorted.
fn short(report: &cascade_backend_composite::ReconcileReport) -> Vec<String> {
    let mut paths: Vec<String> = report
        .replication
        .under_replicated
        .iter()
        .map(|u| u.path.clone())
        .collect();
    paths.sort();
    paths
}

/// A cache writer and three stores at `min_copies = 2`, where store `b` is
/// connected and named but never runs a placement pass, so never fetches.
/// Its files stay under-replicated, never counted, until `b` has been idle
/// for the bound; then the next-ranked store is promoted, fetches them, and
/// every file reaches two verified copies.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_named_peer_that_never_fetches_is_reported_and_passed_over() {
    const FILES: u64 = 8;
    const LEN: usize = 256 * 1024;
    let mesh = Mesh::new(&["writer", "a", "b", "c"]).await;
    let [writer_node, a, b, c] = &mesh.nodes[..] else {
        unreachable!()
    };
    let targets = vec![
        machine(
            "writer",
            writer_node,
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
        machine("a", a, TargetClass::Fast, TargetRole::Store, None),
        machine("b", b, TargetClass::Fast, TargetRole::Store, None),
        machine("c", c, TargetClass::Fast, TargetRole::Store, None),
    ];
    let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
    let store_a = composite(a, &targets, policy(2, &[]), Vec::new());
    let store_c = composite(c, &targets, policy(2, &[]), Vec::new());
    write_all(&writer, FILES, LEN).await;
    for node in [a, b, c] {
        assert_eventually("every store to learn every row", || async {
            node.has(&name(FILES - 1)).await
        })
        .await;
    }
    // A watcher of the writer's replication is woken by each pass that publishes its status.
    let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let listener: Arc<cascade_engine::observers::Listener> = {
        let woken = Arc::clone(&woken);
        Arc::new(move || {
            woken.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })
    };
    assert!(writer.observe_replication(&listener));
    // b is named for the files it ranks top two for; a and c fetch theirs.
    let first = pass(&[&store_a, &store_c, &writer]).await;
    let owed_by_b: Vec<String> = first
        .replication
        .under_replicated
        .iter()
        .filter(|u| u.pending.iter().any(|p| p.holder == "b"))
        .map(|u| u.path.clone())
        .collect();
    assert!(!owed_by_b.is_empty(), "b is named for no file: {first:?}");
    assert_eq!(short(&first), owed_by_b, "only b's files may be short");
    for entry in &first.replication.under_replicated {
        assert_eq!(entry.verified.len(), 1, "{entry:?}");
        assert!(!entry.verified.contains(&"b".to_owned()), "{entry:?}");
    }
    // Until the bound, b's files stay listed and nothing is promoted.
    for _ in 1..IDLE_PASSES_BEFORE_PROMOTION {
        let report = pass(&[&store_a, &store_c, &writer]).await;
        assert_eq!(short(&report), owed_by_b, "{report:?}");
        assert_eq!(report.replication.promoted_files, 0, "{report:?}");
    }
    // Past it, b is reported stalled and the next store takes its share.
    let mut passes = 0;
    let report = loop {
        passes += 1;
        let report = pass(&[&store_a, &store_c, &writer]).await;
        if report.replication.under_replicated.is_empty() {
            break report;
        }
        assert!(passes <= 3, "still short after {passes} passes: {report:?}");
    };
    assert_eq!(
        report.replication.met_min_copies,
        usize::try_from(FILES).unwrap()
    );
    assert_eq!(
        report.replication.promoted_files,
        owed_by_b.len(),
        "{report:?}"
    );
    assert_eq!(
        writer.replication_status().as_ref(),
        Some(&report.replication)
    );
    // One pass of the writer in the first round, one in each idle round, and those of the last loop.
    assert_eq!(
        woken.load(std::sync::atomic::Ordering::SeqCst),
        usize::try_from(IDLE_PASSES_BEFORE_PROMOTION).unwrap() + passes
    );
    let stalled = &report.replication.stalled_targets;
    assert_eq!(stalled.len(), 1, "{stalled:?}");
    assert_eq!(stalled[0].target, "b");
    assert!(!stalled[0].cause.is_empty());
    for path in &owed_by_b {
        assert!(!b.holds_blocks(path), "b fetched {path}");
        assert!(
            a.holds_blocks(path) && c.holds_blocks(path),
            "{path} is not on both a and c"
        );
    }
}

/// A store holding some blocks of a file is not a copy: the file stays under
/// `min_copies` with that store pending at its block count.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_peer_with_part_of_a_file_is_not_counted() {
    const LEN: usize = 1024 * 1024;
    let mesh = Mesh::new(&["writer", "a", "b"]).await;
    let [writer_node, a, b] = &mesh.nodes[..] else {
        unreachable!()
    };
    let targets = vec![
        machine(
            "writer",
            writer_node,
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
        machine("a", a, TargetClass::Fast, TargetRole::Store, None),
        machine("b", b, TargetClass::Fast, TargetRole::Store, None),
    ];
    let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
    let store_a = composite(a, &targets, policy(2, &[]), Vec::new());
    let store_b = composite(b, &targets, policy(2, &[]), Vec::new());
    write_all(&writer, 1, LEN).await;
    let path = name(0);
    assert_eventually("b to learn the row", || async { b.has(&path).await }).await;
    // b reads one block's worth and never runs placement.
    let entry = store_b.metadata(Path::new(&path)).await.unwrap();
    store_b.read_range(&entry, 0, 1024).await.unwrap();
    let report = pass(&[&store_a, &writer]).await;
    let [entry] = &report.replication.under_replicated[..] else {
        panic!("expected one short file: {report:?}")
    };
    assert_eq!(entry.verified, ["a"]);
    let [pending] = &entry.pending[..] else {
        panic!("expected b pending: {entry:?}")
    };
    assert_eq!(pending.holder, "b");
    assert!(
        pending.held_blocks > 0 && pending.held_blocks < pending.total_blocks,
        "{pending:?}"
    );
    assert_ne!(pending.state, HoldState::Complete);
    let holdings = writer.path_holdings(Path::new(&path)).await.unwrap();
    assert_eq!(holdings.complete_holders(), 1, "{holdings:?}");
    assert!(holdings.degraded());
}

/// Copies a node verified still count after it restarts, answered from its
/// own record of them: with the holdings exchange turned off after the
/// restart (so no peer can be asked anything), every file still has two
/// verified copies.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn verified_copies_survive_a_restart() {
    const FILES: u64 = 4;
    const LEN: usize = 256 * 1024;
    let mut mesh = Mesh::new(&["writer", "a", "b"]).await;
    let targets = {
        let [writer_node, a, b] = &mesh.nodes[..] else {
            unreachable!()
        };
        vec![
            machine(
                "writer",
                writer_node,
                TargetClass::Fast,
                TargetRole::Cache,
                None,
            ),
            machine("a", a, TargetClass::Fast, TargetRole::Store, None),
            machine("b", b, TargetClass::Fast, TargetRole::Store, None),
        ]
    };
    {
        let [writer_node, a, b] = &mesh.nodes[..] else {
            unreachable!()
        };
        let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
        let store_a = composite(a, &targets, policy(2, &[]), Vec::new());
        let store_b = composite(b, &targets, policy(2, &[]), Vec::new());
        write_all(&writer, FILES, LEN).await;
        settle(
            "the writer to verify every copy",
            &[&store_a, &store_b, &writer],
            || async {
                writer
                    .reconcile()
                    .await
                    .unwrap()
                    .replication
                    .under_replicated
                    .is_empty()
            },
        )
        .await;
    }
    let (writer_node, rest) = mesh.nodes.split_first_mut().unwrap();
    writer_node.restart("writer").await;
    trust_all(&[&*writer_node, &rest[0], &rest[1]]).await;
    writer_node.backend.sync().set_advertise_holdings(false);
    for store in rest.iter_mut() {
        link(writer_node, store).await;
    }
    let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
    assert_eventually("the writer to reconnect to both stores", || async {
        writer_node.backend.sync().peer_ids().await.len() == 2
    })
    .await;
    let report = writer.reconcile().await.unwrap();
    assert!(report.replication.under_replicated.is_empty(), "{report:?}");
    assert_eq!(
        report.replication.met_min_copies,
        usize::try_from(FILES).unwrap()
    );
    for i in 0..FILES {
        let holdings = writer.path_holdings(Path::new(&name(i))).await.unwrap();
        assert_eq!(holdings.complete_holders(), 2, "{holdings:?}");
    }
}

/// A peer that predates the holdings exchange still syncs (it learns every
/// row and fetches its share), but its copies cannot be verified: it is
/// never counted, and is reported stalled with that cause.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_old_peer_syncs_but_is_never_counted() {
    const FILES: u64 = 3;
    const LEN: usize = 128 * 1024;
    let writer_node = Node::new("writer");
    let mut a = Node::new("a");
    let mut old = Node::new("old");
    old.backend.sync().set_advertise_holdings(false);
    trust_all(&[&writer_node, &a, &old]).await;
    link(&writer_node, &mut a).await;
    link(&writer_node, &mut old).await;
    link(&a, &mut old).await;
    let targets = vec![
        machine(
            "writer",
            &writer_node,
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
        machine("a", &a, TargetClass::Fast, TargetRole::Store, None),
        machine("old", &old, TargetClass::Fast, TargetRole::Store, None),
    ];
    let writer = composite(&writer_node, &targets, policy(2, &[]), Vec::new());
    let store_a = composite(&a, &targets, policy(2, &[]), Vec::new());
    let store_old = composite(&old, &targets, policy(2, &[]), Vec::new());
    write_all(&writer, FILES, LEN).await;
    settle(
        "the old peer and a to fetch every file",
        &[&store_a, &store_old],
        || async { (0..FILES).all(|i| a.holds_blocks(&name(i)) && old.holds_blocks(&name(i))) },
    )
    .await;
    let mut report = writer.reconcile().await.unwrap();
    for _ in 0..IDLE_PASSES_BEFORE_PROMOTION {
        report = writer.reconcile().await.unwrap();
    }
    assert_eq!(
        report.replication.under_replicated.len(),
        usize::try_from(FILES).unwrap()
    );
    for entry in &report.replication.under_replicated {
        assert_eq!(entry.verified, ["a"], "{entry:?}");
        let [pending] = &entry.pending[..] else {
            panic!("expected old pending: {entry:?}")
        };
        assert_eq!(pending.holder, "old");
        assert!(
            pending
                .error
                .as_deref()
                .is_some_and(|e| e.contains("predates")),
            "{pending:?}"
        );
    }
    let stalled = &report.replication.stalled_targets;
    assert_eq!(stalled.len(), 1, "{stalled:?}");
    assert_eq!(stalled[0].target, "old");
}

/// A cache keeps its blocks while the store placement names has not
/// confirmed its copy, and drops them once it has: eviction counts the same
/// verified copies as the report.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cache_keeps_what_no_store_has_confirmed() {
    const FILES: u64 = 2;
    const LEN: usize = 256 * 1024;
    let mesh = Mesh::new(&["cache", "store"]).await;
    let [cache_node, store_node] = &mesh.nodes[..] else {
        unreachable!()
    };
    let targets = vec![
        machine(
            "cache",
            cache_node,
            TargetClass::Fast,
            TargetRole::Cache,
            Some(1),
        ),
        machine(
            "store",
            store_node,
            TargetClass::Fast,
            TargetRole::Store,
            None,
        ),
    ];
    let cache = composite(cache_node, &targets, policy(1, &[]), Vec::new());
    let store = composite(store_node, &targets, policy(1, &[]), Vec::new());
    write_all(&cache, FILES, LEN).await;
    assert_eventually("the store to learn every row", || async {
        store_node.has(&name(FILES - 1)).await
    })
    .await;
    // The store is connected and named but has fetched nothing.
    let report = cache.reconcile().await.unwrap();
    assert_eq!(report.evicted_files, 0, "{report:?}");
    assert_eq!(
        report.replication.under_replicated.len(),
        usize::try_from(FILES).unwrap()
    );
    for i in 0..FILES {
        assert!(cache_node.holds_blocks(&name(i)), "{} evicted", name(i));
    }
    store.reconcile().await.unwrap();
    let report = cache.reconcile().await.unwrap();
    assert!(report.replication.under_replicated.is_empty(), "{report:?}");
    assert_eq!(
        report.evicted_files,
        usize::try_from(FILES).unwrap(),
        "{report:?}"
    );
}

/// The status a pass publishes names the weight each store target was shared
/// copies by, measured on its own machine: a cache is never weighed, and
/// every store has some free space.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_reports_the_weight_it_shared_copies_by() {
    let mesh = Mesh::new(&["writer", "a", "b"]).await;
    let [writer_node, a, b] = &mesh.nodes[..] else {
        unreachable!()
    };
    let targets = vec![
        machine(
            "writer",
            writer_node,
            TargetClass::Fast,
            TargetRole::Cache,
            None,
        ),
        machine("a", a, TargetClass::Fast, TargetRole::Store, None),
        machine("b", b, TargetClass::Fast, TargetRole::Store, None),
    ];
    let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
    write_all(&writer, 1, 4096).await;
    let report = writer.reconcile().await.unwrap();
    let weighed: Vec<&str> = report
        .replication
        .budgets
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(weighed, ["a", "b"], "{report:?}");
    assert!(
        report.replication.budgets.values().all(|w| *w > 0),
        "{report:?}"
    );
}

/// The status counts every short file but lists a bounded number of them, so
/// what a folder keeps in memory for it does not grow with its files.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_status_lists_a_bounded_number_of_short_files() {
    let files = u64::try_from(MAX_LISTED_UNDER_REPLICATED).unwrap() + 1;
    let mesh = Mesh::new(&["writer"]).await;
    let [writer_node] = &mesh.nodes[..] else {
        unreachable!()
    };
    // One store and two copies wanted: no file can ever meet the policy.
    let targets = vec![machine(
        "writer",
        writer_node,
        TargetClass::Fast,
        TargetRole::Store,
        None,
    )];
    let writer = composite(writer_node, &targets, policy(2, &[]), Vec::new());
    write_all(&writer, files, 1).await;
    let status = writer.reconcile().await.unwrap().replication;
    assert_eq!(status.under_replicated_files, status.files);
    assert_eq!(
        status.under_replicated_files,
        MAX_LISTED_UNDER_REPLICATED + 1
    );
    assert_eq!(status.under_replicated.len(), MAX_LISTED_UNDER_REPLICATED);
}
