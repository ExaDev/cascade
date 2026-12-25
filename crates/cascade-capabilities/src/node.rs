//! The node's state as capabilities read it, and the handlers that answer from it.

use crate::{Declaration, query, schema};
use cascade_engine::engine::NativeEngine;
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_engine::{
    db::{AuditEntry, StateDb},
    manage::{DeviceId, Grant, PeerMembership as _},
};
use cascade_membership::Membership;
use herald::{Cancellation, Contract, Handler, Outcome, PortFuture, Request};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// Whether the pid read from the pid file at a path is the running daemon's. The platform's answer is the embedding process's to give.
pub type Liveness = fn(&Path, u32) -> bool;

/// A node's local state: where its database and pid file are, and how to tell whether the daemon is alive.
#[derive(Debug, Clone)]
pub struct Node {
    config_dir: PathBuf,
    db_path: PathBuf,
    pid_path: PathBuf,
    alive: Liveness,
    owner: Option<OwnerIdentity>,
    engine: Option<EngineSource>,
    served: Arc<crate::served::ServedByCaller>,
    membership: Arc<Membership>,
    store: cascade_peer_store::Service,
}

/// How a node learns its own identity: the device id that is the principal issuing what its owner confers, and the key that signs the tokens it issues. It is read from the node's identity files by whoever composes the node, since reading them needs the peer-to-peer backend's configuration.
#[derive(Clone)]
pub struct OwnerIdentity(Arc<dyn Fn() -> Result<DeviceIdentity, String> + Send + Sync>);

impl OwnerIdentity {
    /// Reads the identity with `read`, which fails with the reason the node has none.
    pub fn new(read: impl Fn() -> Result<DeviceIdentity, String> + Send + Sync + 'static) -> Self {
        Self(Arc::new(read))
    }
}

impl std::fmt::Debug for OwnerIdentity {
    // The identity holds a private key, so nothing of it is printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OwnerIdentity")
    }
}

/// How a node reaches its running engine, which holds the mounted backends the folder, file and daemon capabilities act on. The daemon hands over the engine it runs; the command line builds one from the node's configuration when a command needs it. It is read from where the node is composed, since building one needs the configuration and the backend crates.
#[derive(Clone)]
pub struct EngineSource {
    open: Arc<dyn Fn() -> Result<Arc<NativeEngine>, String> + Send + Sync>,
    opened: Arc<std::sync::Mutex<Option<Arc<NativeEngine>>>>,
    /// Whether the engine is one a daemon is running, whose workers and mounts are live, and not one opened to read the node's files.
    live: bool,
}

impl EngineSource {
    /// Obtains the engine with `open`, which fails with the reason there is none. The engine is opened on first use and kept, since opening one reads the configuration and builds every backend; a failure is not kept, so the next call tries again.
    pub fn new(
        open: impl Fn() -> Result<Arc<NativeEngine>, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            open: Arc::new(open),
            opened: Arc::default(),
            live: false,
        }
    }

    /// The engine, opened if this is the first call that needs it.
    fn get(&self) -> Result<Arc<NativeEngine>, String> {
        let mut opened = self
            .opened
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(engine) = opened.as_ref() {
            return Ok(Arc::clone(engine));
        }
        let engine = (self.open)()?;
        *opened = Some(Arc::clone(&engine));
        Ok(engine)
    }

    /// The engine a daemon is running.
    #[must_use]
    pub fn running(engine: Arc<NativeEngine>) -> Self {
        Self {
            live: true,
            ..Self::new(move || Ok(Arc::clone(&engine)))
        }
    }
}

impl std::fmt::Debug for EngineSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EngineSource")
    }
}

/// A registered backend. Its configuration is left out, since it can hold credentials.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Backend {
    /// The backend's id.
    pub id: String,
    /// The kind of backend, such as `gdrive` or `s3`.
    pub backend_type: String,
    /// The name it is shown under.
    pub display_name: String,
    /// Where it is mounted, when it is.
    pub mount_path: Option<String>,
    /// How far its change feed has been read, when it has been.
    pub cursor: Option<String>,
    /// The folder id a peer names this backend by, for a peer-to-peer backend.
    pub folder_id: Option<String>,
}

/// The node's registered backends.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BackendList {
    pub backends: Vec<Backend>,
}

/// Whether the daemon is running, and what it serves.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NodeStatus {
    /// The daemon is running.
    pub running: bool,
    /// Its process id, when it is running.
    pub pid: Option<u32>,
    /// The registered backends, when it is running.
    pub backends: Vec<Backend>,
}

/// A path a node keeps downloaded.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Pin {
    /// The path or glob that is pinned.
    pub path_glob: String,
    /// Whether everything beneath it is pinned too.
    pub recursive: bool,
}

/// Every pinned path.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PinList {
    pub pins: Vec<Pin>,
}

impl Node {
    /// A node whose files are in `config_dir`: its state database `state.db`, the pid its daemon writes in `cascade.pid`, and its configuration.
    #[must_use]
    pub fn new(config_dir: PathBuf, alive: Liveness) -> Self {
        let membership = Arc::new(Membership::new(&config_dir));
        Self {
            db_path: config_dir.join("state.db"),
            pid_path: config_dir.join("cascade.pid"),
            store: cascade_peer_store::Service::new(
                &config_dir.join("store"),
                Arc::new(crate::store::Admitted(membership.clone())),
            ),
            membership,
            config_dir,
            alive,
            owner: None,
            engine: None,
            served: Arc::default(),
        }
    }

    /// The same node, recording what it serves and what callers write in `served`, which a surface that reads and writes files by another route shares so that one caller's read is the base of that caller's later write by either.
    #[must_use]
    pub fn with_served(mut self, served: Arc<crate::served::ServedByCaller>) -> Self {
        self.served = served;
        self
    }

    /// Which peers are members of the groups they are linked to. The daemon gives it to its engine, so that sync and capabilities go by the same answer.
    #[must_use]
    pub fn membership(&self) -> Arc<Membership> {
        Arc::clone(&self.membership)
    }

    /// What the node stores for its peers and publishes, in `store` beside the state database.
    pub(crate) const fn store(&self) -> &cascade_peer_store::Service {
        &self.store
    }

    /// Whether the node was ever started or changed, so that it has a state database.
    pub(crate) fn has_state(&self) -> bool {
        self.db_path.exists()
    }

    /// Whether `peer` may use what it was granted: it is linked to no group, or is a member of the one it is linked to. A failure to tell is a refusal.
    pub(crate) async fn admits(&self, peer: &DeviceId) -> bool {
        // A node that was never started has linked nobody, and asking must not create its database.
        !self.has_state() || self.membership.admits(peer).await.unwrap_or(false)
    }

    /// The versions each caller was last served or wrote.
    pub(crate) fn served(&self) -> &crate::served::ServedByCaller {
        &self.served
    }

    /// The same node, able to reach its engine.
    #[must_use]
    pub fn with_engine(mut self, engine: EngineSource) -> Self {
        self.engine = Some(engine);
        self
    }

    /// The node's engine, for what acts on the mounted backends.
    pub(crate) fn engine(&self) -> Result<Arc<NativeEngine>, schema::Failure> {
        let Some(engine) = &self.engine else {
            return Err(schema::Failure {
                code: "unavailable".to_owned(),
                message: "this node was not given an engine to act on".to_owned(),
            });
        };
        engine.get().map_err(|message| schema::Failure {
            code: "unavailable".to_owned(),
            message,
        })
    }

    /// The engine a daemon is running, for what acts on its workers and live mounts. A node whose engine was only opened to read its files has no daemon to act on.
    pub(crate) fn live_engine(&self) -> Result<Arc<NativeEngine>, schema::Failure> {
        match &self.engine {
            Some(source) if source.live => self.engine(),
            _ => Err(schema::Failure {
                code: "unavailable".to_owned(),
                message: "no daemon is running on this node".to_owned(),
            }),
        }
    }

    /// The directory holding the node's configuration, state database and replica state.
    pub(crate) fn config_dir(&self) -> &std::path::Path {
        &self.config_dir
    }

    /// The same node, able to say which device it is and to sign for it.
    #[must_use]
    pub fn with_owner(mut self, owner: OwnerIdentity) -> Self {
        self.owner = Some(owner);
        self
    }

    /// The node's own identity, whose key signs the tokens it issues.
    pub(crate) fn owner_identity(&self) -> Result<DeviceIdentity, schema::Failure> {
        let Some(owner) = &self.owner else {
            return Err(schema::Failure {
                code: "no_identity".to_owned(),
                message: "this node was not given its device identity".to_owned(),
            });
        };
        (owner.0)().map_err(|message| schema::Failure {
            code: "no_identity".to_owned(),
            message,
        })
    }

    /// The node's own device id, which stamps the grants its owner confers.
    pub(crate) fn owner_device(&self) -> Result<DeviceId, schema::Failure> {
        self.owner_identity()
            .map(|identity| DeviceId::new(identity.device_id))
    }

    /// Every grant on the node, or none when the node has never been started.
    pub(crate) fn grants(&self) -> Result<Vec<Grant>, schema::Failure> {
        let Some(db) = self.db()? else {
            return Ok(vec![]);
        };
        db.list_grants()
            .map(|records| records.into_iter().map(|record| record.grant).collect())
            .map_err(|e| schema::Failure::store(&e))
    }

    /// Appends a row to the management audit log, creating the database if the node has none yet, since a record must be made before an effect whether or not anything else has run.
    pub(crate) fn append_audit(&self, entry: &AuditEntry) -> Result<(), schema::Failure> {
        StateDb::open(&self.db_path)
            .and_then(|db| db.append_audit(entry))
            .map(|_| ())
            .map_err(|e| schema::Failure::store(&e))
    }

    /// The database, creating it when the node has none yet: a change has to be recorded somewhere.
    pub(crate) fn open_db(&self) -> Result<StateDb, schema::Failure> {
        StateDb::open(&self.db_path).map_err(|e| schema::Failure::store(&e))
    }

    /// The database, or `None` when the node has never been started, so a read never creates one.
    pub(crate) fn db_if_present(&self) -> Result<Option<StateDb>, schema::Failure> {
        self.db()
    }

    /// The database, or `None` when the node has never been started, so a read never creates one.
    fn db(&self) -> Result<Option<StateDb>, schema::Failure> {
        if !self.db_path.exists() {
            return Ok(None);
        }
        StateDb::open(&self.db_path)
            .map(Some)
            .map_err(|e| schema::Failure::store(&e))
    }

    fn backends(&self) -> Result<BackendList, schema::Failure> {
        let Some(db) = self.db()? else {
            return Ok(BackendList { backends: vec![] });
        };
        let records = db.list_backends().map_err(|e| schema::Failure::store(&e))?;
        let backends = records
            .into_iter()
            .map(|record| {
                let cursor = db
                    .get_cursor(&record.id)
                    .map_err(|e| schema::Failure::store(&e))?
                    .map(|cursor| cursor.0);
                let folder_id = (record.backend_type == "p2p").then(|| record.id.clone());
                Ok(Backend {
                    folder_id,
                    id: record.id,
                    backend_type: record.backend_type,
                    display_name: record.display_name,
                    mount_path: record.mount_path,
                    cursor,
                })
            })
            .collect::<Result<_, schema::Failure>>()?;
        Ok(BackendList { backends })
    }

    fn status(&self) -> Result<NodeStatus, schema::Failure> {
        let not_running = NodeStatus {
            running: false,
            pid: None,
            backends: vec![],
        };
        // No pid file means the daemon never started or cleaned up after itself.
        let Ok(raw) = std::fs::read_to_string(&self.pid_path) else {
            return Ok(not_running);
        };
        let Ok(pid) = raw.trim().parse::<u32>() else {
            return Err(schema::Failure {
                code: "pid_file".to_owned(),
                message: format!("{} does not hold a process id", self.pid_path.display()),
            });
        };
        if !(self.alive)(&self.pid_path, pid) {
            return Ok(not_running);
        }
        Ok(NodeStatus {
            running: true,
            pid: Some(pid),
            backends: self.backends()?.backends,
        })
    }

    fn pins(&self) -> Result<PinList, schema::Failure> {
        let Some(db) = self.db()? else {
            return Ok(PinList { pins: vec![] });
        };
        let rules = db
            .list_pin_rules()
            .map_err(|e| schema::Failure::store(&e))?;
        Ok(PinList {
            pins: rules
                .into_iter()
                .map(|rule| Pin {
                    path_glob: rule.path_glob,
                    recursive: rule.recursive,
                })
                .collect(),
        })
    }
}

/// Answers a read by running `read` against the node on a blocking thread, since the state database is synchronous.
struct Read {
    node: Arc<Node>,
    read: fn(&Node, &Value) -> Result<Value, schema::Failure>,
}

impl Handler for Read {
    fn invoke<'a>(&'a self, request: &'a Request, _: Cancellation) -> PortFuture<'a, Outcome> {
        let (node, read, input) = (Arc::clone(&self.node), self.read, request.input.clone());
        Box::pin(async move {
            match tokio::task::spawn_blocking(move || read(&node, &input)).await {
                Ok(Ok(value)) => Outcome::Success(value),
                Ok(Err(failure)) => Outcome::Error(to_value(&failure)),
                // A read that panicked or was stopped did not finish, and a read has no effect to have been lost.
                Err(error) => Outcome::Error(to_value(&schema::Failure {
                    code: "interrupted".to_owned(),
                    message: error.to_string(),
                })),
            }
        })
    }
}

/// A value as JSON. The types serialised here are plain structs of strings, numbers and lists, which serialise.
fn to_value(value: &impl Serialize) -> Value {
    serde_json::to_value(value).unwrap_or_default()
}

/// Every capability the node itself answers, as its contract and handler.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn Handler>)> {
    let read = |declaration: &Declaration,
                contract: fn(&Declaration) -> Contract,
                read: fn(&Node, &Value) -> Result<Value, schema::Failure>| {
        let handler: Arc<dyn Handler> = Arc::new(Read {
            node: Arc::clone(node),
            read,
        });
        (contract(declaration), handler)
    };
    vec![
        read(
            &Declaration {
                name: "node.status",
                title: "Node status",
                description: "Whether the Cascade daemon is running, and the backends it serves.",
                needed: "status:read",
            },
            query::<schema::Nothing, NodeStatus>,
            |node, _| node.status().map(|status| to_value(&status)),
        ),
        read(
            &Declaration {
                name: "backend.list",
                title: "List backends",
                description: "The backends registered on this node. Their configuration, which can hold credentials, is not shown.",
                needed: "status:read",
            },
            query::<schema::Nothing, BackendList>,
            |node, _| node.backends().map(|list| to_value(&list)),
        ),
        read(
            &Declaration {
                name: "adopt.plan",
                title: "Plan an adoption",
                description: "What adopting a directory would index, without reading content or writing anything: the files and bytes, what the exclusions leave out, and the largest files.",
                needed: "status:read",
            },
            query::<crate::adopt::PlanInput, crate::adopt::Plan>,
            |_, input| crate::adopt::plan(input).map(|plan| to_value(&plan)),
        ),
        read(
            &Declaration {
                name: "pin.list",
                title: "List pinned paths",
                description: "The paths this node keeps downloaded.",
                needed: "status:read",
            },
            query::<schema::Nothing, PinList>,
            |node, _| node.pins().map(|list| to_value(&list)),
        ),
    ]
}

fn backend_lines(backends: &Value, indent: &str) -> Vec<String> {
    backends
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|backend| {
            let text = |name: &str| backend[name].as_str().unwrap_or_default().to_owned();
            let mut lines = vec![format!(
                "{indent}{} ({}) - {}",
                text("display_name"),
                text("backend_type"),
                text("id")
            )];
            if let Some(cursor) = backend["cursor"].as_str() {
                lines.push(format!("{indent}  cursor: {cursor}"));
            }
            if let Some(mount) = backend["mount_path"].as_str() {
                lines.push(format!("{indent}  Mount: {mount}"));
            }
            lines
        })
        .collect()
}

/// `node.status` as text for a terminal.
#[must_use]
pub fn status_text(status: &Value) -> String {
    if status["running"] != Value::Bool(true) {
        return "Cascade is not running.".to_owned();
    }
    let mut lines = vec![
        "Cascade Status".to_owned(),
        "  Running: true".to_owned(),
        format!("  PID: {}", status["pid"]),
    ];
    let backends = backend_lines(&status["backends"], "    ");
    if backends.is_empty() {
        lines.push("  No backends registered.".to_owned());
    } else {
        lines.push("  Backends:".to_owned());
        lines.extend(backends);
    }
    lines.join("\n")
}

/// `backend.list` as text for a terminal.
#[must_use]
pub fn backends_text(list: &Value) -> String {
    let lines = backend_lines(&list["backends"], "  ");
    if lines.is_empty() {
        "No backends configured.".to_owned()
    } else {
        format!("Configured backends:\n{}", lines.join("\n"))
    }
}

/// `pin.list` as text for a terminal.
#[must_use]
pub fn pins_text(list: &Value) -> String {
    let pins = list["pins"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if pins.is_empty() {
        return "No pinned paths.".to_owned();
    }
    let lines = pins.iter().map(|pin| {
        let scope = if pin["recursive"] == Value::Bool(true) {
            "recursive"
        } else {
            "exact"
        };
        format!(
            "  {} ({scope})",
            pin["path_glob"].as_str().unwrap_or_default()
        )
    });
    format!("Pinned paths:\n{}", lines.collect::<Vec<_>>().join("\n"))
}
