#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Changes made while disconnected must reach a peer on reconnect, whatever
//! the two sides' sequence numbers are.
//!
//! Each node numbers its own index rows. A peer that wrote many times while
//! this node was away leaves this node's record of the peer's index far ahead
//! of this node's own numbering; the delta exchange on reconnect must still
//! send every row the peer lacks. The cases cover a new file, a rename and a
//! delete made offline, each with either side dialling, a rename made while
//! connected, and a third peer reached only through a second.

mod p2p_harness;

use p2p_harness::{Node, assert_eventually, cut, link, trust_all};

/// Writes `peer` makes to one path while disconnected, so the single row the
/// other side then receives carries a sequence far above the other side's own.
const AHEAD_BY: usize = 50;

/// An index change made by one node while it is disconnected.
#[derive(Debug, Clone, Copy)]
enum OfflineChange {
    Write,
    Rename,
    Delete,
}

/// Which side opens the connection each time the link comes up.
#[derive(Debug, Clone, Copy)]
enum Dialler {
    ChangingNode,
    AheadPeer,
}

async fn connect(changer: &mut Node, ahead: &mut Node, dialler: Dialler) -> p2p_harness::Link {
    match dialler {
        Dialler::ChangingNode => link(changer, ahead).await,
        Dialler::AheadPeer => link(ahead, changer).await,
    }
}

/// `changer` and `ahead` share `base.txt`; `ahead` then writes `hot.txt`
/// [`AHEAD_BY`] times while disconnected and `changer` receives the result,
/// so `changer`'s record of `ahead`'s index is far beyond `changer`'s own
/// sequence. `changer` then makes `change` offline, and after one reconnect
/// `ahead` must observe it.
async fn offline_change_reaches_peer_that_ran_ahead(change: OfflineChange, dialler: Dialler) {
    let mut changer = Node::new("changer");
    let mut ahead = Node::new("ahead");
    trust_all(&[&changer, &ahead]).await;

    let link_up = connect(&mut changer, &mut ahead, dialler).await;
    changer.put("base.txt", "base content").await;
    assert_eventually("ahead to receive base.txt", || async {
        ahead.read("base.txt").await.as_deref() == Some("base content")
    })
    .await;
    cut(&changer, &ahead, link_up).await;

    for i in 1..=AHEAD_BY {
        ahead.put("hot.txt", &format!("hot {i}")).await;
    }
    let link_up = connect(&mut changer, &mut ahead, dialler).await;
    let last = format!("hot {AHEAD_BY}");
    assert_eventually("changer to receive the burst on hot.txt", || async {
        changer.read("hot.txt").await.as_deref() == Some(last.as_str())
    })
    .await;
    cut(&changer, &ahead, link_up).await;

    match change {
        OfflineChange::Write => changer.put("offline.txt", "written offline").await,
        OfflineChange::Rename => changer.rename("base.txt", "moved.txt").await,
        OfflineChange::Delete => changer.remove("base.txt").await,
    }

    let _link = connect(&mut changer, &mut ahead, dialler).await;
    match change {
        OfflineChange::Write => {
            assert_eventually("ahead to receive offline.txt", || async {
                ahead.read("offline.txt").await.as_deref() == Some("written offline")
            })
            .await;
        }
        OfflineChange::Rename => {
            assert_eventually("ahead to see base.txt renamed to moved.txt", || async {
                !ahead.has("base.txt").await
                    && ahead.read("moved.txt").await.as_deref() == Some("base content")
            })
            .await;
        }
        OfflineChange::Delete => {
            assert_eventually("ahead to see base.txt deleted", || async {
                !ahead.has("base.txt").await
            })
            .await;
        }
    }
}

#[tokio::test]
async fn offline_write_reaches_peer_that_ran_ahead_when_writer_dials() {
    offline_change_reaches_peer_that_ran_ahead(OfflineChange::Write, Dialler::ChangingNode).await;
}

#[tokio::test]
async fn offline_write_reaches_peer_that_ran_ahead_when_peer_dials() {
    offline_change_reaches_peer_that_ran_ahead(OfflineChange::Write, Dialler::AheadPeer).await;
}

#[tokio::test]
async fn offline_rename_reaches_peer_that_ran_ahead_when_renamer_dials() {
    offline_change_reaches_peer_that_ran_ahead(OfflineChange::Rename, Dialler::ChangingNode).await;
}

#[tokio::test]
async fn offline_rename_reaches_peer_that_ran_ahead_when_peer_dials() {
    offline_change_reaches_peer_that_ran_ahead(OfflineChange::Rename, Dialler::AheadPeer).await;
}

#[tokio::test]
async fn offline_delete_reaches_peer_that_ran_ahead_when_deleter_dials() {
    offline_change_reaches_peer_that_ran_ahead(OfflineChange::Delete, Dialler::ChangingNode).await;
}

#[tokio::test]
async fn offline_delete_reaches_peer_that_ran_ahead_when_peer_dials() {
    offline_change_reaches_peer_that_ran_ahead(OfflineChange::Delete, Dialler::AheadPeer).await;
}

/// A rename made while connected reaches the peer without a reconnect.
#[tokio::test]
async fn live_rename_reaches_connected_peer() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;

    a.put("base.txt", "base content").await;
    assert_eventually("b to receive base.txt", || async {
        b.read("base.txt").await.as_deref() == Some("base content")
    })
    .await;

    a.rename("base.txt", "moved.txt").await;
    assert_eventually("b to see base.txt renamed to moved.txt", || async {
        !b.has("base.txt").await && b.read("moved.txt").await.as_deref() == Some("base content")
    })
    .await;
}

/// In a line A to B to C, a write on A reaches C through B while every link
/// is up. C sees the row only through B, so B must pass on what it accepts.
/// C's presence check is on its index: B relays index rows, not blocks.
#[tokio::test]
async fn three_peer_line_relays_live_write() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    let c = Node::new("c");
    trust_all(&[&a, &b, &c]).await;
    let _ab = link(&a, &mut b).await;
    let _cb = link(&c, &mut b).await;

    a.put("from-a.txt", "relayed").await;
    assert_eventually("c to learn of from-a.txt through b", || async {
        c.has("from-a.txt").await
    })
    .await;
}

/// In a line A to B to C, C ran ahead of B while they were apart; B then
/// receives a write from A while C is away. On reconnect B must send that row
/// to C, although B's own sequence for it is below C's.
#[tokio::test]
async fn three_peer_line_delivers_relayed_row_to_peer_that_ran_ahead() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    let c = Node::new("c");
    trust_all(&[&a, &b, &c]).await;

    let cb = link(&c, &mut b).await;
    cut(&c, &b, cb).await;
    for i in 1..=AHEAD_BY {
        c.put("hot.txt", &format!("hot {i}")).await;
    }
    let cb = link(&c, &mut b).await;
    assert_eventually("b to learn of c's hot.txt", || async {
        b.has("hot.txt").await
    })
    .await;
    cut(&c, &b, cb).await;

    let ab = link(&a, &mut b).await;
    a.put("from-a.txt", "relayed").await;
    assert_eventually("b to receive from-a.txt", || async {
        b.read("from-a.txt").await.as_deref() == Some("relayed")
    })
    .await;
    cut(&a, &b, ab).await;

    let _cb = link(&c, &mut b).await;
    assert_eventually("c to learn of from-a.txt from b", || async {
        c.read("from-a.txt").await.as_deref() == Some("relayed")
    })
    .await;
}
