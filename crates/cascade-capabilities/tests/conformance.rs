#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! A capability answers the same on every surface Herald serves it through (in process, over HTTP and over MCP), whether it succeeds, replays, or is refused.

use cascade_capabilities::{LOCAL_OWNER, Node, Ports, Reach, exposure, id, registry};
use herald::{
    DispatchError, Request, Resource, cancellation,
    runtime::{MemoryOperationStore, RunningLimit, Runtime, StoreBounds},
    service::Service,
    wire::ErrorCode,
};
use herald_conformance::{Case, Expect, assert_conforms};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const fn dead(_: &std::path::Path, _: u32) -> bool {
    false
}

/// A service over a node that has never run, kept at `nowhere`, so every read of it is deterministic.
async fn service(nowhere: PathBuf) -> Arc<Service> {
    let node = Arc::new(Node::new(nowhere, dead));
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = Arc::new(registry(&node, &ports).unwrap());
    let exposure = exposure(&dispatcher, Reach::Network);
    let (runtime, _) = Runtime::open_limited(
        dispatcher,
        Arc::new(MemoryOperationStore::bounded(
            // Records outlive the whole run: a key whose record has expired is a new key, so a short retention would turn the replay and conflict cases into reruns on a slow machine.
            StoreBounds::new(1_000, 3_600).unwrap(),
            ports,
        )),
        RunningLimit::new(64, 64, Duration::from_mins(10)).unwrap(),
    )
    .await
    .unwrap();
    Arc::new(Service::new(Arc::new(runtime), exposure))
}

fn case(
    name: &'static str,
    caller: &'static str,
    capability: &str,
    input: Value,
    expect: Expect,
) -> Case {
    Case {
        name,
        caller,
        capability: id(capability),
        input,
        key: None,
        expect,
    }
}

#[tokio::test]
async fn the_reads_answer_alike_in_process_over_http_and_over_mcp() {
    let cases = [
        case(
            "status of a node that never ran",
            LOCAL_OWNER,
            "node.status",
            json!({}),
            Expect::Success(json!({"running": false, "pid": null, "backends": []})),
        ),
        case(
            "no backends",
            LOCAL_OWNER,
            "backend.list",
            json!({}),
            Expect::Success(json!({"backends": []})),
        ),
        case(
            "no pins",
            LOCAL_OWNER,
            "pin.list",
            json!({}),
            Expect::Success(json!({"pins": []})),
        ),
        case(
            "a stranger cannot tell the capability exists",
            "stranger",
            "node.status",
            json!({}),
            Expect::Refused(ErrorCode::NotFound),
        ),
        case(
            "an input the contract does not allow",
            LOCAL_OWNER,
            "node.status",
            json!({"surprise": true}),
            Expect::Refused(ErrorCode::InvalidInput),
        ),
        Case {
            key: Some("k1"),
            ..case(
                "a change with an input the contract does not allow",
                LOCAL_OWNER,
                "pin.add",
                json!({"path_glob": "x", "surprise": true}),
                Expect::Refused(ErrorCode::InvalidInput),
            )
        },
        case(
            "a capability that acts on this host's own files is not offered to the network",
            LOCAL_OWNER,
            "adopt.plan",
            json!({"dir": "."}),
            Expect::Refused(ErrorCode::NotFound),
        ),
    ];
    assert_conforms(
        || service(PathBuf::from("/nonexistent/cascade-conformance")),
        &cases,
    )
    .await;
}

fn keyed(key: &'static str, case: Case) -> Case {
    Case {
        key: Some(key),
        ..case
    }
}

/// A directory of its own for each surface's node, so no surface sees what another changed.
fn fresh(root: &Path, next: &AtomicUsize) -> PathBuf {
    let dir = root.join(next.fetch_add(1, Ordering::Relaxed).to_string());
    std::fs::create_dir(&dir).unwrap();
    dir
}

#[tokio::test]
async fn changes_replay_conflict_and_ask_for_confirmation_alike_on_every_surface() {
    let pinned = json!({"path_glob": "a/**", "changed": true});
    let add = |name, path: &str, expect| {
        case(
            name,
            LOCAL_OWNER,
            "pin.add",
            json!({"path_glob": path}),
            expect,
        )
    };
    let cases = [
        keyed(
            "pin",
            add("a change succeeds", "a/**", Expect::Success(pinned.clone())),
        ),
        keyed(
            "pin",
            add(
                "the same key replays the recorded answer",
                "a/**",
                Expect::Success(pinned),
            ),
        ),
        keyed(
            "pin",
            add(
                "a key reused for another request",
                "b/**",
                Expect::Refused(ErrorCode::KeyConflict),
            ),
        ),
        keyed(
            "revoke",
            case(
                "a destructive change nobody confirmed",
                LOCAL_OWNER,
                "grant.revoke",
                json!({"id": 1}),
                Expect::Refused(ErrorCode::ConfirmationRequired),
            ),
        ),
        keyed(
            "stranger",
            case(
                "a stranger's change",
                "stranger",
                "pin.add",
                json!({"path_glob": "c/**"}),
                Expect::Refused(ErrorCode::NotFound),
            ),
        ),
    ];
    let root = tempfile::tempdir().unwrap();
    let next = AtomicUsize::new(0);
    assert_conforms(|| service(fresh(root.path(), &next)), &cases).await;
}

#[tokio::test]
async fn a_change_cancelled_before_it_starts_leaves_nothing_behind() {
    let root = tempfile::tempdir().unwrap();
    let node = Arc::new(Node::new(root.path().to_path_buf(), dead));
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = registry(&node, &ports).unwrap();
    let request = |name: &str, input| Request {
        capability: id(name),
        identity: LOCAL_OWNER.to_owned(),
        input,
        confirmed: true,
        confirmation: None,
        context: None,
        resource: Resource::Unscoped,
    };
    let (stop, cancel) = cancellation();
    stop.send(true).unwrap();
    let refused = dispatcher
        .dispatch(request("pin.add", json!({"path_glob": "a/**"})), cancel)
        .await;
    assert!(matches!(
        refused,
        Err(DispatchError::CancelledBeforeDispatch)
    ));
    let listed = dispatcher
        .dispatch(request("pin.list", json!({})), cancellation().1)
        .await
        .unwrap();
    assert_eq!(listed, herald::Outcome::Success(json!({"pins": []})));
}
