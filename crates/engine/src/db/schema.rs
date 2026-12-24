use anyhow::Result;
use rusqlite::{Connection, OptionalExtension as _};

/// Schema version tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SchemaVersion(pub i32);

impl std::fmt::Display for SchemaVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl SchemaVersion {
    /// Current schema version.
    #[must_use]
    pub const fn current() -> Self {
        Self(17)
    }
}

/// One migration step: the version it brings the schema to, and the function that applies it.
type Step = (i32, fn(&Connection) -> Result<()>);

/// Every migration step, in order.
const STEPS: [Step; 17] = [
    (1, v1_init),
    (2, v2_manage_plane),
    (3, v3_capability_tokens),
    (4, v4_data_receive_quarantine),
    (5, v5_data_explicit_control),
    (6, v6_auth_codes),
    (7, v7_max_file_length_rules),
    (8, v8_exec_sessions),
    (9, v9_parked_changes),
    (10, v10_owner_sessions),
    (11, v11_hashed_auth_codes),
    (12, v12_owner_authority),
    (13, v13_owner_provenance),
    (14, v14_path_query_indexes),
    (15, v15_forget_misfiled),
    (16, v16_restricted_peers),
    (17, v17_peer_links),
];

/// Run the migration steps after `from` up to and including `to`, on `conn`, which the caller runs inside one transaction that also records `to` as the version.
///
/// Released binaries before schema v10 rerun every step on every open and then write their own (older) version back, so a step after v9 can run again on a database it has already migrated. Each such step is therefore idempotent: it creates only what is missing, and a step that deletes or revokes runs at most once, guarded by a marker it records in `schema_meta` in the same transaction (`run_once`).
pub fn migrate(conn: &Connection, from: SchemaVersion, to: SchemaVersion) -> Result<()> {
    for (version, step) in STEPS {
        if from.0 < version && version <= to.0 {
            step(conn)?;
        }
    }
    Ok(())
}

/// Run `step` unless the marker `applied:<name>` is in `schema_meta`, then record the marker. The caller holds the migration transaction, so the step and its marker commit together or not at all.
fn run_once(
    conn: &Connection,
    name: &str,
    step: impl FnOnce(&Connection) -> Result<()>,
) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)",
        [],
    )?;
    let key = format!("applied:{name}");
    let applied: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM schema_meta WHERE key = ?1)",
        [&key],
        |row| row.get(0),
    )?;
    if applied {
        return Ok(());
    }
    step(conn)?;
    conn.execute(
        "INSERT INTO schema_meta (key, value) VALUES (?1, '1')",
        [&key],
    )?;
    Ok(())
}

/// Whether `table` has a column named `column`.
fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
        (table, column),
        |row| row.get(0),
    )?)
}

/// Initial schema — all tables for Phase 1.
fn v1_init(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS files (
            id            TEXT PRIMARY KEY,
            backend_id    TEXT NOT NULL,
            path          TEXT UNIQUE NOT NULL,
            parent_id     TEXT,
            name          TEXT NOT NULL,
            is_dir        BOOLEAN NOT NULL,
            size          INTEGER,
            mime_type     TEXT,
            mod_time      INTEGER,
            remote_hash   TEXT,
            local_hash    TEXT,

            cache_state   TEXT NOT NULL DEFAULT 'online',
            provenance    TEXT NOT NULL DEFAULT 'cloud',
            disk_path     TEXT,
            local_path    TEXT,
            cached_at     INTEGER,
            last_access   INTEGER,
            dirty         BOOLEAN NOT NULL DEFAULT FALSE,
            synced_at     INTEGER,

            FOREIGN KEY (backend_id) REFERENCES backends(id)
        );

        CREATE INDEX IF NOT EXISTS idx_files_path ON files(path);
        CREATE INDEX IF NOT EXISTS idx_files_backend ON files(backend_id);
        CREATE INDEX IF NOT EXISTS idx_files_cache_state ON files(cache_state);
        CREATE INDEX IF NOT EXISTS idx_files_last_access ON files(last_access);

        CREATE TABLE IF NOT EXISTS backends (
            id            TEXT PRIMARY KEY,
            backend_type  TEXT NOT NULL,
            display_name  TEXT NOT NULL,
            mount_path    TEXT,
            config        TEXT
        );

        CREATE TABLE IF NOT EXISTS pin_rules (
            id            INTEGER PRIMARY KEY,
            path_glob     TEXT NOT NULL,
            recursive     BOOLEAN NOT NULL DEFAULT TRUE,
            conditions    TEXT
        );

        CREATE UNIQUE INDEX IF NOT EXISTS idx_pin_rules_path ON pin_rules(path_glob);

        CREATE TABLE IF NOT EXISTS lifecycle_policies (
            id            INTEGER PRIMARY KEY,
            path_glob     TEXT NOT NULL,
            max_age       INTEGER,
            max_file_size INTEGER,
            priority      INTEGER NOT NULL DEFAULT 0,
            conditions    TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_lifecycle_priority ON lifecycle_policies(priority DESC);

        CREATE TABLE IF NOT EXISTS config_cache (
            dir_path      TEXT PRIMARY KEY,
            modified_at   INTEGER,
            config        TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sync_cursors (
            backend_id    TEXT PRIMARY KEY,
            cursor        TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS p2p_peers (
            device_id     TEXT PRIMARY KEY,
            name          TEXT,
            addresses     TEXT,
            last_seen     INTEGER,
            online        BOOLEAN NOT NULL DEFAULT FALSE
        );

        CREATE TABLE IF NOT EXISTS p2p_block_index (
            file_id       TEXT NOT NULL,
            block_index   INTEGER NOT NULL,
            block_hash    BLOB NOT NULL,
            PRIMARY KEY (file_id, block_index)
        );

        CREATE INDEX IF NOT EXISTS idx_block_hash ON p2p_block_index(block_hash);
        ",
    )?;

    Ok(())
}

/// Schema v2 — the node management plane.
///
/// Two tables back the capability model in [`crate::manage`]: `grants` holds
/// the capability grants resolved at authorisation time, and `manage_audit` is
/// an append-only log of every management command the node processed. The
/// audit table has no `UPDATE` or `DELETE` path in the typed API so a
/// compromised manager cannot erase its tracks.
fn v2_manage_plane(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS grants (
            id            INTEGER PRIMARY KEY,
            grantee       TEXT NOT NULL,
            capability    TEXT NOT NULL,
            scope_kind    TEXT NOT NULL,
            scope_path    TEXT,
            granted_by    TEXT NOT NULL,
            expires       INTEGER
        );

        CREATE INDEX IF NOT EXISTS idx_grants_grantee ON grants(grantee);

        CREATE TABLE IF NOT EXISTS manage_audit (
            id            INTEGER PRIMARY KEY,
            timestamp     INTEGER NOT NULL,
            actor_device  TEXT NOT NULL,
            capability    TEXT NOT NULL,
            scope_kind    TEXT NOT NULL,
            scope_path    TEXT,
            command       TEXT NOT NULL,
            outcome       TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_manage_audit_ts ON manage_audit(timestamp);
        ",
    )?;

    Ok(())
}

/// Schema v3 — signed capability tokens.
///
/// Two tables back the portable-grant model in [`crate::manage::token`].
/// `capability_tokens` records every token this node issued, so the owner can
/// list and reprint them; the full signed token is stored as JSON because a
/// token is a self-contained credential the bearer carries offline.
/// `token_revocations` is the append-only revocation list the verify path
/// consults — a token id appearing here is a hard rejection at verify time.
/// Neither table has a typed `DELETE` path: an issued token is a historical
/// fact and a revocation is permanent, so a compromised manager cannot un-issue
/// or un-revoke to cover its tracks. Issue and revoke events are additionally
/// recorded in the existing `manage_audit` log.
fn v3_capability_tokens(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS capability_tokens (
            token_id      TEXT PRIMARY KEY,
            issuer        TEXT NOT NULL,
            bearer        TEXT NOT NULL,
            capability    TEXT NOT NULL,
            scope_kind    TEXT NOT NULL,
            scope_path    TEXT,
            expires       INTEGER NOT NULL,
            issued_at     INTEGER NOT NULL,
            token_json    TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_capability_tokens_bearer ON capability_tokens(bearer);

        CREATE TABLE IF NOT EXISTS token_revocations (
            token_id      TEXT PRIMARY KEY,
            revoked_at    INTEGER NOT NULL
        );
        ",
    )?;

    Ok(())
}

/// Schema v4 — directional data-sharing receive-only quarantine.
///
/// `data_receive_quarantine` holds proposed index rows that arrived from a
/// peer whose `data:write` grant for the folder was absent or expired. Rather
/// than silently discarding the frame (which would hide what the peer is
/// trying to push) or merging it into the authoritative index (which would
/// violate the grant), rejected rows are parked here, keyed by
/// `(folder_id, peer_device, path)`.
///
/// A newer proposal for the same path replaces the older (INSERT OR REPLACE),
/// so the table is bounded by the number of distinct paths per peer per
/// folder — it does not grow without bound. The rows are surfaced to the
/// operator as "rejected local additions from `<peer>`". If the operator later
/// grants `data:write` for that peer, quarantined rows become eligible to
/// merge on the next index exchange (the peer re-sends; the node does not
/// auto-replay the quarantine, so a stale proposal cannot resurrect deleted
/// content). Rows may also be pruned explicitly by the operator.
fn v4_data_receive_quarantine(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS data_receive_quarantine (
            folder_id     TEXT NOT NULL,
            peer_device   TEXT NOT NULL,
            path          TEXT NOT NULL,
            file_json     TEXT NOT NULL,
            observed_at   INTEGER NOT NULL,
            PRIMARY KEY (folder_id, peer_device, path)
        );

        CREATE INDEX IF NOT EXISTS idx_quarantine_folder_peer
            ON data_receive_quarantine(folder_id, peer_device);
        ",
    )?;

    Ok(())
}

/// Schema v5 — explicit-control bit for directional data sharing.
///
/// `data_explicit_control` is the durable backing for the F2 invariant: a
/// peer who has *ever* presented a verified data-verb token for a folder is
/// in explicit-control mode for that folder, even after the token has been
/// revoked or has expired. The runtime data-plane gate consults the bit so
/// the absent direction stays denied; a token-only restriction cannot be
/// widened back to the trusted-peer default by revoking or letting the
/// token lapse.
///
/// The bit is set on the first successful token verify (folded in by the
/// `DataAuthority` impl) and persists across restarts, so a stale
/// restart cannot re-introduce the F2 widening. An explicit
/// `clear_data_explicit_control` row operation — the only path that
/// removes a row — exists for the operator to return the peer to the
/// trusted-peer default after they have removed the underlying grant.
fn v5_data_explicit_control(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS data_explicit_control (
            peer_device   TEXT NOT NULL,
            folder_id     TEXT NOT NULL,
            data_read     BOOLEAN NOT NULL,
            data_write    BOOLEAN NOT NULL,
            observed_at   INTEGER NOT NULL,
            PRIMARY KEY (peer_device, folder_id)
        );
        ",
    )?;

    Ok(())
}

/// Schema v6 — PWA authentication codes and daemon shared secret.
///
/// `auth_codes` holds short-lived pending codes for two flows:
/// - *pairing*: the CLI generates a code, the PWA submits it to get a token.
/// - *device*: the PWA requests a code, the CLI authorises it, the PWA polls
///   until the token appears.
///
/// `daemon_secret` is a single-row table holding a hex-encoded secret the
/// operator shares with the PWA for password-style authentication.
fn v6_auth_codes(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS auth_codes (
            code        TEXT PRIMARY KEY,
            kind        TEXT NOT NULL,
            status      TEXT NOT NULL DEFAULT 'pending',
            token_id    TEXT,
            token_json  TEXT,
            created_at  TEXT NOT NULL,
            expires_at  TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_auth_codes_status
            ON auth_codes(status);

        CREATE TABLE IF NOT EXISTS daemon_secret (
            id          INTEGER PRIMARY KEY CHECK (id = 1),
            secret      TEXT NOT NULL,
            created_at  TEXT NOT NULL
        );
        ",
    )?;

    Ok(())
}

/// Schema v7 -- max file length rules.
///
/// `max_file_length_rules` holds per-path-glob constraints on the maximum
/// allowed file size. Rules are matched by priority (higher wins) and
/// optionally gated by a conditional expression string evaluated against
/// the engine's `EvalContext`.
fn v7_max_file_length_rules(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS max_file_length_rules (
            id            INTEGER PRIMARY KEY,
            path_glob     TEXT NOT NULL,
            max_bytes     INTEGER NOT NULL,
            priority      INTEGER NOT NULL DEFAULT 0,
            conditions    TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_max_file_length_priority
            ON max_file_length_rules(priority DESC);
        ",
    )?;

    Ok(())
}

/// Schema v8 -- exec sessions (PTY and headless process control).
///
/// `exec_sessions` tracks every PTY / process session the node spawns through
/// the management plane. The row is the durable, restart-survivable record the
/// dispatcher resolves a write/resize/kill/signal verb's authorisation scope
/// from: a verb that carries only a session id resolves its target scope from
/// `scope_kind` / `scope_path` here, never the caller-advertised wire scope, so
/// a caller holding `exec:pty` over `/work` cannot drive a session spawned under
/// `/personal`. The two scope columns reuse the exact `Scope::to_columns` /
/// `Scope::from_columns` encoding the `grants` and `manage_audit` tables use.
///
/// `owner_device` is the authenticated caller that spawned the session, and the
/// `command` summary backs both audit and the enumerate-for-authorised-peer
/// requirement. `ended_at` is NULL while a session is live and set on exit;
/// because exec rows are operational state rather than integrity state, a future
/// prune of ended rows is acceptable (unlike the audit and token tables, which
/// have no DELETE path).
fn v8_exec_sessions(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS exec_sessions (
            id            INTEGER PRIMARY KEY,
            kind          TEXT NOT NULL,
            owner_device  TEXT NOT NULL,
            scope_kind    TEXT NOT NULL,
            scope_path    TEXT,
            command       TEXT NOT NULL,
            started_at    INTEGER NOT NULL,
            ended_at      INTEGER,
            exit_code     INTEGER,
            exit_signal   INTEGER
        );

        CREATE INDEX IF NOT EXISTS idx_exec_sessions_owner ON exec_sessions(owner_device);
        CREATE INDEX IF NOT EXISTS idx_exec_sessions_live ON exec_sessions(ended_at);
        ",
    )?;

    Ok(())
}

/// Changes the sync runner could not apply yet, held per backend as a JSON
/// array of [`ParkedChange`](crate::types::ParkedChange) so the cursor
/// can move past them without losing them across a restart.
fn v9_parked_changes(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS parked_changes (
            backend_id    TEXT PRIMARY KEY,
            changes       TEXT NOT NULL
        );
        ",
    )?;

    Ok(())
}

/// Schema v10: owner sessions.
///
/// `owner_sessions` names the capability tokens a login issued: a pairing code, the shared secret, or an approved device code. A presented token is an owner session only when it is a root token this node signed and its id and bearer appear here, so the owner class follows from proof of control of the node rather than from the shape of a token's claims (every token the node signs names the node as its issuer). Rows are never deleted: an owner session ends by expiry or by revoking its token id.
fn v10_owner_sessions(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS owner_sessions (
            token_id      TEXT PRIMARY KEY,
            bearer        TEXT NOT NULL,
            source        TEXT NOT NULL,
            issued_at     INTEGER NOT NULL
        );
        ",
    )?;

    Ok(())
}

/// Schema v11: login codes stored by hash, and the shared secret reset.
///
/// `auth_codes` is rebuilt to hold only SHA-256 hashes: `code_hash` of the pairing or device code, and for a device code `poll_hash` of the separate poll secret its requesting page collects the session with, so the database never holds a usable code and lookups never compare a secret byte by byte. Times are Unix seconds. Statuses are `pending`, `approved` (a device code an authenticated principal approved) and `consumed`. The old rows are short-lived and dropped. The shared secret is deleted because earlier versions derived it from the time it was generated rather than from a random source; `cascade auth secret` generates a random one on its next run.
///
/// It runs once ([`run_once`]), and not at all on a database whose `auth_codes` already has the hashed shape, which covers a database this step migrated before steps recorded markers: rerunning it would delete the codes in flight and the secret the operator generated since.
fn v11_hashed_auth_codes(conn: &Connection) -> Result<()> {
    run_once(conn, "v11", |conn| {
        if has_column(conn, "auth_codes", "code_hash")? {
            return Ok(());
        }
        conn.execute_batch(
            "
            DROP TABLE IF EXISTS auth_codes;

            CREATE TABLE auth_codes (
                code_hash     TEXT PRIMARY KEY,
                kind          TEXT NOT NULL,
                poll_hash     TEXT UNIQUE,
                status        TEXT NOT NULL,
                created_at    INTEGER NOT NULL,
                expires_at    INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_auth_codes_kind_status
                ON auth_codes(kind, status);

            DELETE FROM daemon_secret;
            ",
        )?;
        Ok(())
    })
}

/// The `manage_audit` actor recorded for the tokens the v12 step revokes: no device acted, the upgrade did.
pub const UPGRADE_AUDIT_ACTOR: &str = "schema-upgrade-v12";

/// Schema v12: the shared secret stored as a hash, and the tokens the unauthenticated owner path could have minted revoked.
///
/// `shared_secret` holds only the domain-tagged SHA-256 of the shared secret ([`super::shared_secret_hash`]), so the database no longer holds a credential that yields an owner session. A plaintext secret in the old `daemon_secret` table (one a schema v11 binary generated) is carried over as its hash and the plaintext row deleted; nothing writes `daemon_secret` again.
///
/// Before schema v10 the web API treated every root token this node signed as an owner, and its logins issued one to any caller, so an owner token could be had without proof of control and could mint further tokens of any capability, scope, bearer and expiry. None of those can be told apart from a legitimate token afterwards, so this step revokes every unrevoked token that is neither an owner session from a v10 login nor one `cascade token issue` recorded in the audit log (the row `token issue <id> to <bearer>` with the node as actor, which only the CLI writes). Operators lose their browser logins from before the upgrade and any token minted through the web API, and must sign in again and reissue those; tokens issued with `cascade token issue` keep working. One audit row records how many tokens were revoked.
///
/// It runs once ([`run_once`]): a rerun would revoke tokens minted through the web API since the upgrade.
fn v12_owner_authority(conn: &Connection) -> Result<()> {
    run_once(conn, "v12", |conn| {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS shared_secret (
                id            INTEGER PRIMARY KEY CHECK (id = 1),
                secret_hash   TEXT NOT NULL,
                created_at    INTEGER NOT NULL
            );
            ",
        )?;
        let now = chrono::Utc::now().timestamp();
        let plaintext: Option<String> = conn
            .query_row("SELECT secret FROM daemon_secret WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        if let Some(secret) = plaintext {
            conn.execute(
                "INSERT OR IGNORE INTO shared_secret (id, secret_hash, created_at) VALUES (1, ?1, ?2)",
                (super::shared_secret_hash(&secret), now),
            )?;
        }
        conn.execute("DELETE FROM daemon_secret", [])?;

        let revoked = conn.execute(
            "INSERT INTO token_revocations (token_id, revoked_at)
             SELECT t.token_id, ?1 FROM capability_tokens t
             WHERE NOT EXISTS (SELECT 1 FROM token_revocations r WHERE r.token_id = t.token_id)
               AND NOT EXISTS (SELECT 1 FROM owner_sessions o WHERE o.token_id = t.token_id)
               AND NOT EXISTS (
                   SELECT 1 FROM manage_audit a
                   WHERE a.actor_device = t.issuer
                     AND a.outcome = 'allowed'
                     AND a.command = 'token issue ' || t.token_id || ' to ' || t.bearer
               )",
            [now],
        )?;
        if revoked > 0 {
            conn.execute(
                "INSERT INTO manage_audit
                     (timestamp, actor_device, capability, scope_kind, scope_path, command, outcome)
                 VALUES (?1, ?2, 'grant:admin', 'node', NULL, ?3, 'allowed')",
                (
                    now,
                    UPGRADE_AUDIT_ACTOR,
                    format!("token revoke {revoked} tokens issued before owner sessions"),
                ),
            )?;
        }
        Ok(())
    })
}

/// Schema v13: where each owner session and web-minted token came from.
///
/// - `auth_codes.requester` and `auth_codes.client` record, for a device code, the network address of the page that requested it and the label and user agent it sent, so the operator approving the code sees what they approve. Both are supplied by the requester and shown as such.
/// - `auth_codes.approved_by` and `owner_sessions.parent` record who approved a device code: the token id of the owner session that approved it, or `cli` for `cascade auth device approve`. A pairing-code or shared-secret session has no parent.
/// - `capability_tokens.minted_by` records the token id of the session that minted a token through the web API; it is empty for a token the CLI issued.
///
/// Revoking a token revokes every session it approved and every token it minted, transitively, so revoking a stolen owner session also ends what it created. Rows from before this version have no parent and no minter.
fn v13_owner_provenance(conn: &Connection) -> Result<()> {
    for (table, column) in [
        ("auth_codes", "requester"),
        ("auth_codes", "client"),
        ("auth_codes", "approved_by"),
        ("owner_sessions", "parent"),
        ("capability_tokens", "minted_by"),
    ] {
        if !has_column(conn, table, column)? {
            conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {column} TEXT"), [])?;
        }
    }
    conn.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_auth_codes_requester ON auth_codes(requester, kind, status);
        CREATE INDEX IF NOT EXISTS idx_owner_sessions_parent ON owner_sessions(parent);
        CREATE INDEX IF NOT EXISTS idx_capability_tokens_minted_by ON capability_tokens(minted_by);
        ",
    )?;
    Ok(())
}

/// Schema v14: the indexes the per-request and per-cycle queries of `files` need, so that each costs in proportion to what it returns rather than to the whole tree.
fn v14_path_query_indexes(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_files_parent ON files(parent_id, name);
        CREATE INDEX IF NOT EXISTS idx_files_dirty ON files(dirty) WHERE dirty = TRUE;
        ",
    )?;
    Ok(())
}

/// Schema v15: forget the files of a backend that recorded an entry under the id of its root.
///
/// A user's entry called `root` used to take the id `<backend>:root`, which is the backend root's, and whatever was replayed after it was filed inside it (cascade issue 266). The sync cursor keeps those rows from ever being read again, so the backend's rows and cursor go and the next sync rebuilds them. Rows holding an edit not yet uploaded stay. It runs once ([`run_once`]).
fn v15_forget_misfiled(conn: &Connection) -> Result<()> {
    run_once(conn, "v15", |conn| {
        conn.execute_batch(
            "
            CREATE TEMP TABLE misfiled AS
                SELECT DISTINCT backend_id FROM files
                WHERE name = 'root' AND id = backend_id || ':root';
            DELETE FROM files WHERE backend_id IN (SELECT backend_id FROM misfiled) AND NOT dirty;
            DELETE FROM sync_cursors WHERE backend_id IN (SELECT backend_id FROM misfiled);
            DELETE FROM parked_changes WHERE backend_id IN (SELECT backend_id FROM misfiled);
            DROP TABLE misfiled;
            ",
        )?;
        Ok(())
    })
}

/// Schema v16: the peers whose data access is closed by default.
///
/// A peer named here reads and writes only the folders it holds a live data grant or token for, so withdrawing its last one leaves it nothing. A peer that is not named keeps the default for a trusted peer. A row may name a device the node has not met, so that it can be restricted before it is trusted.
fn v16_restricted_peers(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS restricted_peers (
            peer_device   TEXT PRIMARY KEY,
            restricted_at INTEGER NOT NULL
        );
        ",
    )?;
    Ok(())
}

/// Schema v17: the peers linked to a wire-mesh group.
///
/// `peer_device` is the peer's device id and `key_id` the wire-mesh id of the same certificate's key, both derived from the certificate. `device_certificate` is the wire-mesh device certificate that names whose device it is, absent when the peer's own key is the member's. A linked peer has a row in `restricted_peers` too, which stays when the link ends.
fn v17_peer_links(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS peer_links (
            peer_device        TEXT PRIMARY KEY,
            group_id           TEXT NOT NULL,
            key_id             TEXT NOT NULL,
            device_certificate BLOB
        );
        ",
    )?;
    Ok(())
}
