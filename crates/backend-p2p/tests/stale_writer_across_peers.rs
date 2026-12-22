#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The volume gate's stale-writer check across peers (cascade issues 132 and
//! 152): once the new lease holder raises the fence on A, the old holder's
//! late write through B, a peer that has not seen the raised mark, must be
//! refused by B and must never reach A, whether B was connected when the mark
//! was raised or connects later.

mod p2p_harness;

use std::path::Path;

use cascade_engine::backend::Backend;
use cascade_engine::commit::{Commit, CommitError, Fence, FencingToken, Precondition};
use cascade_engine::content::Content;
use p2p_harness::{Node, assert_eventually, link, trust_all};

fn fenced<'a>(path: &'a str, data: &'a [u8], precondition: Precondition, token: u64) -> Commit<'a> {
    Commit {
        path: Path::new(path),
        content: Content::Bytes(data),
        precondition,
        fence: Some(Fence {
            scope: path.to_owned(),
            token: FencingToken(token),
        }),
        block_size: None,
    }
}

#[tokio::test]
async fn a_stale_writer_is_refused_by_a_peer_that_has_not_seen_the_raised_fence() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&b, &mut a).await;
    a.backend
        .commit(&fenced(
            "db",
            b"holder one",
            Precondition::CreateIfAbsent,
            1,
        ))
        .await
        .unwrap();
    assert_eventually("b to read holder one", || async {
        b.read("db").await.as_deref() == Some("holder one")
    })
    .await;
    a.backend
        .advance_fence(&Fence {
            scope: "db".into(),
            token: FencingToken(2),
        })
        .await
        .unwrap();

    let current = b
        .backend
        .committed_version(Path::new("db"))
        .await
        .unwrap()
        .unwrap();
    let late = b
        .backend
        .commit(&fenced(
            "db",
            b"late",
            Precondition::ReplaceIfVersion(current),
            1,
        ))
        .await;
    let refused = late
        .as_ref()
        .err()
        .and_then(|e| e.downcast_ref::<CommitError>());
    assert!(
        matches!(refused, Some(CommitError::StaleFence { .. })),
        "b accepted the stale writer's token 1 after a raised the fence to 2: {late:?}"
    );
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    assert_eq!(a.read("db").await.as_deref(), Some("holder one"));
}

#[tokio::test]
async fn a_peer_that_connects_after_the_fence_was_raised_refuses_the_stale_writer() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    a.backend
        .commit(&fenced(
            "db",
            b"holder one",
            Precondition::CreateIfAbsent,
            1,
        ))
        .await
        .unwrap();
    a.backend
        .advance_fence(&Fence {
            scope: "db".into(),
            token: FencingToken(2),
        })
        .await
        .unwrap();

    let _link = link(&b, &mut a).await;
    // A sends its fence marks before its index, so once B holds A's row it
    // holds A's marks too.
    assert_eventually("b to read holder one", || async {
        b.read("db").await.as_deref() == Some("holder one")
    })
    .await;
    let current = b
        .backend
        .committed_version(Path::new("db"))
        .await
        .unwrap()
        .unwrap();
    let late = b
        .backend
        .commit(&fenced(
            "db",
            b"late",
            Precondition::ReplaceIfVersion(current),
            1,
        ))
        .await;
    let refused = late
        .as_ref()
        .err()
        .and_then(|e| e.downcast_ref::<CommitError>());
    assert!(
        matches!(refused, Some(CommitError::StaleFence { .. })),
        "b, connected after a raised the fence to 2, accepted token 1: {late:?}"
    );
}
