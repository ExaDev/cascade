#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! Each read answers the same on every surface Herald serves it through: in process, over HTTP and over MCP. The HTTP surface is not served to a caller yet, so it is exposed here only for the harness.

use cascade_capabilities::{LOCAL_OWNER, Node, Ports, id, registry};
use herald::{
    exposure::{Exposure, Surface},
    runtime::{MemoryOperationStore, RunningLimit, Runtime, StoreBounds},
    service::Service,
    wire::ErrorCode,
};
use herald_conformance::{Case, Expect, assert_conforms};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc, time::Duration};

const fn dead(_: u32) -> bool {
    false
}

/// A node that has never run: its files do not exist, so every read is deterministic and creates nothing.
async fn service() -> Arc<Service> {
    let nowhere = PathBuf::from("/nonexistent/cascade-conformance");
    let node = Arc::new(Node::new(
        nowhere.join("state.db"),
        nowhere.join("cascade.pid"),
        dead,
    ));
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = Arc::new(registry(&node, &ports).unwrap());
    let exposure = dispatcher
        .contracts()
        .fold(Exposure::none(), |exposure, contract| {
            [Surface::Api, Surface::Mcp]
                .into_iter()
                .fold(exposure, |exposure, surface| {
                    exposure.allow(surface, contract.id.clone())
                })
        });
    let (runtime, _) = Runtime::open_limited(
        dispatcher,
        Arc::new(MemoryOperationStore::bounded(
            StoreBounds::new(1_000, 1).unwrap(),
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
        case(
            "a plan with an input the contract does not allow",
            LOCAL_OWNER,
            "adopt.plan",
            json!({"dir": ".", "surprise": true}),
            Expect::Refused(ErrorCode::InvalidInput),
        ),
    ];
    assert_conforms(service, &cases).await;
}
