//! A private `SQLite` file that several processes may use at once, and that is not created until something has to be written to it.

use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

/// The version of the schemas here, in the file's `user_version`.
const SCHEMA_VERSION: i64 = 1;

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

/// Opens the file and brings it to the schema this version has.
fn open(path: &Path, schema: &str) -> anyhow::Result<Connection> {
    cascade_private_fs::ensure_private_file(path)?;
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(cascade_engine::db::OPEN_BUSY_TIMEOUT)?;
    cascade_engine::db::enable_wal(&connection)?;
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
