//! Opening and upgrading the state database: the migration runs once and atomically, never reruns a destructive step, refuses a newer schema, revokes the tokens the old owner path could have minted, and leaves the files readable by their owner only.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};

use cascade_p2p::identity::DeviceIdentity;
use chrono::{Duration, Utc};
use rusqlite::Connection;

use super::schema::{self, SchemaVersion, UPGRADE_AUDIT_ACTOR};
use super::{StateDb, shared_secret_hash};
use crate::manage::{Capability, CapabilityToken, DeviceId, Scope};

/// A database file at schema v9, the last version released before owner sessions, as a released binary leaves it.
fn v9_database(dir: &Path) -> PathBuf {
    let path = dir.join("state.db");
    let conn = Connection::open(&path).unwrap();
    schema::migrate(&conn, SchemaVersion(0), SchemaVersion(9)).unwrap();
    StateDb::set_version(&conn, SchemaVersion(9)).unwrap();
    path
}

fn token(identity: &DeviceIdentity, id: &str, bearer: &str) -> CapabilityToken {
    CapabilityToken::issue(
        id,
        identity,
        &DeviceId::new(bearer.to_owned()),
        Capability::PinWrite,
        Scope::folder("/work"),
        Utc::now() + Duration::days(30),
    )
    .unwrap()
}

/// Insert `token` into a v9 `capability_tokens` table, which has no provenance column yet.
fn insert_v9_token(conn: &Connection, token: &CapabilityToken) {
    let claims = &token.claims;
    let (scope_kind, scope_path) = claims.scope.to_columns();
    conn.execute(
        "INSERT INTO capability_tokens
             (token_id, issuer, bearer, capability, scope_kind, scope_path, expires, issued_at, token_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        (
            &claims.token_id,
            claims.issuer.as_str(),
            claims.bearer.as_str(),
            claims.capability.as_wire(),
            scope_kind,
            scope_path,
            claims.expires.timestamp(),
            Utc::now().timestamp(),
            serde_json::to_string(token).unwrap(),
        ),
    )
    .unwrap();
}

/// Record `token` as `cascade token issue` does: the token row and its audit row, with the node as actor.
fn record_cli_issue(conn: &Connection, token: &CapabilityToken) {
    insert_v9_token(conn, token);
    conn.execute(
        "INSERT INTO manage_audit
             (timestamp, actor_device, capability, scope_kind, scope_path, command, outcome)
         VALUES (?1, ?2, 'pin:write', 'folder', '/work', ?3, 'allowed')",
        (
            Utc::now().timestamp(),
            token.claims.issuer.as_str(),
            format!(
                "token issue {} to {}",
                token.claims.token_id,
                token.claims.bearer.as_str()
            ),
        ),
    )
    .unwrap();
}

fn version(db: &StateDb) -> SchemaVersion {
    StateDb::get_version(&db.conn.lock().unwrap()).unwrap()
}

fn upgrade_audit_rows(db: &StateDb) -> Vec<String> {
    db.list_audit()
        .unwrap()
        .into_iter()
        .filter(|record| record.entry.actor_device.as_str() == UPGRADE_AUDIT_ACTOR)
        .map(|record| record.entry.command)
        .collect()
}

/// Write `version` as the stored schema version, as a binary from before schema v10 does after rerunning its migrations on every open.
fn rewrite_version(path: &Path, version: SchemaVersion) {
    let conn = Connection::open(path).unwrap();
    StateDb::set_version(&conn, version).unwrap();
}

#[test]
fn upgrading_revokes_every_token_the_old_owner_path_could_have_minted() {
    let dir = tempfile::tempdir().unwrap();
    let path = v9_database(dir.path());
    let node = DeviceIdentity::generate().unwrap();
    let cli_issued = token(&node, "cli-issued", "peer-a");
    let web_minted = token(&node, "web-minted", "peer-b");
    let already_revoked = token(&node, "already-revoked", "peer-c");
    {
        let conn = Connection::open(&path).unwrap();
        record_cli_issue(&conn, &cli_issued);
        insert_v9_token(&conn, &web_minted);
        insert_v9_token(&conn, &already_revoked);
        conn.execute(
            "INSERT INTO token_revocations (token_id, revoked_at) VALUES ('already-revoked', 1)",
            [],
        )
        .unwrap();
        // An audit row naming the web-minted token but written by another actor does not make it traceable.
        conn.execute(
            "INSERT INTO manage_audit
                 (timestamp, actor_device, capability, scope_kind, scope_path, command, outcome)
             VALUES (1, 'pwa-someone', 'grant:admin', 'node', NULL, 'token issue web-minted to peer-b', 'allowed')",
            [],
        )
        .unwrap();
    }

    let db = StateDb::open(&path).unwrap();
    assert_eq!(version(&db), SchemaVersion::current());
    assert!(!db.is_token_revoked("cli-issued").unwrap());
    assert!(db.is_token_revoked("web-minted").unwrap());
    assert!(db.is_token_revoked("already-revoked").unwrap());
    assert_eq!(
        upgrade_audit_rows(&db),
        ["token revoke 1 tokens issued before owner sessions"]
    );
}

#[test]
fn upgrading_keeps_a_plaintext_secret_only_as_its_hash() {
    let dir = tempfile::tempdir().unwrap();
    let path = v9_database(dir.path());
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO daemon_secret (id, secret, created_at) VALUES (1, 'generated-by-v11', 'then')",
            [],
        )
        .unwrap();
    }
    // A v9 database has the old `auth_codes` shape, so v11 rebuilds it and clears the secret before v12 could carry it over.
    let db = StateDb::open(&path).unwrap();
    assert_eq!(db.shared_secret_hash().unwrap(), None);

    // A database a v11 binary migrated has the hashed `auth_codes` and may hold a secret it generated; v12 keeps that secret, as a hash only.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    {
        let conn = Connection::open(&path).unwrap();
        schema::migrate(&conn, SchemaVersion(0), SchemaVersion(11)).unwrap();
        StateDb::set_version(&conn, SchemaVersion(11)).unwrap();
        conn.execute(
            "INSERT INTO daemon_secret (id, secret, created_at) VALUES (1, 'generated-by-v11', 'then')",
            [],
        )
        .unwrap();
    }
    let db = StateDb::open(&path).unwrap();
    assert_eq!(
        db.shared_secret_hash().unwrap(),
        Some(shared_secret_hash("generated-by-v11"))
    );
    let plaintext_rows: i64 = db
        .conn
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM daemon_secret", [], |row| row.get(0))
        .unwrap();
    assert_eq!(plaintext_rows, 0);
}

#[test]
fn an_old_binary_rewriting_its_version_does_not_rerun_destructive_steps() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    let node = DeviceIdentity::generate().unwrap();
    {
        let db = StateDb::open(&path).unwrap();
        // State the operator created after upgrading: a regenerated secret, a pending login code and a token minted through the web API.
        db.insert_shared_secret_hash(&shared_secret_hash("regenerated"), Utc::now())
            .unwrap();
        db.insert_pairing_code("code-hash", Utc::now(), Utc::now() + Duration::minutes(5))
            .unwrap();
        db.insert_token(&token(&node, "minted-since", "peer"), Utc::now())
            .unwrap();
    }
    rewrite_version(&path, SchemaVersion(9));

    let db = StateDb::open(&path).unwrap();
    assert_eq!(version(&db), SchemaVersion::current());
    assert_eq!(
        db.shared_secret_hash().unwrap(),
        Some(shared_secret_hash("regenerated"))
    );
    assert!(!db.is_token_revoked("minted-since").unwrap());
    let codes: i64 = db
        .conn
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM auth_codes", [], |row| row.get(0))
        .unwrap();
    assert_eq!(codes, 1);
}

#[test]
fn a_database_v11_migrated_before_markers_existed_is_not_rebuilt() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    {
        let conn = Connection::open(&path).unwrap();
        schema::migrate(&conn, SchemaVersion(0), SchemaVersion(11)).unwrap();
        conn.execute("DELETE FROM schema_meta WHERE key LIKE 'applied:%'", [])
            .unwrap();
        StateDb::set_version(&conn, SchemaVersion(9)).unwrap();
        conn.execute(
            "INSERT INTO auth_codes (code_hash, kind, poll_hash, status, created_at, expires_at)
             VALUES ('in-flight', 'pairing', NULL, 'pending', 1, 4102444800)",
            [],
        )
        .unwrap();
    }
    let db = StateDb::open(&path).unwrap();
    let codes: i64 = db
        .conn
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM auth_codes", [], |row| row.get(0))
        .unwrap();
    assert_eq!(codes, 1);
}

#[test]
fn a_database_newer_than_the_binary_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    drop(StateDb::open(&path).unwrap());
    rewrite_version(&path, SchemaVersion(SchemaVersion::current().0 + 1));
    let error = StateDb::open(&path).unwrap_err();
    assert!(error.to_string().contains("newer"), "{error}");
}

#[test]
fn concurrent_opens_of_a_v9_database_migrate_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = v9_database(dir.path());
    let node = DeviceIdentity::generate().unwrap();
    {
        let conn = Connection::open(&path).unwrap();
        insert_v9_token(&conn, &token(&node, "untraced", "peer"));
    }

    let openers = 4;
    let barrier = Arc::new(Barrier::new(openers));
    let handles: Vec<_> = (0..openers)
        .map(|_| {
            let barrier = Arc::clone(&barrier);
            let path = path.clone();
            std::thread::spawn(move || {
                barrier.wait();
                StateDb::open(&path).map(drop)
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap().unwrap();
    }

    let db = StateDb::open(&path).unwrap();
    assert_eq!(version(&db), SchemaVersion::current());
    assert_eq!(upgrade_audit_rows(&db).len(), 1);
    assert!(db.is_token_revoked("untraced").unwrap());
}

#[cfg(unix)]
mod permissions {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    fn side(path: &Path, suffix: &str) -> PathBuf {
        let mut side = path.as_os_str().to_owned();
        side.push(suffix);
        PathBuf::from(side)
    }

    #[test]
    fn a_new_database_its_directory_and_its_log_files_are_private() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("config").join("state.db");
        let db = StateDb::open(&path).unwrap();
        db.insert_shared_secret_hash("hash", Utc::now()).unwrap();
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&side(&path, "-wal")), 0o600);
        assert_eq!(mode(&side(&path, "-shm")), 0o600);
    }

    #[test]
    fn an_existing_readable_database_and_log_are_narrowed_on_open() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("state.db");
        drop(StateDb::open(&path).unwrap());
        let wal = side(&path, "-wal");
        std::fs::write(&wal, b"").unwrap();
        for file in [&path, &wal] {
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        let _db = StateDb::open(&path).unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&wal), 0o600);
    }
}

/// A database written while an entry called `root` took the backend root's id records what was replayed beside it under that entry, and its cursor keeps the backend from being read again. Upgrading forgets that backend's files, but for edits not yet uploaded, so that the next sync rebuilds them, and leaves every other backend alone.
#[test]
fn upgrade_forgets_a_backend_that_filed_entries_under_one_called_root() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    let conn = Connection::open(&path).unwrap();
    schema::migrate(&conn, SchemaVersion(0), SchemaVersion(14)).unwrap();
    StateDb::set_version(&conn, SchemaVersion(14)).unwrap();
    conn.execute_batch(
        "INSERT INTO backends (id, backend_type, display_name) VALUES ('hit', 'p2p', 'h'), ('ok', 'p2p', 'o');
         INSERT INTO files (id, backend_id, path, parent_id, name, is_dir, dirty) VALUES
             ('hit:root', 'hit', 'hit/root', 'hit:root', 'root', 1, 0),
             ('hit:other', 'hit', 'hit/root/other', 'hit:root', 'other', 1, 0),
             ('hit:unsent', 'hit', 'hit/unsent', 'hit:root', 'unsent', 0, 1),
             ('ok:root/x', 'ok', 'ok/x', 'ok:root', 'x', 0, 0);
         INSERT INTO sync_cursors (backend_id, cursor) VALUES ('hit', '7'), ('ok', '9');",
    )
    .unwrap();
    drop(conn);

    drop(StateDb::open(&path).unwrap());

    let conn = Connection::open(&path).unwrap();
    let column = |sql: &str| -> Vec<String> {
        conn.prepare(sql)
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        column("SELECT id FROM files ORDER BY id"),
        ["hit:unsent", "ok:root/x"]
    );
    assert_eq!(column("SELECT backend_id FROM sync_cursors"), ["ok"]);
}
