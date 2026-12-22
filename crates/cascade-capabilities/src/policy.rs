//! Lifecycle policies: when the cache gives files back on its own.
//!
//! A policy names a path glob, a maximum age and a maximum file size, and a priority that decides between policies that both match. The cache manager reads them from the node's state database whenever it evicts.

use crate::{
    Declaration, Flags, act_query,
    node::Node,
    operation,
    schema::{Failure, Nothing},
};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// One lifecycle policy.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Policy {
    /// The row id a removal names.
    pub id: i64,
    /// The path glob the policy applies to.
    pub path_glob: String,
    /// The most seconds a file may sit in the cache before it is evicted.
    pub max_age_secs: Option<i64>,
    /// The largest file, in bytes, the cache keeps.
    pub max_file_size: Option<i64>,
    /// Which policy wins when two match: the higher.
    pub priority: i32,
}

/// Every lifecycle policy, highest priority first.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PolicyList {
    pub policies: Vec<Policy>,
}

/// A policy to set.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PolicySet {
    /// The path glob the policy applies to.
    #[schemars(length(min = 1))]
    pub path_glob: String,
    /// The most seconds a file may sit in the cache before it is evicted.
    #[serde(default)]
    #[schemars(range(min = 0))]
    pub max_age_secs: Option<i64>,
    /// The largest file, in bytes, the cache keeps.
    #[serde(default)]
    #[schemars(range(min = 0))]
    pub max_file_size: Option<i64>,
    /// Which policy wins when two match: the higher.
    #[serde(default)]
    pub priority: i32,
}

/// A policy to remove.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PolicyRemove {
    /// The row id `policy.list` shows.
    pub id: i64,
}

/// What removing a policy did.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct Removed {
    /// The policy was there and is gone.
    pub removed: bool,
}

fn input<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Failure> {
    serde_json::from_value(value).map_err(|error| Failure {
        code: "invalid_input".to_owned(),
        message: error.to_string(),
    })
}

fn out(value: &impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| Failure {
        code: "output".to_owned(),
        message: error.to_string(),
    })
}

fn listed(node: &Node) -> Result<PolicyList, Failure> {
    let Some(db) = node.db_if_present()? else {
        return Ok(PolicyList { policies: vec![] });
    };
    let policies = db
        .list_lifecycle_policies()
        .map_err(|e| Failure::store(&e))?
        .into_iter()
        .map(|record| Policy {
            id: record.id,
            path_glob: record.path_glob,
            max_age_secs: record.max_age,
            max_file_size: record.max_file_size,
            priority: record.priority,
        })
        .collect();
    Ok(PolicyList { policies })
}

async fn policy_list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || out(&listed(&node)?))
        .await
        .map_err(|e| Failure::store(&e))?
}

async fn policy_set(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PolicySet {
        path_glob,
        max_age_secs,
        max_file_size,
        priority,
    } = input(value)?;
    tokio::task::spawn_blocking(move || {
        let db = node.open_db()?;
        db.add_lifecycle_policy(&path_glob, max_age_secs, max_file_size, priority, None)
            .map_err(|e| Failure::store(&e))?;
        // The policy just written is the newest row for its glob.
        let policy = listed(&node)?
            .policies
            .into_iter()
            .filter(|policy| policy.path_glob == path_glob)
            .max_by_key(|policy| policy.id)
            .ok_or_else(|| Failure {
                code: "store".to_owned(),
                message: "the policy was set but could not be read back".to_owned(),
            })?;
        out(&policy)
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

async fn policy_remove(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PolicyRemove { id } = input(value)?;
    tokio::task::spawn_blocking(move || {
        let removed = node
            .open_db()?
            .remove_lifecycle_policy(id)
            .map_err(|e| Failure::store(&e))?;
        out(&Removed { removed })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The policy capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        act_query::<Nothing, PolicyList, _, _>(
            node,
            &Declaration {
                name: "policy.list",
                title: "List lifecycle policies",
                description: "The policies that decide when the cache gives files back on its own, highest priority first.",
                needed: "status:read",
            },
            policy_list,
        ),
        operation::<PolicySet, Policy, _, _>(
            node,
            &Declaration {
                name: "policy.set",
                title: "Set a lifecycle policy",
                description: "Add a policy for a path glob: the longest a file may sit in the cache and the largest file it keeps. It takes effect the next time the cache evicts.",
                needed: "policy:set",
            },
            // Setting the same policy twice adds a second row, so it is not idempotent.
            Flags {
                destructive: false,
                idempotent: false,
                confirm: false,
            },
            policy_set,
        ),
        operation::<PolicyRemove, Removed, _, _>(
            node,
            &Declaration {
                name: "policy.remove",
                title: "Remove a lifecycle policy",
                description: "Remove a lifecycle policy by the id `policy.list` shows.",
                needed: "policy:set",
            },
            Flags::IDEMPOTENT,
            policy_remove,
        ),
    ]
}

/// `policy.list` as text for a terminal.
#[must_use]
pub fn policies_text(list: &Value) -> String {
    let policies = list["policies"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if policies.is_empty() {
        return "No lifecycle policies.".to_owned();
    }
    let lines = policies.iter().map(|policy| {
        let limit = |name: &str, unit: &str| {
            policy[name]
                .as_i64()
                .map_or_else(|| "-".to_owned(), |value| format!("{value}{unit}"))
        };
        format!(
            "  [{}] {} (max age {}, max size {}, priority {})",
            policy["id"],
            policy["path_glob"].as_str().unwrap_or_default(),
            limit("max_age_secs", "s"),
            limit("max_file_size", " bytes"),
            policy["priority"],
        )
    });
    format!(
        "Lifecycle policies:\n{}",
        lines.collect::<Vec<_>>().join("\n")
    )
}

/// `policy.set` as text for a terminal.
#[must_use]
pub fn set_text(policy: &Value) -> String {
    format!(
        "Policy set for {} [policy {}]",
        policy["path_glob"].as_str().unwrap_or_default(),
        policy["id"]
    )
}

/// `policy.remove` as text for a terminal.
#[must_use]
pub fn removed_text(result: &Value) -> String {
    if result["removed"] == Value::Bool(true) {
        "Policy removed.".to_owned()
    } else {
        "No such policy.".to_owned()
    }
}
