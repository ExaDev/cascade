#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A node reading a file it does not hold asks the peer that holds it before
//! the peers that do not, keeps a window of block requests in flight rather
//! than one, and when the peer serving it goes away mid-file takes the rest
//! from another holder, or fails without leaving the file looking complete.
//!
//! Work is counted, never timed: each test reads the reader's
//! [`BlockFetchStats`] (requests sent, empty answers, most in flight at once)
//! and the bytes each link carried.

mod p2p_harness;

use std::path::Path;
use std::time::Duration;

use cascade_backend_p2p::sync::{BlockFetchStats, fetch_window};
use cascade_engine::backend::Backend;
use cascade_engine::holdings::HoldState;
use p2p_harness::{Mesh, Node, Shape, assert_eventually};

const FILE: &str = "blocks.bin";

/// The block size a file this small is written with.
const BLOCK: u32 = 128 * 1024;

/// One-way delay on every link, so requests overlap on the wire only when
/// the reader sends them without waiting for each answer.
const LATENCY: Duration = Duration::from_millis(10);

/// `blocks` blocks of distinct content, so no two blocks share a hash and
/// each is fetched on its own.
fn body(blocks: usize) -> Vec<u8> {
    let len = blocks * BLOCK as usize;
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    (0..len)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 56) as u8
        })
        .collect()
}

fn stats(node: &Node) -> BlockFetchStats {
    node.backend.sync().block_fetch_stats()
}

async fn download(node: &Node) -> anyhow::Result<Vec<u8>> {
    let entry = node.backend.metadata(Path::new(FILE)).await?;
    node.backend.download(&entry).await
}

/// Of a reader's two peers, the one whose device id sorts last, which a
/// reader ordering peers by id alone would ask last.
fn last_sorting(mesh: &Mesh, a: usize, b: usize) -> (usize, usize) {
    if mesh.nodes[a].id() > mesh.nodes[b].id() {
        (a, b)
    } else {
        (b, a)
    }
}

/// A file held by one of the reader's two peers is read asking the
/// non-holder at most once (for the first block, before any peer has
/// answered), and with a full window of requests in flight, so the read
/// takes about `blocks / window` round trips instead of `blocks`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_holder_is_asked_first_with_a_window_in_flight() {
    let window = fetch_window(BLOCK);
    let blocks = 2 * window + 8;
    let mesh = Mesh::shaped(
        &["reader", "a", "b"],
        Shape {
            latency: LATENCY,
            ..Shape::default()
        },
    )
    .await;
    let (holder, other) = last_sorting(&mesh, 1, 2);
    let data = body(blocks);
    mesh.nodes[holder].put_bytes(FILE, &data).await;
    let (reader, other) = (&mesh.nodes[0], &mesh.nodes[other]);
    assert_eventually("the row to reach every node", || async {
        reader.has(FILE).await && other.has(FILE).await
    })
    .await;
    assert!(!other.holds_blocks(FILE), "the other peer must not hold it");
    assert!(!reader.holds_blocks(FILE), "the reader must not hold it");

    assert_eq!(download(reader).await.unwrap(), data);

    let fetched = stats(reader);
    let blocks = u64::try_from(blocks).unwrap();
    assert!(
        fetched.empty_answers <= 1,
        "only the first block may be asked of the peer without it: {fetched:?}",
    );
    assert_eq!(
        fetched.requests,
        blocks + fetched.empty_answers,
        "every block is asked of its holder once: {fetched:?}",
    );
    // With `window` requests in flight the read takes one round trip for the
    // first block and then about `blocks / window` more; one at a time it
    // takes `blocks`.
    let window = u64::try_from(window).unwrap();
    assert!(
        (window - 1..=window).contains(&fetched.peak_in_flight),
        "a full window of {window} requests must be in flight: {fetched:?}",
    );
}

/// Bytes a link has carried more than it had at `before`.
fn carried(mesh: &Mesh, a: usize, b: usize, before: u64) -> u64 {
    mesh.link_bytes(a, b) - before
}

/// Cut the reader's link to whichever of `holders` is serving the read once
/// it has carried a quarter of `size`, returning the one cut.
async fn cut_the_server_mid_file(mesh: &mut Mesh, holders: &[usize], size: u64) -> usize {
    let before: Vec<u64> = holders.iter().map(|&h| mesh.link_bytes(0, h)).collect();
    let mut server = None;
    assert_eventually("a quarter of the file to arrive", || {
        let mesh = &*mesh;
        let found = holders
            .iter()
            .zip(&before)
            .find(|&(&h, &b)| carried(mesh, 0, h, b) > size / 4)
            .map(|(&h, _)| h);
        server = found;
        async move { found.is_some() }
    })
    .await;
    let server = server.unwrap();
    assert!(
        carried(
            mesh,
            0,
            server,
            before[holders.iter().position(|&h| h == server).unwrap()]
        ) < size,
        "the server must be cut before it has sent the whole file",
    );
    mesh.kill(server).await;
    server
}

/// Links slow enough that cutting one mid-file lands mid-file.
const SLOW: Shape = Shape {
    rate: Some(4 * 1024 * 1024),
    latency: LATENCY,
};

/// When the holder serving a read goes away mid-file, the rest of the file
/// comes from the other holder and the read returns the whole file.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_holder_lost_mid_file_is_replaced_by_another_holder() {
    let blocks = 64;
    let mut mesh = Mesh::shaped(&["reader", "h1", "h2"], SLOW).await;
    let data = body(blocks);
    mesh.nodes[1].put_bytes(FILE, &data).await;
    assert_eventually("h2 to receive the row", || async {
        mesh.nodes[2].has(FILE).await
    })
    .await;
    assert_eq!(download(&mesh.nodes[2]).await.unwrap(), data);
    assert!(mesh.nodes[2].holds_blocks(FILE));
    assert_eventually("the reader to receive the row", || async {
        mesh.nodes[0].has(FILE).await
    })
    .await;

    let reader = mesh.nodes[0].backend.clone();
    let read = tokio::spawn(async move {
        let entry = reader.metadata(Path::new(FILE)).await?;
        reader.download(&entry).await
    });
    let size = u64::try_from(data.len()).unwrap();
    let cut = cut_the_server_mid_file(&mut mesh, &[1, 2], size).await;

    assert_eq!(
        read.await.unwrap().unwrap(),
        data,
        "the read must complete from the holder left after {cut} was cut",
    );
    assert!(mesh.nodes[0].holds_blocks(FILE));
    assert_eq!(
        stats(&mesh.nodes[0]).timed_out,
        0,
        "requests to the cut holder must fail when its session ends, not wait out the timeout",
    );
}

/// When the only holder goes away mid-file, the read fails and the reader
/// does not report the file as complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn losing_the_only_holder_mid_file_fails_the_read() {
    let blocks = 64;
    let mut mesh = Mesh::shaped(&["reader", "holder"], SLOW).await;
    let data = body(blocks);
    mesh.nodes[1].put_bytes(FILE, &data).await;
    assert_eventually("the reader to receive the row", || async {
        mesh.nodes[0].has(FILE).await
    })
    .await;

    let reader = mesh.nodes[0].backend.clone();
    let read = tokio::spawn(async move {
        let entry = reader.metadata(Path::new(FILE)).await?;
        reader.download(&entry).await
    });
    let size = u64::try_from(data.len()).unwrap();
    cut_the_server_mid_file(&mut mesh, &[1], size).await;

    let error = read.await.unwrap().unwrap_err();
    assert_eq!(
        stats(&mesh.nodes[0]).timed_out,
        0,
        "requests to the cut holder must fail when its session ends, not wait out the timeout",
    );
    assert!(
        format!("{error:#}").contains("is not held here"),
        "the error must say a block could not be fetched, got: {error:#}",
    );
    let reader = &mesh.nodes[0];
    assert!(!reader.holds_blocks(FILE));
    let holdings = reader
        .backend
        .block_holder()
        .unwrap()
        .holdings(Path::new(FILE))
        .await
        .unwrap();
    assert_ne!(holdings.state, HoldState::Complete, "{holdings:?}");
}

/// Two reads of one file at the same moment request each block once: the
/// second waits for the first's request instead of sending its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_reads_of_one_file_request_each_block_once() {
    let blocks = 32;
    let mesh = Mesh::shaped(
        &["reader", "holder"],
        Shape {
            latency: LATENCY,
            ..Shape::default()
        },
    )
    .await;
    let data = body(blocks);
    mesh.nodes[1].put_bytes(FILE, &data).await;
    let reader = &mesh.nodes[0];
    assert_eventually("the reader to receive the row", || async {
        reader.has(FILE).await
    })
    .await;

    let (first, second) = tokio::join!(download(reader), download(reader));
    assert_eq!(first.unwrap(), data);
    assert_eq!(second.unwrap(), data);
    let fetched = stats(reader);
    assert_eq!(
        fetched.requests,
        u64::try_from(blocks).unwrap(),
        "each block must be requested once across both reads: {fetched:?}",
    );
}
