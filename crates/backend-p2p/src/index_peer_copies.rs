//! Peer copies: which peers answered a holdings request with every block of a
//! file, and at which version. A record counts only while the file's local
//! version is the one recorded, so an edit makes every peer prove its copy
//! again.

use anyhow::Result;
use rusqlite::{OptionalExtension, params};

use super::FolderIndex;

impl FolderIndex {
    /// Record that `peer_device_id` holds every block of `path` at `version`
    /// (the version vector in the form
    /// [`HolderBlocks::version`](cascade_engine::holdings::HolderBlocks::version)
    /// carries).
    ///
    /// # Errors
    ///
    /// The index cannot be written.
    pub fn record_peer_copy(&self, peer_device_id: &str, path: &str, version: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO peer_copies (peer_device_id, path, version) VALUES (?1, ?2, ?3)
                 ON CONFLICT(peer_device_id, path) DO UPDATE SET version = excluded.version",
                params![peer_device_id, path, version],
            )?;
            Ok(())
        })
    }

    /// Forget `peer_device_id`'s copy of `path`: it answered without every
    /// block of the version recorded.
    ///
    /// # Errors
    ///
    /// The index cannot be written.
    pub fn forget_peer_copy(&self, peer_device_id: &str, path: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM peer_copies WHERE peer_device_id = ?1 AND path = ?2",
                params![peer_device_id, path],
            )?;
            Ok(())
        })
    }

    /// The version at which `peer_device_id` last confirmed a complete copy
    /// of `path`, if it has.
    ///
    /// # Errors
    ///
    /// The index cannot be read.
    pub fn peer_copy(&self, peer_device_id: &str, path: &str) -> Result<Option<String>> {
        self.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT version FROM peer_copies WHERE peer_device_id = ?1 AND path = ?2",
                    params![peer_device_id, path],
                    |row| row.get(0),
                )
                .optional()?)
        })
    }
}
