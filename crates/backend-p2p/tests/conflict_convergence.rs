#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Concurrent edits of one path must leave every peer holding the same
//! content at that path, with each losing version kept as a conflict copy
//! that every peer also holds.
//!
//! The winner is chosen the same way on every node (newer modification time,
//! then a tie-break on the version vectors), so the outcome does not depend
//! on which side received which row first. The cases cover two peers with
//! either side dialling, an edit that is unambiguously newer, three peers in
//! a full mesh, an edit racing a delete, and edits made while connected.

mod p2p_harness;

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use cascade_engine::manage::{DataAccess, DataAuthority, DeviceId};
use p2p_harness::{Node, assert_eventually, cut, link, trust_all};

const DOC: &str = "doc.txt";

/// Every live file at the root of `node`, with its content.
async fn contents(node: &Node) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    for name in node.names().await {
        let body = node.read(&name).await;
        out.push((name, body));
    }
    out
}

/// Whether every node in `nodes` holds the same files with the same content,
/// every one of them readable, and the same version vector for [`DOC`].
async fn converged(nodes: &[&Node]) -> bool {
    let Some((first, rest)) = nodes.split_first() else {
        return true;
    };
    let reference = contents(first).await;
    if reference.iter().any(|(_, body)| body.is_none()) {
        return false;
    }
    for node in rest {
        if contents(node).await != reference || node.version(DOC) != first.version(DOC) {
            return false;
        }
    }
    true
}

/// The content held at [`DOC`] and in conflict copies of it on `node`.
async fn doc_and_copies(node: &Node) -> (Option<String>, Vec<String>) {
    let mut copies: Vec<String> = Vec::new();
    for (name, body) in contents(node).await {
        if name.starts_with("doc.conflict-") {
            copies.push(body.unwrap());
        }
    }
    copies.sort();
    (node.read(DOC).await, copies)
}

/// Wait until the wall clock is in a later second than `after`, so a write
/// made next has a strictly newer modification time (which has one-second
/// resolution) than one made before.
async fn next_second(after: u64) {
    while SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        <= after
    {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// A and B each write [`DOC`] while apart, then connect with `a_dials`
/// choosing the dialler. Both must converge on one of the two payloads at
/// [`DOC`], with the other kept in a conflict copy on both.
async fn offline_concurrent_edits_converge(a_dials: bool) {
    let mut a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    a.put(DOC, "payload from A").await;
    b.put(DOC, "payload from B").await;

    let _link = if a_dials {
        link(&a, &mut b).await
    } else {
        link(&b, &mut a).await
    };
    assert_eventually("a and b to converge", || async {
        converged(&[&a, &b]).await
    })
    .await;

    let (doc, copies) = doc_and_copies(&a).await;
    let doc = doc.unwrap();
    let loser = if doc == "payload from A" {
        "payload from B"
    } else {
        "payload from A"
    };
    assert_eq!(copies, vec![loser.to_string()]);
}

#[tokio::test]
async fn offline_concurrent_edits_converge_when_first_writer_dials() {
    offline_concurrent_edits_converge(true).await;
}

#[tokio::test]
async fn offline_concurrent_edits_converge_when_second_writer_dials() {
    offline_concurrent_edits_converge(false).await;
}

/// The edit with the newer modification time wins on both sides, whichever
/// side dials, and the older one is kept as the conflict copy.
#[tokio::test]
async fn newer_concurrent_edit_wins_everywhere() {
    for older_dials in [true, false] {
        let mut older = Node::new("older");
        let mut newer = Node::new("newer");
        trust_all(&[&older, &newer]).await;
        older.put(DOC, "older edit").await;
        next_second(now_secs()).await;
        newer.put(DOC, "newer edit").await;

        let _link = if older_dials {
            link(&older, &mut newer).await
        } else {
            link(&newer, &mut older).await
        };
        assert_eventually("both sides to converge", || async {
            converged(&[&older, &newer]).await
        })
        .await;
        assert_eq!(
            doc_and_copies(&older).await,
            (
                Some("newer edit".to_string()),
                vec!["older edit".to_string()]
            ),
            "older_dials={older_dials}",
        );
    }
}

/// Three peers each edit [`DOC`] while apart, then connect in a full mesh.
/// All three converge on one payload, and the other two are conflict copies
/// held by all three.
#[tokio::test]
async fn three_peer_concurrent_edits_converge() {
    let mut a = Node::new("a");
    let mut b = Node::new("b");
    let mut c = Node::new("c");
    trust_all(&[&a, &b, &c]).await;
    a.put(DOC, "payload from A").await;
    b.put(DOC, "payload from B").await;
    c.put(DOC, "payload from C").await;

    let _ab = link(&a, &mut b).await;
    let _bc = link(&b, &mut c).await;
    let _ca = link(&c, &mut a).await;
    assert_eventually("a, b and c to converge", || async {
        converged(&[&a, &b, &c]).await
    })
    .await;

    let (doc, copies) = doc_and_copies(&a).await;
    let mut all = copies;
    all.push(doc.unwrap());
    all.sort();
    assert_eq!(
        all,
        vec!["payload from A", "payload from B", "payload from C"],
        "each payload must survive exactly once, at the path or as a copy",
    );
}

/// One peer edits a shared file while the other deletes it. The peers
/// converge, and the edit survives either at the path or as a conflict copy.
#[tokio::test]
async fn concurrent_edit_and_delete_converge_without_losing_the_edit() {
    for delete_is_newer in [false, true] {
        let editor = Node::new("editor");
        let mut deleter = Node::new("deleter");
        trust_all(&[&editor, &deleter]).await;
        let first = link(&editor, &mut deleter).await;
        editor.put(DOC, "shared").await;
        assert_eventually("deleter to receive doc.txt", || async {
            deleter.read(DOC).await.as_deref() == Some("shared")
        })
        .await;
        p2p_harness::cut(&editor, &deleter, first).await;

        if delete_is_newer {
            editor.put(DOC, "edited").await;
            next_second(now_secs()).await;
            deleter.remove(DOC).await;
        } else {
            deleter.remove(DOC).await;
            next_second(now_secs()).await;
            editor.put(DOC, "edited").await;
        }

        let _link = link(&editor, &mut deleter).await;
        assert_eventually("editor and deleter to converge", || async {
            converged(&[&editor, &deleter]).await
        })
        .await;
        let (doc, copies) = doc_and_copies(&deleter).await;
        if delete_is_newer {
            assert_eq!((doc, copies), (None, vec!["edited".to_string()]));
        } else {
            assert_eq!((doc, copies), (Some("edited".to_string()), Vec::new()));
        }
    }
}

/// Two connected peers write [`DOC`] at the same moment; the rows cross on
/// the wire and both peers must still converge.
#[tokio::test]
async fn live_concurrent_edits_converge() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;

    tokio::join!(a.put(DOC, "live from A"), b.put(DOC, "live from B"));
    assert_eventually("a and b to converge", || async {
        converged(&[&a, &b]).await
    })
    .await;
}

/// Grants every peer write access to the folder and no read access.
#[derive(Debug)]
struct WriteOnly;

#[async_trait]
impl DataAuthority for WriteOnly {
    async fn data_access(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _presented_token: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<DataAccess> {
        Ok(DataAccess {
            read: false,
            write: true,
        })
    }

    async fn quarantine_received(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _path: &str,
        _file_json: &str,
        _observed_at: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

/// A peer that may write the folder but not read it never receives the
/// winner, so it never preserves its own losing edit there. The node that
/// holds the winner must keep the loser as a conflict copy itself, with its
/// blocks, so the edit survives once the writer is gone.
#[tokio::test]
async fn losing_edit_from_a_write_only_peer_is_kept_by_the_winner() {
    let mut node = Node::new("node");
    let writer = Node::new("writer");
    trust_all(&[&node, &writer]).await;
    let first = link(&writer, &mut node).await;
    node.put(DOC, "shared").await;
    assert_eventually("writer to receive doc.txt", || async {
        writer.read(DOC).await.as_deref() == Some("shared")
    })
    .await;
    cut(&writer, &node, first).await;

    writer.put(DOC, "edit from writer").await;
    next_second(now_secs()).await;
    node.put(DOC, "edit from node").await;
    node.backend
        .sync()
        .set_data_authority(Arc::new(WriteOnly))
        .await;

    let second = link(&writer, &mut node).await;
    let copy = || async {
        node.names()
            .await
            .into_iter()
            .find(|name| name.starts_with("doc.conflict-") && node.holds_blocks(name))
    };
    assert_eventually("node to hold the writer's edit as a copy", || async {
        copy().await.is_some()
    })
    .await;
    let copy = copy().await.unwrap();
    cut(&writer, &node, second).await;
    assert_eq!(node.read(&copy).await.as_deref(), Some("edit from writer"));
    assert_eq!(node.read(DOC).await.as_deref(), Some("edit from node"));
}
