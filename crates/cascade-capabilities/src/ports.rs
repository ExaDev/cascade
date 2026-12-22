//! The product-side ports Herald asks of Cascade: who may do what, whether consent was given, what time it is and what to record.
//!
//! Authority is decided by Cascade's own `authorises` over the grants on the node, never by Herald. A request carries one of two kinds of caller:
//!
//! - **The local owner**, the process's own user, who owns the node. A stdio MCP server and the command line run as [`LOCAL_OWNER`], which no network caller can claim, because a network authenticator names the caller with a [`Caller`] in the request's context and that always takes precedence over the identity string.
//! - **A device**, named by a [`Caller`] that an authenticator attached after verifying it (a mutual-TLS device id, a capability token). Its grants are the node's grants for that device, plus the grant its token carries.
//!
//! Every refusal and every effect that is not a plain local read is written to the management audit log before it happens.

use crate::node::Node;
use cascade_engine::{
    db::AuditEntry,
    manage::{Capability, DeviceId, Grant, Scope, authorises},
};
use chrono::Utc;
use herald::{
    AuditError, Auditor, Authorizer, Clock, Confirmer, Contract, Decision, DispatchError, Kind,
    Observer, Outcome, PortFuture, Request, Resource,
};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

/// The identity of the local operator.
pub const LOCAL_OWNER: &str = "local-owner";

/// A caller an authenticator has verified. It rides in a request's [`herald::Context`], where only an authenticator can put it.
#[derive(Clone, Debug)]
pub struct Caller {
    /// The verified device.
    pub device: DeviceId,
    /// The grant a verified capability token carries, if the caller presented one.
    pub token: Option<Grant>,
    /// The caller is the node's owner, logged in: a session this node issued to someone who proved control of it. Only an authenticator that has checked the owner-session registry sets this. The owner has the authority of the node itself, as the local operator does, so grants do not limit it.
    pub owner: bool,
}

/// Cascade's ports over a node.
#[derive(Debug, Clone)]
pub struct Ports {
    node: Arc<Node>,
}

/// What a request needs and where, as the node's authorisation knows them.
struct Need {
    capability: Capability,
    target: Target,
}

enum Target {
    /// The whole node, for a capability that is not about a path.
    Node,
    /// A folder path.
    Folder(String),
    /// Whatever the caller holds a grant for, for listing.
    Anything,
    /// The contract names a resource and the input did not give one.
    Unresolved,
}

impl Ports {
    /// Ports for the node whose state `node` describes.
    #[must_use]
    pub const fn new(node: Arc<Node>) -> Self {
        Self { node }
    }

    fn need(request: &Request, contract: &Contract) -> Option<Need> {
        let capability = contract
            .required_capabilities
            .first()
            .and_then(|name| Capability::from_wire(name))?;
        let target = match &request.resource {
            Resource::Unscoped => Target::Node,
            Resource::Named(value) => value
                .as_str()
                .map_or(Target::Unresolved, |path| Target::Folder(path.to_owned())),
            Resource::Any => Target::Anything,
            Resource::Unresolved => Target::Unresolved,
        };
        Some(Need { capability, target })
    }

    fn caller(request: &Request) -> Option<&Caller> {
        request.context.as_ref().and_then(|context| context.get())
    }

    async fn decide(&self, request: &Request, contract: &Contract) -> bool {
        let caller = Self::caller(request);
        let Some(need) = Self::need(request, contract) else {
            return false;
        };
        let Some(caller) = caller else {
            // No verified caller: only the local operator.
            return request.identity == LOCAL_OWNER;
        };
        if caller.owner {
            return true;
        }
        let (node, caller) = (Arc::clone(&self.node), caller.clone());
        tokio::task::spawn_blocking(move || {
            let mut grants = node.grants().ok()?;
            grants.extend(caller.token.clone());
            let now = Utc::now();
            Some(match need.target {
                Target::Node => {
                    authorises(&grants, &caller.device, need.capability, &Scope::Node, now)
                }
                Target::Folder(path) => authorises(
                    &grants,
                    &caller.device,
                    need.capability,
                    &Scope::folder(path),
                    now,
                ),
                Target::Anything => {
                    let (device, wanted) = (&caller.device, need.capability);
                    grants.iter().any(|grant| {
                        grant.grantee == *device
                            && grant.capability == wanted
                            && !grant.is_expired(now)
                    })
                }
                Target::Unresolved => false,
            })
        })
        .await
        .ok()
        .flatten()
        .unwrap_or(false)
    }
}

impl Authorizer for Ports {
    fn authorize<'a>(
        &'a self,
        request: &'a Request,
        contract: &'a Contract,
    ) -> PortFuture<'a, bool> {
        Box::pin(self.decide(request, contract))
    }
}

impl Confirmer for Ports {
    // The operator's `--yes` arrives as `confirmed`: this process is the trusted local caller. Over a network a caller's own claim of consent is never read here, since the service never sets it from the wire.
    fn confirm<'a>(&'a self, request: &'a Request, _: &'a Contract) -> PortFuture<'a, bool> {
        let confirmed = request.confirmed && Self::caller(request).is_none();
        Box::pin(async move { confirmed })
    }
}

impl Clock for Ports {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs())
    }
}

impl Observer for Ports {
    fn finished(&self, _: &Request, _: u64, _: &Result<Outcome, DispatchError>) {}

    fn subscription_opened(&self, _: &Request, _: u64, _: &Result<(), DispatchError>) {}
}

impl Auditor for Ports {
    fn record<'a>(
        &'a self,
        request: &'a Request,
        contract: &'a Contract,
        decision: Decision,
    ) -> PortFuture<'a, Result<(), AuditError>> {
        let caller = Self::caller(request).map(|caller| caller.device.clone());
        // A plain local read is not worth a row. Every refusal, every effect and every read by another device is.
        if caller.is_none() && decision == Decision::Allowed && contract.kind == Kind::Query {
            return Box::pin(async { Ok(()) });
        }
        let Some(need) = Self::need(request, contract) else {
            return Box::pin(async {
                Err(AuditError("the capability names no known authority".into()))
            });
        };
        let scope = match need.target {
            Target::Folder(path) => Scope::folder(path),
            Target::Node | Target::Anything | Target::Unresolved => Scope::Node,
        };
        let entry = AuditEntry {
            timestamp: Utc::now(),
            actor_device: caller.unwrap_or_else(|| DeviceId::new(LOCAL_OWNER)),
            capability: need.capability,
            scope,
            // The name only: an input can hold a secret, and the plane's rule is that a row says what was done, not with what.
            command: contract.id.name.clone(),
            outcome: match decision {
                Decision::Allowed => "allowed",
                Decision::Denied => "denied",
            }
            .to_owned(),
        };
        let node = Arc::clone(&self.node);
        Box::pin(async move {
            tokio::task::spawn_blocking(move || node.append_audit(&entry))
                .await
                .map_err(|error| AuditError(error.to_string()))?
                .map_err(|error| AuditError(error.to_string()))
        })
    }
}
