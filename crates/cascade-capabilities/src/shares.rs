//! Directional data sharing: what a peer may read from and write to one peer-to-peer folder.
//!
//! A share is a pair of data-verb grants over the folder, so the same bounds, storage and audit apply as for `grant.add`: a caller shares only what it holds itself, over no wider a scope and for no longer than its own authority lasts.

use crate::{
    Acting, Declaration, Flags, act_query,
    grants::{Conferred, confer, label, out, parse_time, refused},
    node::Node,
    operation_as,
    schema::Failure,
};
use cascade_engine::manage::{Capability, Scope, authorises};
use chrono::Utc;
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

/// Which way data may move between this node and the peer.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    ReadOnly,
    WriteOnly,
    ReadWrite,
}

impl Direction {
    const fn capabilities(self) -> &'static [Capability] {
        match self {
            Self::ReadOnly => &[Capability::DataRead],
            Self::WriteOnly => &[Capability::DataWrite],
            Self::ReadWrite => &[Capability::DataRead, Capability::DataWrite],
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WriteOnly => "write-only",
            Self::ReadWrite => "read-write",
        }
    }
}

/// A share to make.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareAdd {
    /// The device id of the peer to share with.
    #[schemars(length(min = 1))]
    pub peer: String,
    /// The name of a peer-to-peer folder this node has, as `backend.list` shows it.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// Which way data may move: `read-only` lets the peer read from the folder, `write-only` lets it push into the folder, `read-write` allows both.
    pub direction: Direction,
    /// When the share lapses, as an RFC 3339 timestamp. It never lapses when this is left out, unless the sharer's own authority does.
    #[serde(default)]
    pub expires: Option<String>,
}

/// A share that was made.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Shared {
    pub peer: String,
    pub folder: String,
    /// The id the folder goes by between peers.
    pub folder_id: String,
    pub direction: Direction,
    /// The grants it is made of.
    pub grants: Vec<Conferred>,
}

/// A share to withdraw.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareRevoke {
    /// The device id of the peer.
    #[schemars(length(min = 1))]
    pub peer: String,
    /// The name of the peer-to-peer folder.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// Withdraw only this direction. Every data grant the peer holds over the folder is withdrawn when this is left out.
    #[serde(default)]
    pub direction: Option<Direction>,
}

/// What withdrawing a share did.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct SharesRevoked {
    /// How many grants were withdrawn.
    pub revoked: usize,
}

/// Which shares to list.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareFilter {
    /// Show only shares that cover this peer-to-peer folder.
    #[serde(default)]
    pub folder: Option<String>,
}

/// What one peer may do over one scope.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Share {
    pub peer: String,
    pub scope: String,
    /// The folder's name as `share.revoke` takes it, present when the scope is one peer-to-peer folder and absent for the whole node.
    pub folder: Option<String>,
    /// `read-only`, `write-only` or `read-write`.
    pub posture: String,
}

/// The shares a node has.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ShareList {
    pub shares: Vec<Share>,
}

/// The id a peer-to-peer folder goes by between peers. Directional sharing applies to those folders only, and the data-plane gate compares against that id, so a scope written under the operator-facing name would restrict nothing.
fn folder_id(node: &Node, name: &str) -> Result<String, Failure> {
    let known: Vec<String> = match node.db_if_present()? {
        Some(db) => db
            .list_backends()
            .map_err(|e| Failure::store(&e))?
            .into_iter()
            .filter(|record| record.backend_type == "p2p")
            .map(|record| record.id)
            .collect(),
        None => vec![],
    };
    known
        .iter()
        .find(|id| cascade_p2p::folder_id::name_of_folder_id(id) == Some(name))
        .cloned()
        .ok_or_else(|| {
            let names: Vec<&str> = known
                .iter()
                .filter_map(|id| cascade_p2p::folder_id::name_of_folder_id(id))
                .collect();
            refused(
                "not_found",
                format!(
                    "no peer-to-peer folder named `{name}` is registered; directional sharing applies to those only. Registered: [{}]",
                    names.join(", ")
                ),
            )
        })
}

fn shared(node: &Arc<Node>, acting: &Acting, add: ShareAdd) -> Result<Value, Failure> {
    let ShareAdd {
        peer,
        folder,
        direction,
        expires,
    } = add;
    if peer.trim().is_empty() {
        return Err(refused(
            "invalid_input",
            "a share needs a peer to share with".to_owned(),
        ));
    }
    let folder_id = folder_id(node, &folder)?;
    let requested = expires.as_deref().map(parse_time).transpose()?;
    let grants = confer(
        node,
        acting,
        &peer,
        direction.capabilities(),
        &Scope::folder(folder_id.clone()),
        requested,
    )?;
    out(&Shared {
        peer,
        folder,
        folder_id,
        direction,
        grants,
    })
}

async fn share_add(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let add = crate::grants::input::<ShareAdd>(value)?;
    tokio::task::spawn_blocking(move || shared(&node, &acting, add))
        .await
        .map_err(|e| Failure::store(&e))?
}

fn withdrawn(node: &Arc<Node>, acting: &Acting, revoke: ShareRevoke) -> Result<Value, Failure> {
    let ShareRevoke {
        peer,
        folder,
        direction,
    } = revoke;
    let folder_id = folder_id(node, &folder)?;
    let folder_scope = Scope::folder(folder_id);
    let db = node.open_db()?;
    let matching: Vec<_> = db
        .list_data_grants()
        .map_err(|e| Failure::store(&e))?
        .into_iter()
        .filter(|record| {
            record.grant.grantee.as_str() == peer
                && record.grant.scope.covers(&folder_scope)
                && direction.is_none_or(|direction| {
                    direction.capabilities().contains(&record.grant.capability)
                })
        })
        .collect();
    if !acting.is_node() {
        // Withdrawing is bounded by the scope of each grant, not by where the caller asked, and nothing is withdrawn unless every one is within the caller's reach.
        let caller = acting
            .caller
            .as_ref()
            .map(|caller| caller.device.clone())
            .ok_or_else(|| refused("denied", "there is no caller".to_owned()))?;
        let grants = crate::grants::backing(node, acting)?;
        let now = Utc::now();
        for record in &matching {
            if !authorises(
                &grants,
                &caller,
                Capability::GrantAdmin,
                &record.grant.scope,
                now,
            ) {
                return Err(refused(
                    "denied",
                    format!(
                        "the caller does not administer grants over {}",
                        label(&record.grant.scope)
                    ),
                ));
            }
        }
    }
    let mut revoked = 0;
    for record in matching {
        if db.revoke_grant(record.id).map_err(|e| Failure::store(&e))? {
            revoked += 1;
        }
    }
    out(&SharesRevoked { revoked })
}

async fn share_revoke(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let revoke = crate::grants::input::<ShareRevoke>(value)?;
    tokio::task::spawn_blocking(move || withdrawn(&node, &acting, revoke))
        .await
        .map_err(|e| Failure::store(&e))?
}

async fn share_list(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ShareFilter { folder } = crate::grants::input(value)?;
    tokio::task::spawn_blocking(move || {
        let Some(db) = node.db_if_present()? else {
            return out(&ShareList { shares: vec![] });
        };
        let filter = folder
            .map(|name| folder_id(&node, &name).map(Scope::folder))
            .transpose()?;
        let mut postures: BTreeMap<(String, String), (bool, bool)> = BTreeMap::new();
        for record in db.list_data_grants().map_err(|e| Failure::store(&e))? {
            let grant = record.grant;
            if filter
                .as_ref()
                .is_some_and(|scope| !grant.scope.covers(scope))
            {
                continue;
            }
            let entry = postures
                .entry((grant.grantee.to_string(), label(&grant.scope)))
                .or_default();
            match grant.capability {
                Capability::DataRead => entry.0 = true,
                Capability::DataWrite => entry.1 = true,
                _ => {}
            }
        }
        let shares = postures
            .into_iter()
            .filter_map(|((peer, scope), (read, write))| {
                let posture = match (read, write) {
                    (true, true) => Direction::ReadWrite,
                    (true, false) => Direction::ReadOnly,
                    (false, true) => Direction::WriteOnly,
                    (false, false) => return None,
                };
                Some(Share {
                    peer,
                    folder: cascade_p2p::folder_id::name_of_folder_id(&scope).map(str::to_owned),
                    scope,
                    posture: posture.label().to_owned(),
                })
            })
            .collect();
        out(&ShareList { shares })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The share capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        operation_as::<ShareAdd, Shared, _, _>(
            node,
            &Declaration {
                name: "share.add",
                title: "Share a folder with a peer",
                description: "Let a peer read from, write into, or both read and write a peer-to-peer folder, for a time or until revoked. A caller can share only what it holds itself, over no wider a scope and for no longer than its own authority lasts.",
                needed: "grant:admin",
            },
            // Sharing twice adds a second pair of rows.
            Flags {
                destructive: false,
                idempotent: false,
                confirm: false,
            },
            share_add,
        ),
        operation_as::<ShareRevoke, SharesRevoked, _, _>(
            node,
            &Declaration {
                name: "share.revoke",
                title: "Withdraw a share",
                description: "Withdraw what a peer was shared over a peer-to-peer folder, in one direction or all. The peer returns to the default for a trusted peer, which is full sharing.",
                needed: "grant:admin",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            share_revoke,
        ),
        act_query::<ShareFilter, ShareList, _, _>(
            node,
            &Declaration {
                name: "share.list",
                title: "List shares",
                description: "What each peer may do with the folders this node shares with it: read only, write only or both.",
                needed: "status:read",
            },
            share_list,
        ),
    ]
}

/// `share.add` as text for a terminal.
#[must_use]
pub fn shared_text(result: &Value) -> String {
    let text = |name: &str| result[name].as_str().unwrap_or_default();
    format!(
        "Sharing posture for {} over {} (folder id {}): {}",
        text("peer"),
        text("folder"),
        text("folder_id"),
        text("direction"),
    )
}

/// `share.revoke` as text for a terminal.
#[must_use]
pub fn revoked_text(result: &Value) -> String {
    match result["revoked"].as_u64() {
        Some(0) | None => "No matching data-sharing grants found.".to_owned(),
        Some(count) => {
            format!(
                "Revoked {count} grant(s). The peer returns to the trusted-peer default (full sharing)."
            )
        }
    }
}

/// `share.list` as text for a terminal.
#[must_use]
pub fn list_text(result: &Value) -> String {
    let shares = result["shares"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if shares.is_empty() {
        return "No directional sharing configured.".to_owned();
    }
    let lines = shares.iter().map(|share| {
        format!(
            "  {} over {}: {}",
            share["peer"].as_str().unwrap_or_default(),
            share["scope"].as_str().unwrap_or_default(),
            share["posture"].as_str().unwrap_or_default(),
        )
    });
    format!(
        "Directional data shares:\n{}",
        lines.collect::<Vec<_>>().join("\n")
    )
}
