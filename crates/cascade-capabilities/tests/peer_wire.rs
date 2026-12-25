#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! The registry served over the node protocol, end to end: one node dials another over loopback and mutual TLS, and the capability it calls is authorised as the device the handshake proved.

mod common;

use cascade_backend_p2p::{
    index::FolderIndex,
    sync::{Peer, SyncEngine},
};
use cascade_capabilities::{Ports, Reach, exposure, id, peer::PeerService, registry};
use cascade_engine::manage::{Capability, Scope};
use cascade_engine::p2p::{identity::DeviceIdentity, store::BlockStore};
use common::{held, node};
use herald::{
    frames::{ClientFrame, ServerFrame},
    runtime::{MemoryOperationStore, RunningLimit, Runtime, StoreBounds},
    service::Service,
    wire::ErrorCode,
};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tempfile::TempDir;

fn engine(dir: &TempDir) -> SyncEngine {
    let index = Arc::new(FolderIndex::open(&dir.path().join("index.db")).unwrap());
    let blocks = Arc::new(BlockStore::new(&dir.path().join("blocks")).unwrap());
    let identity = DeviceIdentity::load_or_generate(&dir.path().join("identity")).unwrap();
    SyncEngine::new("shared".to_owned(), index, blocks, identity)
}

#[tokio::test]
async fn a_peer_calls_a_capability_over_the_node_protocol_as_the_device_it_proved() {
    let manager_dir = TempDir::new().unwrap();
    let target_dir = TempDir::new().unwrap();
    let manager = engine(&manager_dir);
    let target = engine(&target_dir);
    let manager_id = manager.device_id().to_owned();
    let target_id = target.device_id().to_owned();

    // The target grants the manager status:read and nothing else.
    let node = node(target_dir.path());
    let db = cascade_engine::db::StateDb::open(&target_dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(&manager_id, Capability::StatusRead, Scope::Node))
        .unwrap();
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = Arc::new(registry(&node, &ports).unwrap());
    let exposure = exposure(&dispatcher, Reach::Network);
    let (runtime, _) = Runtime::open_limited(
        dispatcher,
        Arc::new(MemoryOperationStore::bounded(
            StoreBounds::new(1_000, 3_600).unwrap(),
            ports,
        )),
        RunningLimit::new(64, 64, Duration::from_mins(10)).unwrap(),
    )
    .await
    .unwrap();
    let service = Arc::new(Service::new(Arc::new(runtime), exposure));
    target
        .set_capability_service(Arc::new(PeerService::new(node, service)))
        .await;

    target.trust(manager_id).await;
    manager.trust(target_id.clone()).await;
    let (_cancel, cancel_rx) = tokio::sync::watch::channel(false);
    let (address, _task) = target
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();
    manager
        .connect_to(Peer {
            device_id: target_id.clone(),
            address,
        })
        .await
        .unwrap();
    let mut channel = loop {
        match manager.open_capability_channel(&target_id).await {
            Ok(channel) => break channel,
            Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    };

    let call = |request, capability| {
        serde_json::to_vec(&ClientFrame::Call {
            id: request,
            capability: id(capability),
            payload: json!({"input": {}}),
        })
        .unwrap()
    };
    channel.send(None, call(1, "node.status")).unwrap();
    let frame = recv(&mut channel).await;
    assert!(
        matches!(frame, ServerFrame::Result { id: 1, .. }),
        "{frame:?}"
    );

    // What the grant does not cover is not there, as over any other surface.
    channel.send(None, call(2, "cache.clear")).unwrap();
    let frame = recv(&mut channel).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 2, error } if error.code == ErrorCode::NotFound),
        "{frame:?}"
    );
}

async fn recv(channel: &mut cascade_backend_p2p::sync::CapabilityChannel) -> ServerFrame {
    let bytes = tokio::time::timeout(Duration::from_secs(10), channel.recv())
        .await
        .expect("an answer within the wait")
        .expect("the connection is open");
    serde_json::from_slice(&bytes).unwrap()
}
