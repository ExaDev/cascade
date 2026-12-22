#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::LOCAL_OWNER;
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use common::{call, device, node_device, node_with_folders, run, succeeded};
use herald::{DispatchError, Outcome};
use serde_json::json;
use tempfile::TempDir;

#[tokio::test]
async fn a_directory_is_listed_a_page_at_a_time_and_an_entry_carries_its_metadata() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(
        dir.path(),
        &["vault"],
        &[
            ("vault", "alpha.txt", "one"),
            ("vault", "Beta.txt", "two"),
            ("vault", "gamma.md", "three"),
        ],
    );
    let first = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "folder.children",
                json!({"folder": "vault", "limit": 2}),
            ),
        )
        .await,
    );
    let names: Vec<_> = first["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Beta.txt", "alpha.txt"]);
    let cursor = first["next_cursor"].as_str().unwrap();
    let second = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "folder.children",
                json!({"folder": "vault", "limit": 2, "cursor": cursor}),
            ),
        )
        .await,
    );
    assert_eq!(second["entries"][0]["name"], json!("gamma.md"));
    assert!(second["next_cursor"].is_null());

    let entry = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "folder.entry",
                json!({"folder": "vault", "path": "alpha.txt"}),
            ),
        )
        .await,
    );
    assert_eq!(entry["kind"], json!("file"));
    assert_eq!(entry["size"], json!(3));

    let found = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "folder.search",
                json!({"folder": "vault", "query": "BETA"}),
            ),
        )
        .await,
    );
    assert_eq!(found["entries"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn an_unknown_folder_or_entry_is_not_found_and_a_backend_that_places_no_copies_has_no_replication()
 {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[("vault", "a.txt", "x")]);
    for (name, input) in [
        ("folder.children", json!({"folder": "nowhere"})),
        (
            "folder.entry",
            json!({"folder": "vault", "path": "missing"}),
        ),
        ("folder.replication", json!({"folder": "vault"})),
    ] {
        let outcome = run(&node, call(None, LOCAL_OWNER, name, input)).await;
        let Ok(Outcome::Error(failure)) = outcome else {
            panic!("{name}: expected a failure, got {outcome:?}");
        };
        assert_eq!(failure["code"], json!("not_found"), "{name}");
    }
}

#[tokio::test]
async fn a_device_reads_only_the_folders_it_holds_status_read_over() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault", "other"], &[("vault", "a.txt", "x")]);
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("reader"),
        capability: Capability::StatusRead,
        scope: Scope::folder("vault"),
        granted_by: node_device(),
        expires: None,
    })
    .unwrap();
    let read = |folder: &str| {
        call(
            Some(device("reader")),
            "reader",
            "folder.children",
            json!({"folder": folder}),
        )
    };
    succeeded(run(&node, read("vault")).await);
    assert!(matches!(
        run(&node, read("other")).await,
        Err(DispatchError::Denied)
    ));
}
