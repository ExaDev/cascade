//! Helpers the capability tests share: a node in a temporary directory, requests as each kind of caller, and the confirmation round trip a network caller makes.
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing
)]

use cascade_capabilities::{Caller, Node, OwnerIdentity, Ports, id, registry};
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Grant, Scope},
};
use cascade_p2p::identity::DeviceIdentity;
use herald::{Context, DispatchError, Outcome, Request, Resource, cancellation};
use serde_json::Value;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

pub const fn dead(_: u32) -> bool {
    false
}

/// The node's identity, generated once: a key pair is slow to make and none of these tests depends on which it is.
pub fn node_identity() -> DeviceIdentity {
    static IDENTITY: OnceLock<DeviceIdentity> = OnceLock::new();
    IDENTITY
        .get_or_init(|| DeviceIdentity::generate().unwrap())
        .clone()
}

pub fn node_device() -> DeviceId {
    DeviceId::new(node_identity().device_id)
}

pub fn node(dir: &Path) -> Arc<Node> {
    Arc::new(
        Node::new(dir.to_path_buf(), dead).with_owner(OwnerIdentity::new(|| Ok(node_identity()))),
    )
}

pub fn held(device: &str, capability: Capability, scope: Scope) -> Grant {
    Grant {
        grantee: DeviceId::new(device),
        capability,
        scope,
        granted_by: node_device(),
        expires: None,
    }
}

pub fn call(caller: Option<Caller>, who: &str, name: &str, input: Value) -> Request {
    Request {
        capability: id(name),
        identity: who.to_owned(),
        input,
        // The local operator's `--yes`; a network caller's claim is never read.
        confirmed: true,
        confirmation: None,
        context: caller.map(Context::new),
        resource: Resource::Unscoped,
    }
}

pub async fn run(node: &Arc<Node>, request: Request) -> Result<Outcome, DispatchError> {
    registry(node, &Arc::new(Ports::new(Arc::clone(node))))
        .unwrap()
        .dispatch(request, cancellation().1)
        .await
}

/// A network caller's request, confirmed the way a client does: refused with a challenge, then resubmitted with it. One registry serves both calls, since the challenge key belongs to its ports.
pub async fn confirmed(node: &Arc<Node>, request: Request) -> Result<Outcome, DispatchError> {
    let dispatcher = registry(node, &Arc::new(Ports::new(Arc::clone(node)))).unwrap();
    let mut request = request;
    request.confirmed = false;
    let Err(DispatchError::ConfirmationChallenged(challenge)) =
        dispatcher.dispatch(request.clone(), cancellation().1).await
    else {
        panic!("expected a confirmation challenge");
    };
    request.confirmation = Some(challenge);
    dispatcher.dispatch(request, cancellation().1).await
}

pub fn device(id: &str) -> Caller {
    Caller {
        device: DeviceId::new(id),
        token: None,
        owner: false,
    }
}

pub fn succeeded(outcome: Result<Outcome, DispatchError>) -> Value {
    match outcome {
        Ok(Outcome::Success(value)) => value,
        other => panic!("expected success, got {other:?}"),
    }
}

pub fn grants(dir: &Path) -> Vec<Grant> {
    StateDb::open(&dir.join("state.db"))
        .unwrap()
        .list_grants()
        .unwrap()
        .into_iter()
        .map(|record| record.grant)
        .collect()
}
