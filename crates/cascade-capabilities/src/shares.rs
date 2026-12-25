//! Directional data sharing: what a peer may read from and write to one peer-to-peer folder.
//!
//! A share is a pair of data-verb grants over the folder, so the same bounds, storage and audit apply as for `grant.add`: a caller shares only what it holds itself, over no wider a scope and for no longer than its own authority lasts.

use crate::{
    Acting, Declaration, Flags, act_query,
    grants::{Conferred, confer, label, out, parse_time, refused},
    node::Node,
    operation, operation_as,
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
    /// Whether the peer is restricted, so that it has no access where it holds no live grant. A peer that is not returns to full sharing of the folder once no data grant for it is left.
    pub restricted: bool,
}

/// A peer to restrict, or to stop restricting.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Restriction {
    /// The device id of the peer. The node need not have met it, so a peer can be restricted before it is trusted.
    #[schemars(length(min = 1))]
    pub peer: String,
}

/// How a peer stands after it was restricted or no longer is.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Restricted {
    pub peer: String,
    /// Whether it is restricted now.
    pub restricted: bool,
    /// Whether that is a change.
    pub changed: bool,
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
    /// The device ids of the restricted peers, which have no access beyond these shares and the data tokens they present.
    pub restricted_peers: Vec<String>,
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
        .find(|id| cascade_engine::p2p::folder_id::name_of_folder_id(id) == Some(name))
        .cloned()
        .ok_or_else(|| {
            let names: Vec<&str> = known
                .iter()
                .filter_map(|id| cascade_engine::p2p::folder_id::name_of_folder_id(id))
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
    let restricted = db
        .is_peer_restricted(&peer)
        .map_err(|e| Failure::store(&e))?;
    out(&SharesRevoked {
        revoked,
        restricted,
    })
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
            return out(&ShareList {
                shares: vec![],
                restricted_peers: vec![],
            });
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
                    folder: cascade_engine::p2p::folder_id::name_of_folder_id(&scope)
                        .map(str::to_owned),
                    scope,
                    posture: posture.label().to_owned(),
                })
            })
            .collect();
        out(&ShareList {
            shares,
            restricted_peers: db.list_restricted_peers().map_err(|e| Failure::store(&e))?,
        })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// Restricts the peer, or stops restricting it. Neither names a folder, because the default covers every folder at once, so only the node's own authority reaches this: `grant:admin` is never satisfied over the whole node by a grant.
fn set_restricted(node: &Node, value: Value, restrict: bool) -> Result<Value, Failure> {
    let Restriction { peer } = crate::grants::input(value)?;
    if peer.trim().is_empty() {
        return Err(refused(
            "invalid_input",
            "a restriction needs a peer".to_owned(),
        ));
    }
    let db = node.open_db()?;
    if !restrict
        && db
            .peer_link(&peer)
            .map_err(|e| Failure::store(&e))?
            .is_some()
    {
        return Err(refused(
            "linked",
            format!("{peer} is linked to a group: `membership.unlink` it first"),
        ));
    }
    let changed = if restrict {
        db.restrict_peer(&peer, Utc::now())
    } else {
        db.unrestrict_peer(&peer)
    }
    .map_err(|e| Failure::store(&e))?;
    out(&Restricted {
        peer,
        restricted: restrict,
        changed,
    })
}

async fn share_restrict(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || set_restricted(&node, value, true))
        .await
        .map_err(|e| Failure::store(&e))?
}

async fn share_unrestrict(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || set_restricted(&node, value, false))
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
                description: "Withdraw what a peer was shared over a peer-to-peer folder, in one direction or all. A peer left with no data grant over the folder returns to full sharing of it, the default for a trusted peer, unless it is restricted (`share.restrict`): then it has no access.",
                needed: "grant:admin",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            share_revoke,
        ),
        operation::<Restriction, Restricted, _, _>(
            node,
            &Declaration {
                name: "share.restrict",
                title: "Restrict a peer to its shares",
                description: "Close a peer's data access by default: from the next frame on it reads and writes only the folders it holds a live share or data token for, and nothing once the last one is withdrawn or lapses. Restrict a guest before trusting its device, so that no folder is open to it in between.",
                needed: "grant:admin",
            },
            Flags::IDEMPOTENT,
            share_restrict,
        ),
        operation::<Restriction, Restricted, _, _>(
            node,
            &Declaration {
                name: "share.unrestrict",
                title: "Stop restricting a peer",
                description: "Give a peer the default for a trusted peer again: full sharing of every folder it holds no share of and has never presented a data token for.",
                needed: "grant:admin",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            share_unrestrict,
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
        Some(count) if result["restricted"] == Value::Bool(true) => format!(
            "Revoked {count} grant(s). The peer is restricted, so it has no access without another live grant."
        ),
        Some(count) => format!(
            "Revoked {count} grant(s). The peer returns to the trusted-peer default (full sharing) once no data grant over the folder is left."
        ),
    }
}

/// `share.restrict` and `share.unrestrict` as text for a terminal.
#[must_use]
pub fn restricted_text(result: &Value) -> String {
    let peer = result["peer"].as_str().unwrap_or_default();
    if result["restricted"] == Value::Bool(true) {
        format!("{peer} is restricted: it reads and writes only what it is shared.")
    } else {
        format!("{peer} is not restricted: it has the trusted-peer default (full sharing).")
    }
}

/// `share.list` as text for a terminal.
#[must_use]
pub fn list_text(result: &Value) -> String {
    let shares = result["shares"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let restricted: Vec<&str> = result["restricted_peers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let restricted = if restricted.is_empty() {
        String::new()
    } else {
        format!(
            "\nRestricted peers (no access beyond their shares):\n  {}",
            restricted.join("\n  ")
        )
    };
    if shares.is_empty() {
        return format!("No directional sharing configured.{restricted}");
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
        "Directional data shares:\n{}{restricted}",
        lines.collect::<Vec<_>>().join("\n")
    )
}
