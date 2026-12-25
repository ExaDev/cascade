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
    Observer, Outcome, PortFuture, Request, Resource, confirmation::Challenges,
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
    /// How to learn that the authority this caller was verified on has since been withdrawn, asked at every decision. A caller verified once may be decided on later (a stream's ticket is redeemed after it is issued, and a recorded operation is replayed), so a token revoked in between must stop counting, which only the authenticator that read the revocation list can tell.
    pub withdrawal: Option<Withdrawal>,
}

/// Whether what a caller was verified on has been withdrawn: true when it has, and also when that cannot be read, since authority that cannot be confirmed is not authority.
#[derive(Clone)]
pub struct Withdrawal(Arc<dyn Fn() -> bool + Send + Sync>);

impl Withdrawal {
    /// Asks `withdrawn` each time a decision is made about the caller. It may read the node's state, and is run off the async executor.
    pub fn new(withdrawn: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self(Arc::new(withdrawn))
    }
}

impl std::fmt::Debug for Withdrawal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Withdrawal")
    }
}

/// Cascade's ports over a node.
#[derive(Clone)]
pub struct Ports {
    node: Arc<Node>,
    challenges: Challenges,
}

impl std::fmt::Debug for Ports {
    // The challenge key is a secret, so it is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ports")
            .field("node", &self.node)
            .finish_non_exhaustive()
    }
}

/// How long a confirmation challenge stays valid, in seconds: long enough to read what is about to happen and answer, short enough that an old one is worthless.
const CHALLENGE_LIFETIME_SECS: u64 = 300;

/// What a request needs and where, as the node's authorisation knows them.
struct Need {
    capability: Capability,
    target: Target,
}

/// Capabilities whose scope is a fact about stored state the input only names by id, so the authoriser admits any caller who holds the capability somewhere and the handler bounds it by the scope it finds (a folder administrator may withdraw only grants over its folder).
const BOUNDED_BY_HANDLER: &[&str] = &[
    "grant.revoke",
    "session.describe",
    "share.add",
    "share.revoke",
    "token.revoke",
];

/// The scope that names the whole node where a capability's resource field takes a path.
const WHOLE_NODE: &str = "*";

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
    ///
    /// # Panics
    ///
    /// When the operating system has no source of random bytes, since a confirmation key that is not random would let a client confirm what it chose.
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn new(node: Arc<Node>) -> Self {
        let mut key = [0_u8; 32];
        getrandom::fill(&mut key).expect("the operating system has no source of random bytes");
        Self {
            node,
            challenges: Challenges::new(&key, CHALLENGE_LIFETIME_SECS)
                .expect("a 32 byte key is long enough"),
        }
    }

    fn need(request: &Request, contract: &Contract) -> Option<Need> {
        let capability = contract
            .required_capabilities
            .first()
            .and_then(|name| Capability::from_wire(name))?;
        let target = match &request.resource {
            Resource::Unscoped if BOUNDED_BY_HANDLER.contains(&contract.id.name.as_str()) => {
                Target::Anything
            }
            Resource::Unscoped => Target::Node,
            Resource::Named(value) => value.as_str().map_or(Target::Unresolved, |path| {
                if path == WHOLE_NODE {
                    Target::Node
                } else {
                    Target::Folder(path.to_owned())
                }
            }),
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
        if let Some(withdrawal) = caller.withdrawal.clone() {
            let withdrawn = tokio::task::spawn_blocking(move || (withdrawal.0)())
                .await
                .unwrap_or(true);
            if withdrawn {
                return false;
            }
        }
        if caller.owner {
            return true;
        }
        if !self.node.admits(&caller.device).await {
            return false;
        }
        // The operator's offers and the owners' shares say who uses the store, and no grant or token does.
        if need.capability == Capability::StoreUse {
            return self
                .node
                .store()
                .is_open_to(caller.device.as_str())
                .await
                .unwrap_or(false);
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
    // The operator's `--yes` arrives as `confirmed`: this process is the trusted local caller. A verified caller's own claim of consent is never read, since the service never sets it from the wire: it confirms by presenting the challenge it was given for exactly this request.
    fn confirm<'a>(&'a self, request: &'a Request, _: &'a Contract) -> PortFuture<'a, bool> {
        let confirmed = if Self::caller(request).is_none() {
            request.confirmed
        } else {
            request
                .confirmation
                .as_deref()
                .is_some_and(|presented| self.challenges.verify(request, presented, unix_now()))
        };
        Box::pin(async move { confirmed })
    }

    fn challenge<'a>(
        &'a self,
        request: &'a Request,
        _: &'a Contract,
    ) -> PortFuture<'a, Option<String>> {
        // The local operator confirms on their own terminal; anyone else is asked to confirm by challenge.
        let challenge = Self::caller(request)
            .is_some()
            .then(|| self.challenges.issue(request, unix_now()));
        Box::pin(async move { challenge })
    }
}

/// Seconds since the Unix epoch.
fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

impl Clock for Ports {
    fn now(&self) -> u64 {
        unix_now()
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
