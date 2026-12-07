#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The budget exchange: a node asks a connected peer for the bytes it stores
//! and the bytes its disk has free, and gets that peer's own figures, not its
//! own.

mod p2p_harness;

use cascade_engine::backend::Backend;
use p2p_harness::{Node, assert_eventually, link, trust_all};

/// Enough bytes to move a block store's size visibly: three blocks of the
/// size-adaptive 128 KiB.
const LEN: usize = 300 * 1024;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_peer_reports_its_own_stored_and_free_bytes() {
    let writer = Node::new("writer");
    let mut reader = Node::new("reader");
    trust_all(&[&writer, &reader]).await;
    let _link = link(&writer, &mut reader).await;
    writer.put("big.bin", &"x".repeat(LEN)).await;
    assert_eventually("the reader to learn the row", || async {
        reader.has("big.bin").await
    })
    .await;

    let writer_holder = writer.backend.block_holder().unwrap();
    let reader_holder = reader.backend.block_holder().unwrap();
    let own = writer_holder.own_budget().await.unwrap();
    assert!(
        own.stored_bytes > 0,
        "the writer holds the file's blocks, so it stores bytes"
    );
    assert!(own.free_bytes > 0);

    // The reader has not fetched the blocks: what it reports for the writer
    // is the writer's stored bytes, and what it reports for itself is none.
    let asked = reader_holder.peer_budget(&writer.id()).await.unwrap();
    assert_eq!(asked.stored_bytes, own.stored_bytes);
    assert_eq!(reader_holder.own_budget().await.unwrap().stored_bytes, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_peer_that_is_not_connected_cannot_be_asked() {
    let lone = Node::new("lone");
    let holder = lone.backend.block_holder().unwrap();
    let failure = holder.peer_budget("not-a-peer").await.unwrap_err();
    assert!(matches!(
        failure,
        cascade_engine::holdings::PeerQueryError::NotConnected
    ));
}
