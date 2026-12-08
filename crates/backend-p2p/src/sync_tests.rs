//! Test module for `sync.rs`, split out to keep the
//! parent file under the source-length cap. Declared from there via
//! `#[cfg(test)] #[path = "sync_tests.rs"] mod tests;`, so it stays a child
//! module with full access to the parent's private items.

use super::merge::incoming_wins_conflict;
use super::*;
use cascade_p2p::framed::MAX_FRAME_BODY;
use cascade_p2p::identity::DeviceIdentity;
use cascade_p2p::protocol::encode_message;
use tempfile::tempdir;

fn make_engine(folder_id: &str) -> (tempfile::TempDir, SyncEngine) {
    let dir = tempdir().unwrap();
    let index = Arc::new(FolderIndex::open(&dir.path().join("idx.db")).unwrap());
    let blocks = Arc::new(BlockStore::new(&dir.path().join("blocks")).unwrap());
    let identity = DeviceIdentity::generate().unwrap();
    let engine = SyncEngine::new(folder_id.to_string(), index, blocks, identity);
    (dir, engine)
}

/// Two engines on loopback. A uploads a file, B should see it in
/// its index after the `IndexUpdate` broadcast.
#[tokio::test]
async fn upload_propagates_via_index_update() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    // Let the handshake settle.
    tokio::time::sleep(Duration::from_millis(150)).await;

    // Upload on A by inserting directly into A's index; A's index sender for
    // the session to B sends it.
    let entry = IndexEntry {
        block_size: None,
        path: "hello.txt".to_string(),
        is_dir: false,
        size: 11,
        modified: 1_700_000_000,
        block_hashes: vec![0u8; 32],
        deleted: false,
        row_version: 0,
        version: Vec::new(),
    };
    engine_a.index.upsert(&entry).unwrap();

    // Wait for B to receive the IndexUpdate.
    for _ in 0..40 {
        if engine_b.index.get("hello.txt").unwrap().is_some() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("hello.txt did not appear in B's index");
}

/// Block-level fetch round trip. A has a block, B requests it.
#[tokio::test]
async fn fetch_block_from_peer() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    // Pre-populate A's block store.
    let data = b"the quick brown fox jumps over the lazy dog".repeat(10);
    let hash = BlockHash::from_data(&data);
    engine_a.blocks.store_block(&hash, &data).await.unwrap();

    let (_cancel_tx_a, cancel_rx_a) = tokio::sync::watch::channel(false);
    let (addr_a, _a_task) = engine_a
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_a)
        .await
        .unwrap();
    engine_b
        .connect_to(Peer {
            device_id: engine_a.device_id().to_string(),
            address: addr_a,
        })
        .await
        .unwrap();

    // Let the handshake settle so the peer handle is registered.
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let peers = engine_b.peers.lock().await;
        if peers.contains_key(engine_a.device_id()) {
            break;
        }
    }

    let fetched = engine_b
        .fetch_block(
            "anything.bin",
            0,
            u32::try_from(data.len()).unwrap(),
            hash.0,
        )
        .await
        .expect("expected to fetch block from peer");
    assert_eq!(fetched, data);
}

/// Two concurrent block requests against the same peer must each
/// get a distinct `request_id` and must each receive the right
/// payload — no Response can be misrouted by FIFO order.
#[tokio::test]
async fn request_block_uses_distinct_request_ids_concurrently() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    // Two distinct blocks on A's store.
    let data_x = vec![0xAAu8; 4096];
    let data_y = vec![0xBBu8; 4096];
    let hash_x = BlockHash::from_data(&data_x);
    let hash_y = BlockHash::from_data(&data_y);
    engine_a.blocks.store_block(&hash_x, &data_x).await.unwrap();
    engine_a.blocks.store_block(&hash_y, &data_y).await.unwrap();

    let (_cancel_tx_a, cancel_rx_a) = tokio::sync::watch::channel(false);
    let (addr_a, _a_task) = engine_a
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_a)
        .await
        .unwrap();
    engine_b
        .connect_to(Peer {
            device_id: engine_a.device_id().to_string(),
            address: addr_a,
        })
        .await
        .unwrap();

    // Wait for the peer handle to be registered.
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let peers = engine_b.peers.lock().await;
        if peers.contains_key(engine_a.device_id()) {
            break;
        }
    }

    // Fire both requests concurrently and assert both succeed with
    // the right bytes.
    let size = u32::try_from(data_x.len()).unwrap();
    let engine_b_x = engine_b.clone();
    let engine_b_y = engine_b.clone();
    let fut_x =
        tokio::spawn(async move { engine_b_x.fetch_block("x.bin", 0, size, hash_x.0).await });
    let fut_y =
        tokio::spawn(async move { engine_b_y.fetch_block("y.bin", 0, size, hash_y.0).await });

    let got_x = fut_x.await.unwrap().expect("expected X block");
    let got_y = fut_y.await.unwrap().expect("expected Y block");
    assert_eq!(got_x, data_x);
    assert_eq!(got_y, data_y);

    // The peer's id allocator must have advanced by at least two.
    let peers = engine_b.peers.lock().await;
    let handle = peers.get(engine_a.device_id()).unwrap();
    assert!(
        handle.next_request_id.load(Ordering::Relaxed) >= 2,
        "expected at least two ids consumed",
    );
}

#[tokio::test]
async fn merge_files_skips_when_local_dominates() {
    let (_dir, engine) = make_engine("f");
    // Local row carries a strictly newer vector for device 1.
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified: 2_000_000_000,
            block_hashes: vec![0u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 5)],
        })
        .unwrap();

    // Older-by-vector incoming row (`(1, 2)` < `(1, 5)`) must be ignored.
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "doc.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 99,
                modified: 1_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(1, 2)],
                },
                block_hashes: vec![[1u8; 32]],
            }],
            None,
        )
        .unwrap();
    let after = engine.index.get("doc.txt").unwrap().unwrap();
    assert_eq!(after.size, 10);
    assert_eq!(after.version, vec![(1, 5)]);
}

#[tokio::test]
async fn merge_files_takes_dominating_peer() {
    let (_dir, engine) = make_engine("f");
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified: 1_000_000_000,
            block_hashes: vec![0u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
    // Incoming dominates: `(1, 1)` is strictly less than `(1, 3)`.
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "doc.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 99,
                modified: 2_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(1, 3)],
                },
                block_hashes: vec![[1u8; 32]],
            }],
            None,
        )
        .unwrap();
    let after = engine.index.get("doc.txt").unwrap().unwrap();
    assert_eq!(after.size, 99);
    assert_eq!(after.modified, 2_000_000_000);
    assert_eq!(after.block_hashes, vec![1u8; 32]);
    assert_eq!(after.version, vec![(1, 3)]);
}

#[tokio::test]
async fn merge_files_noop_on_equal_vector() {
    let (_dir, engine) = make_engine("f");
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified: 1_000_000_000,
            block_hashes: vec![0u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1), (2, 2)],
        })
        .unwrap();
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "doc.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 99, // would be different content, but vector equals — skip
                modified: 2_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(1, 1), (2, 2)],
                },
                block_hashes: vec![[1u8; 32]],
            }],
            None,
        )
        .unwrap();
    let after = engine.index.get("doc.txt").unwrap().unwrap();
    assert_eq!(after.size, 10, "equal vectors are no-ops");
}

#[test]
fn conflict_copy_path_preserves_extension() {
    assert_eq!(
        conflict_copy_path("docs/report.txt", "7BHJ62FL", 1_700_000_000),
        "docs/report.conflict-7BHJ62FL-1700000000.txt",
    );
}

#[test]
fn conflict_copy_path_handles_no_extension() {
    assert_eq!(
        conflict_copy_path("README", "7BHJ62FL", 1_700_000_000),
        "README.conflict-7BHJ62FL-1700000000",
    );
}

#[test]
fn conflict_copy_path_handles_dot_prefixed_filename() {
    // A leading dot is a hidden-file marker, not an extension
    // separator — the whole `.gitignore` is the stem, so no
    // extension is preserved.
    assert_eq!(
        conflict_copy_path(".gitignore", "7BHJ62FL", 1_700_000_000),
        ".gitignore.conflict-7BHJ62FL-1700000000",
    );
}

#[test]
fn conflict_copy_path_splits_on_last_dot() {
    // Compound extensions like `.tar.gz` split on the LAST dot:
    // stem = `archive.tar`, ext = `gz`. The conflict marker lands
    // between them. Two-component restoration (`gunzip` then
    // `tar -xf`) still recognises the file shape.
    assert_eq!(
        conflict_copy_path("archive.tar.gz", "7BHJ62FL", 1_700_000_000),
        "archive.tar.conflict-7BHJ62FL-1700000000.gz",
    );
}

/// A displaced local row is kept at a sibling path named after its own
/// content and modified time, with its extension, size and blocks intact.
#[tokio::test]
async fn persist_conflict_copy_names_the_copy_after_the_loser() {
    let (_dir, engine) = make_engine("f");
    seed_doc(&engine, 1_000_000_000, vec![(2, 1)], 7).await;
    engine
        .merge_files(
            "peer-test",
            &[concurrent_row(2_000_000_000, vec![(1, 1)], 1)],
            None,
        )
        .unwrap();
    let expected = conflict_copy_path("doc.txt", &conflict_content_id(&[7u8; 32]), 1_000_000_000);
    let copy = engine.index.get(&expected).unwrap().expect("conflict copy");
    assert_eq!(copy.size, 10);
    assert_eq!(copy.block_hashes, vec![7u8; 32]);
    assert!(expected.ends_with("-1000000000.txt"), "{expected}");
}

/// A copy whose path already holds the loser's content (the same loser
/// preserved before) or a tombstone (a copy someone deleted) is not written
/// again.
#[tokio::test]
async fn persist_conflict_copy_leaves_an_existing_or_deleted_copy_alone() {
    let (_dir, engine) = make_engine("f");
    let loser = IndexEntry {
        block_size: None,
        path: "doc.txt".into(),
        is_dir: false,
        size: 10,
        modified: 100,
        block_hashes: vec![7u8; 32],
        deleted: false,
        row_version: 0,
        version: vec![(2, 1)],
    };
    let first = engine
        .persist_conflict_copy("doc.txt", &loser)
        .unwrap()
        .unwrap();
    assert!(
        engine
            .persist_conflict_copy("doc.txt", &loser)
            .unwrap()
            .is_none()
    );
    engine.index.mark_deleted(&first.path).unwrap();
    assert!(
        engine
            .persist_conflict_copy("doc.txt", &loser)
            .unwrap()
            .is_none()
    );
    assert!(engine.index.get(&first.path).unwrap().unwrap().deleted);
}

#[tokio::test]
async fn seed_peer_names_round_trips_via_peer_name_lookup() {
    let (_dir, engine) = make_engine("f");
    engine
        .seed_peer_names(vec![
            ("AAAAA".to_string(), "home-laptop".to_string()),
            // An empty value is ignored — the absence is preserved.
            ("BBBBB".to_string(), String::new()),
        ])
        .await;
    assert_eq!(
        engine.peer_name("AAAAA").await.as_deref(),
        Some("home-laptop"),
    );
    assert!(engine.peer_name("BBBBB").await.is_none());
    assert!(engine.peer_name("CCCCC").await.is_none());
}

#[tokio::test]
async fn merge_files_concurrent_edit_accepts_incoming() {
    let (_dir, engine) = make_engine("f");
    // Local row bumped by device 1; incoming row bumped by device 2.
    // Neither dominates — concurrent edit on disconnected peers.
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified: 1_000_000_000,
            block_hashes: vec![0u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
    hold(&engine, &[0u8; 32]).await;
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "doc.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 99,
                modified: 2_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(2, 1)],
                },
                block_hashes: vec![[1u8; 32]],
            }],
            None,
        )
        .unwrap();
    let after = engine.index.get("doc.txt").unwrap().unwrap();
    // The incoming row overwrites the original (matching the
    // ordering chosen by merge_files on the concurrent branch);
    // the version vector must merge both counters so a third peer
    // sees the full history. Separately, the conflict-copy path
    // covered by `merge_files_persists_conflict_copy` ensures the
    // displaced local content is preserved at a sibling path.
    assert_eq!(after.size, 99);
    assert!(
        after.version.iter().any(|(id, _)| *id == 1),
        "local device counter must survive the merge"
    );
    assert!(
        after.version.iter().any(|(id, _)| *id == 2),
        "remote device counter must be present after the merge"
    );
}

/// A concurrent row as a peer would send it: content `marker`, modified at
/// `modified`, with version vector `version`.
fn concurrent_row(modified: i64, version: Vec<(u64, u64)>, marker: u8) -> FileInfo {
    FileInfo {
        name: "doc.txt".into(),
        file_type: FILE_TYPE_FILE,
        size: 99,
        modified,
        sequence: 0,
        block_size: 128 * 1024,
        deleted: false,
        invalid: false,
        no_permissions: false,
        version: Version { counters: version },
        block_hashes: vec![[marker; 32]],
    }
}

impl SyncEngine {
    /// Write the conflict copy [`SyncEngine::plan_conflict_copy`] plans for
    /// `loser`, as conflict resolution does, and return it.
    fn persist_conflict_copy(
        &self,
        original_path: &str,
        loser: &IndexEntry,
    ) -> Result<Option<IndexEntry>> {
        let written = self.index.write_atomically(|write| {
            Ok(self
                .plan_conflict_copy(original_path, loser, &|path| write.get(path))?
                .into_iter()
                .collect())
        })?;
        Ok(written.into_iter().next())
    }
}

/// Store a stand-in block under each 32-byte hash in `hashes`, so the
/// version they belong to counts as held here.
async fn hold(engine: &SyncEngine, hashes: &[u8]) {
    for chunk in hashes.chunks_exact(32) {
        let hash = BlockHash(chunk.try_into().unwrap());
        engine.blocks.store_block(&hash, b"held").await.unwrap();
    }
}

/// Seed `doc.txt` locally with content `marker`, its block held here.
async fn seed_doc(engine: &SyncEngine, modified: i64, version: Vec<(u64, u64)>, marker: u8) {
    hold(engine, &[marker; 32]).await;
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified,
            block_hashes: vec![marker; 32],
            deleted: false,
            row_version: 0,
            version,
        })
        .unwrap();
}

/// On equal modified times the tie is broken on the content: the incoming
/// row's is the greater, so it wins, the local row becomes a conflict copy,
/// and the row takes both histories.
#[tokio::test]
async fn merge_files_merges_version_vectors_when_incoming_wins_tie() {
    let (_dir, engine) = make_engine("f");
    seed_doc(&engine, 100, vec![(2, 1)], 0).await;
    let resolved = engine
        .merge_files("peer-test", &[concurrent_row(100, vec![(1, 1)], 1)], None)
        .unwrap()
        .resolved;
    let row = engine.index.get("doc.txt").unwrap().unwrap();
    assert_eq!(row.block_hashes, vec![1u8; 32], "incoming content must win");
    assert_eq!(
        row.version,
        vec![(1, 1), (2, 1)],
        "both counters must survive"
    );
    assert!(
        resolved.iter().any(|e| e.path == "doc.txt"),
        "the merged row must be returned for broadcast"
    );
    assert!(
        resolved.iter().any(|e| e.path.starts_with("doc.conflict-")),
        "the conflict copy must be returned for broadcast"
    );
}

/// A local row that wins the conflict keeps its content, and the incoming
/// loser is kept here as a conflict copy: the peer that sent it may never
/// receive the winner (it may write but not read), so its edit must not rely
/// on that peer to preserve it. The winner takes both histories, so it
/// supersedes the loser on every node, and both rows go out.
#[tokio::test]
async fn merge_files_local_winner_keeps_the_incoming_loser_as_a_copy() {
    for (local_modified, incoming_modified) in [
        // Newer local modification time.
        (200, 100),
        // Equal times: the local content (marker 2) is the greater.
        (100, 100),
    ] {
        let (_dir, engine) = make_engine("f");
        let local_version = vec![(2, 1)];
        let incoming_version = vec![(1, 1)];
        seed_doc(&engine, local_modified, local_version.clone(), 2).await;
        hold(&engine, &[1u8; 32]).await;
        let incoming = concurrent_row(incoming_modified, incoming_version.clone(), 1);
        let outcome = engine.merge_files("peer-test", &[incoming], None).unwrap();
        let row = engine.index.get("doc.txt").unwrap().unwrap();
        assert_eq!(row.block_hashes, vec![2u8; 32], "the local content wins");
        let mut merged = Version {
            counters: local_version,
        };
        merged.merge(&Version {
            counters: incoming_version,
        });
        assert_eq!(
            row.version, merged.counters,
            "the winner takes both histories"
        );
        let copies: Vec<IndexEntry> = engine
            .index
            .list_children("")
            .unwrap()
            .into_iter()
            .filter(|e| e.path.starts_with("doc.conflict-"))
            .collect();
        assert_eq!(copies.len(), 1, "the incoming loser is kept");
        assert_eq!(copies[0].block_hashes, vec![1u8; 32]);
        assert!(outcome.accepted.is_empty());
        let resolved: Vec<&str> = outcome.resolved.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(resolved, vec![copies[0].path.as_str(), "doc.txt"]);
    }
}

/// A row already at a loser's copy path with other content (a file a user
/// named that way, or another loser whose content id collides) does not stop
/// the loser being kept: it goes to the next free path instead.
#[tokio::test]
async fn conflict_copy_is_kept_when_its_path_holds_other_content() {
    let (_dir, engine) = make_engine("f");
    let loser = IndexEntry {
        block_size: None,
        path: "doc.txt".into(),
        is_dir: false,
        size: 10,
        modified: 100,
        block_hashes: vec![7u8; 32],
        deleted: false,
        row_version: 0,
        version: vec![(2, 1)],
    };
    let first = engine
        .persist_conflict_copy("doc.txt", &loser)
        .unwrap()
        .unwrap();
    let mut occupant = first.clone();
    occupant.block_hashes = vec![9u8; 32];
    engine.index.upsert(&occupant).unwrap();
    let kept = engine
        .persist_conflict_copy("doc.txt", &loser)
        .unwrap()
        .expect("the loser is kept elsewhere");
    assert_ne!(kept.path, first.path);
    assert_eq!(kept.block_hashes, loser.block_hashes);
    assert!(
        engine
            .persist_conflict_copy("doc.txt", &loser)
            .unwrap()
            .is_none(),
        "once kept, the same loser is not copied again",
    );
}

/// Concurrent rows with identical content merge their histories without a
/// conflict copy.
#[tokio::test]
async fn merge_files_same_content_conflict_makes_no_copy() {
    let (_dir, engine) = make_engine("f");
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 99,
            modified: 100,
            block_hashes: vec![1u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(2, 1)],
        })
        .unwrap();
    engine
        .merge_files("peer-test", &[concurrent_row(200, vec![(1, 1)], 1)], None)
        .unwrap();
    let rows = engine.index.list_children("").unwrap();
    assert_eq!(rows.len(), 1, "no conflict copy for identical content");
    assert_eq!(rows[0].version, vec![(1, 1), (2, 1)]);
}

/// One node that loses two different conflicts on the same path within one
/// second keeps both losers: their copies must not share a path.
#[tokio::test]
async fn conflict_copies_of_different_losers_in_one_second_both_survive() {
    let (_dir, engine) = make_engine("f");
    seed_doc(&engine, 100, vec![(2, 1)], 7).await;
    engine
        .merge_files("peer-test", &[concurrent_row(200, vec![(1, 1)], 1)], None)
        .unwrap();
    // A second, unrelated loser at the same path with the same modified time.
    seed_doc(&engine, 100, vec![(3, 1)], 8).await;
    engine
        .merge_files("peer-test", &[concurrent_row(200, vec![(4, 1)], 2)], None)
        .unwrap();
    let mut copies: Vec<Vec<u8>> = engine
        .index
        .list_children("")
        .unwrap()
        .into_iter()
        .filter(|e| e.path.starts_with("doc.conflict-"))
        .map(|e| e.block_hashes)
        .collect();
    copies.sort();
    assert_eq!(copies, vec![vec![7u8; 32], vec![8u8; 32]]);
}

/// Every node that preserves the same loser names its copy identically, so
/// the copies meet at one path instead of multiplying.
#[tokio::test]
async fn conflict_copy_path_depends_only_on_the_loser() {
    let (_dir_a, a) = make_engine("f");
    let (_dir_b, b) = make_engine("f");
    assert_ne!(a.device_id(), b.device_id());
    let loser = IndexEntry {
        block_size: None,
        path: "doc.txt".into(),
        is_dir: false,
        size: 10,
        modified: 100,
        block_hashes: vec![7u8; 32],
        deleted: false,
        row_version: 0,
        version: vec![(2, 1)],
    };
    let on_a = a.persist_conflict_copy("doc.txt", &loser).unwrap().unwrap();
    let on_b = b.persist_conflict_copy("doc.txt", &loser).unwrap().unwrap();
    assert_eq!(on_a.path, on_b.path);
}

/// The rule picks exactly one winner for any concurrent pair, whichever
/// side evaluates it.
/// Three concurrent versions of one path with the same modification time,
/// met in every order. Their vectors are chosen so that a tie-break on
/// version vectors picks different winners depending on which two meet
/// first (merging raises a counter below the one that decided the other
/// pair); every order must end with the same content and the same copies.
#[tokio::test]
async fn concurrent_edits_pick_one_winner_whatever_the_arrival_order() {
    let versions: [(Vec<(u64, u64)>, u8); 3] = [
        (vec![(1, 1), (4, 1)], 10),
        (vec![(2, 5)], 20),
        (vec![(1, 1), (3, 1)], 30),
    ];
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut outcomes = Vec::new();
    for order in orders {
        let (_dir, engine) = make_engine("f");
        for (_, marker) in &versions {
            hold(&engine, &[*marker; 32]).await;
        }
        let [first, second, third] = order.map(|i| &versions[i]);
        seed_doc(&engine, 100, first.0.clone(), first.1).await;
        for (version, marker) in [second, third] {
            engine
                .merge_files(
                    "peer-test",
                    &[concurrent_row(100, version.clone(), *marker)],
                    None,
                )
                .unwrap();
        }
        let doc = engine.index.get("doc.txt").unwrap().unwrap().block_hashes;
        let mut copies: Vec<Vec<u8>> = engine
            .index
            .list_children("")
            .unwrap()
            .into_iter()
            .filter(|e| e.path.starts_with("doc.conflict-"))
            .map(|e| e.block_hashes)
            .collect();
        copies.sort();
        outcomes.push((order, doc, copies));
    }
    let (_, first_doc, first_copies) = &outcomes[0];
    for (order, doc, copies) in &outcomes {
        assert_eq!(
            (doc, copies),
            (first_doc, first_copies),
            "arrival order {order:?} picked another winner",
        );
    }
}

/// A conflict whose loser's blocks are not held here takes the winner at
/// once, so the newer edit shows even with the loser's device away; only the
/// loser's copy waits, and no copy row exists until its content is held. The
/// wait survives a restart, and the copy is written once the blocks are.
#[tokio::test]
async fn a_losers_copy_waits_for_its_blocks_but_the_winner_does_not() {
    let dir = tempdir().unwrap();
    let open = || {
        let index = Arc::new(FolderIndex::open(&dir.path().join("idx.db")).unwrap());
        let blocks = Arc::new(BlockStore::new(&dir.path().join("blocks")).unwrap());
        SyncEngine::new(
            "f".into(),
            index,
            blocks,
            DeviceIdentity::generate().unwrap(),
        )
    };
    let engine = open();
    // The local row is the older edit, whose blocks this node never held.
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified: 100,
            block_hashes: vec![1u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
    let outcome = engine
        .merge_files("peer-test", &[concurrent_row(200, vec![(2, 1)], 2)], None)
        .unwrap();
    let row = engine.index.get("doc.txt").unwrap().unwrap();
    assert_eq!(
        row.block_hashes,
        vec![2u8; 32],
        "the newer edit shows at once"
    );
    assert_eq!(
        row.version,
        vec![(2, 1)],
        "under its own vector, so the loser's holders still keep a copy"
    );
    assert_eq!(outcome.resolved.len(), 1, "only the winner is written");
    assert_eq!(
        engine.index.list_children("").unwrap().len(),
        1,
        "no copy row yet"
    );
    drop(engine);

    let engine = open();
    assert_eq!(engine.index.pending_copies().unwrap().len(), 1);
    engine.retry_pending_copies().await.unwrap();
    assert_eq!(
        engine.index.list_children("").unwrap().len(),
        1,
        "still no copy: no peer has the blocks"
    );
    engine.index.make_pending_copies_due().unwrap();
    hold(&engine, &[1u8; 32]).await;
    assert!(engine.retry_pending_copies().await.unwrap());
    assert!(engine.index.pending_copies().unwrap().is_empty());
    let copy = engine
        .index
        .list_children("")
        .unwrap()
        .into_iter()
        .find(|e| e.path.starts_with("doc.conflict-"))
        .expect("the loser's copy is written once its blocks are held");
    assert_eq!(copy.block_hashes, vec![1u8; 32]);
    assert_eq!(
        engine.index.get("doc.txt").unwrap().unwrap().version,
        vec![(1, 1), (2, 1)],
        "the merged vector is written with the copy"
    );
}

/// A copy whose blocks no peer serves is backed off, so later passes do not
/// spend their fetch budget on it, and a copy whose blocks are held is
/// written whatever the budget.
#[tokio::test]
async fn unfetchable_copies_back_off_and_held_ones_are_written_for_free() {
    let (_dir, engine) = make_engine("f");
    let loser = |marker: u8| IndexEntry {
        block_size: None,
        path: format!("doc-{marker}.txt"),
        is_dir: false,
        size: 10,
        modified: 100,
        block_hashes: vec![marker; 32],
        deleted: false,
        row_version: 0,
        version: vec![(1, 1)],
    };
    engine
        .index
        .write_atomically(|write| {
            write.defer_copy(loser(1));
            write.defer_copy(loser(2));
            Ok(Vec::new())
        })
        .unwrap();
    hold(&engine, &[2u8; 32]).await;
    engine.retry_pending_copies().await.unwrap();
    let pending = engine.index.pending_copies().unwrap();
    assert_eq!(pending.len(), 1, "the held copy was written");
    assert_eq!(pending[0].attempts, 1);
    assert!(pending[0].next_attempt > unix_timestamp_seconds());
    engine.retry_pending_copies().await.unwrap();
    assert_eq!(
        engine.index.pending_copies().unwrap()[0].attempts,
        1,
        "a backed-off copy is not tried again before it is due"
    );
}

/// A decision made under `write_atomically` cannot be overtaken: a write
/// attempted while it runs waits, and lands after it, so the decision never
/// overwrites a row it did not see.
#[tokio::test]
async fn a_write_waits_for_an_atomic_decision_in_progress() {
    let (_dir, engine) = make_engine("f");
    let index = engine.index.clone();
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let writer = std::thread::spawn(move || {
        started_rx.recv().unwrap();
        index
            .upsert(&IndexEntry {
                block_size: None,
                path: "doc.txt".into(),
                is_dir: false,
                size: 1,
                modified: 0,
                block_hashes: vec![9u8; 32],
                deleted: false,
                row_version: 0,
                version: vec![(9, 1)],
            })
            .unwrap()
    });
    let written = engine
        .index
        .write_atomically(|write| {
            started_tx.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(200));
            assert!(write.get("doc.txt")?.is_none(), "the other write waited");
            Ok(vec![IndexEntry {
                block_size: None,
                path: "doc.txt".into(),
                is_dir: false,
                size: 1,
                modified: 0,
                block_hashes: vec![1u8; 32],
                deleted: false,
                row_version: 0,
                version: vec![(1, 1)],
            }])
        })
        .unwrap();
    let later = writer.join().unwrap();
    assert!(
        later > written[0].row_version,
        "the other write landed after"
    );
}

/// A conflict whose merged vector would exceed the limit leaves the local
/// row as it is rather than store a vector no peer could be sent.
#[tokio::test]
async fn a_conflict_whose_merged_vector_is_too_long_keeps_the_local_row() {
    let (_dir, engine) = make_engine("f");
    let full: Vec<(u64, u64)> = (0..u64::from(cascade_p2p::protocol::MAX_VERSION_COUNTERS))
        .map(|id| (id, 1))
        .collect();
    seed_doc(&engine, 100, full.clone(), 1).await;
    hold(&engine, &[2u8; 32]).await;
    let outcome = engine
        .merge_files(
            "peer-test",
            &[concurrent_row(200, vec![(u64::MAX, 1)], 2)],
            None,
        )
        .unwrap();
    assert!(outcome.accepted.is_empty() && outcome.resolved.is_empty());
    let row = engine.index.get("doc.txt").unwrap().unwrap();
    assert_eq!(row.version, full);
    assert_eq!(row.block_hashes, vec![1u8; 32]);
}

#[test]
fn incoming_wins_conflict_is_antisymmetric() {
    let cases: [(i64, Vec<(u64, u64)>, i64, Vec<(u64, u64)>); 4] = [
        (100, vec![(1, 1)], 100, vec![(2, 1)]),
        (100, vec![(1, 2), (3, 1)], 100, vec![(1, 2), (2, 1)]),
        (100, vec![(5, 1)], 200, vec![(1, 9)]),
        (300, vec![(1, 1), (2, 3)], 300, vec![(1, 2), (2, 4)]),
    ];
    for (a_modified, a_version, b_modified, b_version) in cases {
        let as_entry = |modified, version: &Vec<(u64, u64)>, marker: u8| IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 1,
            modified,
            block_hashes: vec![marker; 32],
            deleted: false,
            row_version: 0,
            version: version.clone(),
        };
        let a_wins_at_b = incoming_wins_conflict(
            &as_entry(b_modified, &b_version, 2),
            &concurrent_row(a_modified, a_version.clone(), 1),
        );
        let b_wins_at_a = incoming_wins_conflict(
            &as_entry(a_modified, &a_version, 1),
            &concurrent_row(b_modified, b_version.clone(), 2),
        );
        assert_ne!(
            a_wins_at_b, b_wins_at_a,
            "exactly one side must win: {a_version:?} vs {b_version:?}"
        );
    }
}

#[tokio::test]
async fn merge_files_ignores_directory_entries() {
    let (_dir, engine) = make_engine("f");
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "subdir".into(),
                file_type: FILE_TYPE_DIR,
                size: 0,
                modified: 1_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version::default(),
                block_hashes: vec![],
            }],
            None,
        )
        .unwrap();
    assert!(engine.index.get("subdir").unwrap().is_none());
}

#[tokio::test]
async fn merge_files_applies_dominating_tombstone() {
    let (_dir, engine) = make_engine("f");
    // Seed an undeleted local row with version `(1, 1)`.
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "doc.txt".into(),
            is_dir: false,
            size: 10,
            modified: 1_000_000_000,
            block_hashes: vec![0u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
    // Incoming tombstone dominates with `(1, 2)`.
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "doc.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 0,
                modified: 2_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: true,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(1, 2)],
                },
                block_hashes: vec![],
            }],
            None,
        )
        .unwrap();
    let after = engine.index.get("doc.txt").unwrap().unwrap();
    assert!(after.deleted, "row should be marked deleted");
    assert_eq!(after.version, vec![(1, 2)]);
}

#[tokio::test]
async fn merge_files_creates_tombstone_for_unknown_path() {
    let (_dir, engine) = make_engine("f");
    // No prior upsert for "gone.txt".
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "gone.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 0,
                modified: 1_700_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                block_hashes: vec![],
                deleted: true,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(7, 1)],
                },
            }],
            None,
        )
        .unwrap();
    let row = engine
        .index
        .get("gone.txt")
        .unwrap()
        .expect("tombstone row should exist");
    assert!(row.deleted);
    assert_eq!(row.modified, 1_700_000_000);
    assert_eq!(row.version, vec![(7, 1)]);
}

#[tokio::test]
async fn merge_files_skips_unknown_file_type() {
    let (_dir, engine) = make_engine("f");
    engine
        .merge_files(
            "peer-test",
            &[FileInfo {
                name: "weird".into(),
                file_type: 99,
                size: 1,
                modified: 1_000_000_000,
                sequence: 0,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version::default(),
                block_hashes: vec![[0u8; 32]],
            }],
            None,
        )
        .unwrap();
    assert!(engine.index.get("weird").unwrap().is_none());
}

/// BEP carries directories implicitly, so the sender passes directory rows
/// over and sends the rows after them.
#[tokio::test]
async fn index_sender_skips_directory_rows() {
    let (_dir, engine) = make_engine("f");
    let dir = IndexEntry {
        block_size: None,
        path: "subdir".into(),
        is_dir: true,
        size: 0,
        modified: 0,
        block_hashes: vec![],
        deleted: false,
        row_version: 0,
        version: Vec::new(),
    };
    engine.index.upsert(&dir).unwrap();
    seed_rows(&engine, 1);
    assert_eq!(opening_index_sequences(&engine, &[]).await, vec![2]);
}

/// `connect_to` should record the dialled peer in our `PeerBook`.
#[tokio::test]
async fn peer_book_records_outbound_connections() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    let book = engine_a.peer_book().read().await;
    let recorded = book
        .get(engine_b.device_id())
        .expect("B should be recorded in A's peer book");
    assert_eq!(recorded.addresses, vec![addr_b]);
    assert!(
        recorded.introduced_by.is_empty(),
        "manual contact should record no introducer"
    );
    assert!(
        recorded.last_seen > 0,
        "outbound connect should stamp last_seen with the contact time",
    );
}

/// `handle_inbound` should record the accepted peer in our `PeerBook`.
#[tokio::test]
async fn peer_book_records_inbound_connections() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    // The inbound handler records the peer asynchronously inside the
    // listener task; poll the peer book until A appears (or fail).
    let mut found_last_seen: Option<i64> = None;
    for _ in 0..40 {
        let book = engine_b.peer_book().read().await;
        if let Some(entry) = book.get(engine_a.device_id()) {
            found_last_seen = Some(entry.last_seen);
            break;
        }
        drop(book);
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let last_seen = found_last_seen.expect("A should be recorded in B's peer book");
    assert!(
        last_seen > 0,
        "inbound accept should stamp last_seen with the contact time",
    );
}

/// `current_gossip_snapshot` must carry the per-peer `last_seen`
/// stamped on each `KnownPeer`, not a single broadcast-time
/// timestamp. Build a book with two peers at known timestamps and
/// confirm both come back through the snapshot.
#[tokio::test]
async fn broadcast_gossip_uses_per_peer_last_seen() {
    let (_dir, engine) = make_engine("f");
    {
        let mut book = engine.peer_book.write().await;
        book.add_peer(
            "DEVICE-A".to_string(),
            vec!["127.0.0.1:22000".parse().unwrap()],
        );
        book.mark_seen("DEVICE-A", 1_700_000_000);
        book.add_peer(
            "DEVICE-B".to_string(),
            vec!["127.0.0.1:22001".parse().unwrap()],
        );
        book.mark_seen("DEVICE-B", 1_700_005_000);
    }
    let snapshot = engine.current_gossip_snapshot().await;
    assert_eq!(snapshot.len(), 2);
    let by_id: HashMap<&str, &GossipPeer> =
        snapshot.iter().map(|p| (p.device_id.as_str(), p)).collect();
    assert_eq!(
        by_id.get("DEVICE-A").unwrap().snapshot_unix_seconds,
        1_700_000_000,
        "snapshot must carry the per-peer last_seen, not a global stamp",
    );
    assert_eq!(
        by_id.get("DEVICE-B").unwrap().snapshot_unix_seconds,
        1_700_005_000,
    );
}

/// A peer learned via gossip but never directly contacted has a
/// `last_seen` of `0` and must be broadcast that way — we must not
/// fabricate a contact time we cannot vouch for.
#[tokio::test]
async fn gossip_introduced_peers_broadcast_with_zero_last_seen() {
    let (_dir, engine) = make_engine("f");
    {
        let mut book = engine.peer_book.write().await;
        // Simulate a peer learned solely through gossip — never
        // confirmed reachable by us.
        let message = cascade_p2p::wan::GossipMessage {
            peers: vec![cascade_p2p::wan::GossipPeer {
                device_id: "DEVICE-C".to_string(),
                addresses: vec!["127.0.0.1:22002".parse().unwrap()],
            }],
        };
        book.merge_gossip("INTRODUCER", engine.device_id(), &message);
    }
    let snapshot = engine.current_gossip_snapshot().await;
    let entry = snapshot
        .iter()
        .find(|p| p.device_id == "DEVICE-C")
        .expect("gossip-introduced peer should appear in snapshot");
    assert_eq!(
        entry.snapshot_unix_seconds, 0,
        "uncontacted peers must broadcast last_seen = 0",
    );
}

/// Peer-as-STUN over a real loopback handshake: A dials B. Only the
/// accepting side (B) observes a genuine NAT-mapped source — A's
/// ephemeral outbound port — so only B sends an `ObservedAddress`
/// frame. The connector (A) must NOT echo the address it dialled
/// (B's own listening address) back to B, so the listener must never
/// record its own listening address as a server-reflexive candidate.
///
/// Over loopback the source B observes for A is a `127.0.0.0/8`
/// address, which is not globally routable, so the scope filter in
/// `set_observed_external_addr` drops it at ingress. The net effect
/// is that neither side records a reflexive candidate — which is
/// exactly correct: a same-host observation conveys no public
/// reachability. (A routable observation is covered by
/// `set_observed_external_addr_rejects_non_routable_sources`.)
#[tokio::test]
async fn observed_address_flows_only_from_acceptor() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    // Let the handshake and any ObservedAddress frames settle.
    tokio::time::sleep(Duration::from_millis(300)).await;

    // The listener (B) must never record its own listening address as
    // a server-reflexive candidate. Before the fix, the connector
    // echoed the dialled address (exactly `addr_b`) back to B, which
    // folded it in as a bogus reflexive candidate. The connector now
    // sends nothing, so B holds no reflexive candidate at all.
    let b_reflexive = engine_b.observed_external_candidates().await;
    assert!(
        !b_reflexive.iter().any(|c| c.address == addr_b),
        "listener must not record its own listening address {addr_b} as a reflexive candidate, got {b_reflexive:?}",
    );
    assert!(
        b_reflexive.is_empty(),
        "acceptor sends no ObservedAddress on the outbound leg, so B records nothing, got {b_reflexive:?}",
    );

    // A's loopback source is observed by B and echoed back, but the
    // scope filter drops it because loopback is not globally routable.
    let a_reflexive = engine_a.observed_external_candidates().await;
    assert!(
        a_reflexive.is_empty(),
        "loopback observations are not globally routable and must be dropped, got {a_reflexive:?}",
    );
}

/// A reflexive candidate sourced from an observed address must appear
/// in the broadcast gossip frame as a self entry, and a fresh
/// receiver merging that frame must record the reflexive address in
/// its peer book.
#[tokio::test]
async fn observed_reflexive_address_propagates_through_gossip() {
    let (_dir, engine) = make_engine("f");
    let observed: SocketAddr = "203.0.113.7:51820".parse().unwrap();
    engine.set_observed_external_addr(observed).await;

    // The self entry carrying the reflexive address must appear in
    // the snapshot the broadcaster sends.
    let snapshot = engine.current_gossip_snapshot().await;
    let self_entry = snapshot
        .iter()
        .find(|p| p.device_id == engine.device_id())
        .expect("self entry with reflexive address must be in the gossip snapshot");
    assert!(
        self_entry
            .addresses
            .iter()
            .any(|a| a == &observed.to_string()),
        "the observed reflexive address must be advertised, got {:?}",
        self_entry.addresses,
    );

    // A receiver merging that frame must record the address. The
    // receiver is a different device, so the self-exclusion guard in
    // PeerBook::merge_gossip does not drop the broadcaster's entry.
    let (_dir_rx, receiver) = make_engine("f");
    receiver.merge_gossip(engine.device_id(), snapshot).await;
    let book = receiver.peer_book().read().await;
    let recorded = book
        .get(engine.device_id())
        .expect("receiver should record the broadcaster from the gossip frame");
    assert!(
        recorded.addresses.contains(&observed),
        "receiver must merge the reflexive address into the peer book, got {:?}",
        recorded.addresses,
    );
}

/// Recording the same observed address more than once must not
/// inflate the candidate set — repeated frames from several peers
/// reporting the same reflexive address collapse to one candidate.
#[tokio::test]
async fn set_observed_external_addr_deduplicates() {
    let (_dir, engine) = make_engine("f");
    let observed: SocketAddr = "203.0.113.7:51820".parse().unwrap();
    engine.set_observed_external_addr(observed).await;
    engine.set_observed_external_addr(observed).await;
    assert_eq!(engine.observed_external_candidates().await.len(), 1);
}

/// A peer on the same LAN (or the local host) observes a private,
/// loopback, or link-local source. Folding those into the reflexive
/// set would advertise an unreachable address to off-LAN peers as a
/// public mapping, so `set_observed_external_addr` must drop them at
/// ingress and store nothing.
#[tokio::test]
async fn set_observed_external_addr_rejects_non_routable_sources() {
    let (_dir, engine) = make_engine("f");
    for raw in [
        "127.0.0.1:51820",      // IPv4 loopback
        "10.0.0.5:51820",       // RFC1918 10/8
        "172.16.3.4:51820",     // RFC1918 172.16/12
        "192.168.1.20:51820",   // RFC1918 192.168/16
        "169.254.10.10:51820",  // IPv4 link-local
        "0.0.0.0:51820",        // unspecified
        "[::1]:51820",          // IPv6 loopback
        "[fe80::1]:51820",      // IPv6 link-local
        "[fc00::1]:51820",      // IPv6 unique-local (fc00::/8)
        "[fd12:3456::1]:51820", // IPv6 unique-local (fd00::/8)
        "[::]:51820",           // IPv6 unspecified
    ] {
        let observed: SocketAddr = raw.parse().unwrap();
        engine.set_observed_external_addr(observed).await;
        assert!(
            engine.observed_external_candidates().await.is_empty(),
            "non-routable observed source {raw} must not be stored as a reflexive candidate",
        );
    }

    // A genuinely routable observation is still recorded.
    let routable: SocketAddr = "198.51.100.7:51820".parse().unwrap();
    engine.set_observed_external_addr(routable).await;
    let stored = engine.observed_external_candidates().await;
    assert_eq!(
        stored.len(),
        1,
        "a globally-routable observed source must be recorded, got {stored:?}",
    );
}

#[tokio::test]
async fn entry_to_file_info_rejects_partial_hash() {
    let entry = IndexEntry {
        block_size: None,
        path: "bad.txt".into(),
        is_dir: false,
        size: 1,
        modified: 0,
        block_hashes: vec![0u8; 31], // not a multiple of 32
        deleted: false,
        row_version: 0,
        version: Vec::new(),
    };
    let err = entry_to_file_info(&entry).unwrap_err();
    assert!(err.to_string().contains("partial hash"));
}

#[tokio::test]
async fn merge_files_advances_peer_max_sequence() {
    let (_dir, engine) = make_engine("f");
    engine
        .merge_files(
            "peer-x",
            &[
                FileInfo {
                    name: "a.txt".into(),
                    file_type: FILE_TYPE_FILE,
                    size: 1,
                    modified: 0,
                    sequence: 7,
                    block_size: 128 * 1024,
                    deleted: false,
                    invalid: false,
                    no_permissions: false,
                    version: Version {
                        counters: vec![(1, 1)],
                    },
                    block_hashes: vec![[0u8; 32]],
                },
                FileInfo {
                    name: "b.txt".into(),
                    file_type: FILE_TYPE_FILE,
                    size: 1,
                    modified: 0,
                    sequence: 15,
                    block_size: 128 * 1024,
                    deleted: false,
                    invalid: false,
                    no_permissions: false,
                    version: Version {
                        counters: vec![(1, 1)],
                    },
                    block_hashes: vec![[0u8; 32]],
                },
            ],
            None,
        )
        .unwrap();
    assert_eq!(engine.index.peer_index("peer-x").unwrap().max_sequence, 15);
}

#[tokio::test]
async fn merge_files_does_not_regress_peer_max_sequence() {
    let (_dir, engine) = make_engine("f");
    // Seed: peer reports a high watermark first.
    engine
        .index
        .advance_peer_max_sequence("peer-x", 100)
        .unwrap();
    // A later batch with a lower max sequence must NOT overwrite
    // the prior value — frame reordering should never regress
    // the cursor.
    engine
        .merge_files(
            "peer-x",
            &[FileInfo {
                name: "late.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 1,
                modified: 0,
                sequence: 4,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: false,
                version: Version {
                    counters: vec![(1, 1)],
                },
                block_hashes: vec![[0u8; 32]],
            }],
            None,
        )
        .unwrap();
    assert_eq!(
        engine.index.peer_index("peer-x").unwrap().max_sequence,
        100,
        "out-of-order frames must not regress the cursor",
    );
}

/// Seed `count` rows into `engine`'s index, numbered 1 to `count`.
fn seed_rows(engine: &SyncEngine, count: usize) {
    for i in 0..count {
        write_row(engine, &format!("row-{i}.txt"));
    }
}

/// Write one small file row at `path`.
fn write_row(engine: &SyncEngine, path: &str) {
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: path.to_string(),
            is_dir: false,
            size: 1,
            modified: 0,
            block_hashes: vec![0u8; 32],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
}

/// Upper bound for an index frame the sender owes to arrive: a few `SQLite`
/// reads on an idle machine, with margin for a loaded runner.
const FRAME_WAIT: Duration = Duration::from_secs(5);

/// How long a test waits to conclude no further index frame is coming: many
/// times the few reads a sender makes after a wake-up.
const QUIET: Duration = Duration::from_millis(300);

/// Start the index sender of a session to `peer` answering `states`, with
/// index frame bodies of at most `budget` bytes, and return the session and
/// the receiver its frames arrive on.
fn start_sender(
    engine: &SyncEngine,
    peer: &str,
    states: &[IndexState],
    budget: usize,
) -> (Arc<IndexSession>, mpsc::Receiver<BepMessage>) {
    let (session, rx) = IndexSession::with_frame_budget(budget);
    engine
        .start_index_sender(peer, CallerAuthentication::TlsVerified, states, &session)
        .unwrap();
    (session, rx)
}

/// The next index frame, failing the test after [`FRAME_WAIT`].
async fn next_frame(rx: &mut mpsc::Receiver<BepMessage>) -> BepMessage {
    tokio::time::timeout(FRAME_WAIT, rx.recv())
        .await
        .expect("an index frame within the wait")
        .expect("the index sender to be running")
}

/// Whether no index frame arrives within [`QUIET`].
async fn no_frame(rx: &mut mpsc::Receiver<BepMessage>) -> bool {
    tokio::time::timeout(QUIET, rx.recv()).await.is_err()
}

/// The sequences of the rows an index frame carries.
fn frame_sequences(frame: &BepMessage) -> Vec<u64> {
    match frame {
        BepMessage::Index { files, .. } | BepMessage::IndexUpdate { files, .. } => {
            files.iter().map(|f| f.sequence).collect()
        }
        other => panic!("expected an index frame, got {other:?}"),
    }
}

/// Answer `states` as if a peer had sent them in its `ClusterConfig`, and
/// return the sequences of the rows in the opening `Index`.
async fn opening_index_sequences(engine: &SyncEngine, states: &[IndexState]) -> Vec<u64> {
    let (_session, mut rx) = start_sender(engine, "peer-x", states, MAX_FRAME_BODY);
    let frame = next_frame(&mut rx).await;
    assert!(
        matches!(frame, BepMessage::Index { .. }),
        "the first frame is the Index"
    );
    frame_sequences(&frame)
}

fn state(engine: &SyncEngine, device_id: &str, index_id: u64, max_sequence: u64) -> IndexState {
    IndexState {
        folder: engine.folder_id.clone(),
        device_id: device_id.to_string(),
        index_id,
        max_sequence,
    }
}

/// The peer holds this index up to sequence 2 under this index's id, so only
/// the rows after it are sent.
#[tokio::test]
async fn opening_index_sends_rows_after_the_sequence_the_peer_holds() {
    let (_dir, engine) = make_engine("f");
    seed_rows(&engine, 4);
    let ours = engine.device_id().to_string();
    let index_id = engine.index.index_id().unwrap();
    let held = state(&engine, &ours, index_id, 2);
    assert_eq!(opening_index_sequences(&engine, &[held]).await, vec![3, 4]);
}

/// The sequence the peer holds is measured against this index's numbering
/// alone: the sequence held here of the peer's index plays no part.
#[tokio::test]
async fn opening_index_ignores_the_sequence_held_of_the_peer() {
    let (_dir, engine) = make_engine("f");
    seed_rows(&engine, 3);
    engine.index.set_peer_index_id("peer-x", 99).unwrap();
    engine
        .index
        .advance_peer_max_sequence("peer-x", 50)
        .unwrap();
    let ours = engine.device_id().to_string();
    let index_id = engine.index.index_id().unwrap();
    let held = state(&engine, &ours, index_id, 1);
    assert_eq!(opening_index_sequences(&engine, &[held]).await, vec![2, 3]);
}

/// A peer that holds rows of another index under this device's id (this
/// index was reset since), or that announces nothing (it predates index
/// states), is sent the whole index.
#[tokio::test]
async fn opening_index_is_full_for_unknown_index_or_no_announcement() {
    let (_dir, engine) = make_engine("f");
    seed_rows(&engine, 3);
    let ours = engine.device_id().to_string();
    let other_id = engine.index.index_id().unwrap() ^ 0b10;
    let stale = state(&engine, &ours, other_id, 2);
    assert_eq!(
        opening_index_sequences(&engine, &[stale]).await,
        vec![1, 2, 3]
    );
    assert_eq!(opening_index_sequences(&engine, &[]).await, vec![1, 2, 3]);
}

/// A peer announcing a new id for its own index has been reset: what was
/// held of its old index no longer counts, so the next `ClusterConfig`
/// reports zero and the peer sends its index in full.
#[tokio::test]
async fn opening_index_restarts_held_sequence_when_peer_index_changes() {
    let (_dir, engine) = make_engine("f");
    engine.index.set_peer_index_id("peer-x", 5).unwrap();
    engine
        .index
        .advance_peer_max_sequence("peer-x", 40)
        .unwrap();
    let same = state(&engine, "peer-x", 5, 40);
    opening_index_sequences(&engine, &[same]).await;
    assert_eq!(engine.index.peer_index("peer-x").unwrap().max_sequence, 40);
    let reset = state(&engine, "peer-x", 6, 3);
    opening_index_sequences(&engine, &[reset]).await;
    let held = engine.index.peer_index("peer-x").unwrap();
    assert_eq!((held.index_id, held.max_sequence), (6, 0));
    let announced = engine.index_states_for("peer-x").unwrap();
    assert!(
        announced
            .iter()
            .any(|s| s.device_id == "peer-x" && s.index_id == 6 && s.max_sequence == 0)
    );
}

/// A [`DataAuthority`] whose read access can be switched while a sender
/// runs, and whose first answer can be held back to reorder racing callers.
struct SwitchableAuthority {
    read: AtomicBool,
    write_allowed: AtomicBool,
    hold_first: AtomicBool,
}

impl SwitchableAuthority {
    fn new(read: bool, write: bool) -> Arc<Self> {
        Arc::new(Self {
            read: AtomicBool::new(read),
            write_allowed: AtomicBool::new(write),
            hold_first: AtomicBool::new(false),
        })
    }
}

#[async_trait::async_trait]
impl DataAuthority for SwitchableAuthority {
    async fn data_access(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _presented_token: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<DataAccess> {
        if self.hold_first.swap(false, Ordering::SeqCst) {
            tokio::time::sleep(QUIET).await;
        }
        Ok(DataAccess {
            read: self.read.load(Ordering::SeqCst),
            write: self.write_allowed.load(Ordering::SeqCst),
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

/// Collect index frames until `count` rows have arrived.
async fn collect_rows(rx: &mut mpsc::Receiver<BepMessage>, count: usize) -> Vec<BepMessage> {
    let mut frames = Vec::new();
    let mut rows = 0;
    while rows < count {
        let frame = next_frame(rx).await;
        rows += frame_sequences(&frame).len();
        frames.push(frame);
    }
    frames
}

/// Writers racing each other (and an access check that holds the first
/// caller back) cannot make a later sequence reach a peer before an earlier
/// one: the peer's recorded sequence would then pass a row it lacks.
#[tokio::test]
async fn index_rows_reach_a_peer_in_sequence_order_under_concurrent_writers() {
    const WRITERS: usize = 8;
    const ROWS_EACH: usize = 25;
    let (_dir, engine) = make_engine("f");
    let authority = SwitchableAuthority::new(true, true);
    authority.hold_first.store(true, Ordering::SeqCst);
    engine.set_data_authority(authority).await;
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    let mut writers = Vec::new();
    for w in 0..WRITERS {
        let engine = engine.clone();
        writers.push(tokio::spawn(async move {
            for i in 0..ROWS_EACH {
                engine
                    .index
                    .upsert(&IndexEntry {
                        block_size: None,
                        path: format!("w{w}-{i}.txt"),
                        is_dir: false,
                        size: 1,
                        modified: 0,
                        block_hashes: vec![0u8; 32],
                        deleted: false,
                        row_version: 0,
                        version: vec![(1, 1)],
                    })
                    .unwrap();
                tokio::task::yield_now().await;
            }
        }));
    }
    for writer in writers {
        writer.await.unwrap();
    }
    let frames = collect_rows(&mut rx, WRITERS * ROWS_EACH).await;
    let sequences: Vec<u64> = frames.iter().flat_map(frame_sequences).collect();
    let expected: Vec<u64> = (1..=u64::try_from(WRITERS * ROWS_EACH).unwrap()).collect();
    assert_eq!(sequences, expected);
}

/// A row written while the peer may not read is sent, ahead of later rows,
/// once access returns: the peer is never handed a sequence past a row it
/// lacks.
#[tokio::test]
async fn rows_written_while_read_is_denied_follow_once_access_returns() {
    let (_dir, engine) = make_engine("f");
    let authority = SwitchableAuthority::new(false, true);
    engine.set_data_authority(authority.clone()).await;
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    let opening = next_frame(&mut rx).await;
    assert!(
        matches!(&opening, BepMessage::Index { files, .. } if files.is_empty()),
        "a read-denied peer is sent an empty Index, got {opening:?}",
    );
    write_row(&engine, "while-denied.txt");
    assert!(no_frame(&mut rx).await, "no rows reach a read-denied peer");
    authority.read.store(true, Ordering::SeqCst);
    write_row(&engine, "after-access.txt");
    let frames = collect_rows(&mut rx, 2).await;
    let sequences: Vec<u64> = frames.iter().flat_map(frame_sequences).collect();
    assert_eq!(sequences, vec![1, 2]);
}

/// Access can return with no write to wake the sender: the peer's next
/// `ClusterConfig` (re-presenting a token) wakes it at once.
#[tokio::test]
async fn access_returning_without_a_write_sends_rows_on_the_next_cluster_config() {
    let (_dir, engine) = make_engine("f");
    let authority = SwitchableAuthority::new(false, true);
    engine.set_data_authority(authority.clone()).await;
    let (session, mut rx) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    next_frame(&mut rx).await;
    seed_rows(&engine, 1);
    assert!(no_frame(&mut rx).await);
    authority.read.store(true, Ordering::SeqCst);
    engine
        .start_index_sender("peer-x", CallerAuthentication::TlsVerified, &[], &session)
        .unwrap();
    assert_eq!(frame_sequences(&next_frame(&mut rx).await), vec![1]);
}

/// With neither a write nor a `ClusterConfig` (a grant added on this node),
/// the denied sender asks again on its own and sends the rows.
#[tokio::test(start_paused = true)]
async fn access_returning_without_a_write_or_cluster_config_is_noticed() {
    let (_dir, engine) = make_engine("f");
    let authority = SwitchableAuthority::new(false, true);
    engine.set_data_authority(authority.clone()).await;
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    next_frame(&mut rx).await;
    seed_rows(&engine, 1);
    assert!(no_frame(&mut rx).await);
    authority.read.store(true, Ordering::SeqCst);
    let frame = tokio::time::timeout(index_sender::ACCESS_RECHECK_INTERVAL * 2, rx.recv())
        .await
        .expect("the sender to recheck access")
        .unwrap();
    assert_eq!(frame_sequences(&frame), vec![1]);
}

/// A peer cannot hold more of this index than this index has written: one
/// claiming to (this database restored from an older backup under the same
/// id) is sent the whole index.
#[tokio::test]
async fn opening_index_is_full_when_the_peer_claims_more_than_this_index_holds() {
    let (_dir, engine) = make_engine("f");
    seed_rows(&engine, 3);
    let ours = engine.device_id().to_string();
    let index_id = engine.index.index_id().unwrap();
    let ahead = state(&engine, &ours, index_id, 100);
    assert_eq!(
        opening_index_sequences(&engine, &[ahead]).await,
        vec![1, 2, 3]
    );
}

/// Every `ClusterConfig` on a session used to queue another whole index; only
/// the first starts the sender, the rest wake it.
#[tokio::test]
async fn repeated_cluster_config_sends_the_index_once() {
    let (_dir, engine) = make_engine("f");
    seed_rows(&engine, 2);
    let (session, mut rx) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    for _ in 0..4 {
        engine
            .start_index_sender("peer-x", CallerAuthentication::TlsVerified, &[], &session)
            .unwrap();
    }
    assert_eq!(frame_sequences(&next_frame(&mut rx).await), vec![1, 2]);
    assert!(no_frame(&mut rx).await, "only one Index is sent");
}

/// An index larger than one frame is sent as an `Index` followed by
/// `IndexUpdate`s, every one within the frame budget and the rows in order.
#[tokio::test]
async fn index_frames_stay_within_the_frame_budget() {
    const ROWS: usize = 50;
    const BUDGET: usize = 1024;
    let (_dir, engine) = make_engine("f");
    seed_rows(&engine, ROWS);
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], BUDGET);
    let frames = collect_rows(&mut rx, ROWS).await;
    assert!(frames.len() > 1, "the index spans several frames");
    for (i, frame) in frames.iter().enumerate() {
        assert_eq!(matches!(frame, BepMessage::Index { .. }), i == 0);
        let body = encode_message(frame).unwrap().len() - 4;
        assert!(body <= BUDGET, "frame {i} body {body} exceeds {BUDGET}");
    }
    let sequences: Vec<u64> = frames.iter().flat_map(frame_sequences).collect();
    let expected: Vec<u64> = (1..=u64::try_from(ROWS).unwrap()).collect();
    assert_eq!(sequences, expected);
}

/// At the real limit, rows whose hash lists together exceed one frame are
/// split across frames a receiver accepts.
#[tokio::test]
async fn opening_index_of_large_rows_fits_the_frame_limit() {
    const ROWS: usize = 4;
    let (_dir, engine) = make_engine("f");
    // Each block hash encodes as 36 bytes, so three of these rows fill a
    // frame.
    let hashes_per_row = MAX_FRAME_BODY / 36 / 3;
    for i in 0..ROWS {
        engine
            .index
            .upsert(&IndexEntry {
                block_size: None,
                path: format!("big-{i}.bin"),
                is_dir: false,
                size: 1,
                modified: 0,
                block_hashes: vec![0u8; 32 * hashes_per_row],
                deleted: false,
                row_version: 0,
                version: vec![(1, 1)],
            })
            .unwrap();
    }
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    let frames = collect_rows(&mut rx, ROWS).await;
    for frame in &frames {
        let body = encode_message(frame).unwrap().len() - 4;
        assert!(body <= MAX_FRAME_BODY, "frame body {body} over the limit");
    }
}

/// A row no frame can carry is never passed over: the rows before it are
/// sent, and sending stops there rather than move the peer's sequence past a
/// row it never received.
#[tokio::test]
async fn a_row_too_large_for_any_frame_stops_sending_before_it() {
    const BUDGET: usize = 512;
    let (_dir, engine) = make_engine("f");
    write_row(&engine, "before.txt");
    engine
        .index
        .upsert(&IndexEntry {
            block_size: None,
            path: "huge.bin".into(),
            is_dir: false,
            size: 1,
            modified: 0,
            block_hashes: vec![0u8; 32 * 64],
            deleted: false,
            row_version: 0,
            version: vec![(1, 1)],
        })
        .unwrap();
    write_row(&engine, "after.txt");
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], BUDGET);
    assert_eq!(frame_sequences(&next_frame(&mut rx).await), vec![1]);
    assert!(no_frame(&mut rx).await, "nothing past the unsendable row");
}

/// A local write whose row no frame could carry is refused.
#[tokio::test]
async fn a_row_too_large_for_any_frame_is_refused() {
    let (_dir, engine) = make_engine("f");
    let mut entry = IndexEntry {
        block_size: None,
        path: "fits.bin".into(),
        is_dir: false,
        size: 1,
        modified: 0,
        block_hashes: vec![0u8; 32],
        deleted: false,
        row_version: 0,
        version: vec![(1, 1)],
    };
    engine.check_row_fits_frame(&entry).unwrap();
    entry.block_hashes = vec![0u8; 32 * (MAX_FRAME_BODY / 36 + 1)];
    assert!(engine.check_row_fits_frame(&entry).is_err());
}

/// Read access is checked before every frame, not once per pass: once it
/// is withdrawn, the frames not yet queued are not sent.
#[tokio::test]
async fn read_access_withdrawn_mid_pass_stops_the_frames_after_it() {
    const ROWS: usize = 12;
    let (_dir, engine) = make_engine("f");
    let authority = SwitchableAuthority::new(true, true);
    engine.set_data_authority(authority.clone()).await;
    seed_rows(&engine, ROWS);
    // One row per frame, so the bounded queue fills after a few frames and
    // the sender waits there mid-pass.
    let (_session, mut rx) = start_sender(&engine, "peer-x", &[], 200);
    let first = next_frame(&mut rx).await;
    authority.read.store(false, Ordering::SeqCst);
    let mut rows = frame_sequences(&first).len();
    while let Ok(Some(frame)) = tokio::time::timeout(QUIET, rx.recv()).await {
        rows += frame_sequences(&frame).len();
    }
    assert!(
        rows < ROWS,
        "only frames checked before the withdrawal go, got {rows}"
    );
}

/// A row set aside because its peer could not write is sent again once it
/// can: the sequence reported back stays below it even after a later row
/// from that peer is taken, and the hold clears when a session that asked
/// from below it takes rows.
#[tokio::test]
async fn rows_set_aside_from_a_write_denied_peer_are_asked_for_again() {
    let (_dir, engine) = make_engine("f");
    let authority = SwitchableAuthority::new(true, false);
    engine.set_data_authority(authority.clone()).await;
    let reported = |engine: &SyncEngine| {
        engine
            .index_states_for("peer-x")
            .unwrap()
            .into_iter()
            .find(|s| s.device_id == "peer-x")
            .unwrap()
            .max_sequence
    };
    let row = |name: &str, sequence: u64| {
        let mut file = sample_file(name);
        file.sequence = sequence;
        file.version = Version {
            counters: vec![(7, sequence)],
        };
        file
    };
    let (first, _rx) = IndexSession::new();
    first.note_announced(0);
    let update = |files| BepMessage::IndexUpdate {
        folder: "f".into(),
        files,
    };
    deliver(&engine, "peer-x", update(vec![row("a.txt", 5)]), &first).await;
    authority.write_allowed.store(true, Ordering::SeqCst);
    deliver(&engine, "peer-x", update(vec![row("b.txt", 9)]), &first).await;
    assert_eq!(reported(&engine), 4, "the set-aside row is asked for again");
    // A session whose peer will not let this node read opens with an empty
    // Index: no row is taken, so the hold stays.
    let (empty, _rx) = IndexSession::new();
    empty.note_announced(reported(&engine));
    let index = BepMessage::Index {
        folder: "f".into(),
        files: Vec::new(),
    };
    deliver(&engine, "peer-x", index, &empty).await;
    assert_eq!(reported(&engine), 4, "an empty Index releases nothing");
    // A session that drops after a first frame ending below the held row
    // keeps the hold too.
    let (dropped, _rx) = IndexSession::new();
    dropped.note_announced(reported(&engine));
    deliver(&engine, "peer-x", update(vec![row("c.txt", 3)]), &dropped).await;
    assert_eq!(reported(&engine), 4, "rows below the hold release nothing");
    // A session that resends through the held row releases it.
    let (second, _rx) = IndexSession::new();
    second.note_announced(reported(&engine));
    deliver(
        &engine,
        "peer-x",
        update(vec![row("a.txt", 5), row("b.txt", 9)]),
        &second,
    )
    .await;
    assert!(engine.index.get("a.txt").unwrap().is_some());
    assert_eq!(reported(&engine), 9);
}

/// Only rows stored exactly as the peer sent them are remembered as its
/// echoes; a row the merge passes over leaves nothing behind.
#[tokio::test]
async fn rows_the_merge_passes_over_are_not_remembered_as_echoes() {
    let (_dir, engine) = make_engine("f");
    write_row(&engine, "a.txt");
    let mut newer = engine.index.get("a.txt").unwrap().unwrap();
    newer.version = vec![(1, 5)];
    engine.index.upsert(&newer).unwrap();
    let (session, _rx) = IndexSession::new();
    deliver(
        &engine,
        "peer-x",
        update_from("a.txt", vec![(1, 2)]),
        &session,
    )
    .await;
    assert_eq!(session.echoes_held(), 0);
    deliver(
        &engine,
        "peer-x",
        update_from("b.txt", vec![(7, 1)]),
        &session,
    )
    .await;
    assert_eq!(session.echoes_held(), 1);
}

/// Deliver `msg` from `peer` on the session `session`.
async fn deliver(engine: &SyncEngine, peer: &str, msg: BepMessage, session: &Arc<IndexSession>) {
    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    engine
        .handle_message(
            peer,
            CallerAuthentication::TlsVerified,
            msg,
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            session,
        )
        .await
        .unwrap();
}

fn update_from(name: &str, version: Vec<(u64, u64)>) -> BepMessage {
    let mut file = sample_file(name);
    file.version = Version { counters: version };
    BepMessage::IndexUpdate {
        folder: "f".into(),
        files: vec![file],
    }
}

/// A row a peer sent and this node stored unchanged goes to every other
/// peer but not back to the sender; once it changes here, the sender gets it.
#[tokio::test]
async fn accepted_rows_reach_every_peer_but_the_one_that_sent_them() {
    let (_dir, engine) = make_engine("f");
    let (from_x, mut to_x) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    let (_from_y, mut to_y) = start_sender(&engine, "peer-y", &[], MAX_FRAME_BODY);
    next_frame(&mut to_x).await;
    next_frame(&mut to_y).await;
    deliver(
        &engine,
        "peer-x",
        update_from("a.txt", vec![(7, 1)]),
        &from_x,
    )
    .await;
    assert_eq!(frame_sequences(&next_frame(&mut to_y).await), vec![1]);
    assert!(
        no_frame(&mut to_x).await,
        "the sender is not sent its own row"
    );
    let mut local = engine.index.get("a.txt").unwrap().unwrap();
    local.version = vec![(7, 1), (engine.device_short_id(), 1)];
    engine.index.upsert(&local).unwrap();
    assert_eq!(frame_sequences(&next_frame(&mut to_x).await), vec![2]);
}

/// Rows from a peer that may not write are quarantined, never merged, so no
/// index sender passes them on.
#[tokio::test]
async fn rows_from_a_write_denied_peer_are_not_forwarded() {
    let (_dir, engine) = make_engine("f");
    engine
        .set_data_authority(FixedDataAuthority::new(true, false))
        .await;
    let (from_x, _to_x) = start_sender(&engine, "peer-x", &[], MAX_FRAME_BODY);
    let (_from_y, mut to_y) = start_sender(&engine, "peer-y", &[], MAX_FRAME_BODY);
    next_frame(&mut to_y).await;
    deliver(
        &engine,
        "peer-x",
        update_from("a.txt", vec![(7, 1)]),
        &from_x,
    )
    .await;
    assert!(engine.index.get("a.txt").unwrap().is_none());
    assert!(
        no_frame(&mut to_y).await,
        "a quarantined row is not forwarded"
    );
}

/// A session ending removes its device's handle only while that handle is
/// its own: a newer session to the same device keeps its handle.
#[tokio::test]
async fn an_ended_session_leaves_a_newer_session_handle_in_place() {
    let (_dir, engine) = make_engine("f");
    let handle = |tx: &mpsc::UnboundedSender<BepMessage>| PeerHandle {
        caller_auth: CallerAuthentication::TlsVerified,
        peer_domains: vec![CapabilityDomain::Content],
        outbound: tx.clone(),
        pending: Arc::new(Mutex::new(HashMap::new())),
        manage_pending: Arc::new(Mutex::new(HashMap::new())),
        next_request_id: Arc::new(AtomicU64::new(0)),
    };
    let (older, _older_rx) = mpsc::unbounded_channel();
    let (newer, _newer_rx) = mpsc::unbounded_channel();
    engine
        .peers
        .lock()
        .await
        .insert("peer-x".into(), handle(&older));
    engine
        .peers
        .lock()
        .await
        .insert("peer-x".into(), handle(&newer));
    assert!(!engine.release_session_handle("peer-x", &older).await);
    assert!(engine.has_peer("peer-x").await, "the newer handle stays");
    assert!(engine.release_session_handle("peer-x", &newer).await);
    assert!(!engine.has_peer("peer-x").await);
}

#[tokio::test]
async fn merge_files_skips_invalid_entries() {
    let (_dir, engine) = make_engine("f");
    engine
        .merge_files(
            "peer-x",
            &[FileInfo {
                name: "midwrite.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 99,
                modified: 1_000_000_000,
                sequence: 1,
                block_size: 128 * 1024,
                deleted: false,
                invalid: true,
                no_permissions: false,
                version: Version {
                    counters: vec![(1, 1)],
                },
                block_hashes: vec![[1u8; 32]],
            }],
            None,
        )
        .unwrap();
    assert!(
        engine.index.get("midwrite.txt").unwrap().is_none(),
        "invalid entries must not be upserted",
    );
}

#[tokio::test]
async fn merge_files_skips_no_permissions_entries() {
    let (_dir, engine) = make_engine("f");
    engine
        .merge_files(
            "peer-x",
            &[FileInfo {
                name: "secret.txt".into(),
                file_type: FILE_TYPE_FILE,
                size: 99,
                modified: 1_000_000_000,
                sequence: 1,
                block_size: 128 * 1024,
                deleted: false,
                invalid: false,
                no_permissions: true,
                version: Version {
                    counters: vec![(1, 1)],
                },
                block_hashes: vec![[1u8; 32]],
            }],
            None,
        )
        .unwrap();
    assert!(
        engine.index.get("secret.txt").unwrap().is_none(),
        "no_permissions entries must not be upserted",
    );
}

/// The accept loop must observe the `cancel` watch and exit. Without
/// this, dropping the `JoinHandle` would detach the task and leave
/// the loop running forever, pinning the cloned engine (and its
/// `Arc<FolderIndex>` / `Arc<BlockStore>`) past the backend's
/// lifetime.
#[tokio::test]
async fn start_listener_exits_on_cancel() {
    let (_dir, engine) = make_engine("f");
    let (cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let (_bound, handle) = engine
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();
    cancel_tx.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(2), handle)
        .await
        .expect("listener should exit within 2s of cancel")
        .expect("listener task should not panic");
}

// ── NAT traversal wiring ──

/// Synthesise a host candidate for tests that need a concrete
/// address+port without depending on the machine's real network
/// interface list.
fn fake_host_candidate(addr: SocketAddr, local_preference: u16) -> Candidate {
    Candidate::new(addr, CandidateKind::Host, local_preference)
}

#[test]
fn aggregate_candidates_folds_host_set_and_external_addr() {
    // A typical run: two host candidates from the interface walk
    // plus one server-reflexive candidate derived from the STUN
    // mapping. All three should be present in the output, sorted
    // by descending priority.
    let host_a = fake_host_candidate("192.0.2.1:22000".parse().unwrap(), u16::MAX);
    let host_b = fake_host_candidate("192.0.2.2:22000".parse().unwrap(), u16::MAX - 1);
    let external: SocketAddr = "203.0.113.5:42000".parse().unwrap();

    let aggregated = aggregate_candidates(vec![host_a, host_b], Some(external), Vec::new());

    assert_eq!(
        aggregated.len(),
        3,
        "host + host + srflx survives the merge"
    );
    // Host candidates outrank server-reflexive by type preference
    // (126 vs 100) — both hosts must come before the srflx.
    assert_eq!(aggregated[0].kind, CandidateKind::Host);
    assert_eq!(aggregated[1].kind, CandidateKind::Host);
    assert_eq!(aggregated[2].kind, CandidateKind::ServerReflexive);
    assert_eq!(aggregated[2].address, external);
}

#[test]
fn aggregate_candidates_sorts_by_descending_priority() {
    // The decision tree on the receiving end picks the highest
    // priority pair first; the gossiped order must reflect that so
    // a naïve scan does not have to re-sort.
    let host_high = fake_host_candidate("192.0.2.1:22000".parse().unwrap(), u16::MAX);
    let host_low = fake_host_candidate("192.0.2.2:22000".parse().unwrap(), 0);
    let external: SocketAddr = "203.0.113.5:42000".parse().unwrap();

    let aggregated = aggregate_candidates(
        vec![host_low, host_high], // Deliberately reversed input.
        Some(external),
        Vec::new(),
    );

    // The output must be priority-descending regardless of input
    // order — the highest-preference host first, the lowest host
    // second, and the server-reflexive last.
    assert!(aggregated[0].priority >= aggregated[1].priority);
    assert!(aggregated[1].priority >= aggregated[2].priority);
    assert_eq!(aggregated[0].address.ip().to_string(), "192.0.2.1");
    assert_eq!(aggregated[2].kind, CandidateKind::ServerReflexive);
}

#[test]
fn aggregate_candidates_dedupes_by_address_and_kind() {
    // Two host inputs at the same address+kind collapse to one;
    // a server-reflexive at the same address but different kind
    // survives because the dedupe key is the pair, not the address
    // alone.
    let addr: SocketAddr = "192.0.2.1:22000".parse().unwrap();
    let host_a = fake_host_candidate(addr, u16::MAX);
    let host_a_dup = fake_host_candidate(addr, u16::MAX);

    let aggregated = aggregate_candidates(vec![host_a, host_a_dup], Some(addr), Vec::new());

    assert_eq!(
        aggregated.len(),
        2,
        "duplicate host collapses but the srflx at the same address survives"
    );
    let kinds: Vec<_> = aggregated.iter().map(|c| c.kind).collect();
    assert!(kinds.contains(&CandidateKind::Host));
    assert!(kinds.contains(&CandidateKind::ServerReflexive));
}

#[test]
fn aggregate_candidates_handles_missing_external_addr() {
    // When NAT detection has not produced an external mapping yet
    // (or the host is on a public address), the aggregated set
    // contains only the host candidates and nothing else.
    let host = fake_host_candidate("192.0.2.1:22000".parse().unwrap(), u16::MAX);
    let aggregated = aggregate_candidates(vec![host], None, Vec::new());
    assert_eq!(aggregated.len(), 1);
    assert_eq!(aggregated[0].kind, CandidateKind::Host);
}

#[test]
fn aggregate_candidates_folds_extras_into_output() {
    // PeerReflexive / Relayed entries supplied via `extras` must
    // appear alongside the host + srflx set, sorted into the
    // priority order. No extras flow in production yet, but the
    // helper must honour them so a future round can wire them up
    // without changing the aggregation contract.
    let host = fake_host_candidate("192.0.2.1:22000".parse().unwrap(), u16::MAX);
    let relay_addr: SocketAddr = "198.51.100.7:3478".parse().unwrap();
    let relayed = Candidate::new(relay_addr, CandidateKind::Relayed, 0);

    let aggregated = aggregate_candidates(vec![host], None, vec![relayed]);

    assert_eq!(aggregated.len(), 2);
    assert_eq!(aggregated[0].kind, CandidateKind::Host);
    assert_eq!(aggregated[1].kind, CandidateKind::Relayed);
    assert_eq!(aggregated[1].address, relay_addr);
}

#[tokio::test]
async fn decide_connectivity_chooses_direct_when_both_peers_open() {
    // Two Open peers must end up Direct. Feeding a synthetic host
    // candidate through `aggregate_candidates` proves the decision
    // tree honours the priority sort: the dialler targets that
    // address rather than (say) a relay endpoint.
    let host_addr: SocketAddr = "127.0.0.1:22000".parse().unwrap();
    let candidates = aggregate_candidates(
        vec![fake_host_candidate(host_addr, u16::MAX)],
        None,
        Vec::new(),
    );
    let strategy = decide_connectivity(NatType::Open, NatType::Open, &candidates, &[], &[]);
    match strategy {
        ConnectivityStrategy::Direct { addr } => assert_eq!(addr, host_addr),
        other => panic!("expected Direct, got {other:?}"),
    }
}

#[tokio::test]
async fn local_external_addr_round_trips_via_setter() {
    // The background detection task calls `set_local_external_addr`
    // and the connection-time `gather_local_candidates` reads it
    // back. The round-trip is the contract under test here.
    let (_dir, engine) = make_engine("f");
    assert!(
        engine.local_external_addr().await.is_none(),
        "default is None until detection publishes a reading"
    );
    let external: SocketAddr = "203.0.113.5:42000".parse().unwrap();
    engine.set_local_external_addr(Some(external)).await;
    assert_eq!(engine.local_external_addr().await, Some(external));
}

#[test]
fn decide_connectivity_chooses_relay_when_both_symmetric_with_relay() {
    // Symmetric ↔ Symmetric is doomed for direct punch — the table
    // routes through Relay when one is configured. Without a
    // relay, falls back to a best-effort punch (covered by the
    // upstream `cascade_p2p::traversal` tests).
    let relay: SocketAddr = "198.51.100.7:3478".parse().unwrap();
    let strategy = decide_connectivity(NatType::Symmetric, NatType::Symmetric, &[], &[], &[relay]);
    assert_eq!(
        strategy,
        ConnectivityStrategy::Relay {
            route: RelayRoute::Operated { endpoint: relay }
        }
    );
}

#[tokio::test]
async fn recorded_peer_relay_is_preferred_over_operated_endpoint() {
    // A relay offer recorded on the engine must surface through
    // `peer_relays()` and, fed to `decide_connectivity` alongside an
    // operated endpoint for a Symmetric ↔ Symmetric pair, win.
    let (_dir, engine) = make_engine("f");
    let volunteer_addr: SocketAddr = "203.0.113.9:22000".parse().unwrap();
    engine
        .record_relay_offer("VOLUNTEER".to_owned(), vec![volunteer_addr])
        .await;

    let peer_relays = engine.peer_relays().await;
    assert_eq!(peer_relays.len(), 1);

    let operated: SocketAddr = "198.51.100.7:3478".parse().unwrap();
    let strategy = decide_connectivity(
        NatType::Symmetric,
        NatType::Symmetric,
        &[],
        &peer_relays,
        &[operated],
    );
    assert_eq!(
        strategy,
        ConnectivityStrategy::Relay {
            route: RelayRoute::Peer {
                device_id: "VOLUNTEER".to_owned(),
                address: volunteer_addr,
            }
        }
    );
}

/// End-to-end: a volunteer with a permissive policy and an `Open` NAT must
/// actually emit a `RelayOffer` on session setup, and the connecting peer
/// must record it so its `peer_relays()` becomes non-empty. This drives
/// real framed TLS sessions over loopback — the gap the unit tests left,
/// where `record_relay_offer` was only ever called directly.
#[tokio::test]
async fn volunteer_emits_relay_offer_on_session_setup() {
    let (_dir_v, volunteer) = make_engine("shared");
    let (_dir_a, requester) = make_engine("shared");

    volunteer.trust(requester.device_id().to_string()).await;
    requester.trust(volunteer.device_id().to_string()).await;

    // The volunteer is Open with the default Auto policy, so it should
    // advertise itself once its listener is bound (the offer addresses are
    // drawn from the bound host candidates, filtered to routable IPs).
    volunteer.set_local_nat_type(NatType::Open).await;

    let (_cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let (addr_v, _v_task) = volunteer
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();
    // Seed a routable external mapping so the offer set is non-empty even
    // though the loopback listener address itself is not globally routable.
    volunteer
        .set_local_external_addr(Some("203.0.113.7:22000".parse().unwrap()))
        .await;

    requester
        .connect_to(Peer {
            device_id: volunteer.device_id().to_string(),
            address: addr_v,
        })
        .await
        .unwrap();

    // Wait for the volunteer's handshake (which emits the RelayOffer) to
    // reach the requester and populate its peer-relay map.
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let relays = requester.peer_relays().await;
        if let Some(relay) = relays.first() {
            assert_eq!(relay.device_id, volunteer.device_id());
            assert!(
                relay
                    .addresses
                    .contains(&"203.0.113.7:22000".parse().unwrap()),
                "offer must carry the volunteer's routable endpoint",
            );
            return;
        }
    }
    panic!("requester never recorded the volunteer's relay offer");
}

/// A node whose policy is `Off` must never advertise, even with an `Open`
/// NAT and a routable endpoint — the connecting peer's `peer_relays()`
/// stays empty over a full session.
#[tokio::test]
async fn off_policy_volunteer_emits_no_relay_offer_over_session() {
    let (_dir_v, volunteer) = make_engine("shared");
    let volunteer = volunteer.with_relay_volunteer(RelayVolunteer::Off);
    let (_dir_a, requester) = make_engine("shared");

    volunteer.trust(requester.device_id().to_string()).await;
    requester.trust(volunteer.device_id().to_string()).await;
    volunteer.set_local_nat_type(NatType::Open).await;

    let (_cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let (addr_v, _v_task) = volunteer
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();
    volunteer
        .set_local_external_addr(Some("203.0.113.7:22000".parse().unwrap()))
        .await;

    requester
        .connect_to(Peer {
            device_id: volunteer.device_id().to_string(),
            address: addr_v,
        })
        .await
        .unwrap();

    // Give the handshake ample time, then confirm no offer was recorded.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        requester.peer_relays().await.is_empty(),
        "an Off-policy node must not advertise itself as a relay",
    );
}

/// Full two-hop relay: A reaches B by tunnelling through volunteer V, with
/// no direct A↔B connection. Proves bytes traverse A → V → B AND back:
/// the inner BEP handshake completes (ClusterConfig/Index both ways), an
/// `IndexUpdate` from A lands in B's index (forward), and A fetches a block
/// that only B holds (return), so a request/response round trip survives
/// the bidirectional bridge. The volunteer's bandwidth meter must also see
/// the relayed bytes — the live path it was previously bypassing.
#[tokio::test]
async fn two_hop_relay_carries_bep_session_both_ways() {
    let (_dir_v, volunteer) = make_engine("shared");
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    // Full trust mesh — every device must accept the others' TLS.
    for peer in [engine_a.device_id(), engine_b.device_id()] {
        volunteer.trust(peer.to_string()).await;
    }
    engine_a.trust(volunteer.device_id().to_string()).await;
    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(volunteer.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    // A block only B holds, so the return direction (B → A) is exercised
    // by a real Request/Response.
    let only_on_b = b"payload that only the target peer holds".repeat(4);
    let block_hash = BlockHash::from_data(&only_on_b);
    engine_b
        .blocks
        .store_block(&block_hash, &only_on_b)
        .await
        .unwrap();

    // The volunteer accepts inbound sessions; B and A both dial it.
    let (_cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let (addr_v, _v_task) = volunteer
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();

    // B connects to V first so the volunteer holds a live session to the
    // target before A asks to be bridged to it.
    engine_b
        .connect_to(Peer {
            device_id: volunteer.device_id().to_string(),
            address: addr_v,
        })
        .await
        .unwrap();
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if volunteer.has_peer(engine_b.device_id()).await {
            break;
        }
    }
    assert!(
        volunteer.has_peer(engine_b.device_id()).await,
        "volunteer must hold a session to the target before bridging",
    );

    // A asks the volunteer to bridge it to B. No direct A↔B link exists.
    engine_a
        .attempt_peer_relay(
            &Peer {
                device_id: engine_b.device_id().to_string(),
                address: "127.0.0.1:1".parse().unwrap(),
            },
            volunteer.device_id(),
            addr_v,
        )
        .await
        .unwrap();

    // Wait for the inner relayed session to register on both ends.
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if engine_a.has_peer(engine_b.device_id()).await
            && engine_b.has_peer(engine_a.device_id()).await
        {
            break;
        }
    }
    assert!(
        engine_a.has_peer(engine_b.device_id()).await,
        "A must hold an inner session to B through the relay",
    );
    assert!(
        engine_b.has_peer(engine_a.device_id()).await,
        "B must hold an inner session to A through the relay",
    );

    // Forward direction: an IndexUpdate from A must reach B's index.
    let entry = IndexEntry {
        block_size: None,
        path: "relayed.txt".to_string(),
        is_dir: false,
        size: 11,
        modified: 1_700_000_000,
        block_hashes: vec![0u8; 32],
        deleted: false,
        row_version: 0,
        version: Vec::new(),
    };
    engine_a.index.upsert(&entry).unwrap();
    let mut forward_ok = false;
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if engine_b.index.get("relayed.txt").unwrap().is_some() {
            forward_ok = true;
            break;
        }
    }
    assert!(
        forward_ok,
        "A's IndexUpdate never reached B through the relay"
    );

    // Return direction: A fetches a block only B holds. This requires a
    // Request A → B and a Response B → A, both crossing the bridge.
    let fetched = engine_a
        .fetch_block(
            "relayed.txt",
            0,
            u32::try_from(only_on_b.len()).unwrap(),
            block_hash.0,
        )
        .await
        .expect("A must fetch B's block back through the relay");
    assert_eq!(fetched, only_on_b);

    // The volunteer must have metered the relayed bytes — proof the live
    // forwarding path, not a parallel helper, accounted the traffic.
    assert!(
        volunteer.relay_capacity().bytes_relayed() > 0,
        "the relay bandwidth meter must see the bridged bytes",
    );
}

#[tokio::test]
async fn volunteers_only_when_policy_allows_and_nat_permits() {
    let (_dir, engine) = make_engine("f");

    // Default policy is Auto, but NAT defaults to Unknown — a node
    // that cannot relay must not advertise itself.
    assert_eq!(engine.relay_volunteer(), RelayVolunteer::Auto);
    assert!(
        !engine.should_volunteer_as_relay().await,
        "Unknown NAT must not volunteer"
    );

    // FullCone permits relaying under Auto.
    engine.set_local_nat_type(NatType::FullCone).await;
    assert!(engine.should_volunteer_as_relay().await);

    // Open permits relaying under Auto.
    engine.set_local_nat_type(NatType::Open).await;
    assert!(engine.should_volunteer_as_relay().await);

    // A restrictive NAT cannot relay even when Open earlier.
    engine.set_local_nat_type(NatType::Symmetric).await;
    assert!(!engine.should_volunteer_as_relay().await);
}

#[tokio::test]
async fn volunteer_policy_off_never_advertises() {
    let (_dir, engine) = make_engine("f");
    let engine = engine.with_relay_volunteer(RelayVolunteer::Off);
    // Even with the most permissive NAT, Off means Off.
    engine.set_local_nat_type(NatType::Open).await;
    assert!(!engine.should_volunteer_as_relay().await);
}

#[tokio::test]
async fn candidates_frame_updates_peer_book() {
    // Receiving a `BepMessage::Candidates` must store the wire
    // candidates on the peer book so the next traversal decision
    // can pair them against the local set.
    let (_dir, engine) = make_engine("f");
    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    let remote_addr: SocketAddr = "203.0.113.1:22001".parse().unwrap();
    let candidates = vec![Candidate::new(remote_addr, CandidateKind::Host, 1024)];
    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::Candidates {
                candidates: candidates.clone(),
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();

    let book = engine.peer_book.read().await;
    let stored = book
        .remote_candidates("PEER-A")
        .expect("candidates should be stored under PEER-A");
    assert_eq!(stored, candidates.as_slice());
}

#[tokio::test]
async fn sync_punch_frame_records_agreement_on_peer_book() {
    // Inbound `SyncPunch` must record the peer's nonce and
    // deadline. The matching `run_hole_punch` call reads them back
    // via `PeerBook::current_punch_agreement`.
    let (_dir, engine) = make_engine("f");
    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::SyncPunch {
                nonce: 0xCAFE_BABE,
                deadline_unix_ms: 1_700_000_000_000,
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();

    let book = engine.peer_book.read().await;
    let agreement = book
        .current_punch_agreement("PEER-A")
        .expect("agreement should be stored under PEER-A");
    assert_eq!(agreement.nonce, 0xCAFE_BABE);
    assert_eq!(agreement.deadline_unix_ms, 1_700_000_000_000);
}

#[tokio::test]
async fn local_nat_type_defaults_to_unknown_until_detection_publishes() {
    // No detection has run yet — the engine must report Unknown.
    // This is the conservative reading the strategy table treats
    // as "route through Relay (or best-effort punch)" rather than
    // a brittle optimistic Direct.
    let (_dir, engine) = make_engine("f");
    assert_eq!(engine.local_nat_type().await, NatType::Unknown);
}

#[tokio::test]
async fn set_local_nat_type_publishes_to_strategy_input() {
    // The background detection task calls `set_local_nat_type` and
    // the connection-time `decide_connectivity` reads it back. The
    // round-trip is the contract under test here.
    let (_dir, engine) = make_engine("f");
    engine.set_local_nat_type(NatType::FullCone).await;
    assert_eq!(engine.local_nat_type().await, NatType::FullCone);
}

#[tokio::test]
async fn ensure_sync_punch_agreement_reuses_fresh_peer_agreement() {
    // When the peer signals first, we honour their nonce instead
    // of allocating a new one — both sides must probe with the
    // same value or `run_hole_punch` will treat the matched probe
    // as a wrong-nonce stray and time out.
    let (_dir, engine) = make_engine("f");
    let peer_agreement = SyncPunchAgreement {
        nonce: 0xDEAD_BEEF,
        deadline_unix_ms: unix_now_ms() + 10_000,
    };
    {
        let mut book = engine.peer_book.write().await;
        book.start_punch_with("PEER-A", peer_agreement);
    }
    let got = engine.ensure_sync_punch_agreement("PEER-A").await.unwrap();
    assert_eq!(got.nonce, 0xDEAD_BEEF);
}

#[tokio::test]
async fn ensure_sync_punch_agreement_replaces_expired() {
    // An expired agreement is treated as absent: a fresh nonce
    // and deadline are minted. Otherwise `run_hole_punch` would
    // reject the call with `DeadlinePassed` and burn a punch
    // budget on a doomed attempt. We stamp the stored nonce with
    // `u64::MAX` so the freshly-allocated one (drawn from the
    // monotonic process counter) cannot collide.
    let (_dir, engine) = make_engine("f");
    {
        let mut book = engine.peer_book.write().await;
        book.start_punch_with(
            "PEER-A",
            SyncPunchAgreement {
                nonce: u64::MAX,
                deadline_unix_ms: 0,
            },
        );
    }
    let got = engine.ensure_sync_punch_agreement("PEER-A").await.unwrap();
    assert!(got.deadline_unix_ms > unix_now_ms());
    assert_ne!(got.nonce, u64::MAX);
}

#[tokio::test]
async fn connect_to_with_strategy_rejects_untrusted_peer() {
    // The trust check runs before any traversal logic — an
    // untrusted device must not get as far as candidate selection
    // or UDP socket binding.
    let (_dir, engine) = make_engine("f");
    let err = engine
        .connect_to_with_strategy(Peer {
            device_id: "STRANGER".to_string(),
            address: "127.0.0.1:1".parse().unwrap(),
        })
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not trusted"));
}

// ── Management-plane request handling ──

use std::sync::Mutex as StdMutex;

/// A fake [`ManageDispatch`] that records the caller principal it was
/// invoked with and returns a canned result, so a test can assert the
/// authenticated peer device id is threaded through as the caller and the
/// dispatch outcome is reflected back in the reply frame.
struct RecordingDispatch {
    seen_caller: StdMutex<Option<String>>,
    result: ManageResult,
}

impl RecordingDispatch {
    fn new(result: ManageResult) -> Self {
        Self {
            seen_caller: StdMutex::new(None),
            result,
        }
    }

    fn caller(&self) -> Option<String> {
        self.seen_caller.lock().ok().and_then(|c| c.clone())
    }
}

#[async_trait::async_trait]
impl ManageDispatch for RecordingDispatch {
    async fn dispatch(
        &self,
        caller: &DeviceId,
        _command: ManageCommand,
        _scope: ManageScope,
        _token: Option<String>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> ManageResult {
        if let Ok(mut seen) = self.seen_caller.lock() {
            *seen = Some(caller.as_str().to_owned());
        }
        self.result.clone()
    }
}

#[tokio::test]
async fn manage_request_uses_authenticated_peer_as_caller_and_replies() {
    let dispatch = Arc::new(RecordingDispatch::new(ManageResult::Ok {
        summary: "did the thing".to_owned(),
    }));
    let (_dir, engine) = make_engine("f");
    let engine = engine.with_manage_dispatch(dispatch.clone());

    let (tx, mut rx) = mpsc::unbounded_channel::<BepMessage>();
    engine
        .handle_manage_request(
            "PEER-DEVICE-ID",
            CallerAuthentication::TlsVerified,
            7,
            ManageCommand::StatusRead,
            ManageScope::Node,
            None,
            &tx,
        )
        .await;

    // The authenticated peer device id is the caller principal.
    assert_eq!(dispatch.caller().as_deref(), Some("PEER-DEVICE-ID"));
    // The reply echoes the request id and carries the dispatch outcome.
    match rx.try_recv() {
        Ok(BepMessage::ManageResponse { request_id, result }) => {
            assert_eq!(request_id, 7);
            assert_eq!(
                result,
                ManageResult::Ok {
                    summary: "did the thing".to_owned()
                }
            );
        }
        other => panic!("expected a ManageResponse, got {other:?}"),
    }
}

#[tokio::test]
async fn manage_request_without_dispatch_is_refused_unauthorised() {
    // No dispatch port configured — the node is not accepting remote
    // administration, so a request is refused with a typed unauthorised
    // error rather than silently dropped.
    let (_dir, engine) = make_engine("f");
    let (tx, mut rx) = mpsc::unbounded_channel::<BepMessage>();
    engine
        .handle_manage_request(
            "PEER-DEVICE-ID",
            CallerAuthentication::TlsVerified,
            3,
            ManageCommand::CacheEvict,
            ManageScope::Node,
            None,
            &tx,
        )
        .await;
    match rx.try_recv() {
        Ok(BepMessage::ManageResponse { request_id, result }) => {
            assert_eq!(request_id, 3);
            assert!(matches!(
                result,
                ManageResult::Err {
                    kind: ManageErrorKind::Unauthorised,
                    ..
                }
            ));
        }
        other => panic!("expected an unauthorised ManageResponse, got {other:?}"),
    }
}

#[tokio::test]
async fn manage_request_on_unverified_transport_is_refused_before_dispatch() {
    // Caller-spoofing regression: a relayed or post-hole-punch session
    // carries a wire-asserted device id with no end-to-end TLS handshake. A
    // ManageRequest arriving on such a session must be refused with
    // Unauthorised BEFORE the dispatch port is consulted, so a party that
    // can open a tunnel cannot assert a granted manager's device id and have
    // commands authorised under that spoofed principal. The dispatch double
    // is configured to return Ok, so the only way the reply is unauthorised
    // is if the gate refused the request without ever calling dispatch.
    let dispatch = Arc::new(RecordingDispatch::new(ManageResult::Ok {
        summary: "should never run".to_owned(),
    }));
    let (_dir, engine) = make_engine("f");
    let engine = engine.with_manage_dispatch(dispatch.clone());

    let (tx, mut rx) = mpsc::unbounded_channel::<BepMessage>();
    engine
        .handle_manage_request(
            // The attacker asserts a powerful manager's device id on the wire.
            "SPOOFED-MANAGER-DEVICE-ID",
            CallerAuthentication::Unverified,
            11,
            ManageCommand::CacheEvict,
            ManageScope::Node,
            None,
            &tx,
        )
        .await;

    // The dispatch port was never reached — no caller principal recorded.
    assert_eq!(
        dispatch.caller(),
        None,
        "an unverified session must not reach the dispatch port",
    );
    match rx.try_recv() {
        Ok(BepMessage::ManageResponse { request_id, result }) => {
            assert_eq!(request_id, 11);
            assert!(
                matches!(
                    result,
                    ManageResult::Err {
                        kind: ManageErrorKind::Unauthorised,
                        ..
                    }
                ),
                "a ManageRequest on an unverified transport must be refused, got {result:?}",
            );
        }
        other => panic!("expected an unauthorised ManageResponse, got {other:?}"),
    }
}

// ── Data-plane directional sharing gates ──

/// A configurable [`DataAuthority`] double. Returns a fixed [`DataAccess`]
/// for every (peer, folder) and records the quarantine rows it was handed,
/// so a test can assert both the access decision taken and the receive-only
/// conflict handling.
struct FixedDataAuthority {
    access: DataAccess,
    quarantined: StdMutex<Vec<(String, String, String)>>,
}

impl FixedDataAuthority {
    fn new(read: bool, write: bool) -> Arc<Self> {
        Arc::new(Self {
            access: DataAccess { read, write },
            quarantined: StdMutex::new(Vec::new()),
        })
    }

    /// The `(peer, path, file_json)` triples quarantined so far.
    fn quarantined(&self) -> Vec<(String, String, String)> {
        self.quarantined
            .lock()
            .map(|q| q.clone())
            .unwrap_or_default()
    }
}

#[async_trait::async_trait]
impl DataAuthority for FixedDataAuthority {
    async fn data_access(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _presented_token: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<DataAccess> {
        Ok(self.access)
    }

    async fn quarantine_received(
        &self,
        peer: &DeviceId,
        _folder: &str,
        path: &str,
        file_json: &str,
        _observed_at: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<()> {
        if let Ok(mut q) = self.quarantined.lock() {
            q.push((
                peer.as_str().to_owned(),
                path.to_owned(),
                file_json.to_owned(),
            ));
        }
        Ok(())
    }
}

/// A [`DataAuthority`] whose `data_access` always fails, to exercise the
/// fail-closed branch of [`SyncEngine::data_access_for`].
struct FailingDataAuthority;

#[async_trait::async_trait]
impl DataAuthority for FailingDataAuthority {
    async fn data_access(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _presented_token: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<DataAccess> {
        anyhow::bail!("data authority store is unavailable")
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

fn sample_file(name: &str) -> FileInfo {
    FileInfo {
        name: name.to_owned(),
        file_type: FILE_TYPE_FILE,
        size: 11,
        modified: 1_700_000_000,
        sequence: 1,
        block_size: 128 * 1024,
        deleted: false,
        invalid: false,
        no_permissions: false,
        version: Version::default(),
        block_hashes: vec![[7u8; 32]],
    }
}

#[tokio::test]
async fn default_open_when_authority_unset_allows_both_directions() {
    // The non-breaking default: with no DataAuthority wired, a trusted peer
    // keeps full read-write access exactly as before the feature.
    let (_dir, engine) = make_engine("f");
    let access = engine
        .data_access_for("PEER-A", CallerAuthentication::TlsVerified)
        .await;
    assert!(access.read, "unset authority must default-open read");
    assert!(access.write, "unset authority must default-open write");
}

#[tokio::test]
async fn default_open_holds_for_unverified_session_when_port_unset() {
    // The non-breaking default applies on every transport: an unverified
    // (relayed / post-punch) session keeps full access while the port is
    // unset, so the pre-feature relay sync behaviour is unchanged.
    let (_dir, engine) = make_engine("f");
    let access = engine
        .data_access_for("PEER-A", CallerAuthentication::Unverified)
        .await;
    assert!(
        access.read,
        "unset authority + unverified must default-open read"
    );
    assert!(
        access.write,
        "unset authority + unverified must default-open write"
    );
}

#[tokio::test]
async fn unverified_session_is_no_share_once_port_is_set() {
    // Once directional enforcement engages, an unverified session has no
    // trustworthy principal — it is no-share both ways regardless of grants.
    let (_dir, engine) = make_engine("f");
    engine
        .set_data_authority(FixedDataAuthority::new(true, true))
        .await;
    let access = engine
        .data_access_for("PEER-A", CallerAuthentication::Unverified)
        .await;
    assert!(
        !access.read,
        "unverified session must not read once port is set"
    );
    assert!(
        !access.write,
        "unverified session must not write once port is set"
    );
}

#[tokio::test]
async fn authority_failure_fails_closed_to_no_share() {
    // A faulty authority store must not leak data: the decision fails closed
    // to no-share in both directions rather than defaulting to full access.
    let (_dir, engine) = make_engine("f");
    engine
        .set_data_authority(Arc::new(FailingDataAuthority))
        .await;
    let access = engine
        .data_access_for("PEER-A", CallerAuthentication::TlsVerified)
        .await;
    assert!(!access.read, "authority error must deny read");
    assert!(!access.write, "authority error must deny write");
}

#[tokio::test]
async fn write_denied_peer_is_quarantined_not_merged() {
    // Receive-only semantics: a peer we will not accept writes from has its
    // proposed rows recorded as flagged local additions, never merged into
    // the authoritative index, and the session is not torn down.
    let (_dir, engine) = make_engine("f");
    let authority = FixedDataAuthority::new(true, false);
    engine.set_data_authority(authority.clone()).await;

    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::Index {
                folder: "f".to_owned(),
                files: vec![sample_file("drop.txt")],
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .expect("a write-denied frame is consumed without error");

    // Not merged into our authoritative index.
    assert!(
        engine.index.get("drop.txt").unwrap().is_none(),
        "a write-denied peer's row must not be merged",
    );
    // Recorded in the quarantine, keyed by peer + path, carrying the row.
    let q = authority.quarantined();
    assert_eq!(q.len(), 1, "the rejected row must be quarantined");
    assert_eq!(q[0].0, "PEER-A");
    assert_eq!(q[0].1, "drop.txt");
    assert!(
        q[0].2.contains("drop.txt"),
        "the quarantined JSON must carry the proposed row, got {}",
        q[0].2,
    );
}

#[tokio::test]
async fn write_allowed_peer_is_merged() {
    // A write-allowed peer merges as before, and nothing is quarantined.
    let (_dir, engine) = make_engine("f");
    let authority = FixedDataAuthority::new(true, true);
    engine.set_data_authority(authority.clone()).await;

    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::Index {
                folder: "f".to_owned(),
                files: vec![sample_file("keep.txt")],
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();

    assert!(
        engine.index.get("keep.txt").unwrap().is_some(),
        "a write-allowed peer's row must be merged",
    );
    assert!(
        authority.quarantined().is_empty(),
        "nothing is quarantined when the peer may write",
    );
}

#[tokio::test]
async fn unverified_session_cannot_write_even_with_write_grant() {
    // A relayed / post-punch session asserts its device id on the wire; a
    // data:write grant keyed to it must NOT be honoured, or a spoofed id
    // could push content. The rows are quarantined, never merged.
    let (_dir, engine) = make_engine("f");
    let authority = FixedDataAuthority::new(true, true);
    engine.set_data_authority(authority.clone()).await;

    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::Unverified,
            BepMessage::Index {
                folder: "f".to_owned(),
                files: vec![sample_file("spoof.txt")],
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();

    assert!(
        engine.index.get("spoof.txt").unwrap().is_none(),
        "an unverified session must not write even with a write grant",
    );
    assert_eq!(
        authority.quarantined().len(),
        1,
        "the unverified write is quarantined, not merged",
    );
}

#[tokio::test]
async fn read_denied_peer_gets_empty_block_response() {
    // A read-denied peer that requests a block we hold is told "no such
    // block" uniformly: an empty Response, learning nothing of our content.
    let (_dir, engine) = make_engine("f");
    let authority = FixedDataAuthority::new(false, true);
    engine.set_data_authority(authority).await;

    // We DO hold the block — the gate must refuse before serving it.
    let data = b"secret payload".repeat(8);
    let hash = BlockHash::from_data(&data);
    engine.blocks.store_block(&hash, &data).await.unwrap();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::Request {
                request_id: 3,
                folder: "f".to_owned(),
                name: "secret.txt".to_owned(),
                block_offset: 0,
                block_size: 128 * 1024,
                block_hash: hash.0,
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();

    match rx.try_recv() {
        Ok(BepMessage::Response { request_id, data }) => {
            assert_eq!(request_id, 3);
            assert!(
                data.is_empty(),
                "a read-denied peer must get an empty Response even when we hold the block",
            );
        }
        other => panic!("expected an empty Response, got {other:?}"),
    }
}

#[tokio::test]
async fn read_allowed_peer_gets_block() {
    // The companion to the above: a read-allowed peer is served the block.
    let (_dir, engine) = make_engine("f");
    let authority = FixedDataAuthority::new(true, true);
    engine.set_data_authority(authority).await;

    let data = b"shared payload".repeat(8);
    let hash = BlockHash::from_data(&data);
    engine.blocks.store_block(&hash, &data).await.unwrap();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::Request {
                request_id: 4,
                folder: "f".to_owned(),
                name: "shared.txt".to_owned(),
                block_offset: 0,
                block_size: 128 * 1024,
                block_hash: hash.0,
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();

    match rx.try_recv() {
        Ok(BepMessage::Response {
            request_id,
            data: got,
        }) => {
            assert_eq!(request_id, 4);
            assert_eq!(got, data, "a read-allowed peer must receive the block");
        }
        other => panic!("expected the block Response, got {other:?}"),
    }
}

#[tokio::test]
async fn cluster_config_captures_and_clears_presented_token() {
    // A data token on the peer's ClusterConfig is captured for the session;
    // a later ClusterConfig with no token clears it (no stale authority).
    let (_dir, engine) = make_engine("f");
    let (tx, _rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::ClusterConfig {
                folders: vec![Folder {
                    id: "f".to_owned(),
                    label: "f".to_owned(),
                }],
                data_token: Some("token-json".to_owned()),
                index_states: Vec::new(),
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();
    assert_eq!(
        engine
            .presented_data_tokens
            .lock()
            .await
            .get("PEER-A")
            .cloned(),
        Some("token-json".to_owned()),
    );

    engine
        .handle_message(
            "PEER-A",
            CallerAuthentication::TlsVerified,
            BepMessage::ClusterConfig {
                folders: vec![],
                data_token: None,
                index_states: Vec::new(),
            },
            &[CapabilityDomain::Content, CapabilityDomain::Management],
            &tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .unwrap();
    assert!(
        engine
            .presented_data_tokens
            .lock()
            .await
            .get("PEER-A")
            .is_none(),
        "a ClusterConfig with no token must clear the prior token",
    );
}

#[tokio::test]
async fn read_only_peer_cannot_push_an_accepted_change() {
    // End-to-end over a live loopback session: peer B is read-only from A's
    // point of view (A serves B, but will not accept B's writes). B uploads
    // a file and broadcasts it; A must NOT merge it — B's edit stays local
    // on B and is quarantined on A.
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    // A treats B as read-only: A serves B (read=true) but rejects B's
    // writes (write=false). B has no restriction on A (default-open).
    let a_authority = FixedDataAuthority::new(true, false);
    engine_a.set_data_authority(a_authority.clone()).await;

    let (_cancel_tx_a, cancel_rx_a) = tokio::sync::watch::channel(false);
    let (addr_a, _a_task) = engine_a
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_a)
        .await
        .unwrap();
    engine_b
        .connect_to(Peer {
            device_id: engine_a.device_id().to_string(),
            address: addr_a,
        })
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;

    let entry = IndexEntry {
        block_size: None,
        path: "from-b.txt".to_string(),
        is_dir: false,
        size: 11,
        modified: 1_700_000_000,
        block_hashes: vec![0u8; 32],
        deleted: false,
        row_version: 0,
        version: Vec::new(),
    };
    engine_b.index.upsert(&entry).unwrap();

    // Give A time to receive and (correctly) reject the IndexUpdate.
    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(
        engine_a.index.get("from-b.txt").unwrap().is_none(),
        "a read-only peer must not be able to push an accepted change",
    );
    assert!(
        a_authority
            .quarantined()
            .iter()
            .any(|(_, path, _)| path == "from-b.txt"),
        "the rejected change must be quarantined, not discarded",
    );
}

#[tokio::test]
async fn default_trusted_peer_still_syncs_both_ways() {
    // With no data grants configured (authority unset on both sides), two
    // trusted peers keep full bidirectional sync — the non-breaking default.
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;

    let entry = IndexEntry {
        block_size: None,
        path: "hello.txt".to_string(),
        is_dir: false,
        size: 11,
        modified: 1_700_000_000,
        block_hashes: vec![0u8; 32],
        deleted: false,
        row_version: 0,
        version: Vec::new(),
    };
    engine_a.index.upsert(&entry).unwrap();

    for _ in 0..40 {
        if engine_b.index.get("hello.txt").unwrap().is_some() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("default trusted peer did not receive the update");
}

// ── Capability-negotiation handshake tests ────────────────────────────────────

/// After two engines exchange their opening Handshake frames, each engine
/// should be able to read back the other's advertised capability domains via
/// `peer_domains()`.
///
/// Both engines start with the default configuration (exec not advertised), so
/// each peer's domain list is Content + Management only.
#[tokio::test]
async fn handshake_records_peer_domains() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    // Allow the handshake to complete.
    tokio::time::sleep(Duration::from_millis(150)).await;

    // A should know B's domains.
    let b_domains_from_a = engine_a
        .peer_domains(engine_b.device_id())
        .await
        .expect("A must have recorded B's domains after handshake");

    assert!(
        b_domains_from_a.contains(&CapabilityDomain::Content),
        "B must advertise Content",
    );
    assert!(
        b_domains_from_a.contains(&CapabilityDomain::Management),
        "B must advertise Management",
    );
    assert!(
        !b_domains_from_a.contains(&CapabilityDomain::Exec),
        "B must not advertise Exec when exec is not enabled",
    );

    // B should know A's domains (recorded from the listener side).
    let a_domains_from_b = engine_b
        .peer_domains(engine_a.device_id())
        .await
        .expect("B must have recorded A's domains after handshake");

    assert!(
        a_domains_from_b.contains(&CapabilityDomain::Content),
        "A must advertise Content",
    );
    assert!(
        !a_domains_from_b.contains(&CapabilityDomain::Exec),
        "A must not advertise Exec when exec is not enabled",
    );
}

/// Heterogeneous-peer test: engine A enables exec, engine B does not.
/// After the handshake, A's domain list (as seen by B) must include Exec,
/// while B's domain list (as seen by A) must not.
#[tokio::test]
async fn heterogeneous_exec_capability_is_negotiated() {
    let (_dir_a, engine_a) = make_engine("shared");
    let (_dir_b, engine_b) = make_engine("shared");

    // Only A advertises exec.
    engine_a.set_advertise_exec(true);

    engine_a.trust(engine_b.device_id().to_string()).await;
    engine_b.trust(engine_a.device_id().to_string()).await;

    let (_cancel_tx_b, cancel_rx_b) = tokio::sync::watch::channel(false);
    let (addr_b, _b_task) = engine_b
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx_b)
        .await
        .unwrap();
    engine_a
        .connect_to(Peer {
            device_id: engine_b.device_id().to_string(),
            address: addr_b,
        })
        .await
        .unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;

    // B sees A as exec-capable (A advertised it).
    let a_domains_from_b = engine_b
        .peer_domains(engine_a.device_id())
        .await
        .expect("B must have recorded A's domains");
    assert!(
        a_domains_from_b.contains(&CapabilityDomain::Exec),
        "B must see A as exec-capable (A set advertise_exec = true)",
    );

    // A sees B as exec-incapable (B did not advertise it).
    let b_domains_from_a = engine_a
        .peer_domains(engine_b.device_id())
        .await
        .expect("A must have recorded B's domains");
    assert!(
        !b_domains_from_a.contains(&CapabilityDomain::Exec),
        "A must see B as exec-incapable (B did not set advertise_exec)",
    );
}

/// An inbound `BepMessage::ExecExit` is routed to the exec-stream consumer
/// registered for `(device_id, session)` as the
/// [`ExecStreamEvent::Exited`] variant, carrying the process's exit code and
/// signal. This is the manager-side half of the exit-code propagation chain.
#[tokio::test]
async fn handle_message_routes_exec_exit_to_consumer() {
    use cascade_p2p::exec_stream::ExecStreamEvent;

    let (_dir, engine) = make_engine("test");

    // Register a consumer for session 42 from peer "PEER".
    let mut consumer = engine.subscribe_exec_stream("PEER", 42).await;

    let (outbound_tx, _outbound_rx) = mpsc::unbounded_channel::<BepMessage>();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    // The peer advertised the exec domain.
    let peer_domains = vec![CapabilityDomain::Exec];

    engine
        .handle_message(
            "PEER",
            CallerAuthentication::TlsVerified,
            BepMessage::ExecExit {
                session: 42,
                code: Some(7),
                signal: None,
            },
            &peer_domains,
            &outbound_tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .expect("ExecExit must be handled without error");

    let event = tokio::time::timeout(std::time::Duration::from_secs(2), consumer.recv())
        .await
        .expect("consumer must receive the Exited event")
        .expect("channel must not close before delivery");
    assert_eq!(
        event,
        ExecStreamEvent::Exited {
            code: Some(7),
            signal: None,
        }
    );
}

/// A `BepMessage::ExecExit` from a peer that did not advertise the exec domain
/// is dropped (domain-violation) and never reaches the consumer.
#[tokio::test]
async fn handle_message_drops_exec_exit_without_exec_domain() {
    let (_dir, engine) = make_engine("test");

    let mut consumer = engine.subscribe_exec_stream("PEER", 1).await;

    let (outbound_tx, _outbound_rx) = mpsc::unbounded_channel::<BepMessage>();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let manage_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<ManageResult>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    // Peer advertised management only — no exec domain.
    let peer_domains = vec![CapabilityDomain::Management];

    engine
        .handle_message(
            "PEER",
            CallerAuthentication::TlsVerified,
            BepMessage::ExecExit {
                session: 1,
                code: Some(0),
                signal: None,
            },
            &peer_domains,
            &outbound_tx,
            &pending,
            &manage_pending,
            &IndexSession::new().0,
        )
        .await
        .expect("a dropped domain-violation frame is not an error");

    // The consumer must not receive anything within a short window.
    let result = tokio::time::timeout(std::time::Duration::from_millis(100), consumer.recv()).await;
    assert!(
        result.is_err() || matches!(result, Ok(None)),
        "consumer must not receive an exit from a non-exec peer, got {result:?}",
    );
}

/// A block request over an unverified (relayed or hole-punched) session, with
/// the data-plane authority installed as the daemon installs it, comes back
/// empty because the serving side refuses data on such sessions. The failure
/// must name that cause, not report a generic miss.
#[tokio::test]
async fn block_fetch_over_an_unverified_session_names_the_cause() {
    let (_dir, engine) = make_engine("f");
    engine
        .set_data_authority(FixedDataAuthority::new(true, true))
        .await;
    let (tx, mut rx) = mpsc::unbounded_channel();
    let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    engine.peers.lock().await.insert(
        "relayed-peer".into(),
        PeerHandle {
            caller_auth: CallerAuthentication::Unverified,
            peer_domains: vec![CapabilityDomain::Content],
            outbound: tx,
            pending: pending.clone(),
            manage_pending: Arc::new(Mutex::new(HashMap::new())),
            next_request_id: Arc::new(AtomicU64::new(0)),
        },
    );
    // The serving side's answer to a refused request: an empty response.
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let BepMessage::Request { request_id, .. } = msg
                && let Some(waiter) = pending.lock().await.remove(&request_id)
            {
                let _ = waiter.send(Vec::new());
            }
        }
    });

    let outcome = engine.fetch_block("x.bin", 0, 4, [7u8; 32]).await;
    assert!(
        matches!(
            outcome,
            Err(BlockFetchError::NotSupplied(ref failures)) if !failures.is_empty()
                && failures.iter().all(|(_, failure)| *failure == PeerFetchFailure::Empty {
                    unverified_session: true,
                })
        ),
        "the failure must name the unverified session, got {outcome:?}",
    );
}

/// An inbound peer-relay terminal for a device that already holds a live
/// TLS-verified session must not replace that session's handle with an
/// unverified one: block fetches to the device keep going over the verified
/// session and keep working.
#[tokio::test]
async fn inbound_relay_terminal_leaves_a_live_verified_session_in_place() {
    let (_dir, engine) = make_engine("f");
    engine
        .set_data_authority(FixedDataAuthority::new(true, true))
        .await;
    let handle =
        |tx: &mpsc::UnboundedSender<BepMessage>,
         pending: &Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>>| PeerHandle {
            caller_auth: CallerAuthentication::TlsVerified,
            peer_domains: vec![CapabilityDomain::Content],
            outbound: tx.clone(),
            pending: pending.clone(),
            manage_pending: Arc::new(Mutex::new(HashMap::new())),
            next_request_id: Arc::new(AtomicU64::new(0)),
        };
    let (carry_tx, _carry_rx) = mpsc::unbounded_channel();
    let carry_pending = Arc::new(Mutex::new(HashMap::new()));
    engine
        .peers
        .lock()
        .await
        .insert("carry".into(), handle(&carry_tx, &carry_pending));
    let (verified_tx, mut verified_rx) = mpsc::unbounded_channel();
    let verified_pending: Arc<Mutex<HashMap<u64, oneshot::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    engine
        .peers
        .lock()
        .await
        .insert("source".into(), handle(&verified_tx, &verified_pending));
    // The verified peer serves the block.
    let block = b"held by the verified peer".to_vec();
    let hash = BlockHash::from_data(&block);
    let serving = block.clone();
    let answers = verified_pending.clone();
    tokio::spawn(async move {
        while let Some(msg) = verified_rx.recv().await {
            if let BepMessage::Request { request_id, .. } = msg
                && let Some(waiter) = answers.lock().await.remove(&request_id)
            {
                let _ = waiter.send(serving.clone());
            }
        }
    });

    engine.spawn_relay_terminal("carry", "source".into()).await;

    // Wait until the inner session has either been turned away (its terminal
    // is removed) or has registered itself in place of the verified handle.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let terminal_gone = !engine.relay_terminals.lock().await.contains_key("carry");
        let replaced = engine
            .peers
            .lock()
            .await
            .get("source")
            .is_none_or(|h| !h.outbound.same_channel(&verified_tx));
        if terminal_gone || replaced {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the inner session neither ended nor registered",
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let peers = engine.peers.lock().await;
    let current = peers.get("source").unwrap();
    assert_eq!(current.caller_auth, CallerAuthentication::TlsVerified);
    assert!(current.outbound.same_channel(&verified_tx));
    drop(peers);
    let fetched = engine
        .fetch_block("x.bin", 0, u32::try_from(block.len()).unwrap(), hash.0)
        .await
        .unwrap();
    assert_eq!(fetched, block);
}

/// A peer that completes the handshake and then sends nothing (gone without
/// closing its end) has its session ended within [`SESSION_READ_DEADLINE`]
/// of the last frame, measured on tokio's paused clock, and meanwhile this
/// side sends keepalives every [`KEEPALIVE_INTERVAL`]. Once the session has
/// ended the device no longer counts as connected.
#[tokio::test(start_paused = true)]
async fn a_silent_peer_session_ends_within_the_read_deadline() {
    let (_dir, engine) = make_engine("f");
    let (carry_tx, mut carry_rx) = mpsc::unbounded_channel::<BepMessage>();
    let (inner_tx, inner_rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let transport = crate::peer_relay::PeerRelayTransport::new(carry_tx, inner_rx);
    inner_tx
        .send(
            encode_message(&BepMessage::Handshake {
                protocol_version: PROTOCOL_VERSION,
                domains: vec![CapabilityDomain::Content],
            })
            .unwrap(),
        )
        .unwrap();
    let started = tokio::time::Instant::now();
    let session = tokio::spawn(engine.run_transport_session("silent".into(), transport));
    // Count what this side sends while the peer stays silent.
    let sent = Arc::new(AtomicU64::new(0));
    let counter = sent.clone();
    tokio::spawn(async move {
        while carry_rx.recv().await.is_some() {
            counter.fetch_add(1, Ordering::Relaxed);
        }
    });

    // The opening frames go out at once; anything sent later is a keepalive.
    tokio::time::sleep(Duration::from_secs(1)).await;
    let opening = sent.load(Ordering::Relaxed);

    let bound = SESSION_READ_DEADLINE + KEEPALIVE_INTERVAL;
    let ended = tokio::time::timeout(bound, session).await;
    assert!(
        ended.is_ok(),
        "the session to a silent peer was still open after {bound:?} of virtual time",
    );
    assert!(started.elapsed() >= SESSION_READ_DEADLINE);
    assert!(!engine.has_peer("silent").await);
    // One keepalive per interval until the deadline, less the interval the
    // deadline cuts short.
    let keepalives = SESSION_READ_DEADLINE.as_secs() / KEEPALIVE_INTERVAL.as_secs() - 1;
    let after_opening = sent.load(Ordering::Relaxed) - opening;
    assert!(
        after_opening >= keepalives,
        "expected at least {keepalives} keepalives to a silent peer, saw {after_opening}",
    );
    drop(inner_tx);
}

// ── Fence exchange ──

fn mark(scope: &str, token: Option<u64>) -> cascade_p2p::protocol::FenceMark {
    cascade_p2p::protocol::FenceMark {
        scope: scope.into(),
        token,
    }
}

/// A peer that may write raises this node's marks, and is answered with the
/// token this node then holds: its own when that is higher.
#[tokio::test]
async fn a_fence_advance_raises_marks_and_answers_with_the_highest() {
    let (_dir, engine) = make_engine("f");
    engine.index.advance_fence("held", 5).unwrap();
    let (tx, mut rx) = mpsc::unbounded_channel();
    engine
        .answer_fence_advance(
            "peer-x",
            CallerAuthentication::TlsVerified,
            9,
            "f",
            vec![mark("new", Some(2)), mark("held", Some(3))],
            &tx,
        )
        .await;
    assert_eq!(engine.index.fence("new").unwrap(), Some(2));
    assert_eq!(engine.index.fence("held").unwrap(), Some(5));
    assert_eq!(
        rx.recv().await,
        Some(BepMessage::FenceAck {
            request_id: 9,
            marks: vec![mark("new", Some(2)), mark("held", Some(5))],
        })
    );
}

/// A peer that may not write to the folder, or names another folder, raises
/// nothing and is answered with no token for any scope.
#[tokio::test]
async fn a_fence_advance_from_a_write_denied_peer_or_another_folder_raises_nothing() {
    let (_dir, engine) = make_engine("f");
    let (tx, mut rx) = mpsc::unbounded_channel();
    engine
        .answer_fence_advance(
            "peer-x",
            CallerAuthentication::TlsVerified,
            1,
            "other",
            vec![mark("a", Some(2))],
            &tx,
        )
        .await;
    engine
        .set_data_authority(FixedDataAuthority::new(true, false))
        .await;
    engine
        .answer_fence_advance(
            "peer-x",
            CallerAuthentication::TlsVerified,
            2,
            "f",
            vec![mark("a", Some(2))],
            &tx,
        )
        .await;
    assert_eq!(engine.index.fence("a").unwrap(), None);
    for request_id in [1, 2] {
        assert_eq!(
            rx.recv().await,
            Some(BepMessage::FenceAck {
                request_id,
                marks: vec![mark("a", None)],
            })
        );
    }
}

/// An answer reporting a higher mark raises this node's mark, whether or not
/// an advance waits for it; from a write-denied peer it raises nothing.
#[tokio::test]
async fn a_fence_ack_with_a_higher_mark_raises_this_nodes_mark() {
    let (_dir, engine) = make_engine("f");
    engine.index.advance_fence("db", 2).unwrap();
    engine
        .deliver_fence_ack(
            "peer-x",
            CallerAuthentication::TlsVerified,
            4,
            vec![mark("db", Some(7)), mark("unknown", None)],
        )
        .await;
    assert_eq!(engine.index.fence("db").unwrap(), Some(7));
    assert_eq!(engine.index.fence("unknown").unwrap(), None);

    engine
        .set_data_authority(FixedDataAuthority::new(true, false))
        .await;
    engine
        .deliver_fence_ack(
            "peer-x",
            CallerAuthentication::TlsVerified,
            5,
            vec![mark("db", Some(9))],
        )
        .await;
    assert_eq!(engine.index.fence("db").unwrap(), Some(7));
}

/// Whether a `BudgetRequest` for `folder` from `peer-x` got a `BudgetResponse`.
async fn budget_answered(engine: &SyncEngine, auth: CallerAuthentication, folder: &str) -> bool {
    let (tx, mut rx) = mpsc::unbounded_channel();
    engine.answer_budget("peer-x", auth, 7, folder, &tx).await;
    matches!(
        rx.try_recv(),
        Ok(BepMessage::BudgetResponse { request_id: 7, .. })
    )
}

/// The figures describe this node's disk, so only a verified peer that may
/// read the folder, asking about that folder, is told them.
#[tokio::test]
async fn a_budget_request_is_answered_only_for_a_peer_that_may_read_the_folder() {
    let (_dir, engine) = make_engine("f");
    assert!(
        budget_answered(&engine, CallerAuthentication::TlsVerified, "f").await,
        "with no data authority the folder is open"
    );
    engine
        .set_data_authority(FixedDataAuthority::new(true, false))
        .await;
    assert!(budget_answered(&engine, CallerAuthentication::TlsVerified, "f").await);
    assert!(
        !budget_answered(&engine, CallerAuthentication::TlsVerified, "other").await,
        "another folder's figures are not this folder's to give"
    );
    assert!(
        !budget_answered(&engine, CallerAuthentication::Unverified, "f").await,
        "an unverified session has no principal to grant read to"
    );
    engine
        .set_data_authority(FixedDataAuthority::new(false, false))
        .await;
    assert!(
        !budget_answered(&engine, CallerAuthentication::TlsVerified, "f").await,
        "a peer that may not read the folder gets no answer"
    );
}
