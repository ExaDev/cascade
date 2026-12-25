//! Helpers the capability tests share: a node in a temporary directory, requests as each kind of caller, and the confirmation round trip a network caller makes.
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing
)]

use cascade_capabilities::{Caller, Node, OwnerIdentity, Ports, id, registry};
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Grant, Scope},
};
use herald::{Context, DispatchError, Outcome, Request, Resource, cancellation};
use serde_json::Value;
use std::{
    path::Path,
    sync::{Arc, OnceLock},
};

pub const fn dead(_: &std::path::Path, _: u32) -> bool {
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
        withdrawal: None,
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

/// A node over an engine that mounts one local directory per id in `ids`, each registered under its id as its folder id, with files `name -> contents` written into `files`' folder first.
pub fn node_with_folders(dir: &Path, ids: &[&str], files: &[(&str, &str, &str)]) -> Arc<Node> {
    node_and_engine_with_folders(dir, ids, files).0
}

/// [`node_with_folders`], and the engine it serves, for a test that feeds the engine itself.
pub fn node_and_engine_with_folders(
    dir: &Path,
    ids: &[&str],
    files: &[(&str, &str, &str)],
) -> (Arc<Node>, Arc<cascade_engine::engine::NativeEngine>) {
    use cascade_engine::{
        backend::{Backend, MountedBackend},
        engine::{Engine, EngineConfig},
    };
    let mounts = ids
        .iter()
        .map(|id| {
            let root = dir.join("backends").join(id);
            std::fs::create_dir_all(&root).unwrap();
            for (folder, name, contents) in files {
                if folder == id {
                    std::fs::write(root.join(name), contents).unwrap();
                }
            }
            let config: toml::Value = toml::from_str(&format!(
                "root_path = {:?}\nid = {id:?}",
                root.to_str().unwrap()
            ))
            .unwrap();
            let backend: Arc<dyn Backend> =
                Arc::from(cascade_backend_local::create_backend(&config).unwrap());
            MountedBackend::at_default("local", backend)
        })
        .collect();
    let engine = Arc::new(
        Engine::new(EngineConfig {
            db_path: dir.join("state.db"),
            mount_point: dir.join("mount"),
            backends: mounts,
            cache_dir: None,
            enable_p2p: false,
            p2p_data_dir: None,
            p2p_posture: None,
            p2p_relay_endpoints: Vec::new(),
            p2p_relay_shared_secret: None,
            backend_factory: None,
        })
        .unwrap()
        .with_exec_provider(Arc::new(cascade_exec::LocalExecProvider::new())),
    );
    let node = Arc::new(
        Node::new(dir.to_path_buf(), dead)
            .with_owner(OwnerIdentity::new(|| Ok(node_identity())))
            .with_engine(cascade_capabilities::EngineSource::running(Arc::clone(
                &engine,
            ))),
    );
    (node, engine)
}

/// A node over an engine that mounts `backends` as given, with peer-to-peer enabled so a mounted peer-to-peer backend has its identity, for a test that needs backends of several kinds or at chosen prefixes.
pub fn node_over(
    dir: &Path,
    backends: Vec<cascade_engine::backend::MountedBackend>,
) -> (Arc<Node>, Arc<cascade_engine::engine::NativeEngine>) {
    use cascade_engine::engine::{Engine, EngineConfig};
    let engine = Arc::new(
        Engine::new(EngineConfig {
            db_path: dir.join("state.db"),
            mount_point: dir.join("mount"),
            backends,
            cache_dir: None,
            enable_p2p: true,
            p2p_data_dir: Some(dir.join("p2p")),
            p2p_posture: None,
            p2p_relay_endpoints: Vec::new(),
            p2p_relay_shared_secret: None,
            backend_factory: None,
        })
        .unwrap(),
    );
    let node = Arc::new(
        Node::new(dir.to_path_buf(), dead)
            .with_owner(OwnerIdentity::new(|| Ok(node_identity())))
            .with_engine(cascade_capabilities::EngineSource::running(Arc::clone(
                &engine,
            ))),
    );
    (node, engine)
}
