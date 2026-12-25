#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{LOCAL_OWNER, Node, Ports, id, registry};
use cascade_engine::db::StateDb;
use herald::{DispatchError, Outcome, Request, Resource, cancellation};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc};
use tempfile::TempDir;

const SECRET: &str = "super-secret-backend-credential";

const fn alive(_: &std::path::Path, _: u32) -> bool {
    true
}

fn seeded(dir: &Path) -> Arc<Node> {
    let db = StateDb::open(&dir.join("state.db")).unwrap();
    db.register_backend(
        "gdrive-1",
        "gdrive",
        "Google Drive",
        Some("/mnt/cloud"),
        Some(&format!("token = \"{SECRET}\"")),
    )
    .unwrap();
    db.add_pin_rule("photos/**", true, None).unwrap();
    db.add_pin_rule("notes.md", false, None).unwrap();
    std::fs::write(dir.join("cascade.pid"), "4242").unwrap();
    Arc::new(Node::new(dir.to_path_buf(), alive))
}

async fn call(node: &Arc<Node>, who: &str, name: &str) -> Result<Outcome, DispatchError> {
    let dispatcher = registry(node, &Arc::new(Ports::new(Arc::clone(node)))).unwrap();
    dispatcher
        .dispatch(
            Request {
                capability: id(name),
                identity: who.to_owned(),
                input: json!({}),
                confirmed: false,
                confirmation: None,
                context: None,
                resource: Resource::Unscoped,
            },
            cancellation().1,
        )
        .await
}

fn success(outcome: Result<Outcome, DispatchError>) -> Value {
    match outcome.unwrap() {
        Outcome::Success(value) => value,
        other => panic!("expected a success, got {other:?}"),
    }
}

#[tokio::test]
async fn the_registry_builds_and_declares_each_capability_once() {
    let dir = TempDir::new().unwrap();
    let node = seeded(dir.path());
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    let mut names: Vec<_> = dispatcher.contracts().map(|c| c.id.name.clone()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "adopt.plan",
            "adopt.run",
            "audit.list",
            "backend.add",
            "backend.list",
            "backend.remove",
            "cache.clear",
            "cache.evict",
            "cache.stats",
            "cache.warm",
            "config.push",
            "config.show",
            "config.validate",
            "daemon.restart",
            "daemon.stop",
            "file.archive",
            "file.mkdir",
            "file.move",
            "file.read",
            "file.remove",
            "file.write",
            "folder.changes",
            "folder.children",
            "folder.entry",
            "folder.holdings",
            "folder.replication",
            "folder.replication.watch",
            "folder.search",
            "grant.add",
            "grant.list",
            "grant.revoke",
            "membership.import",
            "membership.link",
            "membership.list",
            "membership.unlink",
            "node.identity",
            "node.status",
            "peer.list",
            "pin.add",
            "pin.list",
            "pin.remove",
            "policy.list",
            "policy.remove",
            "policy.set",
            "process.open",
            "replica.add",
            "replica.list",
            "replica.remove",
            "replica.status",
            "session.describe",
            "share.add",
            "share.list",
            "share.restrict",
            "share.revoke",
            "share.unrestrict",
            "store.begin",
            "store.evict",
            "store.held",
            "store.offer",
            "store.publish",
            "store.put",
            "store.read",
            "store.remove",
            "store.share",
            "store.status",
            "store.unpublish",
            "store.unshare",
            "store.withdraw",
            "sync.progress",
            "terminal.open",
            "token.issue",
            "token.list",
            "token.revoke",
        ]
    );
    for contract in dispatcher.contracts() {
        assert_eq!(contract.id.version, 1);
        assert!(contract.metadata.title.is_some());
        assert!(contract.metadata.description.is_some());
        assert!(!contract.required_capabilities.is_empty());
    }
}

#[tokio::test]
async fn status_reports_the_running_daemon_and_its_backends() {
    let dir = TempDir::new().unwrap();
    let node = seeded(dir.path());
    let status = success(call(&node, LOCAL_OWNER, "node.status").await);
    assert_eq!(status["running"], true);
    assert_eq!(status["pid"], 4242);
    assert_eq!(status["backends"][0]["id"], "gdrive-1");
    assert_eq!(status["backends"][0]["mount_path"], "/mnt/cloud");
}

#[tokio::test]
async fn a_node_that_never_started_is_not_running_and_a_read_creates_nothing() {
    let dir = TempDir::new().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), alive));
    let status = success(call(&node, LOCAL_OWNER, "node.status").await);
    assert_eq!(
        status,
        json!({"running": false, "pid": null, "backends": []})
    );
    assert_eq!(
        success(call(&node, LOCAL_OWNER, "backend.list").await),
        json!({"backends": []})
    );
    assert_eq!(
        success(call(&node, LOCAL_OWNER, "pin.list").await),
        json!({"pins": []})
    );
    assert!(!dir.path().join("state.db").exists());
}

#[tokio::test]
async fn a_dead_pid_is_not_running() {
    let dir = TempDir::new().unwrap();
    seeded(dir.path());
    let node = Arc::new(Node::new(dir.path().to_path_buf(), |_, _| false));
    let status = success(call(&node, LOCAL_OWNER, "node.status").await);
    assert_eq!(status["running"], false);
}

#[tokio::test]
async fn backends_are_listed_without_their_configuration() {
    let dir = TempDir::new().unwrap();
    let node = seeded(dir.path());
    let backends = success(call(&node, LOCAL_OWNER, "backend.list").await);
    assert_eq!(backends["backends"][0]["display_name"], "Google Drive");
    assert!(!backends.to_string().contains(SECRET));
    let status = success(call(&node, LOCAL_OWNER, "node.status").await);
    assert!(!status.to_string().contains(SECRET));
}

#[tokio::test]
async fn pins_are_listed_with_their_scope() {
    let dir = TempDir::new().unwrap();
    let node = seeded(dir.path());
    let pins = success(call(&node, LOCAL_OWNER, "pin.list").await);
    let mut listed: Vec<_> = pins["pins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["path_glob"].as_str().unwrap().to_owned(),
                p["recursive"].as_bool().unwrap(),
            )
        })
        .collect();
    listed.sort();
    assert_eq!(
        listed,
        [
            ("notes.md".to_owned(), false),
            ("photos/**".to_owned(), true)
        ]
    );
}

#[tokio::test]
async fn only_the_local_owner_may_read_and_a_stranger_cannot_tell_a_capability_exists() {
    let dir = TempDir::new().unwrap();
    let node = seeded(dir.path());
    let denied = call(&node, "someone-else", "node.status").await;
    assert_eq!(denied, Err(DispatchError::Denied));
}

/// Every capability a contract names is one the node's authorisation knows, so a typo cannot leave a capability that no grant can ever satisfy.
#[tokio::test]
async fn every_required_capability_is_one_the_node_knows() {
    let dir = TempDir::new().unwrap();
    let node = seeded(dir.path());
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    for contract in dispatcher.contracts() {
        for needed in &contract.required_capabilities {
            assert!(
                cascade_engine::manage::Capability::from_wire(needed).is_some(),
                "{} requires {needed:?}, which is not a capability",
                contract.id.name
            );
        }
    }
}
