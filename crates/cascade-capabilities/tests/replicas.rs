#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::{LOCAL_OWNER, Ports, Reach, exposure, id, registry};
use common::{call, node, run, succeeded};
use herald::{Outcome, exposure::Surface};
use serde_json::json;
use std::sync::Arc;
use tempfile::TempDir;

/// A node whose configuration has one local backend mounted at `shared`.
fn configured() -> TempDir {
    let dir = TempDir::new().unwrap();
    std::fs::write(
        dir.path().join("config.toml"),
        "[backends.shared]\ntype = \"local\"\n",
    )
    .unwrap();
    dir
}

#[tokio::test]
async fn a_replica_is_added_listed_reported_on_and_removed_without_touching_its_directory() {
    let dir = configured();
    let vault = TempDir::new().unwrap();
    std::fs::write(vault.path().join("note.md"), b"kept").unwrap();
    let node = node(dir.path());
    let added = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "replica.add",
                json!({
                    "path": vault.path(),
                    "folder": "/shared/notes/",
                    "name": "vault",
                    "conflicts": "reject"
                }),
            ),
        )
        .await,
    );
    assert_eq!(added["name"], json!("vault"));
    assert_eq!(added["folder"], json!("shared/notes"));
    assert_eq!(added["conflicts"], json!("reject"));

    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "replica.list", json!({}))).await);
    assert_eq!(listed["replicas"][0]["name"], json!("vault"));

    // No daemon has reported yet, which is not an error.
    let status = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "replica.status",
                json!({"name": "vault"}),
            ),
        )
        .await,
    );
    assert!(status["replicas"][0]["progress"].is_null());
    let unknown = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "replica.status",
            json!({"name": "other"}),
        ),
    )
    .await;
    assert!(matches!(unknown, Ok(Outcome::Error(_))), "{unknown:?}");

    succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "replica.remove",
                json!({"name": "vault"}),
            ),
        )
        .await,
    );
    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "replica.list", json!({}))).await);
    assert!(listed["replicas"].as_array().unwrap().is_empty());
    assert_eq!(
        std::fs::read(vault.path().join("note.md")).unwrap(),
        b"kept"
    );
}

#[tokio::test]
async fn a_folder_no_backend_mounts_is_refused_and_nothing_is_written() {
    let dir = configured();
    let vault = TempDir::new().unwrap();
    let node = node(dir.path());
    let outcome = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "replica.add",
            json!({"path": vault.path(), "folder": "elsewhere/notes"}),
        ),
    )
    .await;
    let Ok(Outcome::Error(failure)) = outcome else {
        panic!("expected a failure, got {outcome:?}");
    };
    assert_eq!(failure["code"], json!("invalid_input"));
    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "replica.list", json!({}))).await);
    assert!(listed["replicas"].as_array().unwrap().is_empty());
}

#[test]
fn replicas_name_this_hosts_directories_so_only_the_local_operator_is_offered_them() {
    let dir = configured();
    let node = node(dir.path());
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    let network = exposure(&dispatcher, Reach::Network);
    let local = exposure(&dispatcher, Reach::Local);
    for name in [
        "replica.add",
        "replica.remove",
        "replica.list",
        "replica.status",
    ] {
        assert!(!network.exposes(Surface::Api, &id(name)), "{name}");
        assert!(!network.exposes(Surface::Mcp, &id(name)), "{name}");
        assert!(local.exposes(Surface::Cli, &id(name)), "{name}");
    }
}
