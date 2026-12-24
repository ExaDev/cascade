//! The peers linked to a wire-mesh group.

use super::StateDb;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{OptionalExtension as _, Row};

/// A peer's link to a group: it has what it was granted only while it is a member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerLink {
    /// The peer's device id.
    pub peer_device: String,
    /// The group's id, in lowercase hexadecimal.
    pub group_id: String,
    /// The wire-mesh id of the peer's key, in lowercase hexadecimal.
    pub key_id: String,
    /// The encoded wire-mesh device certificate that names whose device the peer is. Without one the peer's own key is the member's.
    pub device_certificate: Option<Vec<u8>>,
}

fn link_from(row: &Row<'_>) -> rusqlite::Result<PeerLink> {
    Ok(PeerLink {
        peer_device: row.get(0)?,
        group_id: row.get(1)?,
        key_id: row.get(2)?,
        device_certificate: row.get(3)?,
    })
}

impl StateDb {
    /// Link a peer to a group, replacing any link it had, and restrict it in the same step, so that at no moment the group does not vouch for it and the default is open.
    pub fn link_peer(&self, link: &PeerLink, at: DateTime<Utc>) -> Result<()> {
        let mut conn = self.restricted_conn()?;
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO restricted_peers (peer_device, restricted_at) VALUES (?1, ?2)
             ON CONFLICT(peer_device) DO NOTHING",
            (&link.peer_device, at.timestamp()),
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO peer_links
                 (peer_device, group_id, key_id, device_certificate)
             VALUES (?1, ?2, ?3, ?4)",
            (
                &link.peer_device,
                &link.group_id,
                &link.key_id,
                &link.device_certificate,
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// End a peer's link. The peer stays restricted. Returns `false` when it had none.
    pub fn unlink_peer(&self, peer_device: &str) -> Result<bool> {
        let removed = self.restricted_conn()?.execute(
            "DELETE FROM peer_links WHERE peer_device = ?1",
            [peer_device],
        )?;
        Ok(removed > 0)
    }

    /// The link of a peer, if it has one.
    pub fn peer_link(&self, peer_device: &str) -> Result<Option<PeerLink>> {
        Ok(self
            .restricted_conn()?
            .query_row(
                "SELECT peer_device, group_id, key_id, device_certificate
                 FROM peer_links WHERE peer_device = ?1",
                [peer_device],
                link_from,
            )
            .optional()?)
    }

    /// Every link, by the peer's device id.
    pub fn list_peer_links(&self) -> Result<Vec<PeerLink>> {
        let conn = self.restricted_conn()?;
        let mut stmt = conn.prepare(
            "SELECT peer_device, group_id, key_id, device_certificate
             FROM peer_links ORDER BY peer_device",
        )?;
        let links = stmt
            .query_map([], link_from)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(links)
    }
}
