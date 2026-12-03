#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Closing a backend releases everything it holds: its data directory can be
//! deleted at once (Windows refuses to delete a file a task still holds open),
//! and a backend reopened on the same files at once, as a daemon restart
//! does, syncs as before.

mod p2p_harness;

use p2p_harness::{Node, assert_eventually, link, trust_all};

/// A backend with a live peer session is closed and dropped, as the daemon
/// does when it removes the backend, and its data directory is deleted
/// straight afterwards. Without the close, the dropped backend's tasks would
/// still hold its files.
#[tokio::test]
async fn data_dir_of_a_closed_backend_with_a_live_session_can_be_deleted() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;
    a.put("doc.txt", "shared").await;
    assert_eventually("b to read doc.txt", || async {
        b.read("doc.txt").await.as_deref() == Some("shared")
    })
    .await;

    let dir = b.shut_down().await;
    std::fs::remove_dir_all(dir.path()).unwrap();
    assert!(!dir.path().exists());
}

/// A backend is closed and reopened on the same index straight away, and the
/// reopened backend serves and receives rows over a new session.
#[tokio::test]
async fn backend_reopened_on_the_same_index_at_once_syncs() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let first = link(&a, &mut b).await;
    a.put("before.txt", "before").await;
    assert_eventually("b to read before.txt", || async {
        b.read("before.txt").await.as_deref() == Some("before")
    })
    .await;

    b.restart("b").await;
    drop(first);
    trust_all(&[&a, &b]).await;
    let _second = link(&a, &mut b).await;
    b.put("after.txt", "after").await;
    assert_eventually("a to read the reopened backend's row", || async {
        a.read("after.txt").await.as_deref() == Some("after")
    })
    .await;
    assert_eq!(b.read("before.txt").await.as_deref(), Some("before"));
}
