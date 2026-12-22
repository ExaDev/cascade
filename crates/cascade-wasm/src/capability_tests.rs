//! Tests for the worker's capability dispatch, declared from `capability.rs` so they stay a child module.

use super::*;
use cascade_engine::types::{FileEntry, ItemId};

fn storage() -> Arc<WasmStateStorage> {
    Arc::new(WasmStateStorage::new())
}

fn run(dispatcher: &Dispatcher, name: &str, input: Value) -> (u16, Value) {
    call(dispatcher, name, 1, &json!({"input": input}))
}

fn success(dispatcher: &Dispatcher, name: &str, input: Value) -> Value {
    let (status, body) = run(dispatcher, name, input);
    assert_eq!(status, 200, "{body}");
    body["outcome"]["Success"].clone()
}

#[test]
fn every_handler_has_a_contract_in_the_registry_and_registers() {
    let storage = storage();
    assert!(dispatcher(&storage).is_ok());
}

#[test]
fn a_pin_is_added_listed_and_removed_through_the_shared_contracts() {
    let dispatcher = dispatcher(&storage()).unwrap();
    let added = success(&dispatcher, "pin.add", json!({"path_glob": "Photos"}));
    assert_eq!(added, json!({"path_glob": "Photos", "changed": true}));
    // Asking again changes nothing, which the contract promises of an idempotent operation.
    let again = success(&dispatcher, "pin.add", json!({"path_glob": "Photos"}));
    assert_eq!(again["changed"], json!(false));
    let listed = success(&dispatcher, "pin.list", json!({}));
    assert_eq!(
        listed,
        json!({"pins": [{"path_glob": "Photos", "recursive": true}]})
    );
    let removed = success(&dispatcher, "pin.remove", json!({"path_glob": "Photos"}));
    assert_eq!(removed["changed"], json!(true));
    assert_eq!(
        success(&dispatcher, "pin.list", json!({})),
        json!({"pins": []})
    );
}

#[test]
fn input_that_breaks_the_schema_is_refused_before_the_handler_runs() {
    let storage = storage();
    let dispatcher = dispatcher(&storage).unwrap();
    for bad in [
        json!({}),
        json!({"path_glob": ""}),
        json!({"path_glob": "a", "extra": 1}),
    ] {
        let (status, body) = run(&dispatcher, "pin.add", bad);
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["error"]["code"], json!("invalid_input"), "{body}");
    }
    assert!(storage.list_pin_rules_sync().is_empty());
}

#[test]
fn a_capability_the_worker_has_no_handler_for_is_not_found() {
    let dispatcher = dispatcher(&storage()).unwrap();
    let (status, body) = run(&dispatcher, "token.issue", json!({}));
    assert_eq!(status, 404, "{body}");
}

#[test]
fn policies_are_set_listed_highest_priority_first_and_removed() {
    let dispatcher = dispatcher(&storage()).unwrap();
    let low = success(
        &dispatcher,
        "policy.set",
        json!({"path_glob": "a/**", "priority": 1}),
    );
    let high = success(
        &dispatcher,
        "policy.set",
        json!({"path_glob": "b/**", "max_age_secs": 60, "priority": 9}),
    );
    let listed = success(&dispatcher, "policy.list", json!({}));
    assert_eq!(listed["policies"][0]["id"], high["id"]);
    assert_eq!(listed["policies"][1]["id"], low["id"]);
    let removed = success(&dispatcher, "policy.remove", json!({"id": high["id"]}));
    assert_eq!(removed, json!({"removed": true}));
    let gone = success(&dispatcher, "policy.remove", json!({"id": high["id"]}));
    assert_eq!(gone, json!({"removed": false}));
}

#[test]
fn a_folder_is_listed_a_page_at_a_time_by_cursor() {
    let storage = storage();
    for name in ["c", "a", "b"] {
        storage.upsert_file_sync(&FileEntry::file(
            ItemId(format!("f-{name}")),
            ItemId("root".to_owned()),
            name.to_owned(),
        ));
    }
    let dispatcher = dispatcher(&storage).unwrap();
    let first = success(
        &dispatcher,
        "folder.children",
        json!({"folder": "root", "limit": 2}),
    );
    let names: Vec<&str> = first["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["a", "b"]);
    let cursor = first["next_cursor"].as_str().unwrap().to_owned();
    let second = success(
        &dispatcher,
        "folder.children",
        json!({"folder": "root", "limit": 2, "cursor": cursor}),
    );
    assert_eq!(second["entries"][0]["name"], json!("c"));
    assert_eq!(second["next_cursor"], Value::Null);
}

#[test]
fn a_cursor_the_node_did_not_issue_is_an_error_outcome() {
    let dispatcher = dispatcher(&storage()).unwrap();
    let (status, body) = run(
        &dispatcher,
        "folder.children",
        json!({"folder": "root", "cursor": "not-a-number"}),
    );
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["failed"], json!(true));
    assert_eq!(body["outcome"]["Error"]["code"], json!("bad_cursor"));
}

#[test]
fn removing_a_file_that_is_not_there_is_an_error_outcome() {
    let dispatcher = dispatcher(&storage()).unwrap();
    let asked = json!({"input": {"folder": "root", "path": "nope"}});
    // Removal needs consent: without it the capability answers with a challenge-less refusal.
    let (status, body) = call(&dispatcher, "file.remove", 1, &asked);
    assert_eq!(status, 428, "{body}");
    assert_eq!(body["error"]["code"], json!("confirmation_required"));
    let confirmed = json!({"input": {"folder": "root", "path": "nope"}, "confirmed": true});
    let (status, body) = call(&dispatcher, "file.remove", 1, &confirmed);
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["outcome"]["Error"]["code"], json!("not_found"));
}

#[test]
fn the_empty_lists_answer_with_empty_arrays() {
    let dispatcher = dispatcher(&storage()).unwrap();
    assert_eq!(
        success(&dispatcher, "backend.list", json!({})),
        json!({"backends": []})
    );
    assert_eq!(
        success(&dispatcher, "peer.list", json!({})),
        json!({"peers": []})
    );
    assert_eq!(
        success(&dispatcher, "policy.list", json!({})),
        json!({"policies": []})
    );
}
