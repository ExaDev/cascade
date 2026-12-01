#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Multi-engine integration tests for the P2P backend.
//!
//! These tests exercise the public [`Backend`] surface against two or
//! three [`P2pBackend`] instances communicating over loopback TCP +
//! mutual TLS — exactly the wire path the daemon uses, just without
//! Docker. The Docker compose tests in `test/e2e/p2p/` cover the same
//! scenarios against multiple real OS network stacks.
//!
//! Every wait polls for the state it needs, bounded by the harness
//! deadline. `connect_to` returning proves only the dialler's side of the
//! handshake: the listener finishes its side, records the peer and
//! registers the session in a task of its own, so a fixed sleep after a
//! dial is a guess at how long that takes, not a wait for it.

mod p2p_harness;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use cascade_backend_p2p::sync::Peer;
use cascade_backend_p2p::{P2pBackend, P2pBackendConfig};
use cascade_engine::backend::Backend;
use cascade_engine::types::FileId;
use p2p_harness::assert_eventually;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// One backend instance with its own tempdir, ready to be used in a
/// multi-peer scenario.
struct Node {
    _dir: TempDir,
    backend: Arc<P2pBackend>,
}

impl Node {
    fn new(name: &str, folder_id: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let cfg = P2pBackendConfig {
            instance_id: format!("p2p-{name}"),
            folder_id: folder_id.to_string(),
            display_name: name.to_string(),
            index_path: dir.path().join("index.db"),
            block_store_root: dir.path().join("blocks"),
            identity_dir: dir.path().join("identity"),
            ..Default::default()
        };
        let backend = Arc::new(P2pBackend::open(cfg).unwrap());
        Self { _dir: dir, backend }
    }

    fn device_id(&self) -> String {
        self.backend.sync().device_id().to_string()
    }
}

/// Trust both ways between two nodes.
async fn mutual_trust(a: &Node, b: &Node) {
    a.backend.sync().trust(b.device_id()).await;
    b.backend.sync().trust(a.device_id()).await;
}

/// Wait until `dialler` and `listener` both hold a live session with each
/// other. The listener registers its session only after it has finished
/// its side of the handshake and recorded the dialler in its peer book,
/// so once this returns both peer books hold the other side too.
async fn wait_linked(dialler: &Node, listener: &Node) {
    assert_eventually("both sides to register the session", || async {
        dialler.backend.sync().has_peer(&listener.device_id()).await
            && listener.backend.sync().has_peer(&dialler.device_id()).await
    })
    .await;
}

/// Start a listener on `server`, connect `client` to it and wait until
/// both sides hold the session. The returned `Sender` must be held by
/// the caller for the lifetime of the test so the listener task doesn't
/// observe its watch as cancelled when the helper returns.
async fn connect_via_listener(server: &Node, client: &Node) -> tokio::sync::watch::Sender<bool> {
    let (cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let (addr, _) = server
        .backend
        .sync()
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();
    client
        .backend
        .sync()
        .connect_to(Peer {
            device_id: server.device_id(),
            address: addr,
        })
        .await
        .unwrap();
    wait_linked(client, server).await;
    cancel_tx
}

/// Wait until the given index has a live entry for `name` and return its
/// size, panicking once the harness deadline passes.
async fn wait_for_file(node: &Node, name: &str) -> u64 {
    assert_eventually(&format!("an index entry for {name}"), || async {
        node.backend.metadata(Path::new(name)).await.is_ok()
    })
    .await;
    node.backend
        .metadata(Path::new(name))
        .await
        .unwrap()
        .size
        .unwrap_or(0)
}

/// How long [`lagging_accept_proxy`] holds the dialler's bytes after its
/// first write. Longer than any fixed settle sleep a test might be
/// tempted to use, and far inside the harness deadline.
const ACCEPT_LAG: Duration = Duration::from_secs(1);

/// Listen on a fresh loopback port and forward one connection to
/// `target`, passing the dialler's first write (its TLS `ClientHello`)
/// straight through and holding every later dialler-to-listener byte for
/// [`ACCEPT_LAG`].
///
/// This forces the ordering a loaded machine produces at random: the
/// dialler's TLS 1.3 handshake completes once it has written its final
/// flight, so its `connect_to` returns while the listener has not yet
/// read that flight, recorded the peer or registered the session.
async fn lagging_accept_proxy(target: SocketAddr) -> SocketAddr {
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let (inbound, _) = socket.accept().await.unwrap();
        let outbound = TcpStream::connect(target).await.unwrap();
        let (mut from_dialler, mut to_dialler) = inbound.into_split();
        let (mut from_listener, mut to_listener) = outbound.into_split();
        tokio::spawn(async move {
            let _ = tokio::io::copy(&mut from_listener, &mut to_dialler).await;
        });
        let mut first = vec![0u8; 64 * 1024];
        let n = from_dialler.read(&mut first).await.unwrap();
        to_listener.write_all(&first[..n]).await.unwrap();
        tokio::time::sleep(ACCEPT_LAG).await;
        let _ = tokio::io::copy(&mut from_dialler, &mut to_listener).await;
    });
    addr
}

/// Three-peer star: A is the hub, B and C connect to it. An upload on
/// A should appear in both B and C's indexes via `IndexUpdate`.
#[tokio::test]
async fn three_peer_index_propagation() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    let c = Node::new("c", "shared");

    mutual_trust(&a, &b).await;
    mutual_trust(&a, &c).await;

    // A listens; B and C dial in.
    let (_cancel_tx_a, cancel_rx_a) = tokio::sync::watch::channel(false);
    let (addr_a, _task) = a
        .backend
        .sync()
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_a)
        .await
        .unwrap();
    b.backend
        .sync()
        .connect_to(Peer {
            device_id: a.device_id(),
            address: addr_a,
        })
        .await
        .unwrap();
    c.backend
        .sync()
        .connect_to(Peer {
            device_id: a.device_id(),
            address: addr_a,
        })
        .await
        .unwrap();

    wait_linked(&b, &a).await;
    wait_linked(&c, &a).await;

    // Upload on A.
    let payload = b"three-peer test".repeat(20);
    a.backend
        .upload(
            Path::new("hub.txt"),
            &payload,
            &FileId(format!("{}:root", a.backend.id())),
        )
        .await
        .unwrap();

    // Both B and C should observe it via the IndexUpdate broadcast.
    assert_eq!(wait_for_file(&b, "hub.txt").await, payload.len() as u64);
    assert_eq!(wait_for_file(&c, "hub.txt").await, payload.len() as u64);

    // Both B and C should be able to download by pulling blocks from A.
    let entry_b = b.backend.metadata(Path::new("hub.txt")).await.unwrap();
    let out_b = b.backend.download(&entry_b).await.unwrap();
    assert_eq!(out_b, payload);

    let entry_c = c.backend.metadata(Path::new("hub.txt")).await.unwrap();
    let out_c = c.backend.download(&entry_c).await.unwrap();
    assert_eq!(out_c, payload);
}

/// Two peers upload the same path. The later upload (wall-clock
/// `modified`) wins on both sides.
#[tokio::test]
async fn last_write_wins_conflict() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    mutual_trust(&a, &b).await;
    let _cancel = connect_via_listener(&a, &b).await;

    // A uploads first.
    let early = b"early".to_vec();
    a.backend
        .upload(
            Path::new("doc.txt"),
            &early,
            &FileId(format!("{}:root", a.backend.id())),
        )
        .await
        .unwrap();

    // Make sure B sees A's version (so we know B's later upload is
    // unambiguously newer in wall-clock order).
    wait_for_file(&b, "doc.txt").await;

    // Bump wall clock at least one second so the LWW comparison is
    // unambiguous — Index stores `modified` as Unix seconds.
    tokio::time::sleep(Duration::from_millis(1100)).await;

    let late = b"late and longer".to_vec();
    b.backend
        .upload(
            Path::new("doc.txt"),
            &late,
            &FileId(format!("{}:root", b.backend.id())),
        )
        .await
        .unwrap();

    // Both ends should converge on the later content.
    assert_eventually("A to take B's later upload", || async {
        a.backend.metadata(Path::new("doc.txt")).await.unwrap().size == Some(late.len() as u64)
    })
    .await;
    let on_a = a.backend.metadata(Path::new("doc.txt")).await.unwrap();
    assert_eq!(on_a.size, Some(late.len() as u64));
    let on_b = b.backend.metadata(Path::new("doc.txt")).await.unwrap();
    assert_eq!(on_b.size, Some(late.len() as u64));
}

/// A delete on one device propagates to peers via a tombstone row in
/// an `IndexUpdate` frame. After the delete, B should see the file
/// disappear from both `metadata` and `list_children`.
#[tokio::test]
async fn deletes_propagate_to_peers() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    mutual_trust(&a, &b).await;
    let _cancel = connect_via_listener(&a, &b).await;

    let payload = b"to be deleted".to_vec();
    let entry = a
        .backend
        .upload(
            Path::new("ephemeral.txt"),
            &payload,
            &FileId(format!("{}:root", a.backend.id())),
        )
        .await
        .unwrap();
    wait_for_file(&b, "ephemeral.txt").await;

    // Bump the wall clock so the tombstone's `modified` is strictly
    // newer than the upload row's `modified` (both measured in Unix
    // seconds), making the LWW comparison on B unambiguous.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    a.backend.delete(&entry).await.unwrap();

    // A's local listing should hide it.
    let kids_a = a.backend.list_children("root").await.unwrap();
    assert!(!kids_a.iter().any(|e| e.name == "ephemeral.txt"));

    // B should observe the tombstone — metadata reports not found and
    // the file no longer appears in root.
    assert_eventually("B to observe the tombstone for ephemeral.txt", || async {
        let metadata = b.backend.metadata(Path::new("ephemeral.txt")).await;
        let kids = b.backend.list_children("root").await.unwrap();
        metadata.is_err() && !kids.iter().any(|e| e.name == "ephemeral.txt")
    })
    .await;
}

/// Two nodes that have never communicated each upload a different
/// payload to the same path while disconnected. When they finally
/// connect, version-vector dominance must not panic and both sides
/// must end up holding a non-empty payload: naive LWW on `modified`
/// could otherwise drop one side's row entirely if the timestamps
/// collided. Convergence on one payload is covered by
/// `tests/conflict_convergence.rs`.
#[tokio::test]
async fn version_vectors_resolve_concurrent_upload() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    mutual_trust(&a, &b).await;

    // Disconnected uploads — each node bumps its own short_id only.
    let payload_a = b"alpha payload".repeat(8);
    let payload_b = b"beta payload longer than alpha".repeat(4);
    a.backend
        .upload(
            Path::new("doc.txt"),
            &payload_a,
            &FileId(format!("{}:root", a.backend.id())),
        )
        .await
        .unwrap();
    b.backend
        .upload(
            Path::new("doc.txt"),
            &payload_b,
            &FileId(format!("{}:root", b.backend.id())),
        )
        .await
        .unwrap();

    // Connect after both writes happened — this is the concurrent edit.
    let _cancel = connect_via_listener(&a, &b).await;

    // The payloads differ in length, so equal sizes on both sides prove
    // Index frames have flowed and been merged; before that each side
    // holds only its own upload.
    assert_eventually("A and B to agree on doc.txt", || async {
        let on_a = a.backend.metadata(Path::new("doc.txt")).await.unwrap();
        let on_b = b.backend.metadata(Path::new("doc.txt")).await.unwrap();
        on_a.size == on_b.size
    })
    .await;

    // Each side must still hold a non-empty doc.txt — version-vector
    // dominance must not erase a row that has no causal predecessor on
    // the other side.
    let on_a = a.backend.metadata(Path::new("doc.txt")).await.unwrap();
    let on_b = b.backend.metadata(Path::new("doc.txt")).await.unwrap();
    let size_a = on_a.size.unwrap_or(0);
    let size_b = on_b.size.unwrap_or(0);
    assert!(
        size_a == payload_a.len() as u64 || size_a == payload_b.len() as u64,
        "A's size {size_a} matches neither payload",
    );
    assert!(
        size_b == payload_a.len() as u64 || size_b == payload_b.len() as u64,
        "B's size {size_b} matches neither payload",
    );
}

/// Two nodes that have never communicated each upload a different
/// payload to the same path while disconnected. When they finally
/// connect, the loser's content must be preserved at a sibling
/// `*.conflict-*.txt` path on the side that overwrites — the original
/// path holds one payload, and a conflict-copy row holds the other.
#[tokio::test]
async fn concurrent_edit_preserves_loser_as_conflict_copy() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    mutual_trust(&a, &b).await;

    // Disconnected uploads — each node bumps its own short_id only.
    let payload_a = b"alpha payload".repeat(8);
    let payload_b = b"beta payload longer than alpha".repeat(4);
    a.backend
        .upload(
            Path::new("doc.txt"),
            &payload_a,
            &FileId(format!("{}:root", a.backend.id())),
        )
        .await
        .unwrap();
    b.backend
        .upload(
            Path::new("doc.txt"),
            &payload_b,
            &FileId(format!("{}:root", b.backend.id())),
        )
        .await
        .unwrap();

    // Connect after both writes happened — this is the concurrent edit.
    let _cancel = connect_via_listener(&a, &b).await;

    // Wait for both sides to exchange Index frames and persist the
    // conflict copy.
    assert_eventually("A to persist a conflict copy for doc.txt", || async {
        conflict_copy_size(&a).await.is_some()
    })
    .await;
    assert_eventually("B to persist a conflict copy for doc.txt", || async {
        conflict_copy_size(&b).await.is_some()
    })
    .await;
    let conflict_size_a = conflict_copy_size(&a).await.unwrap();
    let conflict_size_b = conflict_copy_size(&b).await.unwrap();

    // The loser's holder snapshots it as a conflict copy and broadcasts
    // the copy, so both sides end up holding a copy whose size matches
    // one of the two payloads.
    let payload_sizes = [payload_a.len() as u64, payload_b.len() as u64];
    assert!(
        payload_sizes.contains(&conflict_size_a),
        "A's conflict copy size {conflict_size_a} matches neither payload",
    );
    assert!(
        payload_sizes.contains(&conflict_size_b),
        "B's conflict copy size {conflict_size_b} matches neither payload",
    );

    // Original path must still hold a valid payload on both sides.
    let on_a = a.backend.metadata(Path::new("doc.txt")).await.unwrap();
    let on_b = b.backend.metadata(Path::new("doc.txt")).await.unwrap();
    assert!(payload_sizes.contains(&on_a.size.unwrap_or(0)));
    assert!(payload_sizes.contains(&on_b.size.unwrap_or(0)));
}

/// The size of the first `doc.conflict-*.txt` copy at the root of `node`,
/// or `None` while no conflict copy exists.
async fn conflict_copy_size(node: &Node) -> Option<u64> {
    node.backend
        .list_children("root")
        .await
        .unwrap()
        .iter()
        .find(|e| {
            e.name.starts_with("doc.conflict-")
                && Path::new(&e.name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
        })
        .map(|e| e.size.unwrap_or(0))
}

/// Concurrent downloads on a single peer connection must not serialise
/// behind each other. B uploads three files to A, then on a separate
/// node C fires three `download` calls in parallel. All three complete
/// with the right content, well inside the worst-case-serial bound.
#[tokio::test]
async fn concurrent_downloads_do_not_serialise() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    mutual_trust(&a, &b).await;
    let _cancel = connect_via_listener(&a, &b).await;

    // Three distinct payloads, each larger than the smallest block
    // size so the download path actually exercises the block-fetch
    // round trip.
    let p1 = vec![0x11u8; 200 * 1024];
    let p2 = vec![0x22u8; 200 * 1024];
    let p3 = vec![0x33u8; 200 * 1024];

    for (name, payload) in [("one.bin", &p1), ("two.bin", &p2), ("three.bin", &p3)] {
        a.backend
            .upload(
                Path::new(name),
                payload,
                &FileId(format!("{}:root", a.backend.id())),
            )
            .await
            .unwrap();
    }

    // Wait until B has seen all three entries.
    assert_eq!(wait_for_file(&b, "one.bin").await, p1.len() as u64);
    assert_eq!(wait_for_file(&b, "two.bin").await, p2.len() as u64);
    assert_eq!(wait_for_file(&b, "three.bin").await, p3.len() as u64);

    // Fire three downloads concurrently. With per-request correlation
    // they overlap on the wire; without it they queue strictly. We
    // assert correctness here, not wall-clock — a generous timeout
    // catches the pathological serialised case.
    let entry_1 = b.backend.metadata(Path::new("one.bin")).await.unwrap();
    let entry_2 = b.backend.metadata(Path::new("two.bin")).await.unwrap();
    let entry_3 = b.backend.metadata(Path::new("three.bin")).await.unwrap();

    let b_1 = b.backend.clone();
    let b_2 = b.backend.clone();
    let b_3 = b.backend.clone();

    let job = async move {
        let f1 = tokio::spawn(async move { b_1.download(&entry_1).await.unwrap() });
        let f2 = tokio::spawn(async move { b_2.download(&entry_2).await.unwrap() });
        let f3 = tokio::spawn(async move { b_3.download(&entry_3).await.unwrap() });
        (f1.await.unwrap(), f2.await.unwrap(), f3.await.unwrap())
    };

    let (out1, out2, out3) = tokio::time::timeout(Duration::from_secs(5), job)
        .await
        .expect("three concurrent downloads should finish well under 5s");
    assert_eq!(out1, p1);
    assert_eq!(out2, p2);
    assert_eq!(out3, p3);
}

/// WAN gossip introduces peers transitively through a shared
/// intermediary. Three nodes in a chain: A trusts B, B trusts C; A
/// and C have no direct trust relationship and never connect. After
/// B broadcasts a gossip frame, A's peer book should contain an
/// entry for C — proving the gossip path works end-to-end at the
/// wire level.
///
/// The test triggers the broadcast manually via `broadcast_gossip()`
/// instead of waiting for the 60s timer in the spawned loop. That one
/// frame reaches only peers whose session B has already registered, so
/// the test waits for both sessions on both sides first. C dials through
/// [`lagging_accept_proxy`], so every run has C's `connect_to` return well
/// before B has accepted C: the ordering that made a fixed settle sleep
/// fail on loaded runners.
#[tokio::test]
async fn wan_gossip_introduces_peers_transitively() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    let c = Node::new("c", "shared");

    // A↔B and B↔C trust each other, but A and C do NOT — without
    // gossip A would never learn about C.
    mutual_trust(&a, &b).await;
    mutual_trust(&b, &c).await;

    // B listens; A and C dial in. B becomes the shared introducer.
    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = b
        .backend
        .sync()
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    a.backend
        .sync()
        .connect_to(Peer {
            device_id: b.device_id(),
            address: addr_b,
        })
        .await
        .unwrap();
    c.backend
        .sync()
        .connect_to(Peer {
            device_id: b.device_id(),
            address: lagging_accept_proxy(addr_b).await,
        })
        .await
        .unwrap();

    // B records a dialler in its peer book before it registers the
    // session, so once B holds both sessions it knows both peers.
    wait_linked(&a, &b).await;
    wait_linked(&c, &b).await;

    // Sanity: B knows about both A and C.
    {
        let book_b = b.backend.sync().peer_book().read().await;
        assert!(
            book_b.get(&a.device_id()).is_some(),
            "B should know A before gossip",
        );
        assert!(
            book_b.get(&c.device_id()).is_some(),
            "B should know C before gossip",
        );
    }

    // Trigger the gossip broadcast directly instead of waiting for
    // the 60s periodic loop in `P2pBackend::open`.
    b.backend.sync().broadcast_gossip().await;

    // A should learn about C transitively.
    assert_eventually("A's peer book to contain C after B's gossip", || async {
        a.backend
            .sync()
            .peer_book()
            .read()
            .await
            .get(&c.device_id())
            .is_some()
    })
    .await;
}

/// Block-fetch fallback: A has a block, B does not. B's `download`
/// must satisfy the read by pulling the block from A.
#[tokio::test]
async fn download_pulls_missing_blocks_from_peer() {
    let a = Node::new("a", "shared");
    let b = Node::new("b", "shared");
    mutual_trust(&a, &b).await;
    let _cancel = connect_via_listener(&a, &b).await;

    let payload = vec![0xCDu8; 200 * 1024]; // > one 128KB block
    a.backend
        .upload(
            Path::new("big.bin"),
            &payload,
            &FileId(format!("{}:root", a.backend.id())),
        )
        .await
        .unwrap();

    // Wait for B to learn about the file via IndexUpdate.
    assert_eq!(wait_for_file(&b, "big.bin").await, payload.len() as u64);

    // B has the index entry but no blocks. Download must pull them
    // from A.
    let entry = b.backend.metadata(Path::new("big.bin")).await.unwrap();
    let out = b.backend.download(&entry).await.unwrap();
    assert_eq!(out, payload);
}
