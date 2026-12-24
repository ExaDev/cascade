//! What the caller itself may do: the answer a client asks once, to decide what to offer.
//!
//! It is a hint for a user interface, derived from the grants the caller holds and the token it presented. It decides nothing: every capability checks the caller again when it is called.

use crate::{
    Acting, Declaration, act_query,
    grants::out,
    node::Node,
    query_as,
    schema::{Failure, Nothing},
};
use cascade_engine::manage::{Capability, Grant, Scope};
use herald::Contract;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

/// How the caller came to be here.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Who {
    /// `local` for the operator of this host, `owner` for the owner logged in, `device` for any other verified device.
    pub class: String,
    /// The device acting, `local` for the operator of this host.
    pub device: String,
}

/// The authority the caller's token confers.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Presented {
    /// The capability it confers, as its wire name.
    pub capability: String,
    /// The scope it applies to: a folder path, or `*` for the whole node.
    pub scope: String,
    /// The device that issued it.
    pub issuer: String,
    /// When it stops working, if it does.
    pub expires: Option<String>,
}

/// What the caller may do.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Abilities {
    /// The wire names of the management capabilities it holds over some scope, such as `pin:write`.
    pub capabilities: Vec<String>,
    /// The folders it may read, `*` for every one.
    pub data_read: Vec<String>,
    /// The folders it may write, `*` for every one.
    pub data_write: Vec<String>,
}

/// The caller, the token it presented and what it may do.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct SessionView {
    pub session: Who,
    /// The authority of the token it presented, when it presented one.
    pub token: Option<Presented>,
    pub abilities: Abilities,
}

fn label(scope: &Scope) -> String {
    match scope {
        Scope::Node => "*".to_owned(),
        Scope::Folder { path } => path.clone(),
    }
}

fn presented(grant: &Grant) -> Presented {
    Presented {
        capability: wire(grant.capability),
        scope: label(&grant.scope),
        issuer: grant.granted_by.as_str().to_owned(),
        expires: grant
            .expires
            .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
    }
}

/// The management capabilities a session may hold, every one `data:*` aside.
const MANAGEMENT: [Capability; 8] = [
    Capability::StatusRead,
    Capability::PinWrite,
    Capability::CacheManage,
    Capability::ConfigPush,
    Capability::PolicySet,
    Capability::BackendManage,
    Capability::LifecycleControl,
    Capability::GrantAdmin,
];

fn wire(capability: Capability) -> String {
    serde_json::to_value(capability)
        .ok()
        .and_then(|name| name.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// What a caller holding `grants` may do, as of now.
fn abilities(grants: &[Grant], whole_node: bool) -> Abilities {
    let now = chrono::Utc::now();
    let held = |needed: Capability| {
        whole_node
            || grants.iter().any(|grant| {
                grant.capability == needed
                    && !grant.is_expired(now)
                    // A dangerous capability is never held by a wildcard, as `authorises` has it.
                    && !(needed.is_dangerous() && grant.scope.is_node_wide())
            })
    };
    let folders = |needed: Capability| {
        if whole_node {
            return vec!["*".to_owned()];
        }
        let mut folders: Vec<String> = grants
            .iter()
            .filter(|grant| grant.capability == needed && !grant.is_expired(now))
            .map(|grant| label(&grant.scope))
            .collect();
        folders.sort_unstable();
        folders.dedup();
        folders
    };
    Abilities {
        capabilities: MANAGEMENT
            .into_iter()
            .filter(|capability| held(*capability))
            .map(wire)
            .collect(),
        data_read: folders(Capability::DataRead),
        data_write: folders(Capability::DataWrite),
    }
}

async fn session_describe(node: Arc<Node>, _: Value, acting: Acting) -> Result<Value, Failure> {
    tokio::task::spawn_blocking(move || {
        let view = match &acting.caller {
            None => SessionView {
                session: Who {
                    class: "local".to_owned(),
                    device: "local".to_owned(),
                },
                token: None,
                abilities: abilities(&[], true),
            },
            Some(caller) => {
                let mut grants: Vec<Grant> = node
                    .grants()?
                    .into_iter()
                    .filter(|grant| grant.grantee == caller.device)
                    .collect();
                grants.extend(caller.token.clone());
                SessionView {
                    session: Who {
                        class: if caller.owner { "owner" } else { "device" }.to_owned(),
                        device: caller.device.as_str().to_owned(),
                    },
                    token: caller.token.as_ref().map(presented),
                    abilities: abilities(&grants, caller.owner),
                }
            }
        };
        out(&view)
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The session capability with its handler.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        query_as::<Nothing, SessionView, _, _>(
            node,
            &Declaration {
                name: "session.describe",
                title: "Describe the calling session",
                description: "Who is calling, the token it presented, and what it may do, as a hint for what to offer. It decides nothing: each capability checks the caller again.",
                needed: "status:read",
            },
            session_describe,
        ),
        act_query::<Nothing, NodeIdentity, _, _>(
            node,
            &Declaration {
                name: "node.identity",
                title: "Show this node's identity",
                description: "The device id peers know this node by, and the certificate it is derived from. It needs a P2P backend, and the identity is created the first time anything uses it.",
                needed: "status:read",
            },
            node_identity,
        ),
    ]
}

/// The device this node is.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NodeIdentity {
    /// The id peers know this node by in its first peer-to-peer folder. Each folder has its own.
    pub device_id: String,
    /// The TLS certificate in PEM that the device id is derived from. It is public: give it to a node whose owner links this one to a group (`membership.link`).
    pub certificate: String,
}

async fn node_identity(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    let identity = node.owner_identity()?;
    out(&NodeIdentity {
        device_id: identity.device_id,
        certificate: identity.cert_pem,
    })
}

/// `node.identity` as text for a terminal: the device id alone, so it can be piped.
#[must_use]
pub fn identity_text(result: &Value) -> String {
    result["device_id"].as_str().unwrap_or_default().to_owned()
}
