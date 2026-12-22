//! Who holds authority on this node: the grants, the tokens issued, the shares between peers and the log of what was done with them.
//!
//! These are reads. A token's signature is never shown, since it is the credential, and every one needs `status:read`.

use crate::{
    Declaration, act_query,
    node::Node,
    schema::{Failure, Nothing},
};
use cascade_engine::manage::Scope;
use herald::Contract;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

fn label(scope: &Scope) -> String {
    match scope {
        Scope::Node => "*".to_owned(),
        Scope::Folder { path } => path.clone(),
    }
}

fn rfc3339(time: chrono::DateTime<chrono::Utc>) -> String {
    time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// One grant held on this node.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct GrantView {
    /// The row id a revoke names.
    pub id: i64,
    /// The capability conferred, as its wire name.
    pub capability: String,
    /// The device it is conferred on.
    pub grantee: String,
    /// The scope it applies to: a folder path, or `*` for the whole node.
    pub scope: String,
    /// The device that issued it.
    pub granted_by: String,
    /// When it expires, if it does.
    pub expires: Option<String>,
}

/// Every grant on this node.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct GrantList {
    pub grants: Vec<GrantView>,
}

/// One row of the management audit log.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AuditView {
    pub id: i64,
    /// When it was recorded.
    pub timestamp: String,
    /// The device that acted.
    pub actor: String,
    /// The capability exercised, as its wire name.
    pub capability: String,
    /// The scope it was exercised over.
    pub scope: String,
    /// What was done: the name of the capability, never its input.
    pub command: String,
    /// `allowed`, `denied` or what became of it.
    pub outcome: String,
}

/// The management audit log, oldest first.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AuditLog {
    pub entries: Vec<AuditView>,
}

/// One token issued by this node.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TokenView {
    /// The handle a revoke names.
    pub token_id: String,
    pub capability: String,
    /// The device that may present it.
    pub bearer: String,
    pub scope: String,
    pub expires: String,
    /// It was revoked, so it no longer authorises anything.
    pub revoked: bool,
}

/// Every token this node issued.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TokenList {
    pub tokens: Vec<TokenView>,
}

fn out(value: &impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| Failure {
        code: "output".to_owned(),
        message: error.to_string(),
    })
}

async fn grant_list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || {
        let Some(db) = node.db_if_present()? else {
            return out(&GrantList { grants: vec![] });
        };
        let grants = db
            .list_grants()
            .map_err(|e| Failure::store(&e))?
            .into_iter()
            .map(|record| GrantView {
                id: record.id,
                capability: record.grant.capability.as_wire().to_owned(),
                grantee: record.grant.grantee.to_string(),
                scope: label(&record.grant.scope),
                granted_by: record.grant.granted_by.to_string(),
                expires: record.grant.expires.map(rfc3339),
            })
            .collect();
        out(&GrantList { grants })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

async fn audit_list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || {
        let Some(db) = node.db_if_present()? else {
            return out(&AuditLog { entries: vec![] });
        };
        let entries = db
            .list_audit()
            .map_err(|e| Failure::store(&e))?
            .into_iter()
            .map(|record| AuditView {
                id: record.id,
                timestamp: rfc3339(record.entry.timestamp),
                actor: record.entry.actor_device.to_string(),
                capability: record.entry.capability.as_wire().to_owned(),
                scope: label(&record.entry.scope),
                command: record.entry.command,
                outcome: record.entry.outcome,
            })
            .collect();
        out(&AuditLog { entries })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

async fn token_list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || {
        let Some(db) = node.db_if_present()? else {
            return out(&TokenList { tokens: vec![] });
        };
        let revoked = db.revoked_token_ids().map_err(|e| Failure::store(&e))?;
        let tokens = db
            .list_tokens()
            .map_err(|e| Failure::store(&e))?
            .into_iter()
            .map(|record| {
                let claims = record.token.claims;
                TokenView {
                    revoked: revoked.contains(&claims.token_id),
                    token_id: claims.token_id,
                    capability: claims.capability.as_wire().to_owned(),
                    bearer: claims.bearer.to_string(),
                    scope: label(&claims.scope),
                    expires: rfc3339(claims.expires),
                }
            })
            .collect();
        out(&TokenList { tokens })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The authority reads with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        act_query::<Nothing, GrantList, _, _>(
            node,
            &Declaration {
                name: "grant.list",
                title: "List grants",
                description: "The capability grants held on this node: who may do what, over which scope, until when.",
                needed: "status:read",
            },
            grant_list,
        ),
        act_query::<Nothing, AuditLog, _, _>(
            node,
            &Declaration {
                name: "audit.list",
                title: "Management audit log",
                description: "Every refusal and every change made through the management plane, oldest first. A row names the capability and never its input.",
                needed: "status:read",
            },
            audit_list,
        ),
        act_query::<Nothing, TokenList, _, _>(
            node,
            &Declaration {
                name: "token.list",
                title: "List issued tokens",
                description: "The capability tokens this node issued, and whether each was revoked. A token's signature is never shown.",
                needed: "status:read",
            },
            token_list,
        ),
    ]
}

/// `grant.list` as text for a terminal.
#[must_use]
pub fn grants_text(list: &Value) -> String {
    let grants = list["grants"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if grants.is_empty() {
        return "No grants.".to_owned();
    }
    let text = |grant: &Value, name: &str| grant[name].as_str().unwrap_or_default().to_owned();
    let lines = grants.iter().map(|grant| {
        format!(
            "  [{}] {} -> {} over {} (granted by {}, expires {})",
            grant["id"],
            text(grant, "capability"),
            text(grant, "grantee"),
            text(grant, "scope"),
            text(grant, "granted_by"),
            grant["expires"].as_str().unwrap_or("never"),
        )
    });
    format!("Grants:\n{}", lines.collect::<Vec<_>>().join("\n"))
}

/// `audit.list` as text for a terminal.
#[must_use]
pub fn audit_text(log: &Value) -> String {
    let entries = log["entries"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if entries.is_empty() {
        return "No audit entries.".to_owned();
    }
    let text = |entry: &Value, name: &str| entry[name].as_str().unwrap_or_default().to_owned();
    let lines = entries.iter().map(|entry| {
        format!(
            "  [{}] {} {} {} over {} -> {} ({})",
            entry["id"],
            text(entry, "timestamp"),
            text(entry, "actor"),
            text(entry, "capability"),
            text(entry, "scope"),
            text(entry, "outcome"),
            text(entry, "command"),
        )
    });
    format!(
        "Management audit log:\n{}",
        lines.collect::<Vec<_>>().join("\n")
    )
}

/// `token.list` as text for a terminal.
#[must_use]
pub fn tokens_text(list: &Value) -> String {
    let tokens = list["tokens"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if tokens.is_empty() {
        return "No tokens issued.".to_owned();
    }
    let text = |token: &Value, name: &str| token[name].as_str().unwrap_or_default().to_owned();
    let lines = tokens.iter().map(|token| {
        let revoked = if token["revoked"] == Value::Bool(true) {
            " [revoked]"
        } else {
            ""
        };
        format!(
            "  {} {} -> {} over {} (expires {}){revoked}",
            text(token, "token_id"),
            text(token, "capability"),
            text(token, "bearer"),
            text(token, "scope"),
            text(token, "expires"),
        )
    });
    format!("Issued tokens:\n{}", lines.collect::<Vec<_>>().join("\n"))
}
