#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The commit primitive on real P2P nodes: preconditions checked against the
//! row a node holds, fencing tokens against the highest it has recorded,
//! per-scope block sizes carried to peers, and the scope policy's `reject`
//! and `fork` outcomes, including the late write of cascade issue 128.

mod p2p_harness;

use std::path::Path;
use std::sync::Arc;

use cascade_config::PolicyConfig;
use cascade_engine::backend::Backend;
use cascade_engine::commit::CommitOutcome;
use cascade_engine::commit::policy::{ScopePolicy, commit_with_policy};
use cascade_engine::commit::{
    Commit, CommitError, ContentVersion, Fence, FencingToken, Precondition,
};
use cascade_engine::content::Content;
use p2p_harness::{Node, assert_eventually, link, trust_all};
use tokio::sync::Barrier;

fn commit<'a>(path: &'a str, data: &'a [u8], precondition: Precondition) -> Commit<'a> {
    Commit {
        path: Path::new(path),
        content: Content::Bytes(data),
        precondition,
        fence: None,
        block_size: None,
    }
}

fn fenced<'a>(path: &'a str, data: &'a [u8], precondition: Precondition, token: u64) -> Commit<'a> {
    Commit {
        fence: Some(Fence {
            scope: path.to_owned(),
            token: FencingToken(token),
        }),
        ..commit(path, data, precondition)
    }
}

fn commit_error(error: &anyhow::Error) -> &CommitError {
    error
        .downcast_ref::<CommitError>()
        .unwrap_or_else(|| panic!("not a commit error: {error:#}"))
}

fn policy(directive: &str) -> ScopePolicy {
    ScopePolicy::resolve(Some(&PolicyConfig::parse_directive(directive).unwrap()))
}

async fn version(node: &Node, path: &str) -> Option<ContentVersion> {
    node.backend
        .committed_version(Path::new(path))
        .await
        .unwrap()
}

#[tokio::test]
async fn create_if_absent_refuses_a_present_file() {
    let node = Node::new("a");
    let first = node
        .backend
        .commit(&commit("doc.txt", b"one", Precondition::CreateIfAbsent))
        .await
        .unwrap();
    assert_eq!(version(&node, "doc.txt").await, Some(first.version.clone()));
    let error = node
        .backend
        .commit(&commit("doc.txt", b"two", Precondition::CreateIfAbsent))
        .await
        .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::PreconditionFailed {
            path: "doc.txt".into(),
            expected: None,
            actual: Some(first.version),
        }
    );
    assert_eq!(node.read("doc.txt").await.as_deref(), Some("one"));
}

#[tokio::test]
async fn replace_if_version_refuses_a_stale_version_and_takes_the_current_one() {
    let node = Node::new("a");
    let first = node
        .backend
        .commit(&commit("doc.txt", b"one", Precondition::CreateIfAbsent))
        .await
        .unwrap();
    let second = node
        .backend
        .commit(&commit(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(first.version.clone()),
        ))
        .await
        .unwrap();
    let error = node
        .backend
        .commit(&commit(
            "doc.txt",
            b"late",
            Precondition::ReplaceIfVersion(first.version),
        ))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PreconditionFailed { actual: Some(actual), .. } if *actual == second.version
    ));
    assert_eq!(node.read("doc.txt").await.as_deref(), Some("two"));
}

/// A deleted file counts as absent, and the new row extends the tombstone's
/// version vector, so a peer holding the tombstone takes the new content as
/// newer instead of forking it as concurrent with the delete.
#[tokio::test]
async fn create_if_absent_over_a_tombstone_supersedes_it_on_peers() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&b, &mut a).await;
    a.put("doc.txt", "old").await;
    assert_eventually("b to hold doc.txt", || async { b.has("doc.txt").await }).await;
    a.remove("doc.txt").await;
    assert_eventually("b to see the delete", || async { !b.has("doc.txt").await }).await;
    assert_eq!(version(&a, "doc.txt").await, None);

    a.backend
        .commit(&commit("doc.txt", b"new", Precondition::CreateIfAbsent))
        .await
        .unwrap();
    assert_eventually("b to read the new content", || async {
        b.read("doc.txt").await.as_deref() == Some("new")
    })
    .await;
    assert_eq!(a.names().await, vec!["doc.txt".to_owned()]);
    assert_eq!(
        b.names().await,
        vec!["doc.txt".to_owned()],
        "no conflict copy"
    );
}

#[tokio::test]
async fn a_stale_fencing_token_is_refused() {
    let node = Node::new("a");
    node.backend
        .commit(&fenced("doc.txt", b"one", Precondition::CreateIfAbsent, 2))
        .await
        .unwrap();
    let current = version(&node, "doc.txt").await.unwrap();
    let error = node
        .backend
        .commit(&fenced(
            "doc.txt",
            b"stale",
            Precondition::ReplaceIfVersion(current.clone()),
            1,
        ))
        .await
        .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::StaleFence {
            scope: "doc.txt".into(),
            presented: FencingToken(1),
            highest: FencingToken(2),
        }
    );
    assert_eq!(node.read("doc.txt").await.as_deref(), Some("one"));
    // The same token commits again: a lease holder writes many times.
    node.backend
        .commit(&fenced(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(current),
            2,
        ))
        .await
        .unwrap();
}

/// A new lease holder advances the fence before its first commit, so the old
/// holder's late commit is refused even though it expects the current
/// version (the new holder has not written yet).
#[tokio::test]
async fn a_fence_for_another_scope_is_refused() {
    let node = Node::new("a");
    let error = node
        .backend
        .commit(&Commit {
            fence: Some(Fence {
                scope: "elsewhere".into(),
                token: FencingToken(1),
            }),
            ..commit("doc.txt", b"one", Precondition::CreateIfAbsent)
        })
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceOutOfScope { .. }
    ));
    assert!(!node.has("doc.txt").await);
}

#[tokio::test]
async fn an_advanced_fence_refuses_the_previous_holder() {
    let node = Node::new("a");
    let first = node
        .backend
        .commit(&fenced("doc.txt", b"one", Precondition::CreateIfAbsent, 1))
        .await
        .unwrap();
    let scope = Fence {
        scope: "doc.txt".into(),
        token: FencingToken(2),
    };
    node.backend.advance_fence(&scope).await.unwrap();
    let error = node
        .backend
        .commit(&fenced(
            "doc.txt",
            b"late",
            Precondition::ReplaceIfVersion(first.version.clone()),
            1,
        ))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::StaleFence {
            highest: FencingToken(2),
            ..
        }
    ));
    // Advancing to a lower token than the target holds is itself refused.
    let error = node
        .backend
        .advance_fence(&Fence {
            scope: "doc.txt".into(),
            token: FencingToken(1),
        })
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::StaleFence { .. }
    ));
    node.backend
        .commit(&fenced(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(first.version),
            2,
        ))
        .await
        .unwrap();
    assert_eq!(node.read("doc.txt").await.as_deref(), Some("two"));
}

/// Two writers race to commit over the same version of a file in a lease
/// scope, each with its own lease token, released together by a barrier on a
/// multi-threaded runtime. Exactly one lands every time; the other is
/// refused, as a rejected conflict or a stale fence depending on which order
/// the target saw them in, and no conflict copy is made.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn exactly_one_of_two_racing_lease_writers_wins() {
    const RACES: u64 = 100;
    let node = Node::new("a");
    let backend = Arc::clone(&node.backend);
    let lease = policy("writers=lease");
    for race in 0..RACES {
        let path = format!("race-{race}.txt");
        let base = backend
            .commit(&fenced(&path, b"base", Precondition::CreateIfAbsent, 1))
            .await
            .unwrap()
            .version;
        let barrier = Arc::new(Barrier::new(2));
        let mut writers = Vec::new();
        for token in [2u64, 3] {
            let (backend, barrier, lease, path, base) = (
                Arc::clone(&backend),
                Arc::clone(&barrier),
                lease.clone(),
                path.clone(),
                base.clone(),
            );
            writers.push(tokio::spawn(async move {
                let body = format!("writer {token}");
                barrier.wait().await;
                commit_with_policy(
                    backend.as_ref(),
                    &lease,
                    &fenced(
                        &path,
                        body.as_bytes(),
                        Precondition::ReplaceIfVersion(base),
                        token,
                    ),
                    "a",
                )
                .await
            }));
        }
        let mut landed = 0;
        for writer in writers {
            match writer.await.unwrap() {
                Ok(CommitOutcome::Landed(_)) => landed += 1,
                Ok(CommitOutcome::Forked { .. }) => panic!("race {race}: a lease scope forked"),
                Err(error) => assert!(
                    matches!(
                        commit_error(&error),
                        CommitError::Rejected { .. } | CommitError::StaleFence { .. }
                    ),
                    "race {race}: {error:#}"
                ),
            }
        }
        assert_eq!(landed, 1, "race {race}: {landed} writers landed");
    }
    assert_eq!(
        node.names().await.len(),
        usize::try_from(RACES).unwrap(),
        "no conflict copies"
    );
}

/// Issue 128: a client on B reads the file, A's newer edit then reaches B,
/// and the client's commit based on what it read must not overwrite A's edit
/// silently. Under `conflicts = reject` it is refused and A's edit stands
/// everywhere.
#[tokio::test]
async fn a_late_write_after_a_peer_edit_is_rejected() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&b, &mut a).await;
    a.put("doc.txt", "first").await;
    assert_eventually("b to read first", || async {
        b.read("doc.txt").await.as_deref() == Some("first")
    })
    .await;
    let read_on_b = version(&b, "doc.txt").await.unwrap();

    a.put("doc.txt", "edit on a").await;
    assert_eventually("b to read a's edit", || async {
        b.read("doc.txt").await.as_deref() == Some("edit on a")
    })
    .await;

    let error = commit_with_policy(
        b.backend.as_ref(),
        &policy("conflicts=reject"),
        &commit(
            "doc.txt",
            b"late on b",
            Precondition::ReplaceIfVersion(read_on_b),
        ),
        "b",
    )
    .await
    .unwrap_err();
    assert!(matches!(commit_error(&error), CommitError::Rejected { .. }));
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert_eq!(a.read("doc.txt").await.as_deref(), Some("edit on a"));
    assert_eq!(a.names().await, vec!["doc.txt".to_owned()]);
    assert_eq!(b.names().await, vec!["doc.txt".to_owned()]);
}

/// Issue 128 under `conflicts = fork`: the late write is kept as a conflict
/// copy beside A's edit, and the copy reaches A.
#[tokio::test]
async fn a_late_write_after_a_peer_edit_is_forked_to_every_peer() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&b, &mut a).await;
    a.put("doc.txt", "first").await;
    assert_eventually("b to read first", || async {
        b.read("doc.txt").await.as_deref() == Some("first")
    })
    .await;
    let read_on_b = version(&b, "doc.txt").await.unwrap();
    a.put("doc.txt", "edit on a").await;
    assert_eventually("b to read a's edit", || async {
        b.read("doc.txt").await.as_deref() == Some("edit on a")
    })
    .await;

    let outcome = commit_with_policy(
        b.backend.as_ref(),
        &policy("conflicts=fork"),
        &commit(
            "doc.txt",
            b"late on b",
            Precondition::ReplaceIfVersion(read_on_b),
        ),
        "b",
    )
    .await
    .unwrap();
    let CommitOutcome::Forked { copy_path, .. } = outcome else {
        panic!("expected a fork, got {outcome:?}");
    };
    let copy = copy_path.to_str().unwrap().to_owned();
    assert_eventually("a to read the conflict copy", || async {
        a.read(&copy).await.as_deref() == Some("late on b")
    })
    .await;
    assert_eq!(a.read("doc.txt").await.as_deref(), Some("edit on a"));
    assert_eq!(b.read("doc.txt").await.as_deref(), Some("edit on a"));
}

/// A commit's block size is recorded on the row and travels to peers, which
/// fetch and range-read the content by it.
#[tokio::test]
async fn a_scope_block_size_reaches_peers() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&b, &mut a).await;
    let body = b"0123456789";
    commit_with_policy(
        a.backend.as_ref(),
        &policy("block_size=4B"),
        &commit("doc.txt", body, Precondition::CreateIfAbsent),
        "a",
    )
    .await
    .unwrap();
    assert_eq!(a.block_size("doc.txt"), Some(4));
    assert_eventually("b to read the content", || async {
        b.read("doc.txt").await.as_deref() == Some("0123456789")
    })
    .await;
    assert_eq!(b.block_size("doc.txt"), Some(4));
    let entry = b.backend.metadata(Path::new("doc.txt")).await.unwrap();
    let range = b.backend.read_range(&entry, 3, 6).await.unwrap();
    assert_eq!(range, b"345678");
}

#[tokio::test]
async fn a_block_size_over_the_frame_limit_is_refused() {
    let node = Node::new("a");
    let error = node
        .backend
        .commit(&Commit {
            block_size: Some(cascade_engine::p2p::block::MAX_BLOCK_SIZE + 1),
            ..commit("doc.txt", b"x", Precondition::CreateIfAbsent)
        })
        .await
        .unwrap_err();
    assert!(error.to_string().contains("block size"), "{error:#}");
    assert!(!node.has("doc.txt").await);
}

#[tokio::test]
async fn delete_if_version_deletes_only_the_version_named() {
    let node = Node::new("a");
    let first = node
        .backend
        .commit(&commit("doc.txt", b"one", Precondition::CreateIfAbsent))
        .await
        .unwrap();
    let second = node
        .backend
        .commit(&commit(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(first.version.clone()),
        ))
        .await
        .unwrap();
    // A delete of the version the caller last saw is refused once another landed.
    let error = node
        .backend
        .delete_if_version(Path::new("doc.txt"), &first.version)
        .await
        .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::PreconditionFailed {
            path: "doc.txt".into(),
            expected: Some(first.version.clone()),
            actual: Some(second.version.clone()),
        }
    );
    assert_eq!(node.read("doc.txt").await.as_deref(), Some("two"));
    node.backend
        .delete_if_version(Path::new("doc.txt"), &second.version)
        .await
        .unwrap();
    assert_eq!(version(&node, "doc.txt").await, None);
    // A deleted file holds nothing, so no version names it.
    let error = node
        .backend
        .delete_if_version(Path::new("doc.txt"), &second.version)
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PreconditionFailed { actual: None, .. }
    ));
}
