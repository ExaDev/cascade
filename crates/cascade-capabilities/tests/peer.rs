#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! A peer's frames reach the registry as the peer the transport named, never as anyone its frames name, and only when the transport proved who it is.

mod common;

use cascade_capabilities::{Node, Ports, Reach, exposure, id, peer::PeerService, registry};
use cascade_engine::manage::{
    Capability, CapabilityAnswers, CapabilityService, CapabilitySession, DeviceId, Scope,
};
use common::{held, node, node_and_engine_with_folders};
use herald::{
    frames::{ClientFrame, ServerFrame},
    runtime::{MemoryOperationStore, RunningLimit, Runtime, StoreBounds},
    service::Service,
    wire::ErrorCode,
};
use serde_json::json;
use std::{path::Path, sync::Arc, time::Duration};
use tempfile::TempDir;
use tokio::sync::mpsc;

/// Collects what a session sends to the peer.
struct Inbox(mpsc::UnboundedSender<Vec<u8>>);

impl CapabilityAnswers for Inbox {
    fn send(&self, frame: Vec<u8>) -> bool {
        self.0.send(frame).is_ok()
    }
}

async fn service(node: &Arc<Node>) -> PeerService {
    let ports = Arc::new(Ports::new(Arc::clone(node)));
    let dispatcher = Arc::new(registry(node, &ports).unwrap());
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
    PeerService::new(
        Arc::clone(node),
        Arc::new(Service::new(Arc::new(runtime), exposure)),
    )
}

fn open(
    service: &PeerService,
    peer: &str,
    verified: bool,
) -> (Arc<dyn CapabilitySession>, mpsc::UnboundedReceiver<Vec<u8>>) {
    let (tx, rx) = mpsc::unbounded_channel();
    (
        service.open(&DeviceId::new(peer), verified, Arc::new(Inbox(tx))),
        rx,
    )
}

fn status_call(request: u64) -> Vec<u8> {
    serde_json::to_vec(&ClientFrame::Call {
        id: request,
        capability: id("node.status"),
        payload: json!({"input": {}}),
    })
    .unwrap()
}

async fn answer(inbox: &mut mpsc::UnboundedReceiver<Vec<u8>>) -> ServerFrame {
    let bytes = tokio::time::timeout(Duration::from_secs(10), inbox.recv())
        .await
        .expect("an answer within the wait")
        .expect("the session is open");
    serde_json::from_slice(&bytes).unwrap()
}

fn grant_status(dir: &Path, device: &str) {
    let db = cascade_engine::db::StateDb::open(&dir.join("state.db")).unwrap();
    db.insert_grant(&held(device, Capability::StatusRead, Scope::Node))
        .unwrap();
}

#[tokio::test]
async fn a_verified_peer_uses_what_its_grants_allow_and_nothing_else() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    grant_status(dir.path(), "reader");
    let service = service(&node).await;

    let (session, mut inbox) = open(&service, "reader", true);
    session.handle(None, status_call(7));
    let ServerFrame::Result { id: request, body } = answer(&mut inbox).await else {
        panic!("a peer holding status:read reads the status");
    };
    assert_eq!(request, 7);
    assert_eq!(
        body["outcome"]["Success"]["running"],
        json!(false),
        "{body}"
    );

    // A peer holding nothing is told the capability is not there, as over any other surface.
    let (session, mut inbox) = open(&service, "stranger", true);
    session.handle(None, status_call(8));
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 8, error } if error.code == ErrorCode::NotFound),
        "{frame:?}"
    );
}

#[tokio::test]
async fn a_peer_the_transport_did_not_verify_is_refused_every_frame() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    // The identity it claims is a granted one, which is the point: a claim is not proof.
    grant_status(dir.path(), "reader");
    let service = service(&node).await;

    let (session, mut inbox) = open(&service, "reader", false);
    session.handle(None, status_call(3));
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 3, error } if error.code == ErrorCode::Unauthenticated),
        "{frame:?}"
    );
}

#[tokio::test]
async fn a_token_that_does_not_verify_and_a_frame_that_cannot_be_read_are_refused() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let service = service(&node).await;
    let (session, mut inbox) = open(&service, "reader", true);

    session.handle(Some("{\"not\":\"a token\"}".to_owned()), status_call(4));
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 4, error } if error.code == ErrorCode::Unauthenticated),
        "{frame:?}"
    );

    session.handle(None, br#"{"id": 5, "type": "no_such_frame"}"#.to_vec());
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 5, error } if error.code == ErrorCode::BadRequest),
        "{frame:?}"
    );
}

#[tokio::test]
async fn a_closed_session_answers_nothing_more() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    grant_status(dir.path(), "reader");
    let service = service(&node).await;
    let (session, mut inbox) = open(&service, "reader", true);
    session.close();
    session.handle(None, status_call(9));
    // The worker ends when the session closes and the relay ends with it, so the inbox reports the end rather than an answer.
    let ended = tokio::time::timeout(Duration::from_secs(10), inbox.recv())
        .await
        .expect("the relay to end");
    assert!(ended.is_none(), "{ended:?}");
}

#[tokio::test]
async fn a_token_the_node_issued_to_the_peer_authorises_it_and_a_revoked_one_does_not() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let service = service(&node).await;
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    let token = |bearer: &str, id: &str| {
        cascade_engine::manage::token::CapabilityToken::issue(
            id,
            &common::node_identity(),
            &DeviceId::new(bearer),
            Capability::StatusRead,
            Scope::Node,
            chrono::Utc::now() + chrono::Duration::hours(1),
        )
        .unwrap()
    };

    // The peer holds no grant of its own, so the token is all it has.
    let good = token("holder", "good");
    let (session, mut inbox) = open(&service, "holder", true);
    session.handle(Some(serde_json::to_string(&good).unwrap()), status_call(1));
    assert!(matches!(
        answer(&mut inbox).await,
        ServerFrame::Result { id: 1, .. }
    ));

    // A token names its bearer, so another peer presenting it gains nothing.
    let (session, mut inbox) = open(&service, "thief", true);
    session.handle(Some(serde_json::to_string(&good).unwrap()), status_call(2));
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 2, error } if error.code == ErrorCode::Unauthenticated),
        "{frame:?}"
    );

    // Revocation reaches the next peer that presents it.
    let revoked = token("holder", "revoked");
    db.insert_token(&revoked, chrono::Utc::now()).unwrap();
    db.revoke_token("revoked", chrono::Utc::now()).unwrap();
    let (session, mut inbox) = open(&service, "holder", true);
    session.handle(
        Some(serde_json::to_string(&revoked).unwrap()),
        status_call(3),
    );
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 3, error } if error.code == ErrorCode::Unauthenticated),
        "{frame:?}"
    );
}

#[tokio::test]
async fn a_token_revoked_while_a_connection_is_open_stops_authorising_it() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let service = service(&node).await;
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    let token = cascade_engine::manage::token::CapabilityToken::issue(
        "held",
        &common::node_identity(),
        &DeviceId::new("holder"),
        Capability::StatusRead,
        Scope::Node,
        chrono::Utc::now() + chrono::Duration::hours(1),
    )
    .unwrap();
    db.insert_token(&token, chrono::Utc::now()).unwrap();

    let (session, mut inbox) = open(&service, "holder", true);
    let presented = serde_json::to_string(&token).unwrap();
    session.handle(Some(presented.clone()), status_call(1));
    assert!(matches!(
        answer(&mut inbox).await,
        ServerFrame::Result { id: 1, .. }
    ));

    // The same connection asks again after the revocation.
    db.revoke_token("held", chrono::Utc::now()).unwrap();
    session.handle(Some(presented), status_call(2));
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 2, .. }),
        "{frame:?}"
    );
}

#[tokio::test]
async fn a_subscription_tells_a_peer_nothing_more_once_its_group_does_not_admit_it() {
    let dir = TempDir::new().unwrap();
    let (node, engine) = node_and_engine_with_folders(dir.path(), &["vault"], &[]);
    grant_status(dir.path(), "guest");
    let service = service(&node).await;
    let (session, mut inbox) = open(&service, "guest", true);
    session.handle(
        None,
        serde_json::to_vec(&ClientFrame::Subscribe {
            id: 3,
            capability: id("sync.progress"),
            input: json!({}),
        })
        .unwrap(),
    );
    assert!(matches!(
        answer(&mut inbox).await,
        ServerFrame::Event { id: 3, .. }
    ));
    engine.change_feed().record("vault", &[]);
    assert!(matches!(
        answer(&mut inbox).await,
        ServerFrame::Event { id: 3, .. }
    ));

    let link = cascade_engine::db::PeerLink {
        peer_device: "guest".to_owned(),
        group_id: "ab".repeat(32),
        key_id: "cd".repeat(32),
        device_certificate: None,
    };
    engine.db().link_peer(&link, chrono::Utc::now()).unwrap();
    engine.change_feed().record("vault", &[]);
    let frame = answer(&mut inbox).await;
    assert!(
        matches!(&frame, ServerFrame::Error { id: 3, error } if error.code == ErrorCode::NotFound),
        "{frame:?}"
    );
}
