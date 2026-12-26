#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A file spread over peers that each hold part of it: a node learns which
//! blocks each has and asks for them there, checks its room before it fetches
//! its own part, and keeps the loser of a conflict that fits on no one node.

mod p2p_harness;

use std::ops::Range;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cascade_backend_p2p::sync::fetch_window;
use cascade_engine::backend::Backend;
use cascade_engine::holdings::{Blocks, HolderRole};
use p2p_harness::{Mesh, Node, assert_eventually, link, trust_all};

const FILE: &str = "big.bin";

/// The block size a file this small is written with.
const BLOCK: usize = 128 * 1024;

/// `blocks` blocks, no two alike, nor any like those of another `seed`.
fn body(seed: u8, blocks: usize) -> Vec<u8> {
    (0..blocks)
        .flat_map(|block| {
            let mut data = vec![seed; BLOCK];
            data[0] = u8::try_from(block).unwrap();
            data
        })
        .collect()
}

async fn fetch(node: &Node, blocks: Range<u64>) -> anyhow::Result<u64> {
    let holder = node.backend.block_holder().unwrap();
    holder
        .prefetch(Path::new(FILE), Blocks::Ranges(&[blocks]))
        .await
}

async fn evict(node: &Node, blocks: Range<u64>) {
    let holder = node.backend.block_holder().unwrap();
    holder
        .evict(Path::new(FILE), Blocks::Ranges(&[blocks]))
        .await
        .unwrap();
}

fn limit(node: &Node, blocks: usize) {
    node.backend
        .block_holder()
        .unwrap()
        .hold_as(HolderRole::Store {
            capacity: Some((blocks * BLOCK) as u64),
        });
}

async fn learn(node: &Node) {
    assert_eventually("the row to arrive", || async { node.has(FILE).await }).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_block_is_asked_of_a_peer_that_has_it() {
    let mut mesh = Mesh::new(&["writer", "a", "b", "reader"]).await;
    let data = body(1, 8);
    mesh.nodes[0].put_bytes(FILE, &data).await;
    for node in &mesh.nodes {
        learn(node).await;
    }
    fetch(&mesh.nodes[1], 0..3).await.unwrap();
    fetch(&mesh.nodes[2], 3..8).await.unwrap();
    mesh.kill(0).await;
    let reader = &mesh.nodes[3];
    let holder = reader.backend.block_holder().unwrap();
    let mut said = Vec::new();
    for peer in &mesh.nodes[1..3] {
        let answer = holder
            .peer_holdings(&peer.id(), &[FILE.to_owned()])
            .await
            .unwrap();
        let [(path, map)] = &answer.maps[..] else {
            panic!("expected one map: {answer:?}")
        };
        assert_eq!(path, FILE);
        said.push((0..8).filter(|b| map.contains(*b)).collect::<Vec<u64>>());
    }
    assert_eq!(said, [vec![0, 1, 2], vec![3, 4, 5, 6, 7]]);

    let entry = reader.backend.metadata(Path::new(FILE)).await.unwrap();
    assert_eq!(reader.backend.download(&entry).await.unwrap(), data);
    let stats = reader.backend.sync().block_fetch_stats();
    assert_eq!((stats.requests, stats.empty_answers), (8, 0), "{stats:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_node_fetches_nothing_of_a_share_it_has_no_room_for() {
    let mesh = Mesh::new(&["writer", "small"]).await;
    let small = &mesh.nodes[1];
    limit(small, 2);
    mesh.nodes[0].put_bytes(FILE, &body(1, 4)).await;
    learn(small).await;
    let refused = fetch(small, 0..3).await.unwrap_err();
    assert!(
        format!("{refused:#}").contains("no room here"),
        "{refused:#}"
    );
    assert_eq!(small.stored_bytes(), 0);
    assert_eq!(fetch(small, 1..3).await.unwrap(), 2 * BLOCK as u64);
    assert_eq!(small.held_blocks(FILE), [1, 2]);
    assert!(fetch(small, 0..1).await.is_err(), "it is full");
}

/// Two nodes hold a version between them that neither has room for, and its
/// writer is gone, when a newer concurrent edit arrives. Its conflict copy is
/// written all the same, reads back whole, and neither node goes over its
/// capacity.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_losing_version_that_fits_on_no_node_keeps_its_conflict_copy() {
    let mut mesh = Mesh::new(&["writer", "a", "b"]).await;
    let lost = body(1, 4);
    mesh.nodes[0].put_bytes(FILE, &lost).await;
    let written = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for (index, blocks) in [(1, 0..2), (2, 2..4)] {
        let node = &mesh.nodes[index];
        limit(node, 2);
        learn(node).await;
        fetch(node, blocks).await.unwrap();
    }
    mesh.kill(0).await;
    // Modification times have one-second resolution, and the newer edit wins.
    assert_eventually("the clock to reach a later second", || async {
        tokio::time::sleep(Duration::from_millis(20)).await;
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            > written
    })
    .await;
    let other = Node::new("other");
    other.put_bytes(FILE, &body(2, 1)).await;
    let [_, a, b] = &mut mesh.nodes[..] else {
        unreachable!()
    };
    trust_all(&[&other, &*a, &*b]).await;
    let _links = (link(&other, a).await, link(&other, b).await);
    for node in [&*a, &*b] {
        assert_eventually("the conflict copy to be listed", || async {
            node.names().await.iter().any(|n| n.contains(".conflict-"))
        })
        .await;
        let name = node
            .names()
            .await
            .into_iter()
            .find(|n| n.contains(".conflict-"))
            .unwrap();
        let entry = node.backend.metadata(Path::new(&name)).await.unwrap();
        assert_eq!(node.backend.download(&entry).await.unwrap(), lost);
        assert!(node.stored_bytes() <= 2 * BLOCK as u64);
    }
    // The one that wrote its copy second has nothing left to wait for either.
    for node in [&*a, &*b] {
        assert_eventually("no copy to be waiting", || async {
            node.pending_copies() == 0
        })
        .await;
    }
}

/// A peer that said it has the whole file and then gives none of it is asked
/// for one window of blocks and not for each block of the file.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_holder_that_fails_is_not_asked_first_again() {
    let mesh = Mesh::new(&["liar", "honest", "reader"]).await;
    let [liar, honest, reader] = &mesh.nodes[..] else {
        unreachable!()
    };
    let window = fetch_window(u32::try_from(BLOCK).unwrap());
    let blocks = 3 * window;
    let len = blocks as u64;
    let data = body(1, blocks);
    honest.put_bytes(FILE, &data).await;
    for node in [liar, reader] {
        learn(node).await;
    }
    // Both have all but one block when they are asked, so both give a map.
    fetch(liar, 0..len - 1).await.unwrap();
    evict(honest, len - 1..len).await;
    let holder = reader.backend.block_holder().unwrap();
    for peer in [liar, honest] {
        let paths = [FILE.to_owned()];
        let answer = holder.peer_holdings(&peer.id(), &paths).await.unwrap();
        assert_eq!(answer.maps.len(), 1);
    }
    evict(liar, 0..len).await;
    holder.prefer_holders(vec![liar.id()]).await;
    fetch(reader, 0..len - 1).await.unwrap();
    let stats = reader.backend.sync().block_fetch_stats();
    assert!(
        (1..=window as u64).contains(&stats.empty_answers),
        "{stats:?}"
    );
}
