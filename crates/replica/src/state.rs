//! What a replica last agreed with its folder, per path: the base each pass compares both sides with.
//!
//! Kept in a `SQLite` database outside the replicated directory, so neither the editor nor anything else watching the directory sees it.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::{Connection, OptionalExtension as _, params};

use crate::scan::Stamp;

/// A version both sides held when last synced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Synced {
    /// The tree's version string.
    pub version: String,
    /// Hex SHA-256 of the content.
    pub sha256: String,
    /// The local file's size and modification time when it was read or written.
    pub stamp: Stamp,
    /// The tree listing's fingerprint of `version`, when it is known.
    pub fingerprint: Option<String>,
}

/// The base of one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base {
    /// Both sides held this version.
    Synced(Synced),
    /// This replica deleted the path, whose tree version was this one: a listing that still shows it is not downloaded again.
    Tombstone {
        /// The deleted version.
        version: String,
    },
}

/// The bases of one replica.
///
/// The connection sits behind a mutex so a replica can be shared between the tasks of one pass; only one pass runs at a time, so the lock is never contended.
#[derive(Debug)]
pub struct State {
    connection: Mutex<Connection>,
}

impl State {
    /// Open (creating when absent) the state at `path`.
    ///
    /// # Errors
    ///
    /// When the database cannot be opened or its schema created.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Self::with(Connection::open(path)?)
    }

    /// A state held in memory, for tests.
    ///
    /// # Errors
    ///
    /// When the schema cannot be created.
    pub fn in_memory() -> anyhow::Result<Self> {
        Self::with(Connection::open_in_memory()?)
    }

    fn with(connection: Connection) -> anyhow::Result<Self> {
        connection.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS bases (
                 path TEXT PRIMARY KEY NOT NULL,
                 tombstone INTEGER NOT NULL,
                 version TEXT NOT NULL,
                 sha256 TEXT,
                 size INTEGER,
                 mtime_ns TEXT,
                 fingerprint TEXT
             );",
        )?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // A panic while the lock was held leaves the connection itself sound: SQLite rolls back whatever statement it was in.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Start the transaction a pass's rows are written in.
    ///
    /// # Errors
    ///
    /// When a transaction is already open or cannot be started.
    pub fn begin(&self) -> anyhow::Result<()> {
        self.connection().execute_batch("BEGIN IMMEDIATE")?;
        Ok(())
    }

    /// Commit the pass's rows.
    ///
    /// # Errors
    ///
    /// When no transaction is open or it cannot be committed.
    pub fn commit(&self) -> anyhow::Result<()> {
        self.connection().execute_batch("COMMIT")?;
        Ok(())
    }

    /// The base of `path`.
    ///
    /// # Errors
    ///
    /// When the row cannot be read.
    pub fn get(&self, path: &str) -> anyhow::Result<Option<Base>> {
        self.connection()
            .query_row(
                "SELECT tombstone, version, sha256, size, mtime_ns, fingerprint FROM bases WHERE path = ?1",
                params![path],
                row_base,
            )
            .optional()?
            .transpose()
    }

    /// Every path with a base, sorted.
    ///
    /// # Errors
    ///
    /// When the rows cannot be read.
    pub fn all(&self) -> anyhow::Result<Vec<(String, Base)>> {
        self.select("SELECT path, tombstone, version, sha256, size, mtime_ns, fingerprint FROM bases ORDER BY path", params![])
    }

    /// The paths with a base at or below `prefix` (`/`-separated tree path).
    ///
    /// # Errors
    ///
    /// When the rows cannot be read.
    pub fn under(&self, prefix: &str) -> anyhow::Result<Vec<(String, Base)>> {
        // `prefix/` and the next code point after `/` (`0`) bound the subtree in the index's order, which LIKE with its wildcards would not.
        self.select(
            "SELECT path, tombstone, version, sha256, size, mtime_ns, fingerprint FROM bases WHERE path = ?1 OR (path >= ?2 AND path < ?3) ORDER BY path",
            params![prefix, format!("{prefix}/"), format!("{prefix}0")],
        )
    }

    fn select(
        &self,
        sql: &str,
        parameters: impl rusqlite::Params,
    ) -> anyhow::Result<Vec<(String, Base)>> {
        let connection = self.connection();
        let mut statement = connection.prepare(sql)?;
        let rows = statement.query_map(parameters, |row| {
            let path: String = row.get(0)?;
            Ok((path, row_base_from(row, 1)?))
        })?;
        let mut bases = Vec::new();
        for row in rows {
            let (path, base) = row?;
            bases.push((path, base?));
        }
        Ok(bases)
    }

    /// Record that both sides hold `synced` at `path`.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub fn set_synced(&self, path: &str, synced: &Synced) -> anyhow::Result<()> {
        self.connection().execute(
            "INSERT OR REPLACE INTO bases (path, tombstone, version, sha256, size, mtime_ns, fingerprint) VALUES (?1, 0, ?2, ?3, ?4, ?5, ?6)",
            params![
                path,
                synced.version,
                synced.sha256,
                i64::try_from(synced.stamp.size)?,
                synced.stamp.mtime_ns.to_string(),
                synced.fingerprint,
            ],
        )?;
        Ok(())
    }

    /// Record that this replica deleted `path`, whose tree version was `version`.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub fn set_tombstone(&self, path: &str, version: &str) -> anyhow::Result<()> {
        self.connection().execute(
            "INSERT OR REPLACE INTO bases (path, tombstone, version, sha256, size, mtime_ns, fingerprint) VALUES (?1, 1, ?2, NULL, NULL, NULL, NULL)",
            params![path, version],
        )?;
        Ok(())
    }

    /// Forget `path`.
    ///
    /// # Errors
    ///
    /// When the row cannot be removed.
    pub fn remove(&self, path: &str) -> anyhow::Result<()> {
        self.connection()
            .execute("DELETE FROM bases WHERE path = ?1", params![path])?;
        Ok(())
    }

    /// Paths with a synced base.
    ///
    /// # Errors
    ///
    /// When the count cannot be read.
    pub fn synced_count(&self) -> anyhow::Result<u64> {
        let count: i64 = self.connection().query_row(
            "SELECT COUNT(*) FROM bases WHERE tombstone = 0",
            [],
            |row| row.get(0),
        )?;
        Ok(u64::try_from(count)?)
    }
}

fn row_base(row: &rusqlite::Row<'_>) -> rusqlite::Result<anyhow::Result<Base>> {
    row_base_from(row, 0)
}

/// The base in the columns of `row` from `first` on: `tombstone`, `version`, `sha256`, `size`, `mtime_ns`, `fingerprint`.
fn row_base_from(row: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<anyhow::Result<Base>> {
    let tombstone: bool = row.get(first)?;
    let version: String = row.get(first + 1)?;
    if tombstone {
        return Ok(Ok(Base::Tombstone { version }));
    }
    let sha256: Option<String> = row.get(first + 2)?;
    let size: Option<i64> = row.get(first + 3)?;
    let mtime_ns: Option<String> = row.get(first + 4)?;
    let fingerprint: Option<String> = row.get(first + 5)?;
    Ok(synced_from(version, sha256, size, mtime_ns, fingerprint))
}

/// A synced base from its columns, refusing a row that lacks the hash or the stamp.
fn synced_from(
    version: String,
    sha256: Option<String>,
    size: Option<i64>,
    mtime_ns: Option<String>,
    fingerprint: Option<String>,
) -> anyhow::Result<Base> {
    let (Some(sha256), Some(size), Some(mtime_ns)) = (sha256, size, mtime_ns) else {
        anyhow::bail!("a synced base of version {version} lacks its content's hash or stamp");
    };
    Ok(Base::Synced(Synced {
        version,
        sha256,
        stamp: Stamp {
            size: u64::try_from(size)?,
            mtime_ns: mtime_ns.parse()?,
        },
        fingerprint,
    }))
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
