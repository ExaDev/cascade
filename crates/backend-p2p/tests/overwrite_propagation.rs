#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! An overwrite of an existing file must reach a peer's engine as a change it can tell apart from the previous content, and every row written to the index, by this process or another one sharing the database file, must reach the `changes()` feed and the peers.

mod p2p_harness;

use cascade_backend_p2p::index::{FolderIndex, IndexEntry};
use cascade_backend_p2p::{P2pBackend, P2pBackendConfig};
use cascade_engine::backend::Backend;
use cascade_engine::types::{Change, Cursor, FileEntry};
use p2p_harness::{Node, assert_eventually, link, trust_all};

const DOC: &str = "doc.txt";

/// The surviving entry a change carries for `name`, if it names it.
fn entry_for<'a>(change: &'a Change, name: &str) -> Option<&'a FileEntry> {
    match change {
        Change::Created(entry) | Change::Deleted(entry) | Change::Updated { new: entry, .. } => {
            (entry.name == name).then_some(entry)
        }
        Change::Moved { to, .. } => (to.name == name).then_some(to),
    }
}

/// An overwrite with content of the same length, in the same second, must
/// reach the receiving peer's `changes()` as an update whose content hash
/// differs from the one reported for the first version. Size and the
/// one-second modification time cannot tell the two versions apart, so
/// without a content hash the engine has no way to see that the file changed.
#[tokio::test]
async fn overwrite_reaches_peer_changes_as_update_with_new_hash() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;

    a.put(DOC, "version one").await;
    assert_eventually("b to read version one", || async {
        b.read(DOC).await.as_deref() == Some("version one")
    })
    .await;
    let (first, cursor) = b.backend.changes(None).await.unwrap();
    let first_hash = first
        .iter()
        .find_map(|c| entry_for(c, DOC))
        .and_then(|e| e.hash.clone());
    assert!(
        first_hash.is_some(),
        "changes() must report a content hash for {DOC}, got {first:?}",
    );

    a.put(DOC, "version two").await;
    assert_eventually("b to read version two", || async {
        b.read(DOC).await.as_deref() == Some("version two")
    })
    .await;
    let (second, _) = b.backend.changes(Some(&cursor)).await.unwrap();
    let update = second
        .iter()
        .find(|c| entry_for(c, DOC).is_some())
        .unwrap_or_else(|| panic!("the overwrite of {DOC} is missing from {second:?}"));
    let Change::Updated { new, .. } = update else {
        panic!("an overwrite of an existing path must be an update, got {update:?}");
    };
    assert!(
        new.hash.is_some() && new.hash != first_hash,
        "the update must carry the new content hash, got {:?} after {first_hash:?}",
        new.hash,
    );
}

/// Rows written while `changes()` polls must each appear in some poll: the
/// cursor a poll returns may not run past a row the poll did not return.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn changes_cursor_misses_no_row_written_during_a_poll() {
    const ROWS: usize = 2000;
    let node = Node::new("node");
    let writer_index = FolderIndex::open(&node.index_path()).unwrap();
    let writer = std::thread::spawn(move || {
        for n in 0..ROWS {
            writer_index
                .upsert(&IndexEntry {
                    block_size: None,
                    path: format!("f{n}"),
                    is_dir: false,
                    size: 0,
                    modified: 0,
                    block_hashes: Vec::new(),
                    deleted: false,
                    row_version: 0,
                    version: vec![(1, 1)],
                })
                .unwrap();
        }
    });
    let mut seen = std::collections::HashSet::new();
    let mut cursor: Option<Cursor> = None;
    loop {
        let finished = writer.is_finished();
        let (changes, next) = node.backend.changes(cursor.as_ref()).await.unwrap();
        for change in &changes {
            if let Change::Created(e) | Change::Updated { new: e, .. } = change {
                seen.insert(e.name.clone());
            }
        }
        cursor = Some(next);
        if finished {
            break;
        }
    }
    writer.join().unwrap();
    assert_eq!(
        seen.len(),
        ROWS,
        "rows were skipped by the changes() cursor"
    );
}

/// A row written through a second handle on the same index file, as another
/// process on the host would write it, must still reach the peer.
#[tokio::test]
async fn row_from_a_second_index_handle_reaches_the_peer() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let _link = link(&a, &mut b).await;
    a.put("first.txt", "first").await;
    assert_eventually("b to receive first.txt", || async {
        b.has("first.txt").await
    })
    .await;

    let second = FolderIndex::open(&a.index_path()).unwrap();
    let mut row = second.get("first.txt").unwrap().unwrap();
    row.path = "second.txt".into();
    second.upsert(&row).unwrap();
    assert_eventually("b to receive the row the second handle wrote", || async {
        b.has("second.txt").await
    })
    .await;
}

/// Open the backend whose files live in `dir`, as a daemon start would.
fn open_backend(dir: &std::path::Path) -> P2pBackend {
    P2pBackend::open(P2pBackendConfig {
        instance_id: "p2p-node".into(),
        folder_id: "shared".into(),
        display_name: "node".into(),
        index_path: dir.join("index.db"),
        block_store_root: dir.join("blocks"),
        identity_dir: dir.join("identity"),
        ..Default::default()
    })
    .unwrap()
}

/// A row in `dir`'s index for `path`, written through a handle of its own.
fn write_row(dir: &std::path::Path, path: &str) {
    FolderIndex::open(&dir.join("index.db"))
        .unwrap()
        .upsert(&IndexEntry {
            block_size: None,
            path: path.into(),
            is_dir: false,
            size: 0,
            modified: 0,
            block_hashes: Vec::new(),
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
}

/// The names of the live entries `changes` reports after `cursor`.
async fn names_after(backend: &P2pBackend, cursor: &Cursor) -> Vec<String> {
    let (changes, _) = backend.changes(Some(cursor)).await.unwrap();
    changes
        .iter()
        .filter_map(|change| match change {
            Change::Created(e) | Change::Updated { new: e, .. } => Some(e.name.clone()),
            _ => None,
        })
        .collect()
}

/// An engine keeps its cursor across a daemon restart. When the index file
/// was replaced meanwhile (deleted and created again), its sequences start
/// over, and a cursor from the old index must not hide the new index's rows.
///
/// The replacement is a second directory rather than deleting the first
/// index in place: a backend's background tasks hold the index file open
/// for a moment after it is dropped, and Windows refuses to delete an open
/// file. The backend sees the same thing either way, a cursor from another
/// index.
#[tokio::test]
async fn cursor_from_a_replaced_index_misses_no_row() {
    let old = tempfile::tempdir().unwrap();
    for n in 0..5 {
        write_row(old.path(), &format!("old{n}"));
    }
    let (_, cursor) = open_backend(old.path()).changes(None).await.unwrap();

    let replaced = tempfile::tempdir().unwrap();
    write_row(replaced.path(), "new.txt");
    let backend = open_backend(replaced.path());
    assert_eq!(
        names_after(&backend, &cursor).await,
        vec!["new.txt".to_string()]
    );
}

/// An index restored from a backup keeps its id but goes back to a lower
/// sequence. A cursor taken before the restore must not hide the rows written
/// after it. The restored copy goes into a directory of its own for the same
/// reason as above.
#[tokio::test]
async fn cursor_from_before_an_index_restore_misses_no_row() {
    let live = tempfile::tempdir().unwrap();
    write_row(live.path(), "kept.txt");
    let restored = tempfile::tempdir().unwrap();
    std::fs::copy(
        live.path().join("index.db"),
        restored.path().join("index.db"),
    )
    .unwrap();
    for n in 0..5 {
        write_row(live.path(), &format!("lost{n}"));
    }
    let (_, cursor) = open_backend(live.path()).changes(None).await.unwrap();

    write_row(restored.path(), "after-restore.txt");
    let backend = open_backend(restored.path());
    let names = names_after(&backend, &cursor).await;
    assert!(
        names.contains(&"after-restore.txt".to_string()),
        "the row written after the restore is missing from {names:?}",
    );
}
