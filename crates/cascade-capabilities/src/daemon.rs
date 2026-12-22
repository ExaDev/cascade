//! Acting on the running daemon: stopping and restarting its workers, and adding or removing a mounted backend while it runs.
//!
//! These act on the engine a daemon runs, so they are offered only where one is serving, never on the local command line, where there is no daemon to reach. `daemon.stop` and `daemon.restart` need `lifecycle:control`, which no node-wide grant satisfies, so the caller names the folder scope its grant is over in `scope`.

use crate::{
    Declaration, Flags,
    grants::{input, out, refused},
    node::Node,
    operation,
    schema::Failure,
};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// The scope a lifecycle command is authorised over.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Lifecycle {
    /// A folder scope the caller holds `lifecycle:control` over. A node-wide scope never satisfies it.
    #[schemars(length(min = 1))]
    pub scope: String,
}

/// What a lifecycle command did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Lifecycled {
    /// What the daemon reports having done.
    pub summary: String,
}

/// A backend to mount.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BackendAdd {
    /// The name the backend is registered under.
    #[schemars(length(min = 1))]
    pub name: String,
    /// The kind of backend, such as `gdrive`, `s3` or `local`.
    #[schemars(length(min = 1))]
    pub backend_type: String,
    /// Where it is mounted in the tree.
    #[schemars(length(min = 1))]
    pub mount_path: String,
    /// The backend's configuration as TOML. It can hold credentials, so it is never kept in an operation record.
    pub config_toml: String,
}

/// A backend to unmount.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BackendRemove {
    /// The name the backend is registered under.
    #[schemars(length(min = 1))]
    pub name: String,
    /// Where it is mounted in the tree.
    #[schemars(length(min = 1))]
    pub mount_path: String,
}

/// What a backend change did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BackendChanged {
    pub name: String,
    pub mount_path: String,
    /// What the daemon reports having done.
    pub summary: String,
}

fn failed(error: &anyhow::Error) -> Failure {
    refused("store", format!("{error:#}"))
}

async fn daemon_stop(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Lifecycle { .. } = input(value)?;
    let engine = node.live_engine()?;
    out(&Lifecycled {
        summary: engine.stop(),
    })
}

async fn daemon_restart(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Lifecycle { .. } = input(value)?;
    let engine = node.live_engine()?;
    // The handle owns the fresh cache-manager task. The daemon keeps the engine alive past this call, so the task is left to run for the daemon's lifetime, as the one `start` spawned does.
    let _worker = engine.restart().map_err(|error| failed(&error))?;
    out(&Lifecycled {
        summary: "the cache-manager worker was restarted; the sync runner is owned by the daemon process and is restarted with it".to_owned(),
    })
}

async fn backend_add(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let BackendAdd {
        name,
        backend_type,
        mount_path,
        config_toml,
    } = input(value)?;
    let engine = node.live_engine()?;
    let summary = engine
        .backend_add(&name, &backend_type, &mount_path, &config_toml)
        .await
        .map_err(|error| failed(&error))?;
    out(&BackendChanged {
        name,
        mount_path,
        summary,
    })
}

async fn backend_remove(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let BackendRemove { name, mount_path } = input(value)?;
    let engine = node.live_engine()?;
    let summary = engine
        .backend_remove(&name, &mount_path)
        .await
        .map_err(|error| failed(&error))?;
    out(&BackendChanged {
        name,
        mount_path,
        summary,
    })
}

/// The capabilities that act on the running daemon, with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let stop = Flags {
        destructive: true,
        idempotent: true,
        confirm: true,
    };
    let (mut daemon_stop_contract, daemon_stop_handler) = operation::<Lifecycle, Lifecycled, _, _>(
        node,
        &Declaration {
            name: "daemon.stop",
            title: "Stop the daemon's workers",
            description: "Signal the daemon's cache eviction and backend sync to stop. It asks for confirmation first.",
            needed: "lifecycle:control",
        },
        stop,
        daemon_stop,
    );
    daemon_stop_contract.resource = Some("/scope".to_owned());
    let (mut restart_contract, restart_handler) = operation::<Lifecycle, Lifecycled, _, _>(
        node,
        &Declaration {
            name: "daemon.restart",
            title: "Restart the daemon's cache manager",
            description: "Restart the daemon's cache-manager worker. It asks for confirmation first.",
            needed: "lifecycle:control",
        },
        Flags {
            idempotent: false,
            ..stop
        },
        daemon_restart,
    );
    restart_contract.resource = Some("/scope".to_owned());
    let (mut add_contract, add_handler) = operation::<BackendAdd, BackendChanged, _, _>(
        node,
        &Declaration {
            name: "backend.add",
            title: "Mount a backend",
            description: "Register a backend and mount it into the running daemon's tree. Its configuration can hold credentials and is never kept in an operation record.",
            needed: "backend:manage",
        },
        Flags {
            destructive: false,
            idempotent: false,
            confirm: false,
        },
        backend_add,
    );
    add_contract.resource = Some("/mount_path".to_owned());
    add_contract.secrets.input = vec!["/config_toml".to_owned()];
    let (mut remove_contract, remove_handler) = operation::<BackendRemove, BackendChanged, _, _>(
        node,
        &Declaration {
            name: "backend.remove",
            title: "Unmount a backend",
            description: "Unmount a backend from the running daemon's tree and deregister it. It asks for confirmation first.",
            needed: "backend:manage",
        },
        stop,
        backend_remove,
    );
    remove_contract.resource = Some("/mount_path".to_owned());
    vec![
        (daemon_stop_contract, daemon_stop_handler),
        (restart_contract, restart_handler),
        (add_contract, add_handler),
        (remove_contract, remove_handler),
    ]
}

/// `daemon.stop` and `daemon.restart` as text for a terminal.
#[must_use]
pub fn lifecycled_text(result: &Value) -> String {
    format!("{}\n", result["summary"].as_str().unwrap_or_default())
}

/// `backend.add` and `backend.remove` as text for a terminal.
#[must_use]
pub fn backend_changed_text(result: &Value) -> String {
    format!("{}\n", result["summary"].as_str().unwrap_or_default())
}
