#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::LOCAL_OWNER;
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use common::{call, confirmed, device, node_device, node_with_folders, run, succeeded};
use herald::{DispatchError, Outcome};
use serde_json::{Value, json};
use tempfile::TempDir;

async fn local(
    node: &std::sync::Arc<cascade_capabilities::Node>,
    name: &str,
    input: Value,
) -> Result<Outcome, DispatchError> {
    run(node, call(None, LOCAL_OWNER, name, input)).await
}

fn failed(outcome: Result<Outcome, DispatchError>) -> Value {
    match outcome {
        Ok(Outcome::Error(failure)) => failure,
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[tokio::test]
async fn a_directory_is_made_an_entry_moved_and_then_removed() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[("vault", "a.txt", "one")]);

    let made = succeeded(
        local(
            &node,
            "file.mkdir",
            json!({"folder": "vault", "path": "docs"}),
        )
        .await,
    );
    assert_eq!(made["kind"], json!("dir"));
    assert_eq!(made["path"], json!("docs"));

    let moved = succeeded(
        local(
            &node,
            "file.move",
            json!({"folder": "vault", "from": "a.txt", "to": "docs/b.txt"}),
        )
        .await,
    );
    assert_eq!(moved["kind"], json!("file"));
    assert_eq!(moved["path"], json!("docs/b.txt"));

    let listed = succeeded(
        local(
            &node,
            "folder.children",
            json!({"folder": "vault", "path": "docs"}),
        )
        .await,
    );
    assert_eq!(listed["entries"][0]["name"], json!("b.txt"));

    let removed = succeeded(
        local(
            &node,
            "file.remove",
            json!({"folder": "vault", "path": "docs/b.txt"}),
        )
        .await,
    );
    assert_eq!(removed["path"], json!("docs/b.txt"));
    let gone = failed(
        local(
            &node,
            "folder.entry",
            json!({"folder": "vault", "path": "docs/b.txt"}),
        )
        .await,
    );
    assert_eq!(gone["code"], json!("not_found"));
}

#[tokio::test]
async fn what_is_not_there_or_is_the_root_is_refused_by_name() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[("vault", "a.txt", "x")]);
    for (name, input, code) in [
        (
            "file.remove",
            json!({"folder": "vault", "path": "missing"}),
            "not_found",
        ),
        (
            "file.remove",
            json!({"folder": "vault", "path": "/"}),
            "invalid_input",
        ),
        (
            "file.mkdir",
            json!({"folder": "vault", "path": "absent/child"}),
            "not_found",
        ),
        (
            "file.move",
            json!({"folder": "vault", "from": "a.txt", "to": ""}),
            "invalid_input",
        ),
        (
            "file.mkdir",
            json!({"folder": "nowhere", "path": "d"}),
            "not_found",
        ),
    ] {
        assert_eq!(
            failed(local(&node, name, input).await)["code"],
            json!(code),
            "{name}"
        );
    }
}

#[tokio::test]
async fn a_network_caller_confirms_a_removal_and_needs_data_write_over_that_folder() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(
        dir.path(),
        &["vault", "other"],
        &[("vault", "a.txt", "x"), ("other", "b.txt", "y")],
    );
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    for capability in [Capability::DataWrite, Capability::StatusRead] {
        db.insert_grant(&Grant {
            grantee: DeviceId::new("writer"),
            capability,
            scope: Scope::folder("vault"),
            granted_by: node_device(),
            expires: None,
        })
        .unwrap();
    }
    let remove = |folder: &str, path: &str| {
        call(
            Some(device("writer")),
            "writer",
            "file.remove",
            json!({"folder": folder, "path": path}),
        )
    };
    assert!(matches!(
        run(&node, remove("other", "b.txt")).await,
        Err(DispatchError::Denied)
    ));
    // Without the challenge, the removal is refused and nothing is removed.
    let mut unconfirmed = remove("vault", "a.txt");
    unconfirmed.confirmed = false;
    assert!(matches!(
        run(&node, unconfirmed).await,
        Err(DispatchError::ConfirmationChallenged(_))
    ));
    succeeded(
        local(
            &node,
            "folder.entry",
            json!({"folder": "vault", "path": "a.txt"}),
        )
        .await,
    );
    succeeded(confirmed(&node, remove("vault", "a.txt")).await);
    failed(
        local(
            &node,
            "folder.entry",
            json!({"folder": "vault", "path": "a.txt"}),
        )
        .await,
    );
}
