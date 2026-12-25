#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Capability-exchange round trip: a manager-side [`SyncEngine`] sends frames
//! to a target node's registry over loopback TCP and mutual TLS, in the
//! `capabilities` domain, and reads the target's answers.
//!
//! The target's registry is a double that echoes each frame with the token it
//! arrived with and records how its session was opened and closed, so the test
//! proves the transport's part: the domain is advertised only by a node that
//! serves a registry, the peer identity reaches the session, a
//! frame's token travels with it, and a session ends with its peer.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cascade_backend_p2p::index::FolderIndex;
use cascade_backend_p2p::protocol::CapabilityDomain;
use cascade_backend_p2p::sync::{CapabilityChannelError, Peer, SyncEngine};
use cascade_engine::manage::{CapabilityAnswers, CapabilityService, CapabilitySession, DeviceId};
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_engine::p2p::store::BlockStore;
use tempfile::TempDir;

/// Echoes `<token>:<frame>` and records the sessions it was asked to open.
#[derive(Default)]
struct Echo {
    opened: Mutex<Vec<String>>,
    closed: Arc<AtomicUsize>,
}

struct EchoSession {
    answers: Arc<dyn CapabilityAnswers>,
    closed: Arc<AtomicUsize>,
}

impl CapabilityService for Echo {
    fn open(
        &self,
        peer: &DeviceId,
        answers: Arc<dyn CapabilityAnswers>,
    ) -> Arc<dyn CapabilitySession> {
        self.opened.lock().unwrap().push(peer.as_str().to_owned());
        Arc::new(EchoSession {
            answers,
            closed: Arc::clone(&self.closed),
        })
    }
}

impl CapabilitySession for EchoSession {
    fn handle(&self, token: Option<String>, frame: Vec<u8>) {
        let mut answer = token.unwrap_or_default().into_bytes();
        answer.push(b':');
        answer.extend(frame);
        self.answers.send(answer);
    }

    fn close(&self) {
        self.closed.fetch_add(1, Ordering::SeqCst);
    }
}

fn make_engine() -> (TempDir, SyncEngine) {
    let dir = tempfile::tempdir().unwrap();
    let index = Arc::new(FolderIndex::open(&dir.path().join("index.db")).unwrap());
    let blocks = Arc::new(BlockStore::new(&dir.path().join("blocks")).unwrap());
    let identity = DeviceIdentity::load_or_generate(&dir.path().join("identity")).unwrap();
    let engine = SyncEngine::new("shared".to_owned(), index, blocks, identity);
    (dir, engine)
}

/// Connect `manager` to `target` over loopback and wait until both sides have
/// the other's handshake.
async fn connect(manager: &SyncEngine, target: &SyncEngine) -> String {
    let manager_id = manager.device_id().to_owned();
    let target_id = target.device_id().to_owned();
    target.trust(manager_id).await;
    manager.trust(target_id.clone()).await;
    let (cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let (addr, _task) = target
        .start_listener("127.0.0.1:0".parse().unwrap(), cancel_rx)
        .await
        .unwrap();
    // The listener stops when the sender drops, so it outlives the test body.
    std::mem::forget(cancel_tx);
    manager
        .connect_to(Peer {
            device_id: target_id.clone(),
            address: addr,
        })
        .await
        .unwrap();
    for _ in 0..200 {
        // Every node offers fences. Until its handshake is read, a session shows the domains every peer has.
        let domains = manager.peer_domains(&target_id).await;
        if domains.is_some_and(|domains| domains.contains(&CapabilityDomain::Fences)) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    target_id
}

#[tokio::test]
async fn a_peer_calls_the_registry_and_its_session_ends_with_it() {
    let (_manager_dir, manager) = make_engine();
    let (_target_dir, target) = make_engine();
    let echo = Arc::new(Echo::default());
    target.set_capability_service(echo.clone()).await;
    let target_id = connect(&manager, &target).await;

    let mut channel = manager.open_capability_channel(&target_id).await.unwrap();
    channel
        .send(Some("token".to_owned()), b"ping".to_vec())
        .unwrap();
    let answer = tokio::time::timeout(Duration::from_secs(10), channel.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(answer, b"token:ping");
    channel.send(None, b"again".to_vec()).unwrap();
    let answer = tokio::time::timeout(Duration::from_secs(10), channel.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(answer, b":again");

    // One session served both frames, and the transport vouched for the peer.
    assert_eq!(
        *echo.opened.lock().unwrap(),
        vec![manager.device_id().to_owned()],
    );

    // The peer's session ending closes the registry's session for it.
    manager.close().await;
    for _ in 0..200 {
        if echo.closed.load(Ordering::SeqCst) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(echo.closed.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_node_without_a_registry_does_not_offer_the_domain() {
    let (_manager_dir, manager) = make_engine();
    let (_target_dir, target) = make_engine();
    let target_id = connect(&manager, &target).await;

    assert_eq!(
        manager
            .open_capability_channel(&target_id)
            .await
            .unwrap_err(),
        CapabilityChannelError::Unsupported,
    );
    assert_eq!(
        manager.open_capability_channel("nobody").await.unwrap_err(),
        CapabilityChannelError::NotConnected,
    );
}
