#[cfg(feature = "native")]
mod links;
#[cfg(feature = "native")]
mod restricted;
#[cfg(feature = "native")]
pub mod schema;

#[cfg(feature = "native")]
use crate::db::schema::SchemaVersion;
#[cfg(feature = "p2p")]
use crate::manage::token::CapabilityToken;
use crate::manage::{Capability, DeviceId, Grant, Scope};
use crate::types::ItemId;
#[cfg(feature = "native")]
use crate::types::{CacheState, Cursor, FileEntry, ParkedChange};
#[cfg(feature = "native")]
use anyhow::Result;
use chrono::{DateTime, Utc};
#[cfg(feature = "native")]
use rusqlite::{Connection, OptionalExtension};
#[cfg(feature = "native")]
use std::path::Path;
#[cfg(feature = "native")]
use std::sync::Mutex;

#[cfg(feature = "native")]
pub use links::PeerLink;

// ───────────── Native-only: StateDb (rusqlite-backed) ─────────────

/// How long opening the database waits for another connection's write transaction (the daemon's or another CLI command's) before failing with "database is locked". Migrating a large database inside that transaction is the longest such wait.
#[cfg(feature = "native")]
pub const OPEN_BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_mins(1);

/// How long to wait before retrying a switch to write-ahead-log mode that `SQLite` refused as busy.
#[cfg(feature = "native")]
const WAL_SWITCH_RETRY: std::time::Duration = std::time::Duration::from_millis(10);

/// Put the database in write-ahead-log mode, retrying while another connection holds it.
///
/// Switching a database from its rollback journal to write-ahead-log mode takes a shared lock and then an exclusive one. When two connections do that at once (the daemon and a CLI command opening a new database, or one an old binary left in rollback mode), `SQLite` detects the possible deadlock and refuses one of them with `SQLITE_BUSY` without calling the busy handler, and its documented response is to retry. Retries stop after [`OPEN_BUSY_TIMEOUT`], the busy handler's own limit.
#[cfg(feature = "native")]
pub fn enable_wal(conn: &Connection) -> Result<()> {
    let started = std::time::Instant::now();
    loop {
        match conn.execute_batch("PRAGMA journal_mode=WAL;") {
            Err(rusqlite::Error::SqliteFailure(error, _))
                if error.code == rusqlite::ErrorCode::DatabaseBusy
                    && started.elapsed() < OPEN_BUSY_TIMEOUT =>
            {
                std::thread::sleep(WAL_SWITCH_RETRY);
            }
            other => return other.map_err(Into::into),
        }
    }
}

/// The files `SQLite` keeps beside a database in write-ahead-log mode (and the rollback journal before the switch), which hold copies of its pages.
#[cfg(feature = "native")]
const SQLITE_SIDE_FILE_SUFFIXES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// The domain tag of the shared secret's stored hash, distinct from the tags of the login-code hashes.
#[cfg(feature = "native")]
const SHARED_SECRET_HASH_DOMAIN: &[u8] = b"cascade-shared-secret-v1\0";

/// The stored form of the shared secret: the hex SHA-256 of a domain tag and the secret. The secret is 128 random bits, so a fast hash leaves nothing to guess from the stored value.
#[cfg(feature = "native")]
#[must_use]
pub fn shared_secret_hash(secret: &str) -> String {
    use sha2::{Digest as _, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(SHARED_SECRET_HASH_DOMAIN);
    hasher.update(secret.as_bytes());
    data_encoding::HEXLOWER.encode(&hasher.finalize())
}

#[cfg(feature = "native")]
/// Cap a logical `u64` size into the `i64` range `SQLite` stores integers in,
/// for binding via `Option::map`. A real file never exceeds `i64::MAX` bytes
/// (8 EiB), so the saturation point is unreachable; this exists only because
/// rusqlite 0.40 dropped the `u64` `ToSql` impl to prevent silent truncation.
fn size_to_sql(size: u64) -> i64 {
    i64::try_from(size).unwrap_or(i64::MAX)
}

#[cfg(feature = "native")]
/// Read an optional `size` column back as `u64`. The column is stored as
/// `i64` (see [`size_to_sql`]); a negative value is never written, so it
/// clamps to 0. Mirrors the inline `Option<i64>` round-trip the
/// `mod_time` column already uses.
fn size_from_row(row: &rusqlite::Row<'_>, idx: usize) -> rusqlite::Result<Option<u64>> {
    Ok(row
        .get::<_, Option<i64>>(idx)?
        .map(|s| u64::try_from(s).unwrap_or(0)))
}

#[cfg(feature = "native")]
/// `SQLite` state database. Stores file metadata, backend config,
/// pin rules, lifecycle policies, config cache, sync cursors, and P2P state.
pub struct StateDb {
    conn: Mutex<Connection>,
}

#[cfg(feature = "native")]
impl std::fmt::Debug for StateDb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StateDb").finish_non_exhaustive()
    }
}

/// The query behind [`StateDb::list_children`], run for every directory listed.
#[cfg(feature = "native")]
const LIST_CHILDREN_SQL: &str =
    "SELECT id, parent_id, name, path, is_dir, size, mime_type, mod_time, remote_hash
             FROM files WHERE parent_id = ?1";

/// The query behind [`StateDb::list_dirty_files`], run every sync cycle.
#[cfg(feature = "native")]
const LIST_DIRTY_SQL: &str = "SELECT id, backend_id, path, parent_id, name, is_dir, size,
                    mime_type, mod_time, remote_hash, local_path
             FROM files WHERE dirty = TRUE
             ORDER BY path ASC";

#[cfg(feature = "native")]
impl StateDb {
    /// Open (or create) the state database at the given path.
    /// Creates the directory and initialises the schema if needed.
    ///
    /// The database holds every issued token and the shared-secret hash, so on Unix it is created readable by the owning user only, before `SQLite` opens it, and an existing database and its write-ahead log and shared-memory files are narrowed to the owner (see [`cascade_private_fs`]; `SQLite` creates the log and shared-memory files with the database file's mode). A missing directory is created private; an existing one keeps its mode.
    ///
    /// # Errors
    ///
    /// An error creating or narrowing the files, opening the database, or migrating it, including a database whose schema version is newer than this binary knows.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            cascade_private_fs::create_private_dir_all(parent)?;
        }
        cascade_private_fs::ensure_private_file(path)?;
        for suffix in SQLITE_SIDE_FILE_SUFFIXES {
            let mut side = path.as_os_str().to_owned();
            side.push(suffix);
            cascade_private_fs::restrict_file_if_present(Path::new(&side))?;
        }

        let conn = Connection::open(path)?;
        conn.busy_timeout(OPEN_BUSY_TIMEOUT)?;
        enable_wal(&conn)?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;

        Ok(db)
    }

    /// Open an in-memory database (for testing).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;

        Ok(db)
    }

    /// Run schema migrations, once, atomically.
    ///
    /// The daemon and a CLI command may open the same database at once, so the version is read and the migrations and the new version written inside one `BEGIN IMMEDIATE` transaction: the second opener waits for the first to commit, then reads the migrated version and runs nothing. A database whose version is newer than this binary knows is refused rather than opened, since this binary cannot know what the newer schema means.
    fn migrate(&self) -> Result<()> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;

        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let current_version = Self::get_version(&tx)?;
        let target_version = SchemaVersion::current();

        if current_version > target_version {
            anyhow::bail!(
                "the state database has schema version {current_version}, newer than the {target_version} this cascade binary supports; upgrade cascade to open it"
            );
        }
        if current_version < target_version {
            schema::migrate(&tx, current_version, target_version)?;
            Self::set_version(&tx, target_version)?;
        }
        tx.commit()?;

        Ok(())
    }

    /// The schema version recorded in `schema_meta`, or 0 for a database no migration has run on.
    ///
    /// The version is stored as text, so it is read as text and parsed: reading it as an integer fails for every stored value, which made every open rerun every migration.
    fn get_version(conn: &Connection) -> Result<SchemaVersion> {
        let has_meta: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_meta')",
            [],
            |row| row.get(0),
        )?;
        if !has_meta {
            return Ok(SchemaVersion(0));
        }
        let stored: Option<String> = conn
            .query_row(
                "SELECT value FROM schema_meta WHERE key = 'version'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let version = stored
            .map(|value| {
                value
                    .parse::<i32>()
                    .map_err(|e| anyhow::anyhow!("invalid schema version `{value}`: {e}"))
            })
            .transpose()?;
        Ok(SchemaVersion(version.unwrap_or(0)))
    }

    fn set_version(conn: &Connection, version: SchemaVersion) -> Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)",
            [],
        )?;
        conn.execute(
            "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('version', ?1)",
            [&version.0.to_string()],
        )?;
        Ok(())
    }

    // ── File operations ──

    /// Upsert a file entry into the database.
    ///
    /// The `files.path` column is set to `entry.path` if non-empty, or falls
    /// back to `entry.name`. At this phase the two are always equal; future
    /// phases assemble a mount-prefixed VFS path and store it here.
    pub fn upsert_file(&self, entry: &FileEntry) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        // Use the explicit VFS path when available; fall back to the bare name
        // for entries whose path has not yet been resolved (backwards-compatible
        // during the transition phases).
        let vfs_path = if entry.path.is_empty() {
            &entry.name
        } else {
            &entry.path
        };
        conn.execute(
            "INSERT OR REPLACE INTO files (
                id, backend_id, path, parent_id, name, is_dir, size,
                mime_type, mod_time, remote_hash, cache_state, provenance
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            (
                &entry.id.0,
                entry.id.backend_id(),
                vfs_path,
                &entry.parent_id.0,
                &entry.name,
                entry.is_dir,
                entry.size.map(size_to_sql),
                &entry.mime_type,
                entry.mod_time.map(|t| t.timestamp()),
                &entry.hash,
                "online",
                "cloud",
            ),
        )?;
        Ok(())
    }

    /// Get a file entry by ID.
    pub fn get_file(&self, id: &ItemId) -> Result<Option<FileEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, is_dir, size, mime_type, mod_time, remote_hash
             FROM files WHERE id = ?1",
        )?;

        let result = stmt.query_row([&id.0], |row| {
            Ok(FileEntry {
                id: ItemId(row.get(0)?),
                parent_id: ItemId(row.get(1)?),
                name: row.get(2)?,
                path: row.get(3)?,
                is_dir: row.get(4)?,
                size: size_from_row(row, 5)?,
                mime_type: row.get(6)?,
                mod_time: row
                    .get::<_, Option<i64>>(7)?
                    .map(|ts| chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default()),
                hash: row.get(8)?,
            })
        });

        match result {
            Ok(entry) => Ok(Some(entry)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Look up the stored VFS path for a file by its [`ItemId`].
    ///
    /// Returns `None` when the file is not in the database. The returned string
    /// is the `files.path` column value — the full VFS-absolute, mount-prefixed
    /// path assembled by the sync runner.
    pub fn get_file_path(&self, id: &ItemId) -> Result<Option<String>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let result = conn.query_row("SELECT path FROM files WHERE id = ?1", [&id.0], |row| {
            row.get::<_, String>(0)
        });
        // Distinguish a genuine absence (no such row) from a real SQL or lock
        // error. Collapsing both into `None` would let a failed lookup masquerade
        // as a missing parent and silently misroute the path assembly, so the
        // error case propagates loudly.
        match result {
            Ok(path) => Ok(Some(path)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Delete a file entry by ID.
    pub fn delete_file(&self, id: &ItemId) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute("DELETE FROM files WHERE id = ?1", [&id.0])?;
        Ok(())
    }

    /// Delete a file or directory and every descendant in one statement.
    pub fn delete_subtree(&self, root_id: &ItemId) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "WITH RECURSIVE subtree(id) AS (
                SELECT id FROM files WHERE id = ?1
                UNION ALL
                SELECT f.id FROM files f INNER JOIN subtree s ON f.parent_id = s.id
             )
             DELETE FROM files WHERE id IN (SELECT id FROM subtree)",
            [&root_id.0],
        )?;
        Ok(())
    }

    /// Update the cache state of a file.
    pub fn update_cache_state(&self, id: &ItemId, state: CacheState) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "UPDATE files SET cache_state = ?1, last_access = ?2 WHERE id = ?3",
            (state.as_str(), now, &id.0),
        )?;
        Ok(())
    }

    /// Get the cache state of a file.
    pub fn get_cache_state(&self, id: &ItemId) -> Result<Option<CacheState>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let result: Option<String> = conn
            .query_row(
                "SELECT cache_state FROM files WHERE id = ?1",
                [&id.0],
                |row| row.get(0),
            )
            .ok();

        match result {
            Some(s) => Ok(Some(s.parse()?)),
            None => Ok(None),
        }
    }

    // ── Sync cursor operations ──

    /// Store a sync cursor for a backend.
    pub fn set_cursor(&self, backend_id: &str, cursor: &Cursor) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT OR REPLACE INTO sync_cursors (backend_id, cursor) VALUES (?1, ?2)",
            (backend_id, &cursor.0),
        )?;
        Ok(())
    }

    /// Replace the changes parked for `backend_id` with `parked`; an empty
    /// slice clears them.
    pub fn set_parked(&self, backend_id: &str, parked: &[ParkedChange]) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        if parked.is_empty() {
            conn.execute(
                "DELETE FROM parked_changes WHERE backend_id = ?1",
                [backend_id],
            )?;
        } else {
            conn.execute(
                "INSERT OR REPLACE INTO parked_changes (backend_id, changes) VALUES (?1, ?2)",
                (backend_id, serde_json::to_string(parked)?),
            )?;
        }
        Ok(())
    }

    /// The changes parked for `backend_id`, in the order they were parked.
    pub fn get_parked(&self, backend_id: &str) -> Result<Vec<ParkedChange>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let stored: Option<String> = conn
            .query_row(
                "SELECT changes FROM parked_changes WHERE backend_id = ?1",
                [backend_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(match stored {
            Some(json) => serde_json::from_str(&json)?,
            None => Vec::new(),
        })
    }

    /// Get the sync cursor for a backend.
    pub fn get_cursor(&self, backend_id: &str) -> Result<Option<Cursor>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let result = conn
            .query_row(
                "SELECT cursor FROM sync_cursors WHERE backend_id = ?1",
                [backend_id],
                |row| row.get::<_, String>(0),
            )
            .ok();
        Ok(result.map(Cursor))
    }

    // ── Backend registration ──

    /// Register a backend in the database.
    pub fn register_backend(
        &self,
        id: &str,
        backend_type: &str,
        display_name: &str,
        mount_path: Option<&str>,
        config: Option<&str>,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT OR REPLACE INTO backends (id, backend_type, display_name, mount_path, config)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            (id, backend_type, display_name, mount_path, config),
        )?;
        Ok(())
    }

    /// Look up the persisted mount path for a backend by its id.
    ///
    /// Returns `Ok(None)` when no backend row exists yet (first run for that
    /// backend) and `Ok(Some(None))` when the row exists but its `mount_path`
    /// is `NULL`. A genuine SQL or lock error propagates loudly rather than
    /// collapsing into an absence, so a failed lookup cannot masquerade as an
    /// unregistered backend and silently re-default its mount.
    pub fn get_backend_mount(&self, id: &str) -> Result<Option<Option<String>>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let result = conn.query_row(
            "SELECT mount_path FROM backends WHERE id = ?1",
            [id],
            |row| row.get::<_, Option<String>>(0),
        );
        match result {
            Ok(mount) => Ok(Some(mount)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Remove a registered backend by ID. Returns `true` if a row was deleted.
    pub fn remove_backend(&self, id: &str) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute("DELETE FROM backends WHERE id = ?1", [id])?;
        Ok(rows > 0)
    }

    /// List all registered backends.
    pub fn list_backends(&self) -> Result<Vec<BackendRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn
            .prepare("SELECT id, backend_type, display_name, mount_path, config FROM backends")?;

        let records = stmt
            .query_map([], |row| {
                Ok(BackendRecord {
                    id: row.get(0)?,
                    backend_type: row.get(1)?,
                    display_name: row.get(2)?,
                    mount_path: row.get(3)?,
                    config: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(records)
    }

    // ── Pin rule operations ──

    /// Add a pin rule.
    pub fn add_pin_rule(
        &self,
        path_glob: &str,
        recursive: bool,
        conditions: Option<&str>,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT OR REPLACE INTO pin_rules (path_glob, recursive, conditions) VALUES (?1, ?2, ?3)",
            (path_glob, recursive, conditions),
        )?;
        Ok(())
    }

    /// Remove a pin rule by path glob.
    pub fn remove_pin_rule(&self, path_glob: &str) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute("DELETE FROM pin_rules WHERE path_glob = ?1", [path_glob])?;
        Ok(rows > 0)
    }

    /// List all pin rules.
    pub fn list_pin_rules(&self) -> Result<Vec<PinRuleRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt =
            conn.prepare("SELECT id, path_glob, recursive, conditions FROM pin_rules")?;
        let rules = stmt
            .query_map([], |row| {
                Ok(PinRuleRecord {
                    id: row.get(0)?,
                    path_glob: row.get(1)?,
                    recursive: row.get(2)?,
                    conditions: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rules)
    }

    // ── Lifecycle policy operations ──

    /// Add a lifecycle policy.
    pub fn add_lifecycle_policy(
        &self,
        path_glob: &str,
        max_age: Option<i64>,
        max_file_size: Option<i64>,
        priority: i32,
        conditions: Option<&str>,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT INTO lifecycle_policies (path_glob, max_age, max_file_size, priority, conditions)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            (path_glob, max_age, max_file_size, priority, conditions),
        )?;
        Ok(())
    }

    /// List all lifecycle policies ordered by priority descending.
    pub fn list_lifecycle_policies(&self) -> Result<Vec<LifecyclePolicyRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, path_glob, max_age, max_file_size, priority, conditions
             FROM lifecycle_policies ORDER BY priority DESC",
        )?;
        let policies = stmt
            .query_map([], |row| {
                Ok(LifecyclePolicyRecord {
                    id: row.get(0)?,
                    path_glob: row.get(1)?,
                    max_age: row.get(2)?,
                    max_file_size: row.get(3)?,
                    priority: row.get(4)?,
                    conditions: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(policies)
    }

    /// Remove a lifecycle policy by ID.
    pub fn remove_lifecycle_policy(&self, id: i64) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute("DELETE FROM lifecycle_policies WHERE id = ?1", [id])?;
        Ok(rows > 0)
    }

    // ── Cache queries ──

    /// List all files in a given cache state.
    pub fn list_files_by_cache_state(&self, state: CacheState) -> Result<Vec<FileEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, is_dir, size, mime_type, mod_time, remote_hash
             FROM files WHERE cache_state = ?1",
        )?;
        let entries = stmt
            .query_map([state.as_str()], |row| {
                Ok(FileEntry {
                    id: ItemId(row.get(0)?),
                    parent_id: ItemId(row.get(1)?),
                    name: row.get(2)?,
                    path: row.get(3)?,
                    is_dir: row.get(4)?,
                    size: size_from_row(row, 5)?,
                    mime_type: row.get(6)?,
                    mod_time: row
                        .get::<_, Option<i64>>(7)?
                        .map(|ts| chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default()),
                    hash: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    /// List all files in the state database.
    pub fn list_all_files(&self) -> Result<Vec<FileEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, is_dir, size, mime_type, mod_time, remote_hash
             FROM files",
        )?;
        let entries = stmt
            .query_map([], |row| {
                Ok(FileEntry {
                    id: ItemId(row.get(0)?),
                    parent_id: ItemId(row.get(1)?),
                    name: row.get(2)?,
                    path: row.get(3)?,
                    is_dir: row.get(4)?,
                    size: size_from_row(row, 5)?,
                    mime_type: row.get(6)?,
                    mod_time: row
                        .get::<_, Option<i64>>(7)?
                        .map(|ts| chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default()),
                    hash: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    /// List all file entries whose parent matches the given [`ItemId`] string.
    pub fn list_children(&self, parent_id: &str) -> Result<Vec<FileEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare_cached(LIST_CHILDREN_SQL)?;
        let entries = stmt
            .query_map([&parent_id], |row| {
                Ok(FileEntry {
                    id: ItemId(row.get(0)?),
                    parent_id: ItemId(row.get(1)?),
                    name: row.get(2)?,
                    path: row.get(3)?,
                    is_dir: row.get(4)?,
                    size: size_from_row(row, 5)?,
                    mime_type: row.get(6)?,
                    mod_time: row
                        .get::<_, Option<i64>>(7)?
                        .map(|ts| chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default()),
                    hash: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    /// Get total cache size (sum of sizes of cached/pinned files).
    pub fn cache_size(&self) -> Result<i64> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let size: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(size), 0) FROM files WHERE cache_state IN ('cached', 'pinned')",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);
        Ok(size)
    }

    // ── Dirty file operations ──

    /// Mark a file as dirty (locally modified, pending upload).
    pub fn mark_dirty(&self, id: &ItemId) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute("UPDATE files SET dirty = TRUE WHERE id = ?1", [&id.0])?;
        Ok(())
    }

    /// Clear the dirty flag for a file (upload succeeded).
    pub fn clear_dirty(&self, id: &ItemId) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute("UPDATE files SET dirty = FALSE WHERE id = ?1", [&id.0])?;
        Ok(())
    }

    /// Set the local (on-disk) path and VFS path for a file.
    /// Used by the cache layer when a file is materialised to disk.
    pub fn set_file_paths(&self, id: &ItemId, path: &str, local_path: &str) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "UPDATE files SET path = ?1, local_path = ?2 WHERE id = ?3",
            (path, local_path, &id.0),
        )?;
        Ok(())
    }

    /// Check whether a file is marked dirty.
    pub fn is_dirty(&self, id: &ItemId) -> Result<Option<bool>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let result = conn
            .query_row("SELECT dirty FROM files WHERE id = ?1", [&id.0], |row| {
                row.get::<_, bool>(0)
            })
            .ok();
        Ok(result)
    }

    /// List all files with `dirty = TRUE`, ordered by path for deterministic processing.
    pub fn list_dirty_files(&self) -> Result<Vec<DirtyFileRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare_cached(LIST_DIRTY_SQL)?;
        let records = stmt
            .query_map([], |row| {
                Ok(DirtyFileRecord {
                    id: ItemId(row.get(0)?),
                    backend_id: row.get(1)?,
                    path: row.get(2)?,
                    parent_id: ItemId(row.get(3)?),
                    name: row.get(4)?,
                    is_dir: row.get(5)?,
                    size: size_from_row(row, 6)?,
                    mime_type: row.get(7)?,
                    mod_time: row
                        .get::<_, Option<i64>>(8)?
                        .map(|ts| chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default()),
                    remote_hash: row.get(9)?,
                    local_path: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(records)
    }

    /// Find eviction candidates: cached (not pinned) files ordered by `last_access` ascending (LRU).
    pub fn eviction_candidates(&self, limit: usize) -> Result<Vec<FileEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, name, path, is_dir, size, mime_type, mod_time, remote_hash
             FROM files
             WHERE cache_state = 'cached' AND dirty = FALSE
             ORDER BY last_access ASC
             LIMIT ?1",
        )?;
        let entries = stmt
            .query_map([i64::try_from(limit).unwrap_or(i64::MAX)], |row| {
                Ok(FileEntry {
                    id: ItemId(row.get(0)?),
                    parent_id: ItemId(row.get(1)?),
                    name: row.get(2)?,
                    path: row.get(3)?,
                    is_dir: row.get(4)?,
                    size: size_from_row(row, 5)?,
                    mime_type: row.get(6)?,
                    mod_time: row
                        .get::<_, Option<i64>>(7)?
                        .map(|ts| chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default()),
                    hash: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    // ── P2P operations ──

    /// Store block index for a file. Each block hash is recorded with its
    /// ordinal position so blocks can be looked up in order.
    pub fn index_p2p_blocks(&self, file_id: &ItemId, block_hashes: &[[u8; 32]]) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        // Remove any previous index for this file.
        conn.execute(
            "DELETE FROM p2p_block_index WHERE file_id = ?1",
            [&file_id.0],
        )?;
        for (index, hash) in block_hashes.iter().enumerate() {
            let block_index =
                i64::try_from(index).map_err(|e| anyhow::anyhow!("block index overflow: {e}"))?;
            conn.execute(
                "INSERT INTO p2p_block_index (file_id, block_index, block_hash) VALUES (?1, ?2, ?3)",
                (&file_id.0, block_index, hash.as_slice()),
            )?;
        }
        Ok(())
    }

    /// Get block hashes for a file, in ordinal order.
    pub fn get_p2p_blocks(&self, file_id: &ItemId) -> Result<Vec<[u8; 32]>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT block_hash FROM p2p_block_index WHERE file_id = ?1 ORDER BY block_index ASC",
        )?;
        let hashes = stmt
            .query_map([&file_id.0], |row| {
                let hash_blob: Vec<u8> = row.get(0)?;
                let arr: [u8; 32] = hash_blob.try_into().unwrap_or([0u8; 32]);
                Ok(arr)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(hashes)
    }

    /// Store or update a known peer.
    pub fn upsert_peer(
        &self,
        device_id: &str,
        address: &str,
        last_seen: DateTime<Utc>,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT OR REPLACE INTO p2p_peers (device_id, addresses, last_seen, online) VALUES (?1, ?2, ?3, TRUE)",
            (device_id, address, last_seen.timestamp()),
        )?;
        Ok(())
    }

    /// List all known peers.
    pub fn list_peers(&self) -> Result<Vec<PeerRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt =
            conn.prepare("SELECT device_id, name, addresses, last_seen, online FROM p2p_peers")?;
        let peers = stmt
            .query_map([], |row| {
                let last_seen_ts: Option<i64> = row.get(3)?;
                Ok(PeerRecord {
                    device_id: row.get(0)?,
                    name: row.get(1)?,
                    addresses: row.get(2)?,
                    last_seen: last_seen_ts.and_then(|ts| DateTime::from_timestamp(ts, 0)),
                    online: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(peers)
    }

    // ── Management-plane grant operations ──

    /// Insert a capability grant. Returns the row id assigned by `SQLite`.
    pub fn insert_grant(&self, grant: &Grant) -> Result<i64> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let (scope_kind, scope_path) = grant.scope.to_columns();
        conn.execute(
            "INSERT INTO grants (grantee, capability, scope_kind, scope_path, granted_by, expires)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (
                grant.grantee.as_str(),
                grant.capability.as_wire(),
                scope_kind,
                scope_path,
                grant.granted_by.as_str(),
                grant.expires.map(|e| e.timestamp()),
            ),
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// List every grant currently held, in insertion order.
    pub fn list_grants(&self) -> Result<Vec<GrantRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, grantee, capability, scope_kind, scope_path, granted_by, expires
             FROM grants ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map([], Self::grant_record_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter().map(GrantRecord::try_from_raw).collect()
    }

    /// The stored [`Scope`] of the grant with row id `id`, or `None` when no
    /// such grant exists.
    ///
    /// Used by the management-plane dispatcher to authorise a `GrantRevoke`
    /// against the scope of the row it will actually delete, rather than a
    /// caller-advertised wire scope.
    pub fn grant_scope(&self, id: i64) -> Result<Option<Scope>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let row = conn.query_row(
            "SELECT scope_kind, scope_path FROM grants WHERE id = ?1",
            [id],
            |row| {
                let kind: String = row.get(0)?;
                let path: Option<String> = row.get(1)?;
                Ok((kind, path))
            },
        );
        match row {
            Ok((kind, path)) => {
                let scope = Scope::from_columns(&kind, path)
                    .ok_or_else(|| anyhow::anyhow!("invalid scope kind in grant {id}: {kind}"))?;
                Ok(Some(scope))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Revoke a grant by its row id. Returns `true` if a row was deleted.
    pub fn revoke_grant(&self, id: i64) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute("DELETE FROM grants WHERE id = ?1", [id])?;
        Ok(rows > 0)
    }

    /// Read a raw grant row. The capability and scope are validated by
    /// [`GrantRecord::try_from_raw`] after the SQL boundary.
    fn grant_record_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawGrantRow> {
        let expires_ts: Option<i64> = row.get(6)?;
        Ok(RawGrantRow {
            id: row.get(0)?,
            grantee: row.get(1)?,
            capability: row.get(2)?,
            scope_kind: row.get(3)?,
            scope_path: row.get(4)?,
            granted_by: row.get(5)?,
            expires: expires_ts.and_then(|ts| DateTime::from_timestamp(ts, 0)),
        })
    }

    // ── Management-plane audit operations ──

    /// Append an audit row. The audit log is append-only — there is
    /// deliberately no update or delete path.
    pub fn append_audit(&self, entry: &AuditEntry) -> Result<i64> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        insert_audit_row(&conn, entry)?;
        Ok(conn.last_insert_rowid())
    }

    /// List audit rows in append order (ascending row id, which is also
    /// chronological for a monotonic clock).
    pub fn list_audit(&self) -> Result<Vec<AuditRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, actor_device, capability, scope_kind, scope_path, command, outcome
             FROM manage_audit ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map([], Self::audit_record_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter().map(AuditRecord::try_from_raw).collect()
    }

    /// Read a raw audit row. The capability and scope are validated by
    /// [`AuditRecord::try_from_raw`] after the SQL boundary.
    fn audit_record_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawAuditRow> {
        let timestamp_ts: i64 = row.get(1)?;
        Ok(RawAuditRow {
            id: row.get(0)?,
            timestamp: timestamp_ts,
            actor_device: row.get(2)?,
            capability: row.get(3)?,
            scope_kind: row.get(4)?,
            scope_path: row.get(5)?,
            command: row.get(6)?,
            outcome: row.get(7)?,
        })
    }

    // ── Exec-session operations ──

    /// Insert a live exec session, returning the row id it was stored under.
    ///
    /// `id` is the [`ExecSessionId`](cascade_exec::ExecSessionId) the provider
    /// minted; it is the primary key so the dispatcher can resolve a session's
    /// spawn scope from it later. `scope` is the folder the session was spawned
    /// under — the extent a subsequent write/resize/kill/signal verb is
    /// authorised over, never the caller-advertised wire scope.
    #[cfg(feature = "exec")]
    pub fn insert_exec_session(&self, session: &ExecSessionRow) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let (scope_kind, scope_path) = session.scope.to_columns();
        conn.execute(
            "INSERT INTO exec_sessions
                 (id, kind, owner_device, scope_kind, scope_path, command, started_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            (
                i64::try_from(session.id)
                    .map_err(|_| anyhow::anyhow!("exec session id exceeds i64"))?,
                session.kind_wire(),
                session.owner_device.as_str(),
                scope_kind,
                scope_path,
                &session.command,
                session.started_at.timestamp(),
            ),
        )?;
        Ok(())
    }

    /// Mark an exec session ended, recording its exit code and signal. Returns
    /// `true` if a live row was updated.
    #[cfg(feature = "exec")]
    pub fn mark_exec_session_ended(
        &self,
        id: u64,
        ended_at: DateTime<Utc>,
        exit_code: Option<i32>,
        exit_signal: Option<i32>,
    ) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute(
            "UPDATE exec_sessions
                SET ended_at = ?2, exit_code = ?3, exit_signal = ?4
              WHERE id = ?1 AND ended_at IS NULL",
            (
                i64::try_from(id).map_err(|_| anyhow::anyhow!("exec session id exceeds i64"))?,
                ended_at.timestamp(),
                exit_code,
                exit_signal,
            ),
        )?;
        Ok(rows > 0)
    }

    /// List every currently-live exec session (`ended_at IS NULL`), in spawn
    /// order. Backs the enumerate-for-authorised-peer requirement.
    #[cfg(feature = "exec")]
    pub fn list_live_exec_sessions(&self) -> Result<Vec<ExecSessionRow>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, kind, owner_device, scope_kind, scope_path, command, started_at
             FROM exec_sessions WHERE ended_at IS NULL ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let kind: String = row.get(1)?;
                let owner_device: String = row.get(2)?;
                let scope_kind: String = row.get(3)?;
                let scope_path: Option<String> = row.get(4)?;
                let command: String = row.get(5)?;
                let started_ts: i64 = row.get(6)?;
                Ok((
                    id,
                    kind,
                    owner_device,
                    scope_kind,
                    scope_path,
                    command,
                    started_ts,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(
                |(id, kind, owner_device, scope_kind, scope_path, command, started_ts)| {
                    let id = u64::try_from(id)
                        .map_err(|_| anyhow::anyhow!("negative exec session id"))?;
                    let scope = Scope::from_columns(&scope_kind, scope_path).ok_or_else(|| {
                        anyhow::anyhow!("invalid scope kind in exec session {id}: {scope_kind}")
                    })?;
                    let started_at = DateTime::from_timestamp(started_ts, 0).ok_or_else(|| {
                        anyhow::anyhow!("invalid started_at in exec session {id}")
                    })?;
                    Ok(ExecSessionRow {
                        id,
                        kind: exec_kind_from_wire(&kind)?,
                        owner_device: DeviceId::new(owner_device),
                        scope,
                        command,
                        started_at,
                    })
                },
            )
            .collect()
    }

    /// The `(owner_device, scope)` a live exec session was spawned under, or
    /// `None` when no live session with that id exists.
    ///
    /// The dispatcher resolves a session-id-only exec verb's authorisation
    /// target from this — both the spawn scope (so the verb is authorised over
    /// the folder the session actually runs in, not a caller-advertised wire
    /// scope) and the owner (so the live stdio path can refuse a frame for a
    /// session the authenticated peer does not own).
    #[cfg(feature = "exec")]
    pub fn exec_session_scope(&self, id: u64) -> Result<Option<(DeviceId, Scope)>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let id_i64 =
            i64::try_from(id).map_err(|_| anyhow::anyhow!("exec session id exceeds i64"))?;
        let row = conn.query_row(
            "SELECT owner_device, scope_kind, scope_path
               FROM exec_sessions WHERE id = ?1 AND ended_at IS NULL",
            [id_i64],
            |row| {
                let owner: String = row.get(0)?;
                let kind: String = row.get(1)?;
                let path: Option<String> = row.get(2)?;
                Ok((owner, kind, path))
            },
        );
        match row {
            Ok((owner, kind, path)) => {
                let scope = Scope::from_columns(&kind, path).ok_or_else(|| {
                    anyhow::anyhow!("invalid scope kind in exec session {id}: {kind}")
                })?;
                Ok(Some((DeviceId::new(owner), scope)))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    // ── Capability-token operations ──

    /// Record an issued [`CapabilityToken`].
    ///
    /// The full signed token is stored as JSON so the owner can list and reprint
    /// it; the indexed columns mirror the claims for querying. `issued_at` is the
    /// wall clock at issuance. A token id is unique, so re-issuing the same id is
    /// a hard error rather than a silent overwrite.
    #[cfg(feature = "p2p")]
    pub fn insert_token(&self, token: &CapabilityToken, issued_at: DateTime<Utc>) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        insert_token_row(&conn, token, issued_at, None)
    }

    /// Record a [`CapabilityToken`] the session with token id `minted_by` minted through the web API, so revoking that session revokes this token too.
    #[cfg(feature = "p2p")]
    pub fn insert_minted_token(
        &self,
        token: &CapabilityToken,
        issued_at: DateTime<Utc>,
        minted_by: &str,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        insert_token_row(&conn, token, issued_at, Some(minted_by))
    }

    /// List every token this node has issued, in issuance order, validating the
    /// stored JSON back into a typed [`CapabilityToken`].
    #[cfg(feature = "p2p")]
    pub fn list_tokens(&self) -> Result<Vec<TokenRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT token_id, issued_at, token_json, minted_by
             FROM capability_tokens ORDER BY issued_at ASC, token_id ASC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let token_id: String = row.get(0)?;
                let issued_at_ts: i64 = row.get(1)?;
                let token_json: String = row.get(2)?;
                let minted_by: Option<String> = row.get(3)?;
                Ok((token_id, issued_at_ts, token_json, minted_by))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(|(token_id, issued_at_ts, token_json, minted_by)| {
                let issued_at = DateTime::from_timestamp(issued_at_ts, 0).ok_or_else(|| {
                    anyhow::anyhow!("invalid issued_at timestamp for token {token_id}")
                })?;
                let token: CapabilityToken = serde_json::from_str(&token_json)
                    .map_err(|e| anyhow::anyhow!("invalid stored token {token_id}: {e}"))?;
                Ok(TokenRecord {
                    issued_at,
                    token,
                    minted_by,
                })
            })
            .collect()
    }

    /// Add a token id to the append-only revocation list, with every owner
    /// session it approved and every token it minted ([`Self::revoke_token_tree`]).
    /// Returns `true` if the id was newly revoked, `false` if it was already on
    /// the list. `revoked_at` is the wall clock at revocation.
    #[cfg(feature = "p2p")]
    pub fn revoke_token(&self, token_id: &str, revoked_at: DateTime<Utc>) -> Result<bool> {
        Ok(self.revoke_token_tree(token_id, revoked_at)?.newly_revoked)
    }

    /// Revoke `token_id` with every owner session it approved and every token it minted, transitively, in one transaction, so revoking a stolen session also ends what it created.
    #[cfg(feature = "p2p")]
    pub fn revoke_token_tree(
        &self,
        token_id: &str,
        revoked_at: DateTime<Utc>,
    ) -> Result<Revocation> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let tx = conn.transaction()?;
        let already: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM token_revocations WHERE token_id = ?1)",
            [token_id],
            |row| row.get(0),
        )?;
        let revoked = revoke_tree(&tx, token_id, revoked_at)?;
        tx.commit()?;
        Ok(Revocation {
            newly_revoked: !already,
            descendants_revoked: revoked - usize::from(!already),
        })
    }

    /// Whether `token_id` is on the revocation list. Consulted by the verify
    /// path for every token in a presented chain.
    #[cfg(feature = "p2p")]
    pub fn is_token_revoked(&self, token_id: &str) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM token_revocations WHERE token_id = ?1",
            [token_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    /// The full set of revoked token ids, for building an in-memory predicate
    /// that does not touch the database per token in a chain.
    #[cfg(feature = "p2p")]
    pub fn revoked_token_ids(&self) -> Result<std::collections::HashSet<String>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare("SELECT token_id FROM token_revocations")?;
        let ids = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<std::collections::HashSet<_>, _>>()?;
        Ok(ids)
    }

    // ── Data-plane grant helpers ──

    /// List every grant whose capability is a data verb (`data:read` or
    /// `data:write`). Used by the `DataAuthority` implementation to evaluate
    /// per-peer, per-folder data-plane access.
    ///
    /// Returns the same [`GrantRecord`] type as [`Self::list_grants`] so callers
    /// share the same validation and conversion path.
    pub fn list_data_grants(&self) -> Result<Vec<GrantRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, grantee, capability, scope_kind, scope_path, granted_by, expires
             FROM grants
             WHERE capability IN ('data:read', 'data:write')
             ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map([], Self::grant_record_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter().map(GrantRecord::try_from_raw).collect()
    }

    // ── Max file length rule operations ──

    /// Add a max file length rule.
    pub fn add_max_file_length_rule(
        &self,
        path_glob: &str,
        max_bytes: u64,
        priority: i32,
        conditions: Option<&str>,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT INTO max_file_length_rules (path_glob, max_bytes, priority, conditions)
             VALUES (?1, ?2, ?3, ?4)",
            (path_glob, size_to_sql(max_bytes), priority, conditions),
        )?;
        Ok(())
    }

    /// List all max file length rules ordered by priority descending.
    pub fn list_max_file_length_rules(&self) -> Result<Vec<MaxFileLengthRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, path_glob, max_bytes, priority, conditions
             FROM max_file_length_rules ORDER BY priority DESC",
        )?;
        let rules = stmt
            .query_map([], |row| {
                Ok(MaxFileLengthRecord {
                    id: row.get(0)?,
                    path_glob: row.get(1)?,
                    max_bytes: size_from_row(row, 2)?.unwrap_or(0),
                    priority: row.get(3)?,
                    conditions: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rules)
    }

    /// Remove a max file length rule by ID. Returns `true` if a row was removed.
    pub fn remove_max_file_length_rule(&self, id: i64) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute("DELETE FROM max_file_length_rules WHERE id = ?1", [id])?;
        Ok(rows > 0)
    }

    // ── Shared secret ──

    /// The stored hash of the shared secret, if one has been set.
    pub fn shared_secret_hash(&self) -> Result<Option<String>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        Ok(conn
            .query_row(
                "SELECT secret_hash FROM shared_secret WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Store `secret_hash` as the shared secret's hash unless one is already stored, in one statement, so of two concurrent callers exactly one stores its secret. Returns whether this call stored it.
    pub fn insert_shared_secret_hash(
        &self,
        secret_hash: &str,
        created_at: DateTime<Utc>,
    ) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute(
            "INSERT INTO shared_secret (id, secret_hash, created_at) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO NOTHING",
            (secret_hash, created_at.timestamp()),
        )?;
        Ok(rows == 1)
    }

    /// Insert or replace a quarantine record. A newer proposal for the same
    /// `(folder_id, peer_device, path)` primary key silently replaces the
    /// older one, keeping the table bounded by the number of distinct paths
    /// per peer per folder.
    pub fn upsert_quarantine(&self, record: &QuarantineRecord) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT OR REPLACE INTO data_receive_quarantine
                 (folder_id, peer_device, path, file_json, observed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            (
                &record.folder_id,
                &record.peer_device,
                &record.path,
                &record.file_json,
                record.observed_at.timestamp(),
            ),
        )?;
        Ok(())
    }

    /// List all quarantined rows for a given `(folder_id, peer_device)` pair,
    /// ordered by path for deterministic iteration.
    pub fn list_quarantine(
        &self,
        folder_id: &str,
        peer_device: &str,
    ) -> Result<Vec<QuarantineRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT folder_id, peer_device, path, file_json, observed_at
             FROM data_receive_quarantine
             WHERE folder_id = ?1 AND peer_device = ?2
             ORDER BY path ASC",
        )?;
        let rows = stmt
            .query_map([folder_id, peer_device], |row| {
                let observed_ts: i64 = row.get(4)?;
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    observed_ts,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        rows.into_iter()
            .map(|(folder_id, peer_device, path, file_json, observed_ts)| {
                let observed_at = DateTime::from_timestamp(observed_ts, 0).ok_or_else(|| {
                    anyhow::anyhow!("invalid observed_at timestamp in quarantine row for {path}")
                })?;
                Ok(QuarantineRecord {
                    folder_id,
                    peer_device,
                    path,
                    file_json,
                    observed_at,
                })
            })
            .collect()
    }

    /// Count quarantined rows for a given `(folder_id, peer_device)` pair.
    /// Useful for the operator-facing surface ("N rejected local additions
    /// from `<peer>`") without loading all the rows.
    pub fn quarantine_count(&self, folder_id: &str, peer_device: &str) -> Result<u64> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM data_receive_quarantine
             WHERE folder_id = ?1 AND peer_device = ?2",
            [folder_id, peer_device],
            |row| row.get(0),
        )?;
        u64::try_from(count).map_err(|e| anyhow::anyhow!("quarantine count overflow: {e}"))
    }

    /// Prune all quarantined rows for a given `(folder_id, peer_device)` pair.
    /// Called by the operator to clear the quarantine after reviewing or
    /// granting `data:write`, or to discard stale proposals.
    ///
    /// Returns the number of rows deleted.
    pub fn prune_quarantine(&self, folder_id: &str, peer_device: &str) -> Result<u64> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute(
            "DELETE FROM data_receive_quarantine
             WHERE folder_id = ?1 AND peer_device = ?2",
            [folder_id, peer_device],
        )?;
        u64::try_from(rows).map_err(|e| anyhow::anyhow!("prune count overflow: {e}"))
    }

    // ── Data-plane explicit-control bit operations ──
    //
    // The F2 invariant: a peer who has ever presented a verified data-verb
    // token for a folder stays in explicit-control mode for that folder
    // for as long as the bit persists, so a token revocation or expiry
    // does not widen the absent direction back to the trusted-peer
    // default. The runtime data-plane gate consults `list_data_explicit_control`
    // on every frame; an operator who wants to return a peer to the
    // trusted-peer default for a folder calls `clear_data_explicit_control`
    // after removing the underlying grant.

    /// Record (or update) the explicit-control bit for `(peer, folder)`.
    /// The `data_read` and `data_write` columns are OR-merged with any
    /// existing row: the bit is sticky across multiple verifies, so a
    /// later `data:read` verify must not clear a previous `data:write`
    /// observation. A new row is created on the first verify.
    pub fn record_data_explicit_control(
        &self,
        peer_device: &str,
        folder_id: &str,
        data_read: bool,
        data_write: bool,
        observed_at: DateTime<Utc>,
    ) -> Result<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        conn.execute(
            "INSERT INTO data_explicit_control
                 (peer_device, folder_id, data_read, data_write, observed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(peer_device, folder_id) DO UPDATE SET
                 data_read  = data_explicit_control.data_read  OR excluded.data_read,
                 data_write = data_explicit_control.data_write OR excluded.data_write,
                 observed_at = MAX(data_explicit_control.observed_at, excluded.observed_at)",
            (
                peer_device,
                folder_id,
                data_read,
                data_write,
                observed_at.timestamp(),
            ),
        )?;
        Ok(())
    }

    /// List every explicit-control row. The runtime gate calls this on
    /// every frame, so the read path is the hot one — the result is held
    /// in the engine's in-memory mirror and refreshed from this on
    /// startup and on `clear_data_explicit_control`.
    pub fn list_data_explicit_control(&self) -> Result<Vec<ExplicitControlRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let mut stmt = conn.prepare(
            "SELECT peer_device, folder_id, data_read, data_write, observed_at
             FROM data_explicit_control
             ORDER BY peer_device ASC, folder_id ASC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let observed_ts: i64 = row.get(4)?;
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, bool>(2)?,
                    row.get::<_, bool>(3)?,
                    observed_ts,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        rows.into_iter()
            .map(
                |(peer_device, folder_id, data_read, data_write, observed_ts)| {
                    let observed_at =
                        DateTime::from_timestamp(observed_ts, 0).ok_or_else(|| {
                            anyhow::anyhow!(
                                "invalid observed_at timestamp in data_explicit_control row for \
                         {peer_device}/{folder_id}"
                            )
                        })?;
                    Ok(ExplicitControlRecord {
                        peer_device,
                        folder_id,
                        data_read,
                        data_write,
                        observed_at,
                    })
                },
            )
            .collect()
    }

    /// Explicitly clear the bit for `(peer, folder)`. Returns `true` if a
    /// row was deleted, `false` if there was no row. This is the only path
    /// that removes a row; token revocation and token expiry never do.
    pub fn clear_data_explicit_control(&self, peer_device: &str, folder_id: &str) -> Result<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))?;
        let rows = conn.execute(
            "DELETE FROM data_explicit_control
             WHERE peer_device = ?1 AND folder_id = ?2",
            [peer_device, folder_id],
        )?;
        Ok(rows > 0)
    }
}

/// An issued capability-token row read back from the database.
#[cfg(feature = "p2p")]
#[derive(Debug, Clone)]
pub struct TokenRecord {
    /// When the token was issued.
    pub issued_at: DateTime<Utc>,
    /// The full signed token.
    pub token: CapabilityToken,
    /// The token id of the session that minted it through the web API; `None` for a token the node's operator issued or one recorded before schema v13.
    pub minted_by: Option<String>,
}

/// Raw column values for a `grants` row, before validation.
#[cfg(feature = "native")]
struct RawGrantRow {
    id: i64,
    grantee: String,
    capability: String,
    scope_kind: String,
    scope_path: Option<String>,
    granted_by: String,
    expires: Option<DateTime<Utc>>,
}

/// A capability grant row from the database, with its row id.
#[derive(Debug, Clone)]
pub struct GrantRecord {
    /// The `SQLite` row id, used to revoke the grant.
    pub id: i64,
    /// The grant itself.
    pub grant: Grant,
}

impl GrantRecord {
    /// Validate a raw grant row into a typed record. Fails loudly if the
    /// stored capability or scope cannot be parsed, rather than silently
    /// dropping an unrecognised grant.
    #[cfg(feature = "native")]
    fn try_from_raw(raw: RawGrantRow) -> Result<Self> {
        let capability = Capability::from_wire(&raw.capability).ok_or_else(|| {
            anyhow::anyhow!("unknown capability in grant {}: {}", raw.id, raw.capability)
        })?;
        let scope = Scope::from_columns(&raw.scope_kind, raw.scope_path).ok_or_else(|| {
            anyhow::anyhow!("invalid scope kind in grant {}: {}", raw.id, raw.scope_kind)
        })?;
        Ok(Self {
            id: raw.id,
            grant: Grant {
                grantee: DeviceId::new(raw.grantee),
                capability,
                scope,
                granted_by: DeviceId::new(raw.granted_by),
                expires: raw.expires,
            },
        })
    }
}

/// An audit entry to append — the input side of the append-only audit log.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    /// When the command was processed.
    pub timestamp: DateTime<Utc>,
    /// The device that issued the command.
    pub actor_device: DeviceId,
    /// The capability the command exercised.
    pub capability: Capability,
    /// The scope the command targeted.
    pub scope: Scope,
    /// A short human-readable summary of the command.
    pub command: String,
    /// The outcome (for example `allowed`, `denied`, or an error summary).
    pub outcome: String,
}

/// Raw column values for a `manage_audit` row, before validation.
#[cfg(feature = "native")]
struct RawAuditRow {
    id: i64,
    timestamp: i64,
    actor_device: String,
    capability: String,
    scope_kind: String,
    scope_path: Option<String>,
    command: String,
    outcome: String,
}

/// An audit row read back from the database, with its row id.
#[derive(Debug, Clone)]
pub struct AuditRecord {
    /// The `SQLite` row id (monotonic, hence the append order).
    pub id: i64,
    /// The audit entry.
    pub entry: AuditEntry,
}

impl AuditRecord {
    /// Validate a raw audit row into a typed record. Fails loudly if the
    /// stored timestamp, capability, or scope cannot be parsed.
    #[cfg(feature = "native")]
    fn try_from_raw(raw: RawAuditRow) -> Result<Self> {
        let timestamp = DateTime::from_timestamp(raw.timestamp, 0)
            .ok_or_else(|| anyhow::anyhow!("invalid audit timestamp in row {}", raw.id))?;
        let capability = Capability::from_wire(&raw.capability).ok_or_else(|| {
            anyhow::anyhow!(
                "unknown capability in audit row {}: {}",
                raw.id,
                raw.capability
            )
        })?;
        let scope = Scope::from_columns(&raw.scope_kind, raw.scope_path).ok_or_else(|| {
            anyhow::anyhow!(
                "invalid scope kind in audit row {}: {}",
                raw.id,
                raw.scope_kind
            )
        })?;
        Ok(Self {
            id: raw.id,
            entry: AuditEntry {
                timestamp,
                actor_device: DeviceId::new(raw.actor_device),
                capability,
                scope,
                command: raw.command,
                outcome: raw.outcome,
            },
        })
    }
}

/// Storage discriminant for a PTY exec session row's `kind` column.
#[cfg(feature = "exec")]
const EXEC_KIND_PTY: &str = "pty";
/// Storage discriminant for a headless-process exec session row's `kind`
/// column.
#[cfg(feature = "exec")]
const EXEC_KIND_PROC: &str = "proc";

/// The storage discriminant for an [`ExecKind`](cascade_exec::ExecKind).
#[cfg(feature = "exec")]
const fn exec_kind_to_wire(kind: cascade_exec::ExecKind) -> &'static str {
    match kind {
        cascade_exec::ExecKind::Pty => EXEC_KIND_PTY,
        cascade_exec::ExecKind::Proc => EXEC_KIND_PROC,
    }
}

/// Parse an [`ExecKind`](cascade_exec::ExecKind) from its storage discriminant,
/// failing loudly on an unrecognised value rather than guessing.
#[cfg(feature = "exec")]
fn exec_kind_from_wire(s: &str) -> Result<cascade_exec::ExecKind> {
    match s {
        EXEC_KIND_PTY => Ok(cascade_exec::ExecKind::Pty),
        EXEC_KIND_PROC => Ok(cascade_exec::ExecKind::Proc),
        other => anyhow::bail!("unknown exec session kind: {other}"),
    }
}

/// A live exec session row — the durable record the dispatcher resolves a
/// session-id-only exec verb's authorisation scope and owner from.
#[cfg(feature = "exec")]
#[derive(Debug, Clone)]
pub struct ExecSessionRow {
    /// The session id the provider minted (the `exec_sessions.id` primary key).
    pub id: u64,
    /// Whether the session is backed by a PTY or a headless process.
    pub kind: cascade_exec::ExecKind,
    /// The authenticated caller that spawned the session.
    pub owner_device: DeviceId,
    /// The folder scope the session was spawned under — the extent a
    /// session-id-only verb is authorised over.
    pub scope: Scope,
    /// A short summary of the spawned command, for audit and enumeration.
    pub command: String,
    /// When the session was spawned.
    pub started_at: DateTime<Utc>,
}

#[cfg(feature = "exec")]
impl ExecSessionRow {
    /// The storage discriminant for this row's [`kind`](Self::kind).
    #[must_use]
    pub const fn kind_wire(&self) -> &'static str {
        exec_kind_to_wire(self.kind)
    }
}

/// A registered backend row from the database.
#[derive(Debug, Clone)]
pub struct BackendRecord {
    pub id: String,
    pub backend_type: String,
    pub display_name: String,
    pub mount_path: Option<String>,
    pub config: Option<String>,
}

/// A pin rule row from the database.
#[derive(Debug, Clone)]
pub struct PinRuleRecord {
    pub id: i64,
    pub path_glob: String,
    pub recursive: bool,
    pub conditions: Option<String>,
}

/// A lifecycle policy row from the database.
#[derive(Debug, Clone)]
pub struct LifecyclePolicyRecord {
    pub id: i64,
    pub path_glob: String,
    pub max_age: Option<i64>,
    pub max_file_size: Option<i64>,
    pub priority: i32,
    pub conditions: Option<String>,
}

/// A dirty file record — a locally modified file pending upload.
#[derive(Debug, Clone)]
pub struct DirtyFileRecord {
    pub id: ItemId,
    pub backend_id: String,
    pub path: String,
    pub parent_id: ItemId,
    pub name: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub mime_type: Option<String>,
    pub mod_time: Option<chrono::DateTime<chrono::Utc>>,
    pub remote_hash: Option<String>,
    pub local_path: Option<String>,
}

/// A P2P peer row from the database.
#[derive(Debug, Clone)]
pub struct PeerRecord {
    pub device_id: String,
    pub name: Option<String>,
    pub addresses: Option<String>,
    pub last_seen: Option<DateTime<Utc>>,
    pub online: bool,
}

/// A quarantined receive row — a proposed file from a peer whose `data:write`
/// grant was absent or expired for the folder at the time the index frame was
/// processed.
#[derive(Debug, Clone)]
pub struct QuarantineRecord {
    /// The folder this proposal belongs to.
    pub folder_id: String,
    /// The peer device that sent the proposal.
    pub peer_device: String,
    /// The path the file would occupy.
    pub path: String,
    /// The serialised `FileInfo` JSON as sent by the peer.
    pub file_json: String,
    /// Unix timestamp (seconds) when the proposal was observed.
    pub observed_at: DateTime<Utc>,
}

/// A row of the F2 explicit-control bit: a peer is in explicit-control
/// mode for a folder, with the per-direction state observed the last
/// time a verified data-verb token granted it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplicitControlRecord {
    /// The peer device in explicit-control mode.
    pub peer_device: String,
    /// The BEP folder id the control applies to.
    pub folder_id: String,
    /// Whether the verified token granted `data:read` for this folder.
    pub data_read: bool,
    /// Whether the verified token granted `data:write` for this folder.
    pub data_write: bool,
    /// Unix timestamp (seconds) when the bit was last refreshed.
    pub observed_at: DateTime<Utc>,
}

/// A max file length rule row from the database.
#[derive(Debug, Clone)]
pub struct MaxFileLengthRecord {
    /// The row id.
    pub id: i64,
    /// Glob pattern matched against file paths.
    pub path_glob: String,
    /// Maximum allowed file size in bytes.
    pub max_bytes: u64,
    /// Higher-priority rules take precedence.
    pub priority: i32,
    /// Optional conditional expression.
    pub conditions: Option<String>,
}

/// The `manage_audit.outcome` of a command that was carried out.
#[cfg(feature = "native")]
pub const AUDIT_ALLOWED: &str = "allowed";

/// The `manage_audit.outcome` of a command that was refused.
#[cfg(feature = "native")]
pub const AUDIT_DENIED: &str = "denied";

/// Insert one `manage_audit` row on `conn`, which may be a transaction.
#[cfg(feature = "native")]
fn insert_audit_row(conn: &Connection, entry: &AuditEntry) -> Result<()> {
    let (scope_kind, scope_path) = entry.scope.to_columns();
    conn.execute(
        "INSERT INTO manage_audit
             (timestamp, actor_device, capability, scope_kind, scope_path, command, outcome)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        (
            entry.timestamp.timestamp(),
            entry.actor_device.as_str(),
            entry.capability.as_wire(),
            scope_kind,
            scope_path,
            &entry.command,
            &entry.outcome,
        ),
    )?;
    Ok(())
}

/// Insert one [`CapabilityToken`] row into `capability_tokens` on `conn`, which may be a transaction. `minted_by` is the token id of the session that minted it through the web API, `None` for a token the node's operator issued.
#[cfg(feature = "p2p")]
fn insert_token_row(
    conn: &Connection,
    token: &CapabilityToken,
    issued_at: DateTime<Utc>,
    minted_by: Option<&str>,
) -> Result<()> {
    let claims = &token.claims;
    let (scope_kind, scope_path) = claims.scope.to_columns();
    let token_json = serde_json::to_string(token)?;
    conn.execute(
        "INSERT INTO capability_tokens
             (token_id, issuer, bearer, capability, scope_kind, scope_path,
              expires, issued_at, token_json, minted_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        (
            &claims.token_id,
            claims.issuer.as_str(),
            claims.bearer.as_str(),
            claims.capability.as_wire(),
            scope_kind,
            scope_path,
            claims.expires.timestamp(),
            issued_at.timestamp(),
            &token_json,
            minted_by,
        ),
    )?;
    Ok(())
}

/// Revoke `root` and, transitively, every owner session it approved and every token it minted, on `conn`, which the caller runs inside a transaction. Returns the number of tokens newly revoked, `root` included.
#[cfg(feature = "p2p")]
fn revoke_tree(conn: &Connection, root: &str, revoked_at: DateTime<Utc>) -> Result<usize> {
    Ok(conn.execute(
        "WITH RECURSIVE
             edges(child, parent) AS (
                 SELECT token_id, parent FROM owner_sessions WHERE parent IS NOT NULL
                 UNION ALL
                 SELECT token_id, minted_by FROM capability_tokens WHERE minted_by IS NOT NULL
             ),
             tree(id) AS (
                 SELECT ?1
                 UNION
                 SELECT edges.child FROM edges JOIN tree ON edges.parent = tree.id
             )
         INSERT OR IGNORE INTO token_revocations (token_id, revoked_at)
         SELECT id, ?2 FROM tree",
        (root, revoked_at.timestamp()),
    )?)
}

/// The result of revoking a token with everything it created.
#[cfg(feature = "p2p")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revocation {
    /// Whether the token itself was newly revoked (`false` when it already was).
    pub newly_revoked: bool,
    /// The sessions it approved and the tokens it minted, transitively, that were newly revoked with it.
    pub descendants_revoked: usize,
}

#[cfg(feature = "p2p")]
mod owner_auth;
#[cfg(feature = "p2p")]
pub(crate) use owner_auth::SHARED_SECRET_SOURCE;
#[cfg(feature = "p2p")]
pub use owner_auth::{
    APPROVER_CLI, Approver, AuthCodeKey, AuthCodeKind, AuthCodeState, AuthCodeStatus,
    DeviceCodeRefusal, NewDeviceCode,
};

#[cfg(all(test, feature = "native"))]
mod tests;
#[cfg(all(test, feature = "p2p"))]
mod upgrade_tests;
