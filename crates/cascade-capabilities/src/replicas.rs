//! Replicas: ordinary directories kept in sync, both ways, with a folder of the shared tree.
//!
//! These capabilities edit the `[[replica]]` entries of the node's configuration and read the status a running daemon writes; the daemon runs the replicas. They name directories of the machine the node runs on, so they are never offered to a network caller.

use crate::{
    Declaration, Flags, act_query,
    grants::{input, out, refused},
    node::Node,
    operation,
    schema::{Failure, Nothing},
};
use cascade_config::Conflicts;
use cascade_node_config::replicas::{add, remove, state_dir};
use cascade_replica::{config::ReplicaConfig, runner::read_status};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::PathBuf, sync::Arc};

/// What a file changed on both sides does.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConflictPolicy {
    #[default]
    Fork,
    Reject,
}

impl From<ConflictPolicy> for Conflicts {
    fn from(policy: ConflictPolicy) -> Self {
        match policy {
            ConflictPolicy::Fork => Self::Fork,
            ConflictPolicy::Reject => Self::Reject,
        }
    }
}

impl From<Conflicts> for ConflictPolicy {
    fn from(conflicts: Conflicts) -> Self {
        match conflicts {
            Conflicts::Fork => Self::Fork,
            Conflicts::Reject => Self::Reject,
        }
    }
}

/// A directory to keep in sync.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplicaAdd {
    /// The directory to keep in sync. It must exist.
    pub path: PathBuf,
    /// The shared folder, as a path in the mounted tree (`<backend mount>/<folder>`).
    #[schemars(length(min = 1))]
    pub folder: String,
    /// The replica's name. It is the directory's name when left out.
    #[serde(default)]
    pub name: Option<String>,
    /// Exclusion presets by name. Every preset applies when none is named, and `secrets` applies whether named or not.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// What a file changed on both sides does: `fork` keeps the shared version at the path and the local one beside it as a conflict copy, `reject` changes neither side and reports the conflict.
    #[serde(default)]
    pub conflicts: ConflictPolicy,
    /// Seconds between listings of the shared folder.
    #[serde(default)]
    pub poll_secs: Option<u64>,
}

/// A configured replica.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Replica {
    pub name: String,
    pub path: String,
    pub folder: String,
    pub exclude: Vec<String>,
    pub conflicts: ConflictPolicy,
    pub poll_secs: Option<u64>,
}

impl From<&ReplicaConfig> for Replica {
    fn from(entry: &ReplicaConfig) -> Self {
        Self {
            name: entry.name.clone(),
            path: entry.path.display().to_string(),
            folder: entry.folder.clone(),
            exclude: entry.exclude.clone(),
            conflicts: entry.conflicts().into(),
            poll_secs: entry.poll_secs,
        }
    }
}

/// The replicas the node is configured with.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReplicaList {
    pub replicas: Vec<Replica>,
}

/// A replica to stop keeping in sync.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplicaRemove {
    /// The replica's name.
    #[schemars(length(min = 1))]
    pub name: String,
}

/// What removing a replica did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReplicaRemoved {
    /// The replica that was removed.
    pub name: String,
}

/// Which replicas to report on.
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplicaFilter {
    /// Only this replica.
    #[serde(default)]
    pub name: Option<String>,
}

/// What a running daemon last reported for a replica.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReplicaProgress {
    /// Files synced on both sides.
    pub tracked: u64,
    /// Paths the last pass left for a later one.
    pub pending: u64,
    /// Conflict copies in the directory as of the last full pass.
    pub conflicts: u64,
    /// Conflicts held unresolved under `reject` by the last pass.
    pub held: u64,
    /// Directory entries the exclusions left out.
    pub excluded: u64,
    /// Names left out because another name holds their case- and normalisation-folded form.
    pub collisions: u64,
    /// Symbolic links in the directory; none is followed or replicated.
    pub symlinks: u64,
    /// The last error, from the last pass that had one.
    pub last_error: Option<String>,
}

/// One replica and what its daemon last reported.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReplicaState {
    pub name: String,
    pub path: String,
    /// What the daemon last reported, or nothing when it has not yet (it may not be running).
    pub progress: Option<ReplicaProgress>,
}

/// The state of the configured replicas.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReplicaStatus {
    pub replicas: Vec<ReplicaState>,
}

fn invalid(error: &anyhow::Error) -> Failure {
    refused("invalid_input", format!("{error:#}"))
}

async fn replica_add(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ReplicaAdd {
        path,
        folder,
        name,
        exclude,
        conflicts,
        poll_secs,
    } = input(value)?;
    tokio::task::spawn_blocking(move || {
        let entry = add(
            node.config_dir(),
            &path,
            &folder,
            name,
            (!exclude.is_empty()).then_some(exclude),
            conflicts.into(),
            poll_secs,
        )
        .map_err(|error| invalid(&error))?;
        out(&Replica::from(&entry))
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

async fn replica_remove(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ReplicaRemove { name } = input(value)?;
    tokio::task::spawn_blocking(move || {
        remove(node.config_dir(), &name).map_err(|error| invalid(&error))?;
        out(&ReplicaRemoved { name })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

async fn replica_list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || {
        let config =
            cascade_node_config::read(node.config_dir()).map_err(|e| Failure::store(&e))?;
        out(&ReplicaList {
            replicas: config.replicas.iter().map(Replica::from).collect(),
        })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

async fn replica_status(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ReplicaFilter { name } = input(value)?;
    tokio::task::spawn_blocking(move || {
        let config =
            cascade_node_config::read(node.config_dir()).map_err(|e| Failure::store(&e))?;
        let replicas: Vec<_> = config
            .replicas
            .iter()
            .filter(|entry| name.as_ref().is_none_or(|name| *name == entry.name))
            .map(|entry| ReplicaState {
                name: entry.name.clone(),
                path: entry.path.display().to_string(),
                progress: read_status(
                    &state_dir(node.config_dir(), &entry.name).join("status.json"),
                )
                .ok()
                .map(|status| ReplicaProgress {
                    tracked: status.tracked,
                    pending: status.pending,
                    conflicts: status.conflicts,
                    held: status.held,
                    excluded: status.excluded,
                    collisions: status.collisions,
                    symlinks: status.symlinks,
                    last_error: status.last_error,
                }),
            })
            .collect();
        if let Some(name) = name
            && replicas.is_empty()
        {
            return Err(refused("not_found", format!("no replica named {name}")));
        }
        out(&ReplicaStatus { replicas })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The replica capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        operation::<ReplicaAdd, Replica, _, _>(
            node,
            &Declaration {
                name: "replica.add",
                title: "Keep a directory in sync with a shared folder",
                description: "Add a replica: an ordinary directory kept in sync, both ways, with a folder of the shared tree. It takes effect at the next start of the daemon.",
                needed: "backend:manage",
            },
            // Adding the same directory again is refused, so a retry cannot add a second.
            Flags {
                destructive: false,
                idempotent: false,
                confirm: false,
            },
            replica_add,
        ),
        operation::<ReplicaRemove, ReplicaRemoved, _, _>(
            node,
            &Declaration {
                name: "replica.remove",
                title: "Stop keeping a directory in sync",
                description: "Remove a replica's entry and its state. The directory and the shared folder are left as they are.",
                needed: "backend:manage",
            },
            Flags {
                destructive: true,
                idempotent: false,
                confirm: true,
            },
            replica_remove,
        ),
        act_query::<Nothing, ReplicaList, _, _>(
            node,
            &Declaration {
                name: "replica.list",
                title: "List replicas",
                description: "The directories this node keeps in sync with a shared folder, and how each is configured.",
                needed: "status:read",
            },
            replica_list,
        ),
        act_query::<ReplicaFilter, ReplicaStatus, _, _>(
            node,
            &Declaration {
                name: "replica.status",
                title: "Replica status",
                description: "What the running daemon last reported for each replica, or for one. A replica the daemon has not reported on shows no progress.",
                needed: "status:read",
            },
            replica_status,
        ),
    ]
}

/// `replica.add` as text for a terminal.
#[must_use]
pub fn added_text(result: &Value) -> String {
    let text = |name: &str| result[name].as_str().unwrap_or_default();
    format!(
        "Added replica {}: {} <-> {}\nIt starts with the next `cascade start`.",
        text("name"),
        text("path"),
        text("folder")
    )
}

/// `replica.remove` as text for a terminal.
#[must_use]
pub fn removed_text(result: &Value) -> String {
    format!(
        "Removed replica {}; the directory and the shared folder are unchanged.",
        result["name"].as_str().unwrap_or_default()
    )
}

/// `replica.list` as text for a terminal.
#[must_use]
pub fn list_text(result: &Value) -> String {
    let replicas = result["replicas"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if replicas.is_empty() {
        return "No replicas configured.".to_owned();
    }
    replicas
        .iter()
        .map(|replica| {
            let text = |name: &str| replica[name].as_str().unwrap_or_default();
            let exclude = replica["exclude"]
                .as_array()
                .map(|names| {
                    names
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default();
            format!(
                "{}  {} <-> {}  exclude={}  conflicts={}",
                text("name"),
                text("path"),
                text("folder"),
                exclude,
                text("conflicts")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `replica.status` as text for a terminal.
#[must_use]
pub fn status_text(result: &Value) -> String {
    let replicas = result["replicas"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if replicas.is_empty() {
        return "No replicas configured.".to_owned();
    }
    replicas
        .iter()
        .map(|replica| {
            let head = format!(
                "{}  {}",
                replica["name"].as_str().unwrap_or_default(),
                replica["path"].as_str().unwrap_or_default()
            );
            let progress = &replica["progress"];
            if progress.is_null() {
                return format!("{head}\n  no status yet; is the daemon running?");
            }
            format!(
                "{head}\n  tracked:    {}\n  pending:    {}\n  conflicts:  {} conflict copies, {} held\n  excluded:   {}\n  collisions: {}\n  symlinks:   {} (never followed)\n  last error: {}",
                progress["tracked"],
                progress["pending"],
                progress["conflicts"],
                progress["held"],
                progress["excluded"],
                progress["collisions"],
                progress["symlinks"],
                progress["last_error"].as_str().unwrap_or("none"),
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
