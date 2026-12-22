#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{LOCAL_OWNER, Node, Ports, id, registry};
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Grant, Scope},
};
use herald::{Outcome, Request, Resource, cancellation};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;

const fn dead(_: &std::path::Path, _: u32) -> bool {
    false
}

async fn read(node: &Arc<Node>, name: &str) -> Value {
    let request = Request {
        capability: id(name),
        identity: LOCAL_OWNER.to_owned(),
        input: json!({}),
        confirmed: false,
        confirmation: None,
        context: None,
        resource: Resource::Unscoped,
    };
    let dispatcher = registry(node, &Arc::new(Ports::new(Arc::clone(node)))).unwrap();
    match dispatcher
        .dispatch(request, cancellation().1)
        .await
        .unwrap()
    {
        Outcome::Success(value) => value,
        other => panic!("expected success, got {other:?}"),
    }
}

#[tokio::test]
async fn grants_are_listed_with_their_scope_and_expiry() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    let id_of = db
        .insert_grant(&Grant {
            grantee: DeviceId::new("phone"),
            capability: Capability::PinWrite,
            scope: Scope::folder("/work"),
            granted_by: DeviceId::new("owner"),
            expires: None,
        })
        .unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("laptop"),
        capability: Capability::StatusRead,
        scope: Scope::Node,
        granted_by: DeviceId::new("owner"),
        expires: chrono::DateTime::parse_from_rfc3339("2030-01-01T00:00:00Z")
            .ok()
            .map(|t| t.with_timezone(&chrono::Utc)),
    })
    .unwrap();
    drop(db);
    let node = Arc::new(Node::new(dir.path().to_path_buf(), dead));
    let listed = read(&node, "grant.list").await;
    assert_eq!(
        listed["grants"][0],
        json!({"id": id_of, "capability": "pin:write", "grantee": "phone", "scope": "/work",
               "granted_by": "owner", "expires": null})
    );
    assert_eq!(listed["grants"][1]["scope"], "*");
    assert_eq!(listed["grants"][1]["expires"], "2030-01-01T00:00:00Z");
}

#[tokio::test]
async fn the_audit_log_is_listed_in_order_and_a_node_that_never_ran_has_none() {
    let dir = TempDir::new().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), dead));
    assert_eq!(read(&node, "audit.list").await, json!({"entries": []}));
    assert_eq!(read(&node, "grant.list").await, json!({"grants": []}));
    assert_eq!(read(&node, "token.list").await, json!({"tokens": []}));
    assert!(!dir.path().join("state.db").exists());
    // A pin through the registry is audited as the owner, and the log shows it.
    let request = Request {
        capability: id("pin.add"),
        identity: LOCAL_OWNER.to_owned(),
        input: json!({"path_glob": "Photos"}),
        confirmed: false,
        confirmation: None,
        context: None,
        resource: Resource::Unscoped,
    };
    registry(&node, &Arc::new(Ports::new(Arc::clone(&node))))
        .unwrap()
        .dispatch(request, cancellation().1)
        .await
        .unwrap();
    let log = read(&node, "audit.list").await;
    assert_eq!(log["entries"][0]["command"], "pin.add");
    assert_eq!(log["entries"][0]["outcome"], "allowed");
    assert_eq!(log["entries"][0]["actor"], LOCAL_OWNER);
    // The row names the capability, never what it was given.
    assert!(!log.to_string().contains("Photos"));
}
