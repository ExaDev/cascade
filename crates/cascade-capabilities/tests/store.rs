#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! The store as peers reach it: each node dials the others over loopback and mutual TLS, and what a peer may do is decided for the device the handshake proved.

mod common;
#[path = "../../membership/tests/pool/mod.rs"]
mod pool;

use async_trait::async_trait;
use cascade_backend_p2p::{
    ConfiguredPeer, P2pBackend, P2pBackendConfig,
    index::FolderIndex,
    sync::{CapabilityChannel, CapabilityChannelError, Peer, SyncEngine},
};
use cascade_capabilities::{
    LOCAL_OWNER, Node, Ports, Reach, exposure, id,
    peer::PeerService,
    registry,
    store::{Frames, PeerHolder},
};
use cascade_engine::manage::{Capability, Scope};
use cascade_engine::p2p::{identity::DeviceIdentity, store::BlockStore};
use cascade_peer_store::{ContentKey, Copies, Holder, HolderError, Packed, fetch, place};
use cascade_relay_server::{config::RelayConfig, server::spawn};
use common::{call, device, held, node, run, succeeded};
use data_encoding::BASE64;
use herald::{
    DispatchError, Outcome,
    exposure::Surface,
    frames::{ClientFrame, ServerFrame},
    runtime::{MemoryOperationStore, RunningLimit, Runtime, StoreBounds},
    service::Service,
};
use pool::{ManualClock, Pool};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc, time::Duration};
use tempfile::TempDir;
use tokio::sync::watch;

struct Channel(CapabilityChannel);

#[async_trait]
impl Frames for Channel {
    fn send(&self, frame: Vec<u8>) -> Result<(), String> {
        self.0.send(None, frame).map_err(|error| error.to_string())
    }

    async fn recv(&mut self) -> Option<Vec<u8>> {
        self.0.recv().await
    }
}

/// The registry of `node` as its daemon offers it to peers.
async fn offered(node: &Arc<Node>) -> Arc<PeerService> {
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
    let service = Arc::new(Service::new(Arc::new(runtime), exposure));
    Arc::new(PeerService::new(Arc::clone(node), service))
}

/// A machine with a peer transport, and the capability registry served over it.
struct Machine {
    dir: TempDir,
    engine: SyncEngine,
    node: Arc<Node>,
    identity: DeviceIdentity,
    stop: watch::Sender<bool>,
}

impl Machine {
    async fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let index = Arc::new(FolderIndex::open(&dir.path().join("index.db")).unwrap());
        let blocks = Arc::new(BlockStore::new(&dir.path().join("blocks")).unwrap());
        let identity = DeviceIdentity::load_or_generate(&dir.path().join("identity")).unwrap();
        let engine = SyncEngine::new("shared".to_owned(), index, blocks, identity.clone());
        let node = node(dir.path());
        engine.set_capability_service(offered(&node).await).await;
        Self {
            dir,
            engine,
            node,
            identity,
            stop: watch::channel(false).0,
        }
    }

    fn id(&self) -> String {
        self.engine.device_id().to_owned()
    }

    /// A capability that this machine's operator calls.
    async fn local(&self, name: &str, input: Value) -> Value {
        succeeded(run(&self.node, call(None, LOCAL_OWNER, name, input)).await)
    }

    async fn dial(&self, other: &Self) -> CapabilityChannel {
        other.engine.trust(self.id()).await;
        self.engine.trust(other.id()).await;
        let (address, _) = other
            .engine
            .start_listener("127.0.0.1:0".parse().unwrap(), other.stop.subscribe())
            .await
            .unwrap();
        self.engine
            .connect_to(Peer {
                device_id: other.id(),
                address,
            })
            .await
            .unwrap();
        loop {
            match self.engine.open_capability_channel(&other.id()).await {
                Ok(channel) => return channel,
                Err(CapabilityChannelError::NotConnected | CapabilityChannelError::Unsupported) => {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                Err(error) => panic!("{error}"),
            }
        }
    }

    /// `other` as this machine reaches it.
    async fn holder(&self, other: &Self) -> Arc<dyn Holder> {
        Arc::new(PeerHolder::new(other.id(), Channel(self.dial(other).await)))
    }
}

fn assert_nowhere(dir: &Path, needles: &[&[u8]]) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            assert_nowhere(&path, needles);
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        for needle in needles {
            assert!(
                !bytes.windows(needle.len()).any(|found| found == *needle),
                "{} is in {}",
                String::from_utf8_lossy(needle),
                path.display()
            );
        }
    }
}

/// A file that is more than one chunk, and the key it is sealed with.
struct Sealed {
    _file: tempfile::NamedTempFile,
    bytes: Vec<u8>,
    key: ContentKey,
    packed: Packed,
}

const LINE: &[u8] = b"a line that is in no other file\n";

fn sealed() -> Sealed {
    let file = tempfile::NamedTempFile::new().unwrap();
    let bytes: Vec<u8> = LINE.iter().copied().cycle().take(700_000).collect();
    std::fs::write(file.path(), &bytes).unwrap();
    let key = ContentKey::generate().unwrap();
    let packed = Packed::sealed(file.path(), &key).unwrap();
    Sealed {
        _file: file,
        bytes,
        key,
        packed,
    }
}

async fn read(content: &Sealed, holders: Vec<Arc<dyn Holder>>) -> Option<Vec<u8>> {
    let copies = Copies::open(content.packed.name(), holders).await.ok()?;
    let mut out = Vec::new();
    fetch(&copies, Some(&content.key), &mut out).await.ok()?;
    Some(out)
}

#[tokio::test(flavor = "multi_thread")]
async fn sealed_content_is_stored_twice_over_proven_connections_and_one_holder_may_go() {
    let (owner, first, second) = tokio::join!(Machine::new(), Machine::new(), Machine::new());
    let (to_first, to_second) = tokio::join!(owner.holder(&first), owner.holder(&second));
    let both = vec![to_first, to_second];
    let content = sealed();

    // Trusted, and offered nothing.
    let placed = place(&content.packed, &both, 2).await.unwrap();
    assert_eq!(placed.on, Vec::<String>::new());
    assert!(!first.dir.path().join("store").exists());

    for holder in [&first, &second] {
        holder
            .local("store.offer", json!({"peer": owner.id(), "cap": "5MB"}))
            .await;
    }
    let placed = place(&content.packed, &both, 2).await.unwrap();
    assert_eq!(placed.on, [first.id(), second.id()], "{:?}", placed.faults);
    let encoded = BASE64.encode(content.key.reveal());
    for holder in [&first, &second] {
        assert_nowhere(
            holder.dir.path(),
            &[LINE, content.key.reveal(), encoded.as_bytes()],
        );
        let status = holder.local("store.status", json!({})).await;
        assert_eq!(status["stored"][0]["owner"], owner.id());
        assert_eq!(status["stored"][0]["contents"][0]["complete"], true);
    }

    // The cap holds over the connection as well.
    let mut placed = placed;
    for _ in 0..8 {
        placed = place(&sealed().packed, &both[..1], 1).await.unwrap();
        if placed.on.is_empty() {
            break;
        }
    }
    assert!(
        placed.faults[0].reason.contains("offered are used"),
        "{placed:?}"
    );
    let status = first.local("store.status", json!({})).await;
    assert!(status["offers"][0]["used"].as_u64().unwrap() <= 5_000_000);

    first.engine.close().await;
    assert_eq!(read(&content, both).await, Some(content.bytes));
}

/// Neither machine listens, so they meet at the relay or not at all.
#[tokio::test(flavor = "multi_thread")]
async fn content_is_stored_and_read_through_a_relay() {
    const SECRET: [u8; 32] = [7; 32];
    let relay = spawn(RelayConfig {
        bind: "127.0.0.1:0".parse().unwrap(),
        shared_secret: SECRET,
        session_timeout: Duration::from_mins(1),
        max_sessions: 16,
        metrics_bind: None,
        announce_bind: None,
    })
    .await
    .unwrap();
    let (owner_dir, holder_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let ids = [&owner_dir, &holder_dir].map(|dir| {
        DeviceIdentity::load_or_generate(&dir.path().join("identity"))
            .unwrap()
            .device_id
    });
    let open = |dir: &TempDir, peer: &str| {
        P2pBackend::open(P2pBackendConfig {
            instance_id: "p2p-relayed".to_owned(),
            folder_id: "shared".to_owned(),
            display_name: "relayed".to_owned(),
            index_path: dir.path().join("index.db"),
            block_store_root: dir.path().join("blocks"),
            identity_dir: dir.path().join("identity"),
            peers: vec![ConfiguredPeer {
                device_id: peer.to_owned(),
                address: "127.0.0.1:1".to_owned(),
                name: None,
            }],
            relay_endpoints: vec![relay.local_addr],
            relay_shared_secret: Some(SECRET),
            ..P2pBackendConfig::default()
        })
        .unwrap()
    };
    let node = node(holder_dir.path());
    succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "store.offer",
                json!({"peer": ids[0], "cap": "5MB"}),
            ),
        )
        .await,
    );
    let holder = open(&holder_dir, &ids[0]);
    holder
        .sync()
        .set_capability_service(offered(&node).await)
        .await;
    let owner = open(&owner_dir, &ids[1]);
    let channel = tokio::time::timeout(Duration::from_mins(1), async {
        loop {
            match owner.sync().open_capability_channel(&ids[1]).await {
                Ok(channel) => return channel,
                Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
            }
        }
    })
    .await
    .expect("the two meet at the relay");
    let to: Arc<dyn Holder> = Arc::new(PeerHolder::new(ids[1].clone(), Channel(channel)));
    let content = sealed();
    let placed = place(&content.packed, std::slice::from_ref(&to), 1)
        .await
        .unwrap();
    assert_eq!(placed.on, [ids[1].clone()], "{:?}", placed.faults);
    assert_eq!(read(&content, vec![to]).await, Some(content.bytes));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_member_removed_from_its_group_finds_its_content_frozen_on_the_open_connection() {
    let (holder, member, friend) = tokio::join!(Machine::new(), Machine::new(), Machine::new());
    let group = Pool::new(ManualClock::new()).await;
    let membership = holder.node.membership();
    let group_id = group.id().await;
    let link = membership
        .link(&member.identity.cert_pem, &group_id, None)
        .await
        .unwrap();
    group.admit(&link.key_id).await;
    let current = async || {
        let records = group.records().await;
        membership.import(&group_id, &records).await.unwrap();
        let statement = group.statement().await;
        membership.import(&group_id, &statement).await.unwrap();
    };
    current().await;
    holder
        .local("store.offer", json!({"peer": member.id(), "cap": "5MB"}))
        .await;
    let (to, from_friend) = tokio::join!(member.holder(&holder), friend.holder(&holder));
    let content = sealed();
    let name = content.packed.name();
    let placed = place(&content.packed, std::slice::from_ref(&to), 1)
        .await
        .unwrap();
    assert_eq!(placed.on, [holder.id()], "{:?}", placed.faults);
    to.share(name, &friend.id()).await.unwrap();
    assert_eq!(
        read(&content, vec![Arc::clone(&from_friend)]).await,
        Some(content.bytes.clone())
    );
    let stored = async || holder.local("store.status", json!({})).await["stored"][0].clone();
    let before = stored().await;
    assert_eq!(before["frozen"], false);

    let removal = group.remove(&link.key_id).await;
    membership.import(&group_id, &removal).await.unwrap();
    current().await;
    assert_eq!(read(&content, vec![Arc::clone(&to)]).await, None);
    assert_eq!(read(&content, vec![Arc::clone(&from_friend)]).await, None);
    let another = place(&sealed().packed, std::slice::from_ref(&to), 1)
        .await
        .unwrap();
    assert_eq!(another.on, Vec::<String>::new());
    assert!(matches!(
        to.remove(name).await,
        Err(HolderError::Refused(_))
    ));
    assert!(matches!(
        to.unshare(name, &friend.id()).await,
        Err(HolderError::Refused(_))
    ));
    let frozen = stored().await;
    assert_eq!(frozen["frozen"], true);
    assert_eq!(frozen["contents"], before["contents"], "it is all there");

    group.admit(&link.key_id).await;
    current().await;
    for reader in [to, from_friend] {
        assert_eq!(
            read(&content, vec![reader]).await,
            Some(content.bytes.clone())
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_peer_with_no_business_in_the_store_is_not_told_that_there_is_one() {
    let (holder, stranger) = tokio::join!(Machine::new(), Machine::new());
    holder
        .local("store.offer", json!({"peer": "SOMEBODYELSE", "cap": "1GB"}))
        .await;
    let mut channel = stranger.dial(&holder).await;
    let mut names = async || {
        let list = serde_json::to_vec(&ClientFrame::List { id: 1 }).unwrap();
        channel.send(None, list).unwrap();
        let answer = tokio::time::timeout(Duration::from_secs(30), channel.recv())
            .await
            .unwrap()
            .unwrap();
        let ServerFrame::Listed { capabilities, .. } = serde_json::from_slice(&answer).unwrap()
        else {
            panic!("a list");
        };
        serde_json::to_value(capabilities).unwrap().to_string()
    };
    assert!(!names().await.contains("store."));

    holder
        .local("store.offer", json!({"peer": stranger.id(), "cap": "1GB"}))
        .await;
    let offered = names().await;
    for name in ["store.begin", "store.put", "store.read", "store.remove"] {
        assert!(offered.contains(name), "{name}");
    }
    // What the operator does with the store is not a peer's to do.
    for name in [
        "store.offer",
        "store.status",
        "store.evict",
        "store.publish",
    ] {
        assert!(!offered.contains(name), "{name}");
    }
}

#[tokio::test]
async fn the_store_is_offered_and_never_granted() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let grant = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "grant.add",
            json!({"grantee": "PEER", "capabilities": ["store:use"], "scope": "*"}),
        ),
    )
    .await;
    assert!(
        matches!(&grant, Ok(Outcome::Error(error)) if error["message"].as_str().unwrap().contains("store.offer")),
        "{grant:?}"
    );
    // A grant that got there another way gives nothing.
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held("PEER", Capability::StoreUse, Scope::Node))
        .unwrap();
    let begin = || call(Some(device("PEER")), "PEER", "store.held", json!({}));
    assert_eq!(run(&node, begin()).await, Err(DispatchError::Denied));
    succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "store.offer",
                json!({"peer": "PEER", "cap": "4096"}),
            ),
        )
        .await,
    );
    assert_eq!(succeeded(run(&node, begin()).await)["cap"], 4096);
}

#[test]
fn the_two_sides_of_the_store_are_on_the_surfaces_they_are_for() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    let (local, network) = (
        exposure(&dispatcher, Reach::Local),
        exposure(&dispatcher, Reach::Network),
    );
    for name in [
        "offer",
        "withdraw",
        "status",
        "evict",
        "publish",
        "unpublish",
    ] {
        let id = id(&format!("store.{name}"));
        assert!(local.exposes(Surface::Cli, &id), "{name}");
        for surface in [Surface::Api, Surface::Mcp, Surface::Peer] {
            assert!(!network.exposes(surface, &id), "{name}");
        }
    }
    for name in ["begin", "put", "read", "held", "share", "unshare", "remove"] {
        let id = id(&format!("store.{name}"));
        assert!(network.exposes(Surface::Peer, &id), "{name}");
        for surface in [Surface::Api, Surface::Mcp] {
            assert!(!network.exposes(surface, &id), "{name}");
        }
        assert!(!local.exposes(Surface::Cli, &id), "{name}");
    }
}
