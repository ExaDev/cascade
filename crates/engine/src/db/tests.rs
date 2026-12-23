use super::*;

#[test]
fn test_open_and_migrate() {
    let db = StateDb::open_in_memory().unwrap();
    // Should have created all tables
    let backends = db.list_backends().unwrap();
    assert!(backends.is_empty());
}

#[test]
fn reopening_a_database_records_the_current_version_and_reruns_no_migration() {
    // A migration may change data, so it must run once per database, not on every open.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    {
        let db = StateDb::open(&path).unwrap();
        db.insert_shared_secret_hash("kept", Utc::now()).unwrap();
        let conn = db.conn.lock().unwrap();
        assert_eq!(
            StateDb::get_version(&conn).unwrap(),
            SchemaVersion::current()
        );
    }
    let db = StateDb::open(&path).unwrap();
    assert_eq!(db.shared_secret_hash().unwrap().as_deref(), Some("kept"));
}

#[test]
fn a_fresh_database_has_version_zero_before_migrating() {
    let conn = Connection::open_in_memory().unwrap();
    assert_eq!(StateDb::get_version(&conn).unwrap(), SchemaVersion(0));
}

#[test]
fn test_file_crud() {
    let db = StateDb::open_in_memory().unwrap();

    // Register backend first (foreign key constraint)
    db.register_backend("gdrive", "gdrive", "Google Drive", None, None)
        .unwrap();

    let file_id = ItemId::new("gdrive", "file1");
    let parent_id = ItemId::new("gdrive", "root");
    let entry = FileEntry::file(file_id.clone(), parent_id, "test.txt".into());

    db.upsert_file(&entry).unwrap();

    let retrieved = db.get_file(&file_id).unwrap().unwrap();
    assert_eq!(retrieved.name, "test.txt");
    assert!(!retrieved.is_dir);

    db.delete_file(&file_id).unwrap();
    assert!(db.get_file(&file_id).unwrap().is_none());
}

#[test]
fn test_cache_state() {
    let db = StateDb::open_in_memory().unwrap();

    db.register_backend("gdrive", "gdrive", "Google Drive", None, None)
        .unwrap();

    let file_id = ItemId::new("gdrive", "file1");
    let parent_id = ItemId::new("gdrive", "root");
    let entry = FileEntry::file(file_id.clone(), parent_id, "test.txt".into());
    db.upsert_file(&entry).unwrap();

    assert_eq!(
        db.get_cache_state(&file_id).unwrap(),
        Some(CacheState::Online)
    );

    db.update_cache_state(&file_id, CacheState::Cached).unwrap();
    assert_eq!(
        db.get_cache_state(&file_id).unwrap(),
        Some(CacheState::Cached)
    );
}

#[test]
fn test_sync_cursor() {
    let db = StateDb::open_in_memory().unwrap();

    assert!(db.get_cursor("gdrive").unwrap().is_none());

    db.set_cursor("gdrive", &Cursor("token123".into())).unwrap();
    assert_eq!(
        db.get_cursor("gdrive").unwrap().map(|c| c.0),
        Some("token123".into())
    );
}

#[test]
fn test_backend_registration() {
    let db = StateDb::open_in_memory().unwrap();

    db.register_backend(
        "gdrive-personal",
        "gdrive",
        "Google Drive (Personal)",
        None,
        None,
    )
    .unwrap();

    let backends = db.list_backends().unwrap();
    assert_eq!(backends.len(), 1);
    assert_eq!(backends[0].backend_type, "gdrive");
}

#[test]
fn test_mark_dirty_and_clear() {
    let db = StateDb::open_in_memory().unwrap();
    db.register_backend("gdrive", "gdrive", "Google Drive", None, None)
        .unwrap();

    let file_id = ItemId::new("gdrive", "file1");
    let parent_id = ItemId::new("gdrive", "root");
    let entry = FileEntry::file(file_id.clone(), parent_id, "test.txt".into());
    db.upsert_file(&entry).unwrap();

    // Initially not dirty.
    assert_eq!(db.is_dirty(&file_id).unwrap(), Some(false));
    assert!(db.list_dirty_files().unwrap().is_empty());

    // Mark dirty.
    db.mark_dirty(&file_id).unwrap();
    assert_eq!(db.is_dirty(&file_id).unwrap(), Some(true));

    let dirty = db.list_dirty_files().unwrap();
    assert_eq!(dirty.len(), 1);
    assert_eq!(dirty[0].id, file_id);
    assert_eq!(dirty[0].name, "test.txt");

    // Clear dirty.
    db.clear_dirty(&file_id).unwrap();
    assert_eq!(db.is_dirty(&file_id).unwrap(), Some(false));
    assert!(db.list_dirty_files().unwrap().is_empty());
}

#[test]
fn test_is_dirty_returns_none_for_missing_file() {
    let db = StateDb::open_in_memory().unwrap();
    let file_id = ItemId::new("gdrive", "nonexistent");
    assert_eq!(db.is_dirty(&file_id).unwrap(), None);
}

// ── Management-plane grant tests ──

fn sample_grant() -> Grant {
    Grant {
        grantee: DeviceId::new("MANAGER"),
        capability: Capability::PinWrite,
        scope: Scope::folder("/work"),
        granted_by: DeviceId::new("OWNER"),
        expires: None,
    }
}

#[test]
fn test_grant_insert_list_revoke_round_trip() {
    let db = StateDb::open_in_memory().unwrap();
    assert!(db.list_grants().unwrap().is_empty());

    let id = db.insert_grant(&sample_grant()).unwrap();

    let listed = db.list_grants().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(listed[0].grant, sample_grant());

    assert!(db.revoke_grant(id).unwrap());
    assert!(db.list_grants().unwrap().is_empty());
    // Revoking again finds nothing.
    assert!(!db.revoke_grant(id).unwrap());
}

#[test]
fn test_grant_node_scope_and_expiry_round_trip() {
    let db = StateDb::open_in_memory().unwrap();
    let expiry = chrono::DateTime::from_timestamp(1_900_000_000, 0).unwrap();
    let grant = Grant {
        grantee: DeviceId::new("MANAGER"),
        capability: Capability::StatusRead,
        scope: Scope::Node,
        granted_by: DeviceId::new("OWNER"),
        expires: Some(expiry),
    };
    db.insert_grant(&grant).unwrap();

    let listed = db.list_grants().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].grant.scope, Scope::Node);
    assert_eq!(listed[0].grant.expires, Some(expiry));
}

#[test]
fn test_grants_list_in_insertion_order() {
    let db = StateDb::open_in_memory().unwrap();
    let first = db.insert_grant(&sample_grant()).unwrap();
    let second = db
        .insert_grant(&Grant {
            capability: Capability::CacheManage,
            ..sample_grant()
        })
        .unwrap();
    let listed = db.list_grants().unwrap();
    assert_eq!(listed[0].id, first);
    assert_eq!(listed[1].id, second);
}

// ── Management-plane audit tests ──

fn audit_entry(command: &str, secs: i64) -> AuditEntry {
    AuditEntry {
        timestamp: chrono::DateTime::from_timestamp(secs, 0).unwrap(),
        actor_device: DeviceId::new("MANAGER"),
        capability: Capability::PinWrite,
        scope: Scope::folder("/work"),
        command: command.to_string(),
        outcome: "allowed".to_string(),
    }
}

#[test]
fn test_audit_append_and_list_round_trip() {
    let db = StateDb::open_in_memory().unwrap();
    assert!(db.list_audit().unwrap().is_empty());

    let entry = audit_entry("pin /work/report", 1_800_000_000);
    let id = db.append_audit(&entry).unwrap();

    let listed = db.list_audit().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(listed[0].entry.command, "pin /work/report");
    assert_eq!(listed[0].entry.capability, Capability::PinWrite);
    assert_eq!(listed[0].entry.scope, Scope::folder("/work"));
    assert_eq!(listed[0].entry.outcome, "allowed");
}

#[test]
fn test_audit_is_append_only_and_ordered() {
    let db = StateDb::open_in_memory().unwrap();
    // Append three entries; later entries get larger row ids regardless of
    // timestamp, so the listing preserves append order.
    let a = db.append_audit(&audit_entry("first", 1_000)).unwrap();
    let b = db.append_audit(&audit_entry("second", 999)).unwrap();
    let c = db.append_audit(&audit_entry("third", 1_001)).unwrap();
    assert!(a < b && b < c);

    let listed = db.list_audit().unwrap();
    let commands: Vec<&str> = listed.iter().map(|r| r.entry.command.as_str()).collect();
    assert_eq!(commands, ["first", "second", "third"]);
}

// ── Capability-token store tests ──

#[cfg(feature = "p2p")]
fn sample_token() -> CapabilityToken {
    // The store only persists and reloads token JSON, so any validly-signed
    // token serves. Sign with a freshly generated node identity.
    let node = cascade_p2p::identity::DeviceIdentity::generate().unwrap();
    CapabilityToken::issue(
        "tok-store-1",
        &node,
        &DeviceId::new("BEARER"),
        Capability::PinWrite,
        Scope::folder("/work"),
        chrono::DateTime::from_timestamp(2_000_000_000, 0).unwrap(),
    )
    .unwrap()
}

#[cfg(feature = "p2p")]
#[test]
fn token_insert_and_list_round_trip() {
    let db = StateDb::open_in_memory().unwrap();
    assert!(db.list_tokens().unwrap().is_empty());

    let token = sample_token();
    let issued_at = chrono::DateTime::from_timestamp(1_800_000_000, 0).unwrap();
    db.insert_token(&token, issued_at).unwrap();

    let listed = db.list_tokens().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].token, token);
    assert_eq!(listed[0].issued_at, issued_at);
}

#[cfg(feature = "p2p")]
#[test]
fn token_revocation_is_recorded_and_queryable() {
    let db = StateDb::open_in_memory().unwrap();
    let now = chrono::DateTime::from_timestamp(1_800_000_000, 0).unwrap();
    assert!(!db.is_token_revoked("tok-store-1").unwrap());

    // First revocation is new; a second is a no-op.
    assert!(db.revoke_token("tok-store-1", now).unwrap());
    assert!(!db.revoke_token("tok-store-1", now).unwrap());

    assert!(db.is_token_revoked("tok-store-1").unwrap());
    assert!(db.revoked_token_ids().unwrap().contains("tok-store-1"));
}

#[cfg(feature = "p2p")]
#[test]
fn duplicate_token_id_is_rejected() {
    let db = StateDb::open_in_memory().unwrap();
    let token = sample_token();
    let issued_at = chrono::DateTime::from_timestamp(1_800_000_000, 0).unwrap();
    db.insert_token(&token, issued_at).unwrap();
    // Re-issuing the same token id must be a hard error, never a silent
    // overwrite.
    assert!(db.insert_token(&token, issued_at).is_err());
}

// ── Data-verb grant filter tests ──

#[test]
fn list_data_grants_returns_only_data_verbs() {
    let db = StateDb::open_in_memory().unwrap();
    // Insert a mix of data and non-data grants.
    db.insert_grant(&Grant {
        grantee: DeviceId::new("PEER"),
        capability: Capability::DataRead,
        scope: Scope::folder("/work"),
        granted_by: DeviceId::new("OWNER"),
        expires: None,
    })
    .unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("PEER"),
        capability: Capability::PinWrite,
        scope: Scope::folder("/work"),
        granted_by: DeviceId::new("OWNER"),
        expires: None,
    })
    .unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("PEER"),
        capability: Capability::DataWrite,
        scope: Scope::folder("/work"),
        granted_by: DeviceId::new("OWNER"),
        expires: None,
    })
    .unwrap();

    let all = db.list_grants().unwrap();
    assert_eq!(all.len(), 3, "three grants total");

    let data = db.list_data_grants().unwrap();
    assert_eq!(data.len(), 2, "two data-verb grants");
    assert!(
        data.iter().all(|r| r.grant.capability.is_data_verb()),
        "every returned grant must be a data verb"
    );
}

#[test]
fn list_data_grants_empty_when_no_data_grants() {
    let db = StateDb::open_in_memory().unwrap();
    db.insert_grant(&sample_grant()).unwrap();
    assert!(
        db.list_data_grants().unwrap().is_empty(),
        "no data grants when only admin grants exist"
    );
}

// ── Data-receive quarantine tests ──

fn quarantine_record(folder_id: &str, peer: &str, path: &str) -> QuarantineRecord {
    QuarantineRecord {
        folder_id: folder_id.to_owned(),
        peer_device: peer.to_owned(),
        path: path.to_owned(),
        file_json: "{\"name\":\"test\"}".to_owned(),
        observed_at: chrono::DateTime::from_timestamp(1_800_000_000, 0).unwrap(),
    }
}

#[test]
fn quarantine_upsert_list_count_round_trip() {
    let db = StateDb::open_in_memory().unwrap();
    let rec = quarantine_record("folder1", "PEER", "/work/a.txt");
    db.upsert_quarantine(&rec).unwrap();

    let count = db.quarantine_count("folder1", "PEER").unwrap();
    assert_eq!(count, 1);

    let listed = db.list_quarantine("folder1", "PEER").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, "/work/a.txt");
    assert_eq!(listed[0].file_json, "{\"name\":\"test\"}");
}

#[test]
fn quarantine_upsert_replaces_same_key() {
    let db = StateDb::open_in_memory().unwrap();
    let rec = quarantine_record("folder1", "PEER", "/work/a.txt");
    db.upsert_quarantine(&rec).unwrap();
    // A newer proposal for the same path replaces the older row.
    let updated = QuarantineRecord {
        file_json: "{\"name\":\"updated\"}".to_owned(),
        ..rec
    };
    db.upsert_quarantine(&updated).unwrap();
    let listed = db.list_quarantine("folder1", "PEER").unwrap();
    assert_eq!(listed.len(), 1, "upsert must replace, not append");
    assert_eq!(listed[0].file_json, "{\"name\":\"updated\"}");
}

#[test]
fn quarantine_prune_removes_all_rows_for_peer_folder() {
    let db = StateDb::open_in_memory().unwrap();
    db.upsert_quarantine(&quarantine_record("folder1", "PEER", "/work/a.txt"))
        .unwrap();
    db.upsert_quarantine(&quarantine_record("folder1", "PEER", "/work/b.txt"))
        .unwrap();
    // A row for a different peer must not be pruned.
    db.upsert_quarantine(&quarantine_record("folder1", "OTHER", "/work/c.txt"))
        .unwrap();

    let pruned = db.prune_quarantine("folder1", "PEER").unwrap();
    assert_eq!(pruned, 2);
    assert_eq!(db.quarantine_count("folder1", "PEER").unwrap(), 0);
    // The OTHER peer's row must still exist.
    assert_eq!(db.quarantine_count("folder1", "OTHER").unwrap(), 1);
}

#[test]
fn quarantine_different_folders_are_isolated() {
    let db = StateDb::open_in_memory().unwrap();
    db.upsert_quarantine(&quarantine_record("folder1", "PEER", "/work/a.txt"))
        .unwrap();
    db.upsert_quarantine(&quarantine_record("folder2", "PEER", "/work/a.txt"))
        .unwrap();

    assert_eq!(db.quarantine_count("folder1", "PEER").unwrap(), 1);
    assert_eq!(db.quarantine_count("folder2", "PEER").unwrap(), 1);

    db.prune_quarantine("folder1", "PEER").unwrap();
    assert_eq!(db.quarantine_count("folder1", "PEER").unwrap(), 0);
    assert_eq!(
        db.quarantine_count("folder2", "PEER").unwrap(),
        1,
        "pruning folder1 must not affect folder2"
    );
}

// ── Exec sessions (schema v8) ──

#[cfg(feature = "exec")]
fn exec_row(id: u64, scope: Scope) -> ExecSessionRow {
    ExecSessionRow {
        id,
        kind: cascade_exec::ExecKind::Pty,
        owner_device: DeviceId::new("OWNER"),
        scope,
        command: "/bin/sh".to_owned(),
        started_at: Utc::now(),
    }
}

#[cfg(feature = "exec")]
#[test]
fn exec_session_scope_resolves_spawn_scope() {
    let db = StateDb::open_in_memory().unwrap();
    db.insert_exec_session(&exec_row(1, Scope::folder("/personal")))
        .unwrap();
    let resolved = db.exec_session_scope(1).unwrap();
    assert_eq!(
        resolved,
        Some((DeviceId::new("OWNER"), Scope::folder("/personal"))),
        "the session's owner and spawn scope must round-trip",
    );
    // An unknown id resolves to None — a session-id-only verb on it is
    // refused rather than falling back to a caller-chosen scope.
    assert_eq!(db.exec_session_scope(999).unwrap(), None);
}

#[cfg(feature = "exec")]
#[test]
fn ended_exec_session_no_longer_resolves() {
    let db = StateDb::open_in_memory().unwrap();
    db.insert_exec_session(&exec_row(2, Scope::folder("/work")))
        .unwrap();
    assert!(db.exec_session_scope(2).unwrap().is_some());
    let ended = db
        .mark_exec_session_ended(2, Utc::now(), Some(0), None)
        .unwrap();
    assert!(ended, "marking a live session ended must update a row");
    assert_eq!(
        db.exec_session_scope(2).unwrap(),
        None,
        "an ended session must not resolve a scope — a verb on it is refused",
    );
    // Marking an already-ended (or unknown) session ended is a no-op.
    assert!(
        !db.mark_exec_session_ended(2, Utc::now(), None, None)
            .unwrap()
    );
}

#[cfg(feature = "exec")]
#[test]
fn list_live_exec_sessions_excludes_ended() {
    let db = StateDb::open_in_memory().unwrap();
    db.insert_exec_session(&exec_row(3, Scope::folder("/a")))
        .unwrap();
    db.insert_exec_session(&exec_row(4, Scope::folder("/b")))
        .unwrap();
    db.mark_exec_session_ended(3, Utc::now(), Some(0), None)
        .unwrap();
    let live = db.list_live_exec_sessions().unwrap();
    assert_eq!(live.len(), 1, "only the live session is listed");
    assert_eq!(live.first().map(|s| s.id), Some(4));
    assert_eq!(
        live.first().map(|s| s.scope.clone()),
        Some(Scope::folder("/b"))
    );
}

#[test]
fn parked_changes_round_trip_per_backend_and_clear_when_empty() {
    use crate::types::{Change, ParkCause, ParkedChange};
    let db = StateDb::open_in_memory().unwrap();
    let parked = ParkedChange {
        change: Change::Created(FileEntry::file(
            ItemId::new("a", "dir/f"),
            ItemId::new("a", "dir"),
            "f".into(),
        )),
        cause: ParkCause::MissingParent {
            parent: ItemId::new("a", "dir"),
        },
        attempts: 2,
        retry_at_cycle: 5,
    };
    db.set_parked("a", std::slice::from_ref(&parked)).unwrap();
    let read = db.get_parked("a").unwrap();
    let [got] = read.as_slice() else {
        panic!("one parked change expected, got {read:?}");
    };
    assert_eq!(got.cause, parked.cause);
    assert_eq!((got.attempts, got.retry_at_cycle), (2, 5));
    assert_eq!(got.change.entry().id, ItemId::new("a", "dir/f"));
    assert!(db.get_parked("b").unwrap().is_empty());
    db.set_parked("a", &[]).unwrap();
    assert!(db.get_parked("a").unwrap().is_empty());
}

/// Each query of `files` that runs for every request or every sync cycle reads through an index: a scan of the table costs in proportion to the whole tree.
#[test]
fn per_request_queries_of_files_do_not_scan_the_table() {
    let db = StateDb::open_in_memory().unwrap();
    let conn = db.conn.lock().unwrap();
    let delete_subtree = "DELETE FROM files WHERE id IN (
        WITH RECURSIVE subtree(id) AS (
            SELECT id FROM files WHERE id = ?1
            UNION ALL
            SELECT f.id FROM files f INNER JOIN subtree s ON f.parent_id = s.id
        )
        SELECT id FROM subtree)";
    for sql in [LIST_CHILDREN_SQL, LIST_DIRTY_SQL, delete_subtree] {
        let parameters = [""; 1];
        let bound = sql.matches('?').count();
        let plan: Vec<String> = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap()
            .query_map(rusqlite::params_from_iter(&parameters[..bound]), |row| {
                row.get(3)
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        // A scan of the partial index of dirty rows reads only dirty rows.
        let scans: Vec<&String> = plan
            .iter()
            .filter(|step| step.starts_with("SCAN f") && !step.contains("idx_files_dirty"))
            .collect();
        assert!(scans.is_empty(), "{sql}: {plan:?}");
    }
}
