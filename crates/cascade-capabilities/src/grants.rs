//! Conferring and withdrawing authority: the grants a node gives to other devices.
//!
//! Conferring is bounded by the authority of whoever confers. The node's own operator and a logged-in owner confer anything the grant shapes allow. Any other caller confers only what its own grants and token already give it, over no wider a scope and for no longer than they last, so a delegate can never outlive or exceed the authority that backed it.

use crate::{Acting, Declaration, Flags, node::Node, operation_as, schema::Failure};
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope, authorises, delegation_bound};
use chrono::{DateTime, Utc};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// The scope that means the whole node.
const WILDCARD: &str = "*";

/// Grants to confer.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GrantAdd {
    /// The device to confer authority on.
    #[schemars(length(min = 1))]
    pub grantee: String,
    /// The capabilities to confer, as their wire names such as `status:read`. One grant is made for each.
    #[schemars(length(min = 1))]
    pub capabilities: Vec<String>,
    /// The scope: a folder path, or `*` for the whole node. Dangerous capabilities and the data verbs are never conferred node-wide.
    pub scope: String,
    /// When the grants lapse, as an RFC 3339 timestamp. They never lapse when this is left out, unless the conferrer's own authority does.
    #[serde(default)]
    pub expires: Option<String>,
}

/// A grant that was conferred.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Conferred {
    /// The row id a revoke names.
    pub id: i64,
    pub capability: String,
    pub grantee: String,
    pub scope: String,
    /// When it lapses, if it does.
    pub expires: Option<String>,
}

/// The grants a conferral made.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ConferredGrants {
    pub grants: Vec<Conferred>,
}

/// A grant to withdraw.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GrantRevoke {
    /// The row id `grant.list` shows.
    pub id: i64,
}

/// What withdrawing a grant did.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct Revoked {
    /// The grant was there and is gone.
    pub revoked: bool,
}

pub(crate) fn refused(code: &str, message: String) -> Failure {
    Failure {
        code: code.to_owned(),
        message,
    }
}

pub(crate) fn input<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Failure> {
    serde_json::from_value(value).map_err(|error| refused("invalid_input", error.to_string()))
}

pub(crate) fn out(value: &impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| refused("output", error.to_string()))
}

pub(crate) fn scope_of(raw: &str) -> Scope {
    if raw == WILDCARD {
        Scope::Node
    } else {
        Scope::folder(raw)
    }
}

pub(crate) fn label(scope: &Scope) -> String {
    match scope {
        Scope::Node => WILDCARD.to_owned(),
        Scope::Folder { path } => path.clone(),
    }
}

/// The grants a caller's authority rests on: the node's grants for it, and the grant its token carries.
pub(crate) fn backing(node: &Node, acting: &Acting) -> Result<Vec<Grant>, Failure> {
    let mut grants = node.grants()?;
    grants.extend(
        acting
            .caller
            .as_ref()
            .and_then(|caller| caller.token.clone()),
    );
    Ok(grants)
}

/// Reads capability names, failing on the first that is not one.
pub(crate) fn parse_capabilities(names: &[String]) -> Result<Vec<Capability>, Failure> {
    names
        .iter()
        .map(|name| {
            Capability::from_wire(name.trim())
                .ok_or_else(|| refused("invalid_input", format!("`{name}` is not a capability")))
        })
        .collect()
}

/// Reads an RFC 3339 timestamp.
pub(crate) fn parse_time(raw: &str) -> Result<DateTime<Utc>, Failure> {
    DateTime::parse_from_rfc3339(raw)
        .map(|time| time.with_timezone(&Utc))
        .map_err(|error| refused("invalid_input", format!("`{raw}` is not RFC 3339: {error}")))
}

/// Who a conferral is made as, and how long each capability may last: the node's own device when the node itself confers, otherwise the caller, whose authority bounds both what it may confer and for how long.
pub(crate) struct Conferral {
    pub(crate) issuer: DeviceId,
    pub(crate) expiries: Vec<Option<DateTime<Utc>>>,
}

/// Settles whether `acting` may confer `capabilities` over `scope`, and until when. Refuses before anything is written.
pub(crate) fn conferral(
    node: &Arc<Node>,
    acting: &Acting,
    capabilities: &[Capability],
    scope: &Scope,
    requested: Option<DateTime<Utc>>,
) -> Result<Conferral, Failure> {
    for capability in capabilities {
        if *capability == Capability::StoreUse {
            return Err(refused(
                "invalid_input",
                "`store:use` is not granted: offer the peer space with `store.offer`".to_owned(),
            ));
        }
        // A dangerous capability is never satisfied by a node-wide grant, and the data verbs key on a folder id there is no node-wide form of, so such a grant could never authorise what it names. Refusing all of them first keeps the call all or nothing.
        if scope.is_node_wide() && (capability.is_dangerous() || capability.is_data_verb()) {
            return Err(refused(
                "invalid_input",
                format!(
                    "`{}` cannot be granted over the whole node: name a folder",
                    capability.as_wire()
                ),
            ));
        }
    }
    if acting.is_node() {
        return Ok(Conferral {
            issuer: node.owner_device()?,
            expiries: vec![requested; capabilities.len()],
        });
    }
    let caller = acting
        .caller
        .as_ref()
        .map(|caller| caller.device.clone())
        .ok_or_else(|| refused("denied", "there is no caller".to_owned()))?;
    let grants = backing(node, acting)?;
    let now = Utc::now();
    if !authorises(&grants, &caller, Capability::GrantAdmin, scope, now) {
        return Err(refused(
            "denied",
            format!(
                "the caller does not administer grants over {}",
                label(scope)
            ),
        ));
    }
    let mut expiries = Vec::with_capacity(capabilities.len());
    for capability in capabilities {
        let bound =
            delegation_bound(&grants, &caller, *capability, scope, now).ok_or_else(|| {
                refused(
                    "denied",
                    format!(
                        "the caller does not hold {} over {}, so it cannot confer it",
                        capability.as_wire(),
                        label(scope)
                    ),
                )
            })?;
        expiries.push(bound.clamp(requested));
    }
    Ok(Conferral {
        issuer: caller,
        expiries,
    })
}

/// Writes one grant for each capability, as the conferral allows.
pub(crate) fn confer(
    node: &Arc<Node>,
    acting: &Acting,
    grantee: &str,
    capabilities: &[Capability],
    scope: &Scope,
    requested: Option<DateTime<Utc>>,
) -> Result<Vec<Conferred>, Failure> {
    let Conferral { issuer, expiries } = conferral(node, acting, capabilities, scope, requested)?;
    let db = node.open_db()?;
    let mut made = Vec::with_capacity(capabilities.len());
    for (capability, expires) in capabilities.iter().zip(expiries) {
        let grant = Grant {
            grantee: DeviceId::new(grantee),
            capability: *capability,
            scope: scope.clone(),
            granted_by: issuer.clone(),
            expires,
        };
        let id = db.insert_grant(&grant).map_err(|e| Failure::store(&e))?;
        made.push(Conferred {
            id,
            capability: capability.as_wire().to_owned(),
            grantee: grantee.to_owned(),
            scope: label(scope),
            expires: expires.map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
        });
    }
    Ok(made)
}

fn conferred(node: &Arc<Node>, acting: &Acting, add: GrantAdd) -> Result<Value, Failure> {
    let GrantAdd {
        grantee,
        capabilities,
        scope,
        expires,
    } = add;
    if grantee.trim().is_empty() {
        return Err(refused(
            "invalid_input",
            "a grant needs a device to confer on".to_owned(),
        ));
    }
    let capabilities = parse_capabilities(&capabilities)?;
    let requested = expires.as_deref().map(parse_time).transpose()?;
    let grants = confer(
        node,
        acting,
        &grantee,
        &capabilities,
        &scope_of(&scope),
        requested,
    )?;
    out(&ConferredGrants { grants })
}

async fn grant_add(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let add = input::<GrantAdd>(value)?;
    tokio::task::spawn_blocking(move || conferred(&node, &acting, add))
        .await
        .map_err(|e| Failure::store(&e))?
}

fn withdrawn(node: &Arc<Node>, acting: &Acting, id: i64) -> Result<Value, Failure> {
    let db = node.open_db()?;
    if !acting.is_node() {
        // Withdrawing is bounded by the scope of the grant itself, not by where the caller asked: a folder administrator reaches only grants over that folder.
        let caller = acting
            .caller
            .as_ref()
            .map(|caller| caller.device.clone())
            .ok_or_else(|| refused("denied", "there is no caller".to_owned()))?;
        if let Some(scope) = db.grant_scope(id).map_err(|e| Failure::store(&e))? {
            let grants = backing(node, acting)?;
            if !authorises(&grants, &caller, Capability::GrantAdmin, &scope, Utc::now()) {
                return Err(refused(
                    "denied",
                    "the caller does not administer grants over that scope".to_owned(),
                ));
            }
        }
    }
    let revoked = db.revoke_grant(id).map_err(|e| Failure::store(&e))?;
    out(&Revoked { revoked })
}

async fn grant_revoke(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let GrantRevoke { id } = input(value)?;
    tokio::task::spawn_blocking(move || withdrawn(&node, &acting, id))
        .await
        .map_err(|e| Failure::store(&e))?
}

/// The grant capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let (mut add, add_handler) = operation_as::<GrantAdd, ConferredGrants, _, _>(
        node,
        &Declaration {
            name: "grant.add",
            title: "Confer authority on a device",
            description: "Give a device capabilities over a folder or the whole node, for a time or until revoked. A caller can confer only what it holds itself, over no wider a scope and for no longer than its own authority lasts.",
            needed: "grant:admin",
        },
        // Conferring twice adds a second row.
        Flags {
            destructive: false,
            idempotent: false,
            confirm: false,
        },
        grant_add,
    );
    // The scope the grants are conferred over is the resource the caller must be authorised for.
    add.resource = Some("/scope".to_owned());
    vec![
        (add, add_handler),
        operation_as::<GrantRevoke, Revoked, _, _>(
            node,
            &Declaration {
                name: "grant.revoke",
                title: "Withdraw a grant",
                description: "Withdraw a grant by the id `grant.list` shows. Tokens issued under it stop working at once.",
                needed: "grant:admin",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            grant_revoke,
        ),
    ]
}

/// `grant.add` as text for a terminal.
#[must_use]
pub fn conferred_text(result: &Value) -> String {
    let grants = result["grants"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    grants
        .iter()
        .map(|grant| {
            format!(
                "Granted {} to {} over {} (expires {}) [grant {}]",
                grant["capability"].as_str().unwrap_or_default(),
                grant["grantee"].as_str().unwrap_or_default(),
                grant["scope"].as_str().unwrap_or_default(),
                grant["expires"].as_str().unwrap_or("never"),
                grant["id"],
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `grant.revoke` as text for a terminal.
#[must_use]
pub fn revoked_text(result: &Value) -> String {
    if result["revoked"] == Value::Bool(true) {
        "Grant revoked.".to_owned()
    } else {
        "No such grant.".to_owned()
    }
}
