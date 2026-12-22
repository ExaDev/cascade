#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{LOCAL_OWNER, Node, Ports, id, registry};
use cascade_engine::{
    db::StateDb,
    types::{CacheState, FileEntry, ItemId},
};
use herald::{
    DispatchError, Outcome, Request, Resource, cancellation,
    runtime::{MemoryOperationStore, RunningLimit, Runtime, StoreBounds},
};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc, time::Duration};
use tempfile::TempDir;

const fn dead(_: u32) -> bool {
    false
}

fn node(dir: &Path) -> Arc<Node> {
    Arc::new(Node::new(
        dir.join("state.db"),
        dir.join("cascade.pid"),
        dead,
    ))
}

fn request(name: &str, input: Value) -> Request {
    Request {
        capability: id(name),
        identity: LOCAL_OWNER.to_owned(),
        input,
        confirmed: false,
        confirmation: None,
        context: None,
        resource: Resource::Unscoped,
    }
}

async fn run(node: &Arc<Node>, name: &str, input: Value) -> Result<Outcome, DispatchError> {
    registry(node, &Arc::new(Ports::new(Arc::clone(node))))
        .unwrap()
        .dispatch(request(name, input), cancellation().1)
        .await
}

async fn succeeded(node: &Arc<Node>, name: &str, input: Value) -> Value {
    match run(node, name, input).await.unwrap() {
        Outcome::Success(value) => value,
        other => panic!("expected success, got {other:?}"),
    }
}

fn pins(dir: &Path) -> Vec<(String, bool)> {
    let mut found: Vec<_> = StateDb::open(&dir.join("state.db"))
        .unwrap()
        .list_pin_rules()
        .unwrap()
        .into_iter()
        .map(|rule| (rule.path_glob, rule.recursive))
        .collect();
    found.sort();
    found
}

#[tokio::test]
async fn pinning_adds_a_recursive_rule_once_and_unpinning_removes_it() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    assert_eq!(
        succeeded(&node, "pin.add", json!({"path_glob": "Photos"})).await,
        json!({"path_glob": "Photos", "changed": true})
    );
    // The default is recursive, as the command line has always pinned.
    assert_eq!(pins(dir.path()), [("Photos".to_owned(), true)]);
    assert_eq!(
        succeeded(&node, "pin.add", json!({"path_glob": "Photos"})).await,
        json!({"path_glob": "Photos", "changed": false})
    );
    assert_eq!(
        succeeded(
            &node,
            "pin.add",
            json!({"path_glob": "notes.md", "recursive": false})
        )
        .await,
        json!({"path_glob": "notes.md", "changed": true})
    );
    assert_eq!(
        succeeded(&node, "pin.remove", json!({"path_glob": "Photos"})).await,
        json!({"path_glob": "Photos", "changed": true})
    );
    assert_eq!(
        succeeded(&node, "pin.remove", json!({"path_glob": "Photos"})).await,
        json!({"path_glob": "Photos", "changed": false})
    );
    assert_eq!(pins(dir.path()), [("notes.md".to_owned(), false)]);
    // The pin shows up in the read that lists them.
    let listed = succeeded(&node, "pin.list", json!({})).await;
    assert_eq!(listed["pins"][0]["path_glob"], "notes.md");
}

#[tokio::test]
async fn warming_pins_and_a_bad_input_is_refused_before_anything_runs() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    assert_eq!(
        succeeded(&node, "cache.warm", json!({"path_glob": "Docs"})).await,
        json!({"path_glob": "Docs"})
    );
    assert_eq!(pins(dir.path()), [("Docs".to_owned(), true)]);
    for (name, input) in [
        ("pin.add", json!({"path_glob": ""})),
        ("pin.add", json!({"path_glob": "x", "surprise": 1})),
        ("pin.remove", json!({})),
        ("cache.clear", json!({"path": ""})),
    ] {
        let refused = run(&node, name, input.clone()).await;
        assert!(
            matches!(refused, Err(DispatchError::InvalidInput(_))),
            "{name} {input}: {refused:?}"
        );
    }
    assert_eq!(pins(dir.path()), [("Docs".to_owned(), true)]);
}

fn seed_file(db: &StateDb, name: &str, state: CacheState) {
    let id = ItemId::new("test", name);
    let entry = FileEntry::file(id.clone(), ItemId::new("test", "root"), name.to_owned());
    db.upsert_file(&entry).unwrap();
    db.update_cache_state(&id, state).unwrap();
}

#[tokio::test]
async fn clearing_reverts_a_path_and_what_is_beneath_it_and_nothing_that_only_shares_its_prefix() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.register_backend("test", "local", "Test", None, None)
        .unwrap();
    for (name, state) in [
        ("foo/bar", CacheState::Cached),
        ("foo/bar/baz", CacheState::Pinned),
        ("foo/barbaz", CacheState::Cached),
        ("other", CacheState::Cached),
    ] {
        seed_file(&db, name, state);
    }
    drop(db);
    let node = node(dir.path());
    succeeded(&node, "pin.add", json!({"path_glob": "foo/bar"})).await;

    assert_eq!(
        succeeded(&node, "cache.clear", json!({"path": "foo/bar"})).await,
        json!({"path": "foo/bar", "cleared": 2})
    );
    // The pin went with it, so the worker will not fetch the files again.
    assert!(pins(dir.path()).is_empty());
    let usage = succeeded(&node, "cache.stats", json!({})).await;
    assert_eq!(usage["cached"], 2);
    assert_eq!(usage["online"], 2);
}

#[tokio::test]
async fn eviction_reports_what_it_gave_back_and_a_node_that_never_ran_has_nothing_to_evict() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let nothing = succeeded(&node, "cache.evict", json!({})).await;
    assert_eq!(nothing["evicted"], 0);
    // Stats on a node that never started read as empty and create nothing.
    let empty = TempDir::new().unwrap();
    let never = self::node(empty.path());
    assert_eq!(
        succeeded(&never, "cache.stats", json!({})).await["pinned"],
        0
    );
    assert!(!empty.path().join("state.db").exists());
}

#[tokio::test]
async fn through_the_durable_runtime_a_retry_with_the_same_key_does_not_pin_twice() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = Arc::new(registry(&node, &ports).unwrap());
    let (runtime, _) = Runtime::open_limited(
        dispatcher,
        Arc::new(MemoryOperationStore::bounded(
            StoreBounds::new(100, 1).unwrap(),
            ports,
        )),
        RunningLimit::new(8, 8, Duration::from_mins(1)).unwrap(),
    )
    .await
    .unwrap();
    let first = runtime
        .submit(
            request("pin.add", json!({"path_glob": "Photos"})),
            "k1".into(),
            cancellation().1,
        )
        .await;
    assert_eq!(
        first.result,
        Ok(Outcome::Success(
            json!({"path_glob": "Photos", "changed": true})
        ))
    );
    // The same key replays the recorded outcome and does not run the handler again, which would answer that nothing changed.
    let replay = runtime
        .submit(
            request("pin.add", json!({"path_glob": "Photos"})),
            "k1".into(),
            cancellation().1,
        )
        .await;
    assert_eq!(replay.result, first.result);
    assert_eq!(pins(dir.path()).len(), 1);
}
