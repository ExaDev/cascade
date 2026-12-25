#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Two devices that can only meet at a relay: neither listens, so neither can be dialled. They share data through a real `cascade-relay` as they would directly, by the same grants and group membership, and the relay reads none of it.

mod p2p_harness;
#[path = "../../membership/tests/pool/mod.rs"]
mod pool;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cascade_backend_p2p::ConfiguredPeer;
use cascade_engine::backend::{Backend, MountedBackend, NullBackend};
use cascade_engine::engine::{Engine, EngineConfig, NativeEngine};
use cascade_engine::manage::command::{ManageCommand, ManageErrorKind, ManageResult, ManageScope};
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_membership::Membership;
use cascade_relay_server::config::RelayConfig;
use cascade_relay_server::server::{RelayHandle, spawn};
use p2p_harness::{FOLDER, Node, RelayedNode, assert_eventually};
use pool::{ManualClock, Pool};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

const SECRET: [u8; 32] = [7; 32];

/// A relay that serves nobody until [`Relay::open`], with a tap in front of it that keeps what it sends to its clients. That direction is not masked by the WebSocket protocol, and whatever one client sends the relay sends to the other.
struct Relay {
    address: SocketAddr,
    forwarded: Arc<Mutex<Vec<u8>>>,
    opened: watch::Sender<bool>,
    _server: RelayHandle,
}

impl Relay {
    async fn start() -> Self {
        let server = spawn(RelayConfig {
            bind: "127.0.0.1:0".parse().unwrap(),
            shared_secret: SECRET,
            session_timeout: Duration::from_mins(1),
            max_sessions: 16,
            metrics_bind: None,
            announce_bind: None,
        })
        .await
        .unwrap();
        let tap = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = tap.local_addr().unwrap();
        let forwarded = Arc::new(Mutex::new(Vec::new()));
        let (target, kept) = (server.local_addr, Arc::clone(&forwarded));
        let (opened, open) = watch::channel(false);
        tokio::spawn(async move {
            loop {
                let (client, _) = tap.accept().await.unwrap();
                let (kept, mut open) = (Arc::clone(&kept), open.clone());
                tokio::spawn(async move {
                    // The sender goes with the test.
                    if open.wait_for(|open| *open).await.is_err() {
                        return;
                    }
                    let relay = TcpStream::connect(target).await.unwrap();
                    let (mut from_client, mut to_client) = client.into_split();
                    let (mut from_relay, mut to_relay) = relay.into_split();
                    let down = async {
                        let mut buffer = vec![0; 64 * 1024];
                        while let Ok(count @ 1..) = from_relay.read(&mut buffer).await {
                            kept.lock().unwrap().extend_from_slice(&buffer[..count]);
                            if to_client.write_all(&buffer[..count]).await.is_err() {
                                break;
                            }
                        }
                    };
                    tokio::select! {
                        _ = tokio::io::copy(&mut from_client, &mut to_relay) => {}
                        () = down => {}
                    }
                });
            }
        });
        Self {
            address,
            forwarded,
            opened,
            _server: server,
        }
    }

    /// Let the nodes meet. A test wires them first: a session from before a node had its authority is ended and replaced when it gets it, which would drop a request made on it.
    fn open(&self) {
        self.opened.send_replace(true);
    }

    fn saw(&self, needle: &[u8]) -> bool {
        self.forwarded
            .lock()
            .unwrap()
            .windows(needle.len())
            .any(|window| window == needle)
    }

    /// Open a node with each of `identities` in [`FOLDER`], each knowing the others' ids and an address nobody listens at.
    fn nodes<const N: usize>(&self, identities: &[DeviceIdentity; N], owner: usize) -> Vec<Node> {
        (0..N)
            .map(|at| {
                let peers = (0..N)
                    // The guests only know the owner, so that nothing reaches one through another.
                    .filter(|peer| *peer != at && (at == owner || *peer == owner))
                    .map(|peer| ConfiguredPeer {
                        device_id: identities[peer].device_id.clone(),
                        address: "127.0.0.1:1".to_owned(),
                        name: None,
                    })
                    .collect();
                Node::through_relay(RelayedNode {
                    name: &format!("node-{at}"),
                    folder: FOLDER,
                    identity: &identities[at],
                    peers,
                    relay: self.address,
                    secret: SECRET,
                })
            })
            .collect()
    }
}

fn identities<const N: usize>() -> [DeviceIdentity; N] {
    std::array::from_fn(|_| DeviceIdentity::generate().unwrap())
}

fn engine(dir: &tempfile::TempDir) -> Arc<NativeEngine> {
    Arc::new(
        Engine::new(EngineConfig {
            db_path: dir.path().join("state.db"),
            mount_point: PathBuf::from("/tmp/relayed-peer-mount"),
            backends: vec![MountedBackend::at_default(
                "null",
                Arc::new(NullBackend::new("null")),
            )],
            cache_dir: None,
            enable_p2p: false,
            p2p_data_dir: None,
            p2p_posture: None,
            p2p_relay_endpoints: Vec::new(),
            p2p_relay_shared_secret: None,
            backend_factory: None,
        })
        .unwrap(),
    )
}

fn grant(engine: &NativeEngine, peer: &str, capability: Capability) -> i64 {
    engine
        .db()
        .insert_grant(&Grant {
            grantee: DeviceId::new(peer),
            capability,
            scope: Scope::folder(FOLDER),
            granted_by: DeviceId::new("OWNER"),
            expires: None,
        })
        .unwrap()
}

/// Let `peer` read the node's status, which is a management command.
fn grant_status(engine: &NativeEngine, peer: &str) {
    engine
        .db()
        .insert_grant(&Grant {
            grantee: DeviceId::new(peer),
            capability: Capability::StatusRead,
            scope: Scope::Node,
            granted_by: DeviceId::new("OWNER"),
            expires: None,
        })
        .unwrap();
}

/// Whether `node` answers `peer`'s request for its status, sent on the session they have. Anything but an answer or a refusal of the authority fails.
async fn status_answered(peer: &Node, node: &Node) -> bool {
    let sync = peer.backend.sync();
    let answer = sync
        .send_manage_request(
            &node.id(),
            ManageCommand::StatusRead,
            ManageScope::Node,
            None,
        )
        .await
        .unwrap();
    assert!(!sync.has_direct_peer(&node.id()).await);
    match answer {
        ManageResult::Ok { .. } => true,
        ManageResult::Err {
            kind: ManageErrorKind::Unauthorised,
            message,
        } => {
            assert_ne!(message, "node is not accepting remote management");
            false
        }
        other => panic!("{other:?}"),
    }
}

async fn assert_relayed(a: &Node, b: &Node) {
    assert_eventually("the two to meet at the relay", || async {
        a.backend.sync().has_peer(&b.id()).await && b.backend.sync().has_peer(&a.id()).await
    })
    .await;
    assert!(!a.backend.sync().has_direct_peer(&b.id()).await);
}

/// The content of `path`, or `None` while it cannot be read.
async fn bytes(node: &Node, path: &str) -> Option<Vec<u8>> {
    let entry = node.backend.metadata(path.as_ref()).await.ok()?;
    node.backend.download(&entry).await.ok()
}

/// Content that is not repeated, `len` bytes of it.
fn content(seed: u32, len: usize) -> Vec<u8> {
    let mut state = seed;
    std::iter::repeat_with(|| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state.to_be_bytes()[0]
    })
    .take(len)
    .collect()
}

#[tokio::test]
async fn files_cross_a_relay_both_ways_and_the_relay_reads_none_of_them() {
    let relay = Relay::start().await;
    let ids = identities::<2>();
    let nodes = relay.nodes(&ids, 0);
    let [owner, guest] = &nodes[..] else {
        panic!("two nodes");
    };
    let states = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    for (node, state) in nodes.iter().zip(&states) {
        node.backend.set_data_authority(engine(state)).await;
    }
    relay.open();
    assert_relayed(owner, guest).await;

    // One is more than an end takes in at once. The other is small, since unoptimised builds seal slowly.
    let (theirs, ours) = (content(1, 4 * 1024 * 1024 + 1), content(2, 256 * 1024));
    owner.put_bytes("from-owner.bin", &theirs).await;
    guest.put_bytes("from-guest.bin", &ours).await;
    assert_eventually("each to read the other's file", || async {
        bytes(guest, "from-owner.bin").await.as_ref() == Some(&theirs)
            && bytes(owner, "from-guest.bin").await.as_ref() == Some(&ours)
    })
    .await;

    let names = [&b"from-owner.bin"[..], &b"from-guest.bin"[..]];
    for hidden in [&theirs[..32], &ours[..32]].into_iter().chain(names) {
        assert!(!relay.saw(hidden));
    }
    // The search does find what is sent in the clear.
    assert!(relay.saw(&ids[0].cert_der().unwrap()));
}

#[tokio::test]
async fn a_restricted_peer_reads_through_a_relay_only_what_it_is_granted() {
    let relay = Relay::start().await;
    let ids = identities::<3>();
    let nodes = relay.nodes(&ids, 0);
    let [owner, granted, ungranted] = &nodes[..] else {
        panic!("three nodes");
    };
    let state = tempfile::tempdir().unwrap();
    let engine = engine(&state);
    for peer in [granted, ungranted] {
        engine
            .db()
            .restrict_peer(&peer.id(), chrono::Utc::now())
            .unwrap();
        peer.backend.set_data_plane_ready(true);
    }
    let share = grant(&engine, &granted.id(), Capability::DataRead);
    grant_status(&engine, &granted.id());
    owner.backend.set_manage_dispatch(engine.clone()).await;
    owner.backend.set_data_authority(engine.clone()).await;
    relay.open();
    assert_relayed(owner, granted).await;
    assert_relayed(owner, ungranted).await;
    assert!(status_answered(granted, owner).await);
    assert!(!status_answered(ungranted, owner).await);

    owner.put("read.txt", "shared").await;
    owner.put("unread.txt", "never fetched").await;
    assert_eventually("the granted peer to read", || async {
        granted.read("read.txt").await.as_deref() == Some("shared")
            && granted.has("unread.txt").await
    })
    .await;
    assert!(!granted.holds_blocks("unread.txt"));
    assert_eq!(ungranted.names().await, Vec::<String>::new());
    // It was given one direction.
    granted.put("pushed.txt", "from the guest").await;
    assert_eventually("the owner to set the guest's file aside", || async {
        engine.db().quarantine_count(FOLDER, &granted.id()).unwrap() == 1
    })
    .await;
    assert!(!owner.has("pushed.txt").await);

    // Withdrawn on the open session.
    assert!(engine.db().revoke_grant(share).unwrap());
    owner.put("later.txt", "after the withdrawal").await;
    assert_eq!(granted.read("unread.txt").await, None);
    assert!(!granted.has("later.txt").await);

    // The refusals were the authority's: with a grant the session of the peer that had none carries the folder.
    grant(&engine, &ungranted.id(), Capability::DataRead);
    owner.put("nudge.txt", "again").await;
    assert_eventually("the peer granted last to read", || async {
        ungranted.read("later.txt").await.as_deref() == Some("after the withdrawal")
    })
    .await;
    assert!(!granted.has("later.txt").await);
}

#[tokio::test]
async fn a_member_removed_from_the_group_is_refused_through_a_relay() {
    let relay = Relay::start().await;
    let ids = identities::<3>();
    let nodes = relay.nodes(&ids, 0);
    // The friend is in no group and not restricted. It shows how far the owner's rows have got.
    let [owner, member, friend] = &nodes[..] else {
        panic!("three nodes");
    };
    let state = tempfile::tempdir().unwrap();
    let engine = engine(&state);
    let clock = ManualClock::new();
    let group = Pool::new(clock.clone()).await;
    let membership = Arc::new(Membership::with_clock(state.path(), clock.clone()));
    let id = group.id().await;
    let linked = membership.link(&ids[1].cert_pem, &id, None).await.unwrap();
    group.admit(&linked.key_id).await;
    for import in [group.records().await, group.statement().await] {
        membership.import(&id, &import).await.unwrap();
    }
    grant(&engine, &member.id(), Capability::DataRead);
    engine.wire_membership(membership.clone());
    owner.backend.set_data_authority(engine.clone()).await;
    owner.backend.set_manage_dispatch(engine.clone()).await;
    grant_status(&engine, &member.id());
    for guest in [member, friend] {
        guest.backend.set_data_plane_ready(true);
    }
    relay.open();
    for guest in [member, friend] {
        assert_relayed(owner, guest).await;
    }
    assert!(status_answered(member, owner).await);

    owner.put("read.txt", "for members").await;
    owner.put("unread.txt", "never fetched").await;
    assert_eventually("the member to read", || async {
        member.read("read.txt").await.as_deref() == Some("for members")
            && member.has("unread.txt").await
    })
    .await;

    let removal = group.remove(&linked.key_id).await;
    membership.import(&id, &removal).await.unwrap();
    owner.put("later.txt", "after the removal").await;
    assert_eventually("the friend to learn of the later file", || async {
        friend.has("later.txt").await
    })
    .await;
    assert!(!status_answered(member, owner).await);
    assert_eq!(member.read("unread.txt").await, None);
    assert!(!member.has("later.txt").await);
    // Its session is still up and its grant still there: it is the removal that refuses it.
    assert!(member.backend.sync().has_peer(&owner.id()).await);
    assert_eq!(engine.db().list_data_grants().unwrap().len(), 1);
}
