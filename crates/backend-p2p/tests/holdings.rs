#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Block-level completion status (cascade issue 57) of the P2P backend: a
//! merged row is streaming until prefetched, prefetch fetches exactly the
//! missing blocks, and eviction never drops a block another file still uses.

mod p2p_harness;

use std::path::Path;

use cascade_engine::backend::Backend;
use cascade_engine::holdings::{Blocks, HoldState};
use p2p_harness::{Node, assert_eventually, link, trust_all};

/// Three blocks of the size-adaptive 128 KiB, the last one short.
const LEN: usize = 300 * 1024;

fn body(seed: u8) -> String {
    (0..LEN)
        .map(|i| char::from(b'a' + u8::try_from((i + usize::from(seed)) % 26).unwrap()))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_merged_row_streams_until_prefetched_and_then_is_complete() {
    let writer = Node::new("writer");
    let mut reader = Node::new("reader");
    trust_all(&[&writer, &reader]).await;
    let _link = link(&writer, &mut reader).await;
    writer.put("big.bin", &body(0)).await;
    assert_eventually("the reader to learn the row", || async {
        reader.has("big.bin").await
    })
    .await;

    let own = writer.backend.block_holder().unwrap();
    let mine = own.holdings(Path::new("big.bin")).await.unwrap();
    assert_eq!(
        (mine.state, mine.total_blocks, mine.held_blocks),
        (HoldState::Complete, 3, 3)
    );
    assert_eq!(mine.holder, writer.id());

    let holder = reader.backend.block_holder().unwrap();
    let cold = holder.holdings(Path::new("big.bin")).await.unwrap();
    assert_eq!(cold.state, HoldState::Streaming);
    assert_eq!(cold.missing_blocks, [0, 1, 2]);
    assert_eq!(cold.version, mine.version, "both describe the same version");

    let fetched = holder
        .prefetch(Path::new("big.bin"), Blocks::All)
        .await
        .unwrap();
    assert_eq!(
        fetched, LEN as u64,
        "prefetch fetches exactly the missing blocks"
    );
    let warm = holder.holdings(Path::new("big.bin")).await.unwrap();
    assert_eq!((warm.state, warm.held_blocks), (HoldState::Complete, 3));
    assert!(reader.holds_blocks("big.bin"));
    assert_eq!(
        holder
            .prefetch(Path::new("big.bin"), Blocks::All)
            .await
            .unwrap(),
        0,
        "nothing left to fetch"
    );

    let holdings = reader
        .backend
        .path_holdings(Path::new("big.bin"))
        .await
        .unwrap();
    assert_eq!(holdings.complete_holders(), 1);
    assert_eq!(holdings.required_copies, None);
}

#[tokio::test]
async fn eviction_keeps_blocks_another_file_shares() {
    let node = Node::new("solo");
    node.put("one.bin", &body(1)).await;
    node.put("copy.bin", &body(1)).await;
    node.put("other.bin", &body(2)).await;
    let holder = node.backend.block_holder().unwrap();
    assert_eq!(
        holder
            .evict(Path::new("one.bin"), Blocks::All)
            .await
            .unwrap(),
        0,
        "every block is shared with copy.bin"
    );
    assert!(node.holds_blocks("copy.bin"));
    assert_eq!(
        holder
            .evict(Path::new("other.bin"), Blocks::All)
            .await
            .unwrap(),
        LEN as u64
    );
    assert!(!node.holds_blocks("other.bin"));
    let evicted = holder.holdings(Path::new("other.bin")).await.unwrap();
    assert_eq!(
        (evicted.state, evicted.held_blocks),
        (HoldState::Streaming, 0)
    );
    assert!(
        node.has("other.bin").await,
        "the row stays, so the file still streams"
    );
}

#[tokio::test]
async fn holdings_of_an_unknown_or_deleted_path_is_an_error() {
    let node = Node::new("solo");
    let holder = node.backend.block_holder().unwrap();
    assert!(holder.holdings(Path::new("absent.bin")).await.is_err());
    node.put("gone.bin", "x").await;
    node.remove("gone.bin").await;
    assert!(holder.holdings(Path::new("gone.bin")).await.is_err());
}
