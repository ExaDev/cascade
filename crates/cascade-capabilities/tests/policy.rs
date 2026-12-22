#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{LOCAL_OWNER, Node, Ports, id, registry};
use herald::{DispatchError, Outcome, Request, Resource, cancellation};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;

const fn dead(_: &std::path::Path, _: u32) -> bool {
    false
}

async fn run(node: &Arc<Node>, name: &str, input: Value) -> Result<Outcome, DispatchError> {
    let request = Request {
        capability: id(name),
        identity: LOCAL_OWNER.to_owned(),
        input,
        confirmed: false,
        confirmation: None,
        context: None,
        resource: Resource::Unscoped,
    };
    registry(node, &Arc::new(Ports::new(Arc::clone(node))))
        .unwrap()
        .dispatch(request, cancellation().1)
        .await
}

async fn ok(node: &Arc<Node>, name: &str, input: Value) -> Value {
    match run(node, name, input).await.unwrap() {
        Outcome::Success(value) => value,
        other => panic!("expected success, got {other:?}"),
    }
}

#[tokio::test]
async fn a_policy_is_set_listed_and_removed() {
    let dir = TempDir::new().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), dead));
    assert_eq!(
        ok(&node, "policy.list", json!({})).await,
        json!({"policies": []})
    );
    assert!(!dir.path().join("state.db").exists());

    let set = ok(
        &node,
        "policy.set",
        json!({"path_glob": "/work/*.tmp", "max_age_secs": 3600, "priority": 2}),
    )
    .await;
    assert_eq!(set["path_glob"], "/work/*.tmp");
    assert_eq!(set["max_age_secs"], 3600);
    assert_eq!(set["max_file_size"], Value::Null);
    assert_eq!(set["priority"], 2);
    let id = set["id"].as_i64().unwrap();

    let listed = ok(&node, "policy.list", json!({})).await;
    assert_eq!(listed["policies"][0], set);

    assert_eq!(
        ok(&node, "policy.remove", json!({"id": id})).await,
        json!({"removed": true})
    );
    assert_eq!(
        ok(&node, "policy.remove", json!({"id": id})).await,
        json!({"removed": false})
    );
    assert_eq!(
        ok(&node, "policy.list", json!({})).await,
        json!({"policies": []})
    );
}

#[tokio::test]
async fn a_policy_that_cannot_mean_anything_is_refused_before_it_is_stored() {
    let dir = TempDir::new().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), dead));
    for input in [
        json!({"path_glob": ""}),
        json!({"path_glob": "x", "max_age_secs": -1}),
        json!({"path_glob": "x", "max_file_size": -5}),
        json!({"path_glob": "x", "surprise": true}),
        json!({}),
    ] {
        let refused = run(&node, "policy.set", input.clone()).await;
        assert!(
            matches!(refused, Err(DispatchError::InvalidInput(_))),
            "{input}: {refused:?}"
        );
    }
    assert_eq!(
        ok(&node, "policy.list", json!({})).await,
        json!({"policies": []})
    );
}
