//! Folder index — persistent file metadata for a P2P backend instance.
//!
//! Stores per-file: path, type (file/dir), size, modified time, the list of
//! content-addressed block hashes that reassemble the file, a row-level
//! monotonically-increasing counter used for `changes()` cursors, and a
//! per-file version vector (one `(device_short_id, counter)` entry per
//! device that has ever modified the row) used to resolve concurrent
//! edits with peer Index updates.
//!
//! The index lives in its own `SQLite` database file (one per backend instance)
//! so it can be rebuilt or wiped without touching the main cascade state DB.
//! The file runs in write-ahead logging, so its `-wal` and `-shm` files beside
//! it are part of the index: moving, copying or wiping the index means all
//! three together, with no process holding it open.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use rusqlite::{Connection, ErrorCode, OptionalExtension, TransactionBehavior, params};
use tokio::sync::watch;

/// How long an index operation waits for another connection's write lock on
/// the file before it fails with [`IndexError::Busy`].
///
/// Under write-ahead logging only a writer waits, and only on another
/// writer's transaction. A peer's index is merged inside its session's read
/// loop, so a wait longer than one session keepalive interval
/// (`sync::KEEPALIVE_INTERVAL`, which this is) leaves that session reading
/// no frames for longer than a live session is allowed to stay quiet; past
/// that bound the write fails loudly instead.
pub const BUSY_DEADLINE: Duration = crate::sync::KEEPALIVE_INTERVAL;

/// The sleeps, in milliseconds, between attempts to take a lock another
/// connection holds: `SQLite`'s own default busy handler's schedule, the last
/// repeated. The deadline is measured against elapsed time, not against the
/// sum of these, since a sleep can run past what it requested.
const BUSY_SLEEPS_MS: [u64; 12] = [1, 2, 5, 10, 15, 20, 25, 25, 25, 50, 50, 100];

thread_local! {
    /// When the current statement on this thread first found the lock held.
    static BUSY_SINCE: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The deadline of the index whose statement is running on this thread.
    static BUSY_LIMIT: Cell<Duration> = const { Cell::new(BUSY_DEADLINE) };
}

/// `SQLite` busy handler: wait for a held lock until [`BUSY_LIMIT`] has
/// elapsed since the statement first found it held. `count` is zero on the
/// first call for each statement.
fn wait_for_lock(count: i32) -> bool {
    if count == 0 {
        BUSY_SINCE.set(Some(Instant::now()));
    }
    let limit = BUSY_LIMIT.get();
    if BUSY_SINCE
        .get()
        .is_none_or(|since| since.elapsed() >= limit)
    {
        return false;
    }
    // Past the end of the schedule its last sleep repeats.
    let [.., last] = BUSY_SLEEPS_MS;
    let sleep = usize::try_from(count)
        .ok()
        .and_then(|n| BUSY_SLEEPS_MS.get(n))
        .copied()
        .unwrap_or(last);
    std::thread::sleep(Duration::from_millis(sleep));
    true
}

/// Why an index operation failed because of the database file itself.
#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    /// Another connection to the file held its write lock for longer than
    /// the deadline: another process on the host writing the same index.
    #[error("index {path} was locked by another connection's write for longer than {deadline:?}")]
    Busy {
        /// The index file.
        path: PathBuf,
        /// The deadline the operation waited for.
        deadline: Duration,
    },
    /// The file could not be put in write-ahead logging, which the index
    /// needs so readers are never blocked by a writer. `SQLite` refuses it on
    /// a filesystem without shared memory, as network filesystems are.
    #[error(
        "index {path} cannot use write-ahead logging (its journal mode stayed {mode}); \
         keep the data directory on a local filesystem, not a network share"
    )]
    WalUnavailable {
        /// The index file.
        path: PathBuf,
        /// The journal mode `SQLite` reported instead.
        mode: String,
    },
}

/// One row in the folder index.
#[derive(Debug, Clone)]
pub struct IndexEntry {
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: i64,
    /// Concatenated 32-byte block hashes, in order.
    pub block_hashes: Vec<u8>,
    pub deleted: bool,
    /// Monotonic row sequence number used by the `changes()` cursor.
    /// This is *not* a version vector — see `version`. Bumped on every
    /// upsert and tombstone.
    pub row_version: i64,
    /// Per-file version vector — one `(device_short_id, counter)`
    /// entry per device that has ever modified the row, sorted ascending
    /// by `device_short_id`. Empty for rows that pre-date the version
    /// vector schema migration; new writes always carry at least one
    /// entry (the local device's counter).
    pub version: Vec<(u64, u64)>,
    /// The block size the content was split into, when a scope policy chose
    /// it. `None` means the block store's size-adaptive choice for `size`
    /// ([`cascade_engine::p2p::block::block_size_for_file`]), which every row written
    /// before per-scope block sizes existed used.
    pub block_size: Option<u32>,
}

impl IndexEntry {
    /// The block size the row's content is split into.
    #[must_use]
    pub fn effective_block_size(&self) -> u32 {
        self.block_size
            .unwrap_or_else(|| cascade_engine::p2p::block::block_size_for_file(self.size))
    }
}

/// The `PRAGMA user_version` the newest migration in [`FolderIndex::open`]
/// leaves a database at.
const SCHEMA_VERSION: i64 = 8;

/// What one index holds of a peer's index; see [`FolderIndex::peer_index`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PeerIndex {
    /// The peer index's id, or zero when not known.
    pub index_id: u64,
    /// The highest sequence of the peer index held here.
    pub max_sequence: u64,
    /// The lowest sequence of the peer index whose row was set aside
    /// (quarantined because the peer could not write) and not yet taken, or
    /// zero when there is none. The sequence reported back to the peer stays
    /// below it, so the peer sends that row again; see [`Self::reported`].
    pub held_from: u64,
}

impl PeerIndex {
    /// The sequence to report to the peer as held of its index: the highest
    /// received, kept below any row set aside so that row is sent again.
    #[must_use]
    pub fn reported(&self) -> u64 {
        if self.held_from == 0 {
            self.max_sequence
        } else {
            self.max_sequence.min(self.held_from.saturating_sub(1))
        }
    }
}

/// A conflict copy waiting for its loser's blocks; see
/// [`FolderIndex::pending_copies`].
#[derive(Debug, Clone)]
pub struct PendingCopy {
    /// The losing version, at the path it lost at.
    pub loser: IndexEntry,
    /// Failed attempts to fetch its blocks so far.
    pub attempts: u64,
    /// When it may next be tried, in Unix seconds.
    pub next_attempt: i64,
}

/// The view of the index a [`FolderIndex::write_atomically`] decision reads
/// through, and where it defers conflict copies.
#[derive(Debug)]
pub struct AtomicWrite<'a> {
    conn: &'a Connection,
    deferred: Vec<IndexEntry>,
}

/// The first row after `?1` and before `?2`, in the primary key's order: the step [`FolderIndex::list_children`] walks a directory by.
const NEXT_ROW_SQL: &str =
    "SELECT path, is_dir, size, modified, block_hashes, deleted, version, version_blob, block_size
     FROM files
     WHERE path > ?1 AND path < ?2
     ORDER BY path
     LIMIT 1";

impl AtomicWrite<'_> {
    /// The row at `path`, as the index holds it now.
    pub fn get(&self, path: &str) -> Result<Option<IndexEntry>> {
        FolderIndex::get_with(self.conn, path)
    }

    /// Every live row strictly under `path` (children, grandchildren and so
    /// on), read from the primary key's range for the subtree: paths under
    /// `dir` sort between `dir/` and `dir0` (`0` follows `/`).
    pub fn live_descendants(&self, path: &str) -> Result<Vec<IndexEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT path, is_dir, size, modified, block_hashes, deleted, version, version_blob, block_size
             FROM files
             WHERE path > ?1 AND path < ?2
               AND deleted = 0",
        )?;
        let rows = stmt
            .query_map(
                params![format!("{path}/"), format!("{path}0")],
                FolderIndex::map_row,
            )?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Whether any live row lies strictly under `path`.
    pub fn has_live_descendant(&self, path: &str) -> Result<bool> {
        FolderIndex::has_live_descendant_with(self.conn, path)
    }

    /// Keep `loser`, at the path it lost at, waiting until its blocks are
    /// held so its conflict copy can be written with content behind it.
    pub fn defer_copy(&mut self, loser: IndexEntry) {
        self.deferred.push(loser);
    }

    /// The highest fencing token recorded for `scope`, if any.
    pub fn fence(&self, scope: &str) -> Result<Option<u64>> {
        FolderIndex::fence_with(self.conn, scope)
    }

    /// Record `token` as the highest fencing token seen for `scope`. Kept
    /// only if the decision's rows are written.
    pub fn set_fence(&self, scope: &str, token: u64) -> Result<()> {
        FolderIndex::set_fence_with(self.conn, scope, token)
    }
}

/// SQLite-backed folder index.
pub struct FolderIndex {
    conn: Mutex<Connection>,
    db_path: PathBuf,
    /// The highest row sequence written, published after every write while
    /// the connection lock is still held, so subscribers see it rise in step
    /// with the rows; see [`Self::subscribe`].
    written: watch::Sender<i64>,
    /// How long an operation waits for another connection's write lock.
    busy_deadline: Duration,
}

impl std::fmt::Debug for FolderIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FolderIndex")
            .field("db_path", &self.db_path)
            .finish_non_exhaustive()
    }
}

impl FolderIndex {
    /// Open or create an index at the given path.
    ///
    /// New databases get every column from the start. Older databases —
    /// created before the version-vector schema — are migrated in
    /// place: the `version_blob` column is added with an empty default.
    /// A `peer_sequences` table is also created (or added on migration)
    /// so the sync engine can record, per peer, the id of that peer's
    /// index and the highest `FileInfo::sequence` of it held here, which
    /// it reports back on reconnect so the peer sends only the delta.
    /// Each index carries a random non-zero id of its own in `meta`,
    /// drawn when the database is created, so a peer can tell this index
    /// apart from a reset or replaced one.
    ///
    /// Schema initialisation runs inside a single `BEGIN EXCLUSIVE`
    /// transaction so that two processes opening the same `SQLite` file
    /// concurrently serialise on the migration rather than racing on
    /// `PRAGMA table_info` and `ALTER TABLE`. `PRAGMA user_version`
    /// records the highest applied migration so already-migrated
    /// databases skip the column check on subsequent opens.
    ///
    /// The database is put in write-ahead logging before anything else, so a
    /// reader never waits on a writer and a writer never waits on a reader;
    /// only two writers wait on each other, for at most [`BUSY_DEADLINE`],
    /// after which the operation fails with [`IndexError::Busy`]. Write-ahead
    /// logging needs shared memory between the processes opening the file, so
    /// the index must be on a local filesystem: one on a network share (a
    /// `data_dir` there, or a configuration directory redirected to one)
    /// fails to open with [`IndexError::WalUnavailable`].
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_with_busy_deadline(path, BUSY_DEADLINE)
    }

    fn open_with_busy_deadline(path: &Path, busy_deadline: Duration) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        let mut conn =
            Connection::open(path).with_context(|| format!("failed to open {}", path.display()))?;
        conn.busy_handler(Some(wait_for_lock))
            .context("install busy handler")?;
        BUSY_LIMIT.set(busy_deadline);
        Self::migrate(&mut conn, path).map_err(|e| name_busy(e, path, busy_deadline))?;
        let max_sequence: Option<i64> = conn
            .query_row("SELECT MAX(version) FROM files", [], |r| r.get(0))
            .context("read highest row sequence")
            .map_err(|e| name_busy(e, path, busy_deadline))?;
        Ok(Self {
            conn: Mutex::new(conn),
            db_path: path.to_path_buf(),
            written: watch::Sender::new(max_sequence.unwrap_or(0)),
            busy_deadline,
        })
    }

    /// Run `op` on the connection under its lock, naming a lock another
    /// connection held past the deadline as [`IndexError::Busy`].
    fn with_conn<T>(&self, op: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let mut conn = self.conn.lock().map_err(|e| anyhow::anyhow!("lock: {e}"))?;
        BUSY_LIMIT.set(self.busy_deadline);
        op(&mut conn).map_err(|e| name_busy(e, &self.db_path, self.busy_deadline))
    }

    /// Put the database in write-ahead logging and bring its schema to
    /// [`SCHEMA_VERSION`].
    fn migrate(conn: &mut Connection, path: &Path) -> Result<()> {
        // The journal mode cannot change inside a transaction, and `SQLite`
        // reports the mode in effect rather than failing when it cannot
        // switch, so the answer is checked.
        let mode: String = conn
            .query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))
            .context("set journal mode")?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(IndexError::WalUnavailable {
                path: path.to_path_buf(),
                mode,
            }
            .into());
        }
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Exclusive)
            .context("begin schema transaction")?;

        // Step 1: base schema. Idempotent — `IF NOT EXISTS` everywhere,
        // so this is a no-op on a database that already has the schema.
        tx.execute_batch(
            r"
            CREATE TABLE IF NOT EXISTS files (
                path TEXT PRIMARY KEY NOT NULL,
                is_dir INTEGER NOT NULL,
                size INTEGER NOT NULL DEFAULT 0,
                modified INTEGER NOT NULL DEFAULT 0,
                block_hashes BLOB NOT NULL DEFAULT (x''),
                deleted INTEGER NOT NULL DEFAULT 0,
                version INTEGER NOT NULL DEFAULT 1,
                version_blob BLOB NOT NULL DEFAULT (x'')
            );
            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS peer_sequences (
                peer_device_id TEXT PRIMARY KEY NOT NULL,
                max_sequence INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS files_version ON files(version);
            ",
        )
        .context("init schema")?;

        // Step 2: migrations. `PRAGMA user_version` is the schema
        // version sentinel — each bump represents a one-time migration.
        let current_version: i64 = tx
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .context("read user_version")?;

        if current_version < 1 {
            // Migration 1: add `version_blob` to pre-v0.1.20 databases
            // that were created before the column existed. New
            // databases get the column from the `CREATE TABLE` above
            // and skip the `ALTER`. We still have to check, because
            // `user_version` is 0 in both cases.
            let has_version_blob: bool = tx
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('files') WHERE name = 'version_blob'",
                    [],
                    |r| r.get::<_, i64>(0).map(|n| n > 0),
                )
                .context("probe files.version_blob")?;
            if !has_version_blob {
                tx.execute(
                    "ALTER TABLE files ADD COLUMN version_blob BLOB NOT NULL DEFAULT (x'')",
                    [],
                )
                .context("add files.version_blob")?;
            }
            tx.execute_batch("PRAGMA user_version = 1")
                .context("bump user_version")?;
        }

        if current_version < 2 {
            // Migration 2: add `peer_sequences` for delta-sync tracking.
            // New databases already created the table via the base
            // schema above; the `IF NOT EXISTS` makes the re-create a
            // no-op there. Existing v1 databases pick the table up here.
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS peer_sequences (
                    peer_device_id TEXT PRIMARY KEY NOT NULL,
                    max_sequence INTEGER NOT NULL
                )",
            )
            .context("create peer_sequences table")?;
            tx.execute_batch("PRAGMA user_version = 2")
                .context("bump user_version to 2")?;
        }

        if current_version < 3 {
            // Migration 3: delta-index identity. Every index gets a random
            // non-zero id (63 random bits with the low bit forced on, so it
            // is positive in SQLite's signed integer and never zero, which
            // the protocol reserves for "unknown"). Each recorded peer
            // sequence gains the id of the peer index it counts; rows from
            // before this migration take 0, so the first exchange with such
            // a peer is a full index and later ones are deltas.
            tx.execute_batch(
                "ALTER TABLE peer_sequences ADD COLUMN index_id INTEGER NOT NULL DEFAULT 0;
                 INSERT OR IGNORE INTO meta (key, value)
                   VALUES ('index_id', CAST((random() & 9223372036854775807) | 1 AS TEXT));
                 PRAGMA user_version = 3;",
            )
            .context("migrate to delta-index identity")?;
        }

        if current_version < 4 {
            // Migration 4: rows set aside from a peer. A peer's rows that
            // could not be taken (it lacked write access) hold the sequence
            // reported back to it below the lowest of them, so it sends them
            // again once it may write.
            tx.execute_batch(
                "ALTER TABLE peer_sequences ADD COLUMN held_from INTEGER NOT NULL DEFAULT 0;
                 PRAGMA user_version = 4;",
            )
            .context("migrate to held peer sequences")?;
        }

        if current_version < 5 {
            // Migration 5: conflict copies waiting for the losing version's
            // blocks. The winner of a conflict is written at once; a loser
            // whose blocks are not held here waits in this table, keyed by
            // the path it lost at and its content, until they are fetched
            // and its copy can be written with content behind it.
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS pending_copies (
                    path TEXT NOT NULL,
                    size INTEGER NOT NULL,
                    modified INTEGER NOT NULL,
                    block_hashes BLOB NOT NULL,
                    version_blob BLOB NOT NULL,
                    attempts INTEGER NOT NULL DEFAULT 0,
                    next_attempt INTEGER NOT NULL DEFAULT 0,
                    PRIMARY KEY (path, modified, block_hashes)
                 );
                 PRAGMA user_version = 5;",
            )
            .context("migrate to pending conflicts")?;
        }

        if current_version < 6 {
            // Migration 6: the commit primitive. Each row (and each waiting
            // conflict copy) records the block size its content was split
            // into when a scope policy chose one, NULL for the size-adaptive
            // default every earlier row used. `fences` holds the highest
            // fencing token seen per fence scope, so a commit under an older
            // lease is refused.
            tx.execute_batch(
                "ALTER TABLE files ADD COLUMN block_size INTEGER;
                 ALTER TABLE pending_copies ADD COLUMN block_size INTEGER;
                 CREATE TABLE IF NOT EXISTS fences (
                    scope TEXT PRIMARY KEY NOT NULL,
                    token INTEGER NOT NULL
                 );
                 PRAGMA user_version = 6;",
            )
            .context("migrate to commit preconditions")?;
        }

        if current_version < 7 {
            // Migration 7: a directory row for every ancestor of a live row.
            // Rows taken from peers before ancestors were kept have none, as
            // BEP carries directories only through each file's parent path.
            let live: Vec<(String, i64)> = {
                let mut stmt = tx.prepare(
                    "SELECT path, modified FROM files
                     WHERE deleted = 0 AND instr(path, '/') > 0
                     ORDER BY version",
                )?;
                stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<Result<_, _>>()?
            };
            for (path, modified) in &live {
                Self::write_ancestors_with(&tx, path, *modified)?;
            }
            tx.execute_batch("PRAGMA user_version = 7;")
                .context("migrate to ancestor directory rows")?;
        }

        if current_version < 8 {
            // Migration 8: peer copies. A peer that answered a holdings
            // request with every block of a file at a version is recorded
            // against that version, so the copy still counts after this node
            // restarts without asking the peer again.
            tx.execute_batch(&format!(
                "CREATE TABLE IF NOT EXISTS peer_copies (
                    peer_device_id TEXT NOT NULL,
                    path TEXT NOT NULL,
                    version TEXT NOT NULL,
                    PRIMARY KEY (peer_device_id, path)
                 );
                 PRAGMA user_version = {SCHEMA_VERSION};"
            ))
            .context("migrate to peer copies")?;
        }

        tx.commit().context("commit schema transaction")?;
        Ok(())
    }

    /// Insert or update an entry. Always bumps the row sequence number.
    /// A live entry is written after a live directory row for each ancestor
    /// that has none, outermost first, so in sequence order every directory
    /// comes before the entries under it. A tombstone is written before one
    /// for each ancestor directory it leaves empty that was only implied by
    /// the entries under it (one never made with `create_dir`), innermost
    /// first. Returns the entry's own new sequence.
    ///
    /// The per-file `version` vector is persisted verbatim — callers
    /// are responsible for bumping the local device's counter before
    /// calling this when the change originates locally.
    ///
    /// The new sequence is drawn and written in one statement under the
    /// connection lock, so concurrent writers never share a sequence: the
    /// delta index exchange relies on every row having its own.
    pub fn upsert(&self, entry: &IndexEntry) -> Result<i64> {
        self.with_conn(|conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let row_version = Self::upsert_with(&tx, entry)?;
            let highest = Self::max_version_with(&tx)?;
            tx.commit()?;
            self.written.send_replace(highest);
            Ok(row_version)
        })
    }

    /// Decide rows to write from what the index holds now, and write them,
    /// with no other write in between: `decide` reads any path through the
    /// [`AtomicWrite`] it is given and returns the rows to write, in order,
    /// and they are written, with any copies it deferred, in one transaction
    /// under the connection lock before any other reader or writer runs.
    /// Returns the rows written, each carrying its new sequence.
    ///
    /// A decision made on a row read earlier and written later can overwrite
    /// a change made in between; this closes that gap.
    pub fn write_atomically<F>(&self, decide: F) -> Result<Vec<IndexEntry>>
    where
        F: FnOnce(&mut AtomicWrite<'_>) -> Result<Vec<IndexEntry>>,
    {
        self.with_conn(|conn| {
            // IMMEDIATE takes the write lock before the decision reads, so a
            // second process writing the same file waits on the busy timeout
            // instead of failing to upgrade a read lock mid-decision: a decision
            // that checks a precondition sees the row it then replaces.
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut write = AtomicWrite {
                conn: &tx,
                deferred: Vec::new(),
            };
            let rows = decide(&mut write)?;
            let deferred = write.deferred;
            let mut written = Vec::with_capacity(rows.len());
            for mut row in rows {
                row.row_version = Self::upsert_with(&tx, &row)?;
                written.push(row);
            }
            for copy in &deferred {
                // The same loser (path, time and content) already waiting stays
                // as it is: its copy is the same whatever vector it arrived with,
                // since a copy takes a vector of its own.
                tx.execute(
                    "INSERT INTO pending_copies (path, size, modified, block_hashes, version_blob, block_size)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT (path, modified, block_hashes) DO NOTHING",
                    params![
                        copy.path,
                        i64::try_from(copy.size).unwrap_or(i64::MAX),
                        copy.modified,
                        copy.block_hashes,
                        encode_version_blob(&copy.version),
                        copy.block_size,
                    ],
                )?;
            }
            let highest = Self::max_version_with(&tx)?;
            tx.commit()?;
            if !written.is_empty() {
                self.written.send_replace(highest);
            }
            Ok(written)
        })
    }

    /// Every conflict copy waiting for its loser's blocks, oldest path
    /// first.
    pub fn pending_copies(&self) -> Result<Vec<PendingCopy>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT path, 0, size, modified, block_hashes, 0, 0, version_blob, block_size,
                        attempts, next_attempt
                 FROM pending_copies ORDER BY path, modified",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(PendingCopy {
                        loser: Self::map_row(r)?,
                        attempts: r.get::<_, i64>(9)?.cast_unsigned(),
                        next_attempt: r.get(10)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Drop the pending copy of `loser`: written, or no longer needed.
    pub fn clear_pending_copy(&self, loser: &IndexEntry) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM pending_copies WHERE path = ?1 AND modified = ?2 AND block_hashes = ?3",
                params![loser.path, loser.modified, loser.block_hashes],
            )?;
            Ok(())
        })
    }

    /// Record a failed attempt to fetch `loser`'s blocks: it is not tried
    /// again before `next_attempt` (Unix seconds).
    pub fn back_off_pending_copy(&self, loser: &IndexEntry, next_attempt: i64) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE pending_copies SET attempts = attempts + 1, next_attempt = ?4
                 WHERE path = ?1 AND modified = ?2 AND block_hashes = ?3",
                params![loser.path, loser.modified, loser.block_hashes, next_attempt],
            )?;
            Ok(())
        })
    }

    /// Make every pending copy due now, as when a new peer connects that may
    /// hold the blocks.
    pub fn make_pending_copies_due(&self) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("UPDATE pending_copies SET next_attempt = 0", [])?;
            Ok(())
        })
    }

    /// Raise the fencing token recorded for `scope` to `token`, as a new
    /// lease holder does before its first commit. Returns the highest token
    /// recorded before, if any; a higher one is left in place.
    pub fn advance_fence(&self, scope: &str, token: u64) -> Result<Option<u64>> {
        self.with_conn(|conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let highest = Self::fence_with(&tx, scope)?;
            if highest.is_none_or(|highest| token > highest) {
                Self::set_fence_with(&tx, scope, token)?;
            }
            tx.commit()?;
            Ok(highest)
        })
    }

    /// The highest fencing token recorded for `scope`, if any.
    pub fn fence(&self, scope: &str) -> Result<Option<u64>> {
        self.with_conn(|conn| Self::fence_with(conn, scope))
    }

    /// Every fence scope with the highest fencing token recorded for it, in
    /// scope order.
    pub fn fences(&self) -> Result<Vec<(String, u64)>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT scope, token FROM fences ORDER BY scope")?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?.cast_unsigned()))
            })?;
            Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
        })
    }

    fn fence_with(conn: &Connection, scope: &str) -> Result<Option<u64>> {
        Ok(conn
            .query_row(
                "SELECT token FROM fences WHERE scope = ?1",
                params![scope],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .map(i64::cast_unsigned))
    }

    fn set_fence_with(conn: &Connection, scope: &str, token: u64) -> Result<()> {
        conn.execute(
            "INSERT INTO fences (scope, token) VALUES (?1, ?2)
             ON CONFLICT(scope) DO UPDATE SET token = excluded.token",
            params![scope, token.cast_signed()],
        )?;
        Ok(())
    }

    fn get_with(conn: &Connection, path: &str) -> Result<Option<IndexEntry>> {
        Ok(conn
            .query_row(
                "SELECT path, is_dir, size, modified, block_hashes, deleted, version, version_blob, block_size
                 FROM files WHERE path = ?1",
                params![path],
                Self::map_row,
            )
            .optional()?)
    }

    /// Write `entry`, after a directory row for each of its ancestors that has
    /// none when the entry is live (see [`Self::write_ancestors_with`]), or
    /// before retiring the implied ancestors it empties when it is a
    /// tombstone (see [`Self::retire_implied_ancestors_with`]). Returns the
    /// entry's own new sequence.
    fn upsert_with(conn: &Connection, entry: &IndexEntry) -> Result<i64> {
        if entry.deleted {
            let sequence = Self::write_row_with(conn, entry)?;
            Self::retire_implied_ancestors_with(conn, &entry.path, entry.modified)?;
            return Ok(sequence);
        }
        Self::write_ancestors_with(conn, &entry.path, entry.modified)?;
        Self::write_row_with(conn, entry)
    }

    /// Tombstone each ancestor directory of `path`, innermost first, that was
    /// only implied by the entries under it and has no live entry left under
    /// it. An implied directory is one [`Self::write_ancestors_with`] wrote:
    /// its version vector is empty, where `create_dir` always bumps one, so a
    /// directory made on purpose stays when emptied. A directory deletion
    /// reaches a peer only as the tombstones of the files under it (BEP sends
    /// no directory rows), so this is what removes it there; the writer
    /// applies the same rule, so every node agrees.
    fn retire_implied_ancestors_with(conn: &Connection, path: &str, modified: i64) -> Result<()> {
        let mut child = path;
        while let Some((ancestor, _)) = child.rsplit_once('/') {
            child = ancestor;
            let Some(row) = Self::get_with(conn, ancestor)? else {
                continue;
            };
            if row.deleted {
                continue;
            }
            if !row.is_dir
                || !row.version.is_empty()
                || Self::has_live_descendant_with(conn, ancestor)?
            {
                // Every directory further out holds this entry, so it stays too.
                break;
            }
            Self::write_row_with(
                conn,
                &IndexEntry {
                    deleted: true,
                    modified,
                    ..row
                },
            )?;
        }
        Ok(())
    }

    /// Whether any live row lies under the directory `dir`. Paths under it
    /// sort between `dir/` and `dir0` (`0` follows `/`), so the primary key
    /// index answers it.
    fn has_live_descendant_with(conn: &Connection, dir: &str) -> Result<bool> {
        Ok(conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM files WHERE path > ?1 AND path < ?2 AND deleted = 0)",
            params![format!("{dir}/"), format!("{dir}0")],
            |r| r.get(0),
        )?)
    }

    fn max_version_with(conn: &Connection) -> Result<i64> {
        let highest: Option<i64> =
            conn.query_row("SELECT MAX(version) FROM files", [], |r| r.get(0))?;
        Ok(highest.unwrap_or(0))
    }

    /// Write a live directory row for each ancestor of `path` that has no
    /// live row, outermost first, so in sequence order every directory comes
    /// before the entries under it and the `changes()` feed lists a parent
    /// before its children. Peers never send directory rows (BEP carries a
    /// directory only through the parent path of each file), so this is what
    /// gives a receiving node the directories of the files it takes. An
    /// ancestor held as a live file is left as it is. A new directory row
    /// carries an empty version vector and `modified`.
    fn write_ancestors_with(conn: &Connection, path: &str, modified: i64) -> Result<()> {
        let mut parts = path.split('/');
        parts.next_back();
        let mut ancestor = String::new();
        for part in parts {
            if !ancestor.is_empty() {
                ancestor.push('/');
            }
            ancestor.push_str(part);
            if Self::get_with(conn, &ancestor)?.is_some_and(|row| !row.deleted) {
                continue;
            }
            Self::write_row_with(
                conn,
                &IndexEntry {
                    block_size: None,
                    path: ancestor.clone(),
                    is_dir: true,
                    size: 0,
                    modified,
                    block_hashes: Vec::new(),
                    deleted: false,
                    row_version: 0,
                    version: Vec::new(),
                },
            )?;
        }
        Ok(())
    }

    fn write_row_with(conn: &Connection, entry: &IndexEntry) -> Result<i64> {
        let version_blob = encode_version_blob(&entry.version);
        let row_version = conn.query_row(
            "INSERT INTO files (path, is_dir, size, modified, block_hashes, deleted, version, version_blob, block_size)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, (SELECT COALESCE(MAX(version), 0) + 1 FROM files), ?7, ?8)
             ON CONFLICT(path) DO UPDATE SET
               is_dir = excluded.is_dir,
               size = excluded.size,
               modified = excluded.modified,
               block_hashes = excluded.block_hashes,
               deleted = excluded.deleted,
               version = excluded.version,
               version_blob = excluded.version_blob,
               block_size = excluded.block_size
             RETURNING version",
            params![
                entry.path,
                i64::from(entry.is_dir),
                i64::try_from(entry.size).unwrap_or(i64::MAX),
                entry.modified,
                entry.block_hashes,
                i64::from(entry.deleted),
                version_blob,
                entry.block_size,
            ],
            |r| r.get(0),
        )?;
        Ok(row_version)
    }

    /// Mark an entry as deleted (tombstone). Returns the new row
    /// sequence number.
    ///
    /// The row's `modified` column is bumped to the current wall-clock
    /// timestamp. The version vector is *not* mutated here — callers
    /// that originate the delete locally must bump the local device's
    /// counter and call `upsert` instead. This helper exists for
    /// remote-driven deletes where the peer's version vector is
    /// supplied directly through `upsert`.
    pub fn mark_deleted(&self, path: &str) -> Result<i64> {
        let now = chrono::Utc::now().timestamp();
        self.with_conn(|conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let row_version = tx.query_row(
                "UPDATE files
                 SET deleted = 1, modified = ?2,
                     version = (SELECT COALESCE(MAX(version), 0) + 1 FROM files)
                 WHERE path = ?1
                 RETURNING version",
                params![path, now],
                |r| r.get(0),
            )?;
            Self::retire_implied_ancestors_with(&tx, path, now)?;
            let highest = Self::max_version_with(&tx)?;
            tx.commit()?;
            self.written.send_replace(highest);
            Ok(row_version)
        })
    }

    /// Get a single entry by path.
    pub fn get(&self, path: &str) -> Result<Option<IndexEntry>> {
        self.with_conn(|conn| Self::get_with(conn, path))
    }

    /// List direct children of a parent path (no recursion).
    ///
    /// Pass `""` for the root. The work is in proportion to the direct
    /// children (and to the names under the parent that hold further rows),
    /// not to the rows beneath them: the primary key is walked in order, and
    /// on meeting a row under a child the walk jumps past that child's whole
    /// subtree. Paths are compared byte for byte.
    pub fn list_children(&self, parent: &str) -> Result<Vec<IndexEntry>> {
        self.with_conn(|conn| Self::list_children_with(conn, parent))
    }

    fn list_children_with(conn: &Connection, parent: &str) -> Result<Vec<IndexEntry>> {
        let prefix = if parent.is_empty() {
            String::new()
        } else {
            format!("{parent}/")
        };
        // The end of the parent's subtree; the root's has none, and no path
        // sorts above the highest code point.
        let end = if parent.is_empty() {
            char::MAX.to_string()
        } else {
            format!("{parent}0")
        };
        let mut next = conn.prepare_cached(NEXT_ROW_SQL)?;
        let mut children = Vec::new();
        let mut after = prefix.clone();
        while let Some(row) = next
            .query_row(params![after, end], Self::map_row)
            .optional()?
        {
            let name = row.path.get(prefix.len()..).unwrap_or_default();
            if let Some((child, _)) = name.split_once('/') {
                // Everything under `child/` sorts before `child0`, and rows
                // such as `child.txt` sort before `child/`, so none is
                // skipped. `child0` itself may exist, so resume just below it.
                after = format!("{prefix}{child}/\u{10ffff}");
                continue;
            }
            after.clone_from(&row.path);
            if !row.deleted {
                children.push(row);
            }
        }
        Ok(children)
    }

    /// All entries (including tombstones) with row sequence greater
    /// than `since`. Used to generate Change events from a cursor.
    pub fn entries_since(&self, since: i64) -> Result<Vec<IndexEntry>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT path, is_dir, size, modified, block_hashes, deleted, version, version_blob, block_size
                 FROM files WHERE version > ?1 ORDER BY version ASC",
            )?;
            let rows = stmt
                .query_map(params![since], Self::map_row)?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Up to `limit` entries (including tombstones) with row sequence greater
    /// than `since`, in increasing sequence order.
    ///
    /// Every write draws its sequence and commits its row in one statement
    /// under the connection lock, so a read never sees a row without also
    /// seeing every row of a lower sequence: reading forward from a cursor
    /// misses nothing.
    pub fn entries_after(&self, since: i64, limit: usize) -> Result<Vec<IndexEntry>> {
        let limit = i64::try_from(limit).context("row limit exceeds i64::MAX")?;
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT path, is_dir, size, modified, block_hashes, deleted, version, version_blob, block_size
                 FROM files WHERE version > ?1 ORDER BY version ASC LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![since, limit], Self::map_row)?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Watch the highest row sequence written. The receiver is marked
    /// changed after every write, carrying that write's sequence, so a task
    /// that reads rows after a cursor can wait for more without polling.
    pub fn subscribe(&self) -> watch::Receiver<i64> {
        self.written.subscribe()
    }

    /// Current max row sequence number (cursor value to report after a
    /// `changes()` poll).
    pub fn max_version(&self) -> Result<i64> {
        self.with_conn(|conn| {
            let v: Option<i64> = conn
                .query_row("SELECT MAX(version) FROM files", [], |r| r.get(0))
                .optional()?
                .flatten();
            Ok(v.unwrap_or(0))
        })
    }

    /// This index's own id: random, non-zero, drawn when the database was
    /// created. A peer that recorded a different id for this device holds
    /// rows of some other index, and is sent this index in full.
    pub fn index_id(&self) -> Result<u64> {
        self.with_conn(|conn| {
            let value: String = conn
                .query_row("SELECT value FROM meta WHERE key = 'index_id'", [], |r| {
                    r.get(0)
                })
                .context("read index_id")?;
            value
                .parse()
                .with_context(|| format!("malformed index_id {value:?}"))
        })
    }

    /// What this index holds of `peer_device_id`'s index: the id of that
    /// index and the highest [`FileInfo::sequence`](crate::protocol::FileInfo::sequence)
    /// received from it. Both are zero for a peer never heard from, and the
    /// id is zero for a peer recorded before index ids existed.
    pub fn peer_index(&self, peer_device_id: &str) -> Result<PeerIndex> {
        self.with_conn(|conn| {
            let row: Option<(i64, i64, i64)> = conn
                .query_row(
                    "SELECT index_id, max_sequence, held_from FROM peer_sequences
                     WHERE peer_device_id = ?1",
                    params![peer_device_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            Ok(
                row.map_or_else(PeerIndex::default, |(index_id, max_sequence, held_from)| {
                    PeerIndex {
                        index_id: index_id.cast_unsigned(),
                        max_sequence: max_sequence.cast_unsigned(),
                        held_from: held_from.cast_unsigned(),
                    }
                }),
            )
        })
    }

    /// Record that `peer_device_id`'s index is now `index_id`. When that
    /// differs from the id on record, the recorded sequence restarts at
    /// zero: sequences of a different index say nothing about this one.
    pub fn set_peer_index_id(&self, peer_device_id: &str, index_id: u64) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO peer_sequences (peer_device_id, index_id, max_sequence)
                 VALUES (?1, ?2, 0)
                 ON CONFLICT(peer_device_id) DO UPDATE SET
                   max_sequence = CASE WHEN index_id = excluded.index_id
                                       THEN max_sequence ELSE 0 END,
                   index_id = excluded.index_id",
                params![peer_device_id, index_id.cast_signed()],
            )?;
            Ok(())
        })
    }

    /// Raise the highest sequence held of `peer_device_id`'s index to
    /// `sequence` if it is higher than the one on record, so rows applied
    /// out of order never move it backwards.
    pub fn advance_peer_max_sequence(&self, peer_device_id: &str, sequence: u64) -> Result<()> {
        let stored = i64::try_from(sequence)
            .with_context(|| format!("peer sequence {sequence} exceeds i64::MAX"))?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO peer_sequences (peer_device_id, max_sequence)
                 VALUES (?1, ?2)
                 ON CONFLICT(peer_device_id) DO UPDATE SET
                   max_sequence = MAX(max_sequence, excluded.max_sequence)",
                params![peer_device_id, stored],
            )?;
            Ok(())
        })
    }

    /// Record that `peer_device_id`'s row at `sequence` was set aside, so
    /// the sequence reported back to the peer stays below the lowest such
    /// row until [`Self::release_peer_hold`].
    pub fn hold_peer_sequence(&self, peer_device_id: &str, sequence: u64) -> Result<()> {
        let stored = i64::try_from(sequence)
            .with_context(|| format!("peer sequence {sequence} exceeds i64::MAX"))?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO peer_sequences (peer_device_id, max_sequence, held_from)
                 VALUES (?1, 0, ?2)
                 ON CONFLICT(peer_device_id) DO UPDATE SET
                   held_from = CASE WHEN held_from = 0 THEN excluded.held_from
                                    ELSE MIN(held_from, excluded.held_from) END",
                params![peer_device_id, stored],
            )?;
            Ok(())
        })
    }

    /// Clear the hold [`Self::hold_peer_sequence`] placed: the rows set aside
    /// have been sent again and taken.
    pub fn release_peer_hold(&self, peer_device_id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE peer_sequences SET held_from = 0 WHERE peer_device_id = ?1",
                params![peer_device_id],
            )?;
            Ok(())
        })
    }

    fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<IndexEntry> {
        let blob: Vec<u8> = row.get(7)?;
        let version = decode_version_blob(&blob).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(7, rusqlite::types::Type::Blob, e.into())
        })?;
        Ok(IndexEntry {
            path: row.get(0)?,
            is_dir: row.get::<_, i64>(1)? != 0,
            size: row.get::<_, i64>(2)?.try_into().unwrap_or(0),
            modified: row.get(3)?,
            block_hashes: row.get(4)?,
            deleted: row.get::<_, i64>(5)? != 0,
            row_version: row.get(6)?,
            version,
            block_size: row.get(8)?,
        })
    }
}

/// `error` with [`IndexError::Busy`] as its context when any cause in it is
/// `SQLite` reporting a lock still held after the busy handler gave up.
fn name_busy(error: anyhow::Error, path: &Path, deadline: Duration) -> anyhow::Error {
    let busy = error.chain().any(|cause| {
        cause
            .downcast_ref::<rusqlite::Error>()
            .is_some_and(|e| e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy))
    });
    if busy {
        error.context(IndexError::Busy {
            path: path.to_path_buf(),
            deadline,
        })
    } else {
        error
    }
}

/// Encode a version vector as a flat blob: pairs of 8-byte big-endian
/// (`device_short_id`, counter), in stored order.
fn encode_version_blob(version: &[(u64, u64)]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(version.len() * 16);
    for (id, ctr) in version {
        buf.extend_from_slice(&id.to_be_bytes());
        buf.extend_from_slice(&ctr.to_be_bytes());
    }
    buf
}

/// Decode the on-disk version vector blob. An empty blob is a valid
/// empty vector (used for rows that pre-date the schema migration).
fn decode_version_blob(blob: &[u8]) -> Result<Vec<(u64, u64)>> {
    if !blob.len().is_multiple_of(16) {
        anyhow::bail!(
            "version_blob has length {}, not a multiple of 16",
            blob.len()
        );
    }
    let mut out = Vec::with_capacity(blob.len() / 16);
    for chunk in blob.chunks_exact(16) {
        let (id_bytes, ctr_bytes) = chunk.split_at(8);
        let mut id_arr = [0u8; 8];
        let mut ctr_arr = [0u8; 8];
        id_arr.copy_from_slice(id_bytes);
        ctr_arr.copy_from_slice(ctr_bytes);
        out.push((u64::from_be_bytes(id_arr), u64::from_be_bytes(ctr_arr)));
    }
    Ok(out)
}

#[path = "index_peer_copies.rs"]
mod peer_copies;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn entry(path: &str, is_dir: bool, size: u64) -> IndexEntry {
        IndexEntry {
            block_size: None,
            path: path.to_string(),
            is_dir,
            size,
            modified: 0,
            block_hashes: Vec::new(),
            deleted: false,
            row_version: 0,
            version: Vec::new(),
        }
    }

    /// Two handles on one index file, as two processes on a host hold it,
    /// race a read-check-write decision over the same row. The write lock is
    /// taken before the decision reads, so every race ends with exactly one
    /// write and the other decision seeing it, never a busy error from a
    /// read lock that could not be upgraded.
    #[test]
    fn racing_decisions_on_two_handles_serialise() {
        const RACES: u64 = 100;
        let dir = tempdir().unwrap();
        let db = dir.path().join("index.db");
        let first = std::sync::Arc::new(FolderIndex::open(&db).unwrap());
        let second = std::sync::Arc::new(FolderIndex::open(&db).unwrap());
        for race in 0..RACES {
            let path = format!("race-{race}");
            let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
            let spawn = |index: &std::sync::Arc<FolderIndex>| {
                let (index, barrier, path) = (
                    std::sync::Arc::clone(index),
                    std::sync::Arc::clone(&barrier),
                    path.clone(),
                );
                std::thread::spawn(move || {
                    barrier.wait();
                    index.write_atomically(|write| {
                        if write.get(&path)?.is_some() {
                            anyhow::bail!("already written");
                        }
                        Ok(vec![entry(&path, false, 1)])
                    })
                })
            };
            let (one, two) = (spawn(&first), spawn(&second));
            let outcomes = [one.join().unwrap(), two.join().unwrap()];
            let wrote = outcomes.iter().filter(|o| o.is_ok()).count();
            assert_eq!(wrote, 1, "race {race}: {outcomes:?}");
            for outcome in outcomes.iter().filter_map(|o| o.as_ref().err()) {
                assert_eq!(outcome.to_string(), "already written", "race {race}");
            }
        }
    }

    /// Every read `changes()` makes (the index id, the highest sequence and
    /// the rows after a cursor) succeeds while another connection to the
    /// file, as another process on the host holds one, is in the middle of
    /// a write transaction, and sees the rows committed before it.
    #[test]
    fn reads_succeed_while_another_connection_holds_the_write_lock() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("index.db");
        let idx = FolderIndex::open(&db).unwrap();
        idx.upsert(&entry("committed", false, 1)).unwrap();
        let holder = Connection::open(&db).unwrap();
        holder
            .execute_batch(
                "BEGIN EXCLUSIVE;
                 UPDATE files SET size = 2 WHERE path = 'committed';",
            )
            .unwrap();

        idx.index_id().unwrap();
        assert_eq!(idx.max_version().unwrap(), 1);
        let rows = idx.entries_since(0).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].size, 1, "a read sees only committed rows");
        assert!(
            !holder.is_autocommit(),
            "the write lock was held throughout"
        );
        holder.execute_batch("ROLLBACK").unwrap();
    }

    /// A write that finds another connection holding the file's write lock
    /// past the deadline fails with [`IndexError::Busy`], keeping `SQLite`'s
    /// error as its cause, and the same write succeeds once the lock is
    /// released.
    #[test]
    fn a_write_locked_out_past_the_deadline_fails_as_busy() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("index.db");
        let idx = FolderIndex::open_with_busy_deadline(&db, Duration::from_millis(50)).unwrap();
        let holder = Connection::open(&db).unwrap();
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();

        let error = idx.upsert(&entry("locked-out", false, 1)).unwrap_err();
        let busy = error.downcast_ref::<IndexError>();
        assert!(
            matches!(busy, Some(IndexError::Busy { path, .. }) if *path == db),
            "{error:?}"
        );
        assert!(
            error
                .chain()
                .any(|cause| cause.downcast_ref::<rusqlite::Error>().is_some()),
            "SQLite's error stays in the chain: {error:?}"
        );
        assert!(
            !holder.is_autocommit(),
            "the write lock was held throughout"
        );

        holder.execute_batch("COMMIT").unwrap();
        assert_eq!(idx.upsert(&entry("locked-out", false, 1)).unwrap(), 1);
    }

    /// The index runs in write-ahead logging, which every connection to the
    /// file then shares.
    #[test]
    fn open_puts_the_index_in_write_ahead_logging() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("index.db");
        drop(FolderIndex::open(&db).unwrap());
        let probe = Connection::open(&db).unwrap();
        let mode: String = probe
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
    }

    #[test]
    fn upsert_and_get() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("test.db")).unwrap();
        let v = idx.upsert(&entry("foo.txt", false, 42)).unwrap();
        assert_eq!(v, 1);
        let got = idx.get("foo.txt").unwrap().unwrap();
        assert_eq!(got.size, 42);
        assert!(!got.is_dir);
        assert_eq!(got.row_version, 1);
    }

    #[test]
    fn upsert_preserves_version_vector() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("vv.db")).unwrap();
        let mut e = entry("doc.txt", false, 1);
        e.version = vec![(7, 3), (42, 1)];
        idx.upsert(&e).unwrap();
        let got = idx.get("doc.txt").unwrap().unwrap();
        assert_eq!(got.version, vec![(7, 3), (42, 1)]);
    }

    #[test]
    fn open_backfills_missing_ancestor_directories() {
        // An index at schema 6 holds file rows with no directory row for
        // their ancestors, as every receiving node's index did before
        // ancestors were kept. Opening it adds a live directory row for each
        // missing ancestor of a live file, and none for a tombstone's.
        let dir = tempdir().unwrap();
        let path = dir.path().join("v6.db");
        {
            let index = FolderIndex::open(&path).unwrap();
            index.upsert(&entry("a/b/live.txt", false, 1)).unwrap();
            let mut gone = entry("x/gone.txt", false, 1);
            gone.deleted = true;
            index.upsert(&gone).unwrap();
        }
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch("DELETE FROM files WHERE is_dir = 1; PRAGMA user_version = 6;")
                .unwrap();
        }
        let index = FolderIndex::open(&path).unwrap();
        for ancestor in ["a", "a/b"] {
            let row = index
                .get(ancestor)
                .unwrap()
                .unwrap_or_else(|| panic!("{ancestor} must be backfilled"));
            assert!(row.is_dir && !row.deleted, "{ancestor}: {row:?}");
        }
        assert!(
            index.get("x").unwrap().is_none(),
            "a tombstone implies no directory"
        );
    }

    #[test]
    fn a_live_row_is_written_after_a_directory_row_for_each_ancestor() {
        let dir = tempdir().unwrap();
        let index = FolderIndex::open(&dir.path().join("index.db")).unwrap();
        let child = index.upsert(&entry("a/b/c.txt", false, 1)).unwrap();
        let rows = index.entries_since(0).unwrap();
        let paths: Vec<&str> = rows.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(
            paths,
            ["a", "a/b", "a/b/c.txt"],
            "parents first, in sequence order"
        );
        assert!(rows.iter().take(2).all(|r| r.is_dir && !r.deleted));
        assert_eq!(rows.last().unwrap().row_version, child);

        // A tombstoned ancestor is brought back by a live child; a tombstone
        // child brings back nothing.
        let mut gone = entry("a", true, 0);
        gone.deleted = true;
        index.upsert(&gone).unwrap();
        index.upsert(&entry("a/again.txt", false, 1)).unwrap();
        assert!(!index.get("a").unwrap().unwrap().deleted);
        let mut tomb = entry("z/t.txt", false, 1);
        tomb.deleted = true;
        index.upsert(&tomb).unwrap();
        assert!(index.get("z").unwrap().is_none());
    }

    #[test]
    fn open_migrates_pre_version_blob_database() {
        // Build a database with the *old* schema (no version_blob), then
        // reopen via FolderIndex::open and confirm the column is added
        // with an empty default for the existing row.
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE files (
                    path TEXT PRIMARY KEY NOT NULL,
                    is_dir INTEGER NOT NULL,
                    size INTEGER NOT NULL DEFAULT 0,
                    modified INTEGER NOT NULL DEFAULT 0,
                    block_hashes BLOB NOT NULL DEFAULT (x''),
                    deleted INTEGER NOT NULL DEFAULT 0,
                    version INTEGER NOT NULL DEFAULT 1
                );",
            )
            .unwrap();
            conn.execute(
                "INSERT INTO files (path, is_dir, size, modified, deleted, version)
                 VALUES ('legacy.txt', 0, 99, 1700000000, 0, 1)",
                [],
            )
            .unwrap();
        }
        let idx = FolderIndex::open(&path).unwrap();
        let row = idx.get("legacy.txt").unwrap().unwrap();
        assert_eq!(row.size, 99);
        assert!(row.version.is_empty(), "legacy row has empty vector");
    }

    #[test]
    fn migration_is_idempotent_and_bumps_user_version() {
        // Hand-craft a database with the pre-v0.1.20 schema (no
        // `version_blob` column) and confirm:
        //   1. The first `FolderIndex::open` migrates it and sets
        //      `PRAGMA user_version` to 1.
        //   2. A second open is a no-op — it does not attempt the
        //      `ALTER TABLE` again. (If `user_version` weren't being
        //      consulted, the column check still saves us, but tracking
        //      the version is what makes the migration cheap to skip
        //      and safe under concurrent open contention.)
        //
        // This is the regression test for the `BEGIN EXCLUSIVE` +
        // `PRAGMA user_version` change: under the previous code, a
        // second concurrent open could race on the `ALTER TABLE` and
        // fail with `duplicate column name`. We can't easily simulate
        // process-level contention from a unit test, but we can prove
        // the migration leaves the database in a state where subsequent
        // opens skip the alter entirely.
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE files (
                    path TEXT PRIMARY KEY NOT NULL,
                    is_dir INTEGER NOT NULL,
                    size INTEGER NOT NULL DEFAULT 0,
                    modified INTEGER NOT NULL DEFAULT 0,
                    block_hashes BLOB NOT NULL DEFAULT (x''),
                    deleted INTEGER NOT NULL DEFAULT 0,
                    version INTEGER NOT NULL DEFAULT 1
                );",
            )
            .unwrap();
        }

        // First open — migration runs.
        drop(FolderIndex::open(&path).unwrap());

        // Inspect the database directly: `user_version` must reflect
        // the latest applied migration and `version_blob` must exist.
        let probe = Connection::open(&path).unwrap();
        let user_version: i64 = probe
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            user_version, SCHEMA_VERSION,
            "migration should bump user_version"
        );
        let has_column: i64 = probe
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('files') WHERE name = 'version_blob'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(has_column, 1, "version_blob column should exist");
        drop(probe);

        // Second open — must succeed without attempting the ALTER again.
        // If `BEGIN EXCLUSIVE` weren't wrapping the migration, two
        // racing processes could both hit `ALTER TABLE ... ADD COLUMN
        // version_blob` and one would error with `duplicate column
        // name`. The user_version guard short-circuits that probe.
        drop(FolderIndex::open(&path).unwrap());
    }

    /// A parent path is matched byte for byte: SQL `LIKE` treats `_` and `%`
    /// as wildcards and ignores ASCII case, which would list another
    /// directory's children under this one.
    #[test]
    fn list_children_matches_the_parent_exactly() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("t.db")).unwrap();
        for path in [
            "a_b",
            "a_b/mine.txt",
            "axb",
            "axb/wildcard.txt",
            "A_B",
            "A_B/case.txt",
        ] {
            idx.upsert(&entry(path, !path.contains('/'), 0)).unwrap();
        }
        idx.upsert(&entry("100%", true, 0)).unwrap();
        idx.upsert(&entry("100%/pct.txt", false, 0)).unwrap();
        idx.upsert(&entry("100x", true, 0)).unwrap();
        idx.upsert(&entry("100x/other.txt", false, 0)).unwrap();

        let names = |parent: &str| {
            let mut paths: Vec<String> = idx
                .list_children(parent)
                .unwrap()
                .into_iter()
                .map(|e| e.path)
                .collect();
            paths.sort();
            paths
        };
        assert_eq!(names("a_b"), vec!["a_b/mine.txt".to_string()]);
        assert_eq!(names("100%"), vec!["100%/pct.txt".to_string()]);
    }

    #[test]
    fn list_children_one_level_only() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("t.db")).unwrap();
        idx.upsert(&entry("a", true, 0)).unwrap();
        idx.upsert(&entry("a/b.txt", false, 1)).unwrap();
        idx.upsert(&entry("a/c", true, 0)).unwrap();
        idx.upsert(&entry("a/c/deep.txt", false, 1)).unwrap();
        idx.upsert(&entry("other.txt", false, 1)).unwrap();

        let root = idx.list_children("").unwrap();
        let root_names: Vec<_> = root.iter().map(|e| e.path.clone()).collect();
        assert!(root_names.contains(&"a".to_string()));
        assert!(root_names.contains(&"other.txt".to_string()));
        assert!(!root_names.contains(&"a/b.txt".to_string()));

        let in_a = idx.list_children("a").unwrap();
        let a_names: Vec<_> = in_a.iter().map(|e| e.path.clone()).collect();
        assert!(a_names.contains(&"a/b.txt".to_string()));
        assert!(a_names.contains(&"a/c".to_string()));
        assert!(!a_names.contains(&"a/c/deep.txt".to_string()));
    }

    #[test]
    fn deleted_entries_excluded_from_list() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("t.db")).unwrap();
        idx.upsert(&entry("foo.txt", false, 1)).unwrap();
        idx.mark_deleted("foo.txt").unwrap();
        let root = idx.list_children("").unwrap();
        assert!(root.is_empty());
        // But entries_since should still include the tombstone.
        let since = idx.entries_since(0).unwrap();
        assert!(since.iter().any(|e| e.deleted));
    }

    #[test]
    fn entries_since_returns_only_newer() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("t.db")).unwrap();
        idx.upsert(&entry("a", false, 1)).unwrap(); // v=1
        idx.upsert(&entry("b", false, 1)).unwrap(); // v=2
        let after = idx.upsert(&entry("c", false, 1)).unwrap(); // v=3
        assert_eq!(after, 3);
        let since_two = idx.entries_since(2).unwrap();
        assert_eq!(since_two.len(), 1);
        assert_eq!(since_two[0].path, "c");
    }

    #[test]
    fn peer_index_defaults_to_zero_for_unknown_peer() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("seq.db")).unwrap();
        assert_eq!(
            idx.peer_index("unknown-device").unwrap(),
            PeerIndex::default()
        );
    }

    #[test]
    fn advance_peer_max_sequence_only_moves_forward() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("seq.db")).unwrap();
        idx.advance_peer_max_sequence("peer-a", 17).unwrap();
        idx.advance_peer_max_sequence("peer-b", 42).unwrap();
        idx.advance_peer_max_sequence("peer-a", 9).unwrap();
        assert_eq!(idx.peer_index("peer-a").unwrap().max_sequence, 17);
        assert_eq!(idx.peer_index("peer-b").unwrap().max_sequence, 42);
    }

    #[test]
    fn set_peer_index_id_keeps_sequence_for_same_index_and_resets_for_another() {
        let dir = tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("seq.db")).unwrap();
        idx.set_peer_index_id("peer-a", 7).unwrap();
        idx.advance_peer_max_sequence("peer-a", 30).unwrap();
        idx.set_peer_index_id("peer-a", 7).unwrap();
        assert_eq!(
            idx.peer_index("peer-a").unwrap(),
            PeerIndex {
                index_id: 7,
                max_sequence: 30,
                held_from: 0
            }
        );
        idx.set_peer_index_id("peer-a", 8).unwrap();
        assert_eq!(
            idx.peer_index("peer-a").unwrap(),
            PeerIndex {
                index_id: 8,
                max_sequence: 0,
                held_from: 0
            }
        );
    }

    #[test]
    fn index_id_is_non_zero_stable_and_distinct_per_database() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("id.db");
        let first = FolderIndex::open(&path).unwrap().index_id().unwrap();
        assert_ne!(first, 0);
        assert_eq!(FolderIndex::open(&path).unwrap().index_id().unwrap(), first);
        let other = FolderIndex::open(&dir.path().join("other.db"))
            .unwrap()
            .index_id()
            .unwrap();
        assert_ne!(other, first);
    }

    /// Concurrent writers must each get their own row sequence: the delta
    /// index exchange skips a row whose sequence another row already holds.
    #[test]
    fn concurrent_upserts_get_distinct_sequences() {
        let dir = tempdir().unwrap();
        let idx = std::sync::Arc::new(FolderIndex::open(&dir.path().join("t.db")).unwrap());
        let mut writers = Vec::new();
        for w in 0..8 {
            let idx = idx.clone();
            writers.push(std::thread::spawn(move || {
                (0..50)
                    .map(|i| idx.upsert(&entry(&format!("w{w}-{i}"), false, 1)).unwrap())
                    .collect::<Vec<_>>()
            }));
        }
        let mut seen: Vec<i64> = Vec::new();
        for writer in writers {
            seen.extend(writer.join().unwrap());
        }
        let total = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), total, "two upserts shared a sequence");
    }

    #[test]
    fn migration_two_creates_peer_sequences_on_legacy_database() {
        // A database that completed migration 1 (version_blob present,
        // user_version = 1) but predates migration 2 should pick up the
        // `peer_sequences` table on the next open.
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy_v1.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE files (
                    path TEXT PRIMARY KEY NOT NULL,
                    is_dir INTEGER NOT NULL,
                    size INTEGER NOT NULL DEFAULT 0,
                    modified INTEGER NOT NULL DEFAULT 0,
                    block_hashes BLOB NOT NULL DEFAULT (x''),
                    deleted INTEGER NOT NULL DEFAULT 0,
                    version INTEGER NOT NULL DEFAULT 1,
                    version_blob BLOB NOT NULL DEFAULT (x'')
                );
                PRAGMA user_version = 1;",
            )
            .unwrap();
        }

        let idx = FolderIndex::open(&path).unwrap();
        // The table must now exist and be usable.
        idx.advance_peer_max_sequence("peer-a", 11).unwrap();
        assert_eq!(idx.peer_index("peer-a").unwrap().max_sequence, 11);

        // Every later migration ran too.
        let probe = Connection::open(&path).unwrap();
        let user_version: i64 = probe
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(user_version, SCHEMA_VERSION);
    }

    /// A database at migration 2 keeps the sequences it recorded, with an
    /// unknown (zero) peer index id, and gains an index id of its own.
    #[test]
    fn migration_three_keeps_peer_sequences_with_unknown_index_id() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy_v2.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE files (
                    path TEXT PRIMARY KEY NOT NULL,
                    is_dir INTEGER NOT NULL,
                    size INTEGER NOT NULL DEFAULT 0,
                    modified INTEGER NOT NULL DEFAULT 0,
                    block_hashes BLOB NOT NULL DEFAULT (x''),
                    deleted INTEGER NOT NULL DEFAULT 0,
                    version INTEGER NOT NULL DEFAULT 1,
                    version_blob BLOB NOT NULL DEFAULT (x'')
                );
                CREATE TABLE meta (key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);
                CREATE TABLE peer_sequences (
                    peer_device_id TEXT PRIMARY KEY NOT NULL,
                    max_sequence INTEGER NOT NULL
                );
                INSERT INTO peer_sequences VALUES ('peer-a', 50);
                PRAGMA user_version = 2;",
            )
            .unwrap();
        }
        let idx = FolderIndex::open(&path).unwrap();
        assert_eq!(
            idx.peer_index("peer-a").unwrap(),
            PeerIndex {
                index_id: 0,
                max_sequence: 50,
                held_from: 0
            }
        );
        assert_ne!(idx.index_id().unwrap(), 0);
    }

    /// `SQLite` virtual machine steps spent walking directories since the index was opened.
    fn listing_steps(idx: &FolderIndex) -> i32 {
        idx.with_conn(|conn| {
            Ok(conn
                .prepare_cached(NEXT_ROW_SQL)?
                .get_status(rusqlite::StatementStatus::VmStep))
        })
        .unwrap()
    }

    /// The work of one listing of `parent`.
    fn listed(idx: &FolderIndex, parent: &str) -> (Vec<String>, i32) {
        let before = listing_steps(idx);
        let names = idx
            .list_children(parent)
            .unwrap()
            .into_iter()
            .map(|row| row.path)
            .collect();
        (names, listing_steps(idx) - before)
    }

    /// A listing costs what its direct children cost, however much lies under them or elsewhere in the store.
    #[test]
    fn list_children_does_no_more_work_for_a_larger_tree() {
        let dir = tempfile::tempdir().unwrap();
        let idx = FolderIndex::open(&dir.path().join("index.db")).unwrap();
        for path in ["d/a.txt", "d/a/deep", "d/a0", "d/b", "z/other"] {
            idx.upsert(&entry(path, false, 1)).unwrap();
        }
        let (small, small_steps) = listed(&idx, "d");
        assert_eq!(small, ["d/a", "d/a.txt", "d/a0", "d/b"]);

        for n in 0..200 {
            idx.upsert(&entry(&format!("d/a/deep{n}/file"), false, 1))
                .unwrap();
            idx.upsert(&entry(&format!("z/other{n}"), false, 1))
                .unwrap();
        }
        let (large, large_steps) = listed(&idx, "d");

        assert_eq!(large, small);
        assert_eq!(large_steps, small_steps);
    }
}
