//! The peers whose data access is closed by default.

use super::StateDb;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::Connection;
use std::sync::MutexGuard;

impl StateDb {
    pub(super) fn restricted_conn(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))
    }

    /// Restrict `peer_device`: from the next frame on it reads and writes only what a live data grant or token gives it. Returns `false` when it already was.
    pub fn restrict_peer(&self, peer_device: &str, at: DateTime<Utc>) -> Result<bool> {
        let added = self.restricted_conn()?.execute(
            "INSERT INTO restricted_peers (peer_device, restricted_at) VALUES (?1, ?2)
             ON CONFLICT(peer_device) DO NOTHING",
            (peer_device, at.timestamp()),
        )?;
        Ok(added > 0)
    }

    /// Give `peer_device` the default for a trusted peer again. Returns `false` when it was not restricted.
    ///
    /// # Errors
    ///
    /// When the peer is linked to a group, which it has access through only while restricted, or the database fails.
    pub fn unrestrict_peer(&self, peer_device: &str) -> Result<bool> {
        let mut conn = self.restricted_conn()?;
        let tx = conn.transaction()?;
        let linked: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM peer_links WHERE peer_device = ?1)",
            [peer_device],
            |row| row.get(0),
        )?;
        anyhow::ensure!(
            !linked,
            "{peer_device} is linked to a group: unlink it first"
        );
        let removed = tx.execute(
            "DELETE FROM restricted_peers WHERE peer_device = ?1",
            [peer_device],
        )?;
        tx.commit()?;
        Ok(removed > 0)
    }

    /// Whether `peer_device` is restricted.
    pub fn is_peer_restricted(&self, peer_device: &str) -> Result<bool> {
        Ok(self.restricted_conn()?.query_row(
            "SELECT EXISTS (SELECT 1 FROM restricted_peers WHERE peer_device = ?1)",
            [peer_device],
            |row| row.get(0),
        )?)
    }

    /// Every restricted peer, by device id.
    pub fn list_restricted_peers(&self) -> Result<Vec<String>> {
        let conn = self.restricted_conn()?;
        let mut stmt =
            conn.prepare("SELECT peer_device FROM restricted_peers ORDER BY peer_device")?;
        let peers = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(peers)
    }
}
