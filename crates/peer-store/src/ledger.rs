//! A private `SQLite` file that several processes may use at once, and that is not created until something has to be written to it.

use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

/// The version of the schemas here, in the file's `user_version`.
const SCHEMA_VERSION: i64 = 1;

/// How long to wait for another process's transaction before failing with "database is locked". The longest one removes a large content.
const BUSY_TIMEOUT: Duration = Duration::from_mins(1);

/// How long to wait before trying a switch to write-ahead-log mode again.
const WAL_SWITCH_RETRY: Duration = Duration::from_millis(10);

pub struct Ledger {
    path: PathBuf,
    schema: &'static str,
    connection: Mutex<Option<Connection>>,
}

impl std::fmt::Debug for Ledger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ledger")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

/// Puts the file in write-ahead-log mode. When two connections do that to a new file at once, `SQLite` refuses one of them as busy without waiting, and has it try again.
fn enable_wal(connection: &Connection) -> rusqlite::Result<()> {
    let started = Instant::now();
    loop {
        match connection.execute_batch("PRAGMA journal_mode=WAL;") {
            Err(rusqlite::Error::SqliteFailure(error, _))
                if error.code == rusqlite::ErrorCode::DatabaseBusy
                    && started.elapsed() < BUSY_TIMEOUT =>
            {
                std::thread::sleep(WAL_SWITCH_RETRY);
            }
            other => return other,
        }
    }
}

/// Opens the file and brings it to the schema this version has.
fn open(path: &Path, schema: &str) -> anyhow::Result<Connection> {
    cascade_private_fs::ensure_private_file(path)?;
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    enable_wal(&connection)?;
    // A holder that says it has a part has to have it after a power cut.
    connection.execute_batch("PRAGMA synchronous=FULL;")?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = transaction.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    match version {
        SCHEMA_VERSION => {}
        0 => transaction.execute_batch(&format!(
            "{schema}\nPRAGMA user_version = {SCHEMA_VERSION};"
        ))?,
        other => anyhow::bail!(
            "{} has schema version {other}, and this Cascade knows {SCHEMA_VERSION}",
            path.display()
        ),
    }
    transaction.commit()?;
    Ok(connection)
}

impl Ledger {
    pub const fn new(path: PathBuf, schema: &'static str) -> Self {
        Self {
            path,
            schema,
            connection: Mutex::new(None),
        }
    }

    fn run<T>(
        &self,
        work: impl FnOnce(&Transaction<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let mut slot = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let connection = match slot.as_mut() {
            Some(connection) => connection,
            None => slot.insert(open(&self.path, self.schema)?),
        };
        // One transaction at a time over all processes, from before its first read, so what `work` reads still holds when it writes.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = work(&transaction)?;
        transaction.commit()?;
        Ok(result)
    }

    /// Runs `work` in one transaction, creating the file if there is none. An error undoes what it wrote.
    pub fn write<T>(
        &self,
        work: impl FnOnce(&Transaction<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        if let Some(directory) = self.path.parent() {
            cascade_private_fs::create_private_dir_all(directory)?;
        }
        self.run(work)
    }

    /// Runs `work` in one transaction, or answers `None` when there is no file and so nothing in it.
    pub fn existing<T>(
        &self,
        work: impl FnOnce(&Transaction<'_>) -> anyhow::Result<T>,
    ) -> anyhow::Result<Option<T>> {
        if !self.path.try_exists()? {
            return Ok(None);
        }
        self.run(work).map(Some)
    }
}
