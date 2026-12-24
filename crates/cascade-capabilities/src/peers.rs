//! The peers this node knows, and what each may do with each folder.
//!
//! A peer's data access is shown two ways: the data-verb grants it holds, and the folders pinned into explicit control. Both are directional, since a peer may read a folder without writing it.

use crate::{
    Declaration, act_query,
    node::Node,
    schema::{Failure, Nothing},
};
use cascade_engine::manage::{Capability, Scope};
use herald::Contract;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

/// What a peer may do with one folder.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FolderAccess {
    /// The folder's id.
    pub folder: String,
    /// Whether the peer may read it.
    pub data_read: bool,
    /// Whether the peer may write it.
    pub data_write: bool,
}

/// One known peer.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PeerView {
    /// The peer's device id.
    pub device_id: String,
    /// The name it goes by, when one is known.
    pub name: Option<String>,
    /// Whether it is connected now.
    pub online: bool,
    /// When it was last seen, when it has been.
    pub last_seen: Option<String>,
    /// The folders its data-verb grants reach.
    pub data_verb_grants: Vec<FolderAccess>,
    /// The folders pinned into explicit control for it.
    pub explicit_control: Vec<FolderAccess>,
    /// Whether its data access is closed by default, so that it has only what a live grant or data token gives.
    pub restricted: bool,
}

/// Every known peer.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PeerList {
    pub peers: Vec<PeerView>,
}

fn listed(node: &Node) -> Result<PeerList, Failure> {
    let Some(db) = node.db_if_present()? else {
        return Ok(PeerList { peers: vec![] });
    };
    let now = chrono::Utc::now();
    let store = |e: &anyhow::Error| Failure::store(e);
    let peers = db.list_peers().map_err(|e| store(&e))?;
    let data_grants = db.list_data_grants().map_err(|e| store(&e))?;
    let explicit = db.list_data_explicit_control().map_err(|e| store(&e))?;
    let restricted = db.list_restricted_peers().map_err(|e| store(&e))?;
    let views = peers
        .into_iter()
        .map(|peer| {
            // Per folder, whether an unexpired grant of this peer reads and whether one writes.
            let mut by_folder: BTreeMap<String, (bool, bool)> = BTreeMap::new();
            for record in &data_grants {
                let grant = &record.grant;
                if grant.grantee.as_str() != peer.device_id || grant.is_expired(now) {
                    continue;
                }
                if let Scope::Folder { path } = &grant.scope {
                    let entry = by_folder.entry(path.clone()).or_default();
                    match grant.capability {
                        Capability::DataRead => entry.0 = true,
                        Capability::DataWrite => entry.1 = true,
                        _ => {}
                    }
                }
            }
            PeerView {
                data_verb_grants: by_folder
                    .into_iter()
                    .map(|(folder, (data_read, data_write))| FolderAccess {
                        folder,
                        data_read,
                        data_write,
                    })
                    .collect(),
                explicit_control: explicit
                    .iter()
                    .filter(|row| row.peer_device == peer.device_id)
                    .map(|row| FolderAccess {
                        folder: row.folder_id.clone(),
                        data_read: row.data_read,
                        data_write: row.data_write,
                    })
                    .collect(),
                restricted: restricted.contains(&peer.device_id),
                device_id: peer.device_id,
                name: peer.name,
                online: peer.online,
                last_seen: peer
                    .last_seen
                    .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
            }
        })
        .collect();
    Ok(PeerList { peers: views })
}

async fn peer_list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || {
        serde_json::to_value(listed(&node)?).map_err(|error| Failure {
            code: "output".to_owned(),
            message: error.to_string(),
        })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The peer capability with its handler.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![act_query::<Nothing, PeerList, _, _>(
        node,
        &Declaration {
            name: "peer.list",
            title: "List known peers",
            description: "Every peer this node knows, whether it is online, and what each may read and write in each folder.",
            needed: "status:read",
        },
        peer_list,
    )]
}

/// `peer.list` as text for a terminal.
#[must_use]
pub fn peers_text(list: &Value) -> String {
    let peers = list["peers"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if peers.is_empty() {
        return "No known peers.".to_owned();
    }
    let lines = peers.iter().map(|peer| {
        let state = if peer["online"].as_bool().unwrap_or(false) {
            "online"
        } else {
            "offline"
        };
        let name = peer["name"].as_str().unwrap_or("unnamed");
        let folders = peer["data_verb_grants"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|access| {
                let verbs = match (
                    access["data_read"].as_bool().unwrap_or(false),
                    access["data_write"].as_bool().unwrap_or(false),
                ) {
                    (true, true) => "read, write",
                    (true, false) => "read",
                    (false, true) => "write",
                    (false, false) => "none",
                };
                format!(
                    "{} ({verbs})",
                    access["folder"].as_str().unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let folders = if folders.is_empty() {
            "no folders".to_owned()
        } else {
            folders
        };
        let restricted = if peer["restricted"] == Value::Bool(true) {
            ", restricted"
        } else {
            ""
        };
        format!(
            "  {} {name} [{state}{restricted}]: {folders}",
            peer["device_id"].as_str().unwrap_or_default()
        )
    });
    format!("Known peers:\n{}", lines.collect::<Vec<_>>().join("\n"))
}
