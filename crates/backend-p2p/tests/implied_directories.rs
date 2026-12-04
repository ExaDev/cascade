#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Every file row in an index has a directory row for each of its ancestors, written before it, on the node that wrote the file and on every node that received it: BEP carries directories only implicitly, through the parent path of each file, so a receiving node that kept only the file rows would hand its engine a file whose parent never appears in the change feed.

mod p2p_harness;

use std::path::Path;

use cascade_engine::backend::Backend;
use cascade_engine::types::{Change, FileId};
use p2p_harness::{Mesh, Node, assert_eventually, link, trust_all};

/// Write `body` at `path` on `node`, under the directory `path` names, the
/// way a mount writes a file into a directory.
async fn put_nested(node: &Node, path: &str, body: &str) {
    let (parent, name) = path.rsplit_once('/').unwrap();
    node.backend
        .upload(
            Path::new(name),
            body.as_bytes(),
            &FileId(format!("{}:{parent}", node.backend.id())),
        )
        .await
        .unwrap();
}

/// Assert that `node`'s full change feed lists a live directory for every
/// ancestor of `file`, each before the entries under it, and `file` itself.
async fn assert_feed_orders_parents_first(node: &Node, file: &str) {
    let (changes, _) = node.backend.changes(None).await.unwrap();
    let position = |native: &str| {
        changes
            .iter()
            .position(|c| c.entry().id.native_id() == native)
            .unwrap_or_else(|| panic!("{native} is missing from the feed {changes:?}"))
    };
    let mut child = position(file);
    let mut path = file;
    while let Some((parent, _)) = path.rsplit_once('/') {
        let at = position(parent);
        let entry = changes[at].entry();
        assert!(
            entry.is_dir && matches!(changes[at], Change::Created(_) | Change::Updated { .. }),
            "{parent} must be a live directory in the feed, got {:?}",
            changes[at],
        );
        assert!(
            at < child,
            "{parent} (feed position {at}) must come before the entry under it (position {child})",
        );
        child = at;
        path = parent;
    }
}

/// Assert that every ancestor of `file` is a directory to `node`'s backend.
async fn assert_ancestors_are_directories(node: &Node, file: &str) {
    let mut path = file;
    while let Some((parent, _)) = path.rsplit_once('/') {
        let entry = node
            .backend
            .metadata(Path::new(parent))
            .await
            .unwrap_or_else(|e| panic!("{parent} must exist as a directory: {e:#}"));
        assert!(entry.is_dir, "{parent} must be a directory, got {entry:?}");
        path = parent;
    }
}

/// The directory a writer created, and the files under it, reach a peer with
/// the directory listed before its files: the receiving engine can place every
/// file without waiting for a parent that never arrives.
#[tokio::test]
async fn received_files_bring_their_directories_two_nodes() {
    const FILE: &str = "acceptance/nested/doc.txt";
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;

    a.backend.create_dir(Path::new("acceptance")).await.unwrap();
    put_nested(&a, FILE, "body").await;
    assert_eventually("b to read the file", || async {
        b.read(FILE).await.as_deref() == Some("body")
    })
    .await;

    for node in [&a, &b] {
        assert_ancestors_are_directories(node, FILE).await;
        assert_feed_orders_parents_first(node, FILE).await;
    }
}

/// The same holds on every node of a three-node mesh, whichever peer a node
/// took the file from.
#[tokio::test]
async fn received_files_bring_their_directories_three_nodes() {
    const FILE: &str = "acceptance/doc.txt";
    let mesh = Mesh::new(&["a", "b", "c"]).await;
    put_nested(&mesh.nodes[0], FILE, "body").await;
    for node in &mesh.nodes[1..] {
        assert_eventually("every node to read the file", || async {
            node.read(FILE).await.as_deref() == Some("body")
        })
        .await;
    }
    for node in &mesh.nodes {
        assert_ancestors_are_directories(node, FILE).await;
        assert_feed_orders_parents_first(node, FILE).await;
    }
}

/// A directory a node holds only because files were under it goes when the
/// last of them does, on the writer and on every peer, whether the files were
/// deleted or moved elsewhere: a directory deletion reaches a peer only as the
/// tombstones of the files under it.
#[tokio::test]
async fn implied_directories_go_with_their_last_file() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;

    put_nested(&a, "gone/sub/f.txt", "one").await;
    put_nested(&a, "moved/g.txt", "two").await;
    assert_eventually("b to read both files", || async {
        b.read("gone/sub/f.txt").await.is_some() && b.read("moved/g.txt").await.is_some()
    })
    .await;

    a.remove("gone/sub/f.txt").await;
    a.rename("moved/g.txt", "g.txt").await;
    for node in [&a, &b] {
        assert_eventually("the emptied directories to go", || async {
            !node.has("gone/sub").await && !node.has("gone").await && !node.has("moved").await
        })
        .await;
        assert_eventually("the moved file to arrive", || async {
            node.read("g.txt").await.as_deref() == Some("two")
        })
        .await;
    }
}

/// A directory made with `create_dir` stays when it is emptied, as a mounted
/// directory does after its last file is removed.
#[tokio::test]
async fn a_created_directory_stays_when_emptied() {
    let a = Node::new("a");
    a.backend.create_dir(Path::new("kept")).await.unwrap();
    put_nested(&a, "kept/f.txt", "one").await;
    a.remove("kept/f.txt").await;
    let entry = a.backend.metadata(Path::new("kept")).await.unwrap();
    assert!(entry.is_dir);
}
