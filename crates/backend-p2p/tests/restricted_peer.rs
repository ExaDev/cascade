#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A restricted peer, and one linked to a wire-mesh group, over real mutual TLS, with a live [`Engine`](cascade_engine::engine::Engine) as the data-plane authority: it reads the one folder it is shared and no other, and nothing once the share is withdrawn or the group removes it, on the session that is already open.

mod p2p_harness;
#[path = "../../membership/tests/pool/mod.rs"]
mod pool;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cascade_backend_p2p::{P2pBackend, open_from_config};
use cascade_engine::backend::{Backend, BackendFactory, MountedBackend, NullBackend};
use cascade_engine::engine::{Engine, EngineConfig, NativeEngine};
use cascade_engine::manage::{Capability, DataAccess, DeviceId, Grant, Scope};
use cascade_engine::p2p::folder_id::folder_id_for;
use cascade_membership::Membership;
use p2p_harness::{FOLDER, Node, assert_eventually, configuration, link, trust_all};
use pool::{ManualClock, Pool};

const PRIVATE: &str = "private";

/// Opens each P2P backend from its configuration, as the daemon's factory does, and keeps the last one for the test to ask.
struct Factory {
    dir: tempfile::TempDir,
    opened: Mutex<Option<Arc<P2pBackend>>>,
}

impl BackendFactory for Factory {
    fn create(&self, name: &str, _: &str, _: &str) -> anyhow::Result<Arc<dyn Backend>> {
        let backend = Arc::new(open_from_config(&configuration(self.dir.path(), name))?);
        *self.opened.lock().unwrap() = Some(backend.clone());
        Ok(backend)
    }
}

fn engine(dir: &tempfile::TempDir) -> Arc<NativeEngine> {
    engine_with(dir, None)
}

fn engine_with(
    dir: &tempfile::TempDir,
    backend_factory: Option<Arc<dyn BackendFactory>>,
) -> Arc<NativeEngine> {
    Arc::new(
        Engine::new(EngineConfig {
            db_path: dir.path().join("state.db"),
            mount_point: PathBuf::from("/tmp/restricted-peer-mount"),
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
            backend_factory,
        })
        .unwrap(),
    )
}

/// Let `peer` read `folder`, and return the grant's id.
fn share(engine: &NativeEngine, peer: &str, folder: &str) -> i64 {
    engine
        .db()
        .insert_grant(&Grant {
            grantee: DeviceId::new(peer),
            capability: Capability::DataRead,
            scope: Scope::folder(folder),
            granted_by: DeviceId::new("OWNER"),
            expires: None,
        })
        .unwrap()
}

#[tokio::test]
async fn a_restricted_peer_reads_its_one_share_until_it_is_withdrawn() {
    let state = tempfile::tempdir().unwrap();
    let engine = engine(&state);
    // One owner device and one guest device, each with both folders.
    let mut owner = Node::new("owner");
    let mut owner_private = owner.also_in_folder("owner-private", PRIVATE);
    let guest = Node::new("guest");
    let guest_private = guest.also_in_folder("guest-private", PRIVATE);
    for node in [&owner, &owner_private] {
        node.backend.sync().set_data_authority(engine.clone()).await;
    }
    engine
        .db()
        .restrict_peer(&guest.id(), chrono::Utc::now())
        .unwrap();
    let grant = share(&engine, &guest.id(), FOLDER);
    // A peer nobody restricted, whose session shows how far the owner has got.
    let friend = Node::new("friend");
    trust_all(&[&owner, &guest, &friend]).await;
    trust_all(&[&owner_private, &guest_private]).await;
    owner_private.put("secret.txt", "not shared").await;
    let _link = link(&guest, &mut owner).await;
    let _friend_link = link(&friend, &mut owner).await;
    let _private_link = link(&guest_private, &mut owner_private).await;

    owner.put("read.txt", "shared").await;
    assert_eventually("the guest to read the shared file", || async {
        guest.read("read.txt").await.as_deref() == Some("shared")
    })
    .await;
    // The guest learns of this one while it may, and has not fetched its block.
    owner.put("unread.txt", "never fetched").await;
    assert_eventually("the guest to learn of the second file", || async {
        guest.has("unread.txt").await
    })
    .await;
    assert!(!guest.holds_blocks("unread.txt"));
    assert!(!guest_private.has("secret.txt").await);
    // It was given one direction, so what it writes stays its own.
    guest.put("pushed.txt", "from the guest").await;
    assert_eventually("the owner to set the guest's file aside", || async {
        engine.db().quarantine_count(FOLDER, &guest.id()).unwrap() == 1
    })
    .await;

    assert!(engine.db().revoke_grant(grant).unwrap());
    owner.put("later.txt", "after the withdrawal").await;
    assert_eventually("the friend to learn of the later file", || async {
        friend.has("later.txt").await
    })
    .await;
    assert_eq!(guest.read("unread.txt").await, None);
    assert!(!guest.has("later.txt").await);
    assert!(!guest_private.has("secret.txt").await);
    assert!(!owner.has("pushed.txt").await);

    // The refusals above were the authority's: with a share the same sessions carry both folders.
    share(&engine, &guest.id(), FOLDER);
    share(&engine, &guest.id(), PRIVATE);
    owner.put("nudge.txt", "again").await;
    owner_private.put("nudge.txt", "again").await;
    assert_eventually("the guest to read again", || async {
        guest.read("unread.txt").await.as_deref() == Some("never fetched")
            && guest.has("later.txt").await
            && guest_private.read("secret.txt").await.as_deref() == Some("not shared")
    })
    .await;
}

const FULL: DataAccess = DataAccess {
    read: true,
    write: true,
};
const NOTHING: DataAccess = DataAccess {
    read: false,
    write: false,
};

/// The daemon's backends dial before its engine exists. A session from then shares nothing, and is replaced once the engine is wired, so a peer that may read misses nothing either.
#[tokio::test]
async fn nobody_is_shared_anything_before_the_engine_is_wired() {
    let state = tempfile::tempdir().unwrap();
    let engine = engine(&state);
    let owner = Node::configured("owner", "shared");
    let mut friend = Node::in_folder("friend", &folder_id_for("shared"));
    trust_all(&[&owner, &friend]).await;
    owner.put("before.txt", "written early").await;
    let _early = link(&owner, &mut friend).await;
    let sync = owner.backend.sync();
    let peer = friend.id();
    assert_eq!(sync.data_access_for_tls_verified(&peer).await, NOTHING);
    friend.put("pushed.txt", "early too").await;

    owner.backend.set_data_authority(engine.clone()).await;
    assert_eq!(sync.data_access_for_tls_verified(&peer).await, FULL);
    assert_eventually("the early session to end", || async {
        !sync.has_peer(&peer).await
    })
    .await;
    assert!(!friend.has("before.txt").await);
    assert!(!owner.has("pushed.txt").await);

    let _wired = link(&owner, &mut friend).await;
    assert_eventually("each to read the other's file", || async {
        friend.read("before.txt").await.as_deref() == Some("written early")
            && owner.read("pushed.txt").await.as_deref() == Some("early too")
    })
    .await;
}

/// A folder added to a running node goes by the same restrictions as those it started with.
#[tokio::test]
async fn a_folder_added_later_is_closed_to_a_restricted_peer() {
    let state = tempfile::tempdir().unwrap();
    let factory = Arc::new(Factory {
        dir: tempfile::tempdir().unwrap(),
        opened: Mutex::default(),
    });
    let engine = engine_with(&state, Some(factory.clone()));
    engine.wire_manage_dispatch().await;
    engine
        .db()
        .restrict_peer("GUEST", chrono::Utc::now())
        .unwrap();
    engine
        .backend_add("late", "p2p", "/late", "")
        .await
        .unwrap();
    let added = factory.opened.lock().unwrap().clone().unwrap();
    assert_eq!(
        added.sync().data_access_for_tls_verified("GUEST").await,
        NOTHING
    );
    assert_eq!(
        added.sync().data_access_for_tls_verified("FRIEND").await,
        FULL
    );
}

/// One admin's removal ends everything the member was granted, with the grant still there. Neither an admission without a grant nor a grant without an admission gives access.
#[tokio::test]
async fn a_member_reads_its_share_until_the_group_removes_it() {
    let state = tempfile::tempdir().unwrap();
    let engine = engine(&state);
    let clock = ManualClock::new();
    let group = Pool::new(clock.clone()).await;
    let membership = Arc::new(Membership::with_clock(state.path(), clock.clone()));
    let mut owner = Node::new("owner");
    let member = Node::new("member");
    let ungranted = Node::new("ungranted");
    let unadmitted = Node::new("unadmitted");
    owner
        .backend
        .sync()
        .set_data_authority(engine.clone())
        .await;
    trust_all(&[&owner, &member, &ungranted, &unadmitted]).await;

    let id = group.id().await;
    let mut keys = Vec::new();
    for peer in [&member, &ungranted, &unadmitted] {
        let certificate = &peer.identity().cert_pem;
        let linked = membership.link(certificate, &id, None).await.unwrap();
        assert_eq!(linked.peer, peer.id());
        keys.push(linked.key_id);
    }
    group.admit(&keys[0]).await;
    group.admit(&keys[1]).await;
    share(&engine, &member.id(), FOLDER);
    let grant = share(&engine, &unadmitted.id(), FOLDER);
    for import in [group.records().await, group.statement().await] {
        let imported = membership.import(&id, &import).await.unwrap();
        assert_eq!(imported.not_taken, []);
    }

    let _links = [
        link(&member, &mut owner).await,
        link(&ungranted, &mut owner).await,
        link(&unadmitted, &mut owner).await,
    ];
    // An engine that was not given the membership yet refuses every linked peer.
    let access = || async {
        owner
            .backend
            .sync()
            .data_access_for_tls_verified(&member.id())
            .await
            .read
    };
    assert!(!access().await);
    engine.wire_membership(membership.clone());
    assert!(access().await);

    owner.put("read.txt", "for members").await;
    owner.put("unread.txt", "never fetched").await;
    assert_eventually("the member to read the shared file", || async {
        member.read("read.txt").await.as_deref() == Some("for members")
            && member.has("unread.txt").await
    })
    .await;
    assert!(!member.holds_blocks("unread.txt"));
    assert_eq!(ungranted.names().await, Vec::<String>::new());
    assert_eq!(unadmitted.names().await, Vec::<String>::new());

    // The command line takes the removal over: another opening of the same store.
    let removal = group.remove(&keys[0]).await;
    Membership::with_clock(state.path(), clock.clone())
        .import(&id, &removal)
        .await
        .unwrap();
    owner.put("later.txt", "after the removal").await;
    assert_eq!(member.read("unread.txt").await, None);
    assert!(!member.has("later.txt").await);
    assert_eq!(engine.db().list_data_grants().unwrap().len(), 2);

    // The other sessions were up all along: admitting the peer that only lacked that opens the folder to it.
    let admission = group.admit(&keys[2]).await;
    membership.import(&id, &admission).await.unwrap();
    owner.put("nudge.txt", "again").await;
    assert_eventually("the peer admitted last to read", || async {
        unadmitted.read("later.txt").await.as_deref() == Some("after the removal")
    })
    .await;
    assert!(!member.has("later.txt").await);
    assert_eq!(ungranted.names().await, Vec::<String>::new());
    assert!(engine.db().revoke_grant(grant).unwrap());
}

/// Which devices are near a node is told only to a peer that may read the folder, and names only devices that may read it too.
#[tokio::test]
async fn the_devices_a_node_hears_are_told_only_to_readers_of_the_folder() {
    let state = tempfile::tempdir().unwrap();
    let engine = engine(&state);
    let mut owner = Node::new("owner");
    let mut owner_private = owner.also_in_folder("owner-private", PRIVATE);
    let guest = Node::new("guest");
    let guest_private = guest.also_in_folder("guest-private", PRIVATE);
    let friend = Node::new("friend");
    let stranger = Node::new("stranger");
    for node in [&owner, &owner_private] {
        node.backend.sync().set_data_authority(engine.clone()).await;
    }
    for peer in [&guest, &stranger] {
        engine
            .db()
            .restrict_peer(&peer.id(), chrono::Utc::now())
            .unwrap();
    }
    share(&engine, &guest.id(), FOLDER);
    trust_all(&[&owner, &guest, &friend]).await;
    trust_all(&[&owner_private, &guest_private]).await;
    let _link = link(&guest, &mut owner).await;
    let _private_link = link(&guest_private, &mut owner_private).await;

    // The owner has listened long enough to say what it hears.
    let now = Instant::now();
    for owner_side in [&owner, &owner_private] {
        let sync = owner_side.backend.sync();
        for ago in [200, 100, 0] {
            sync.listened_on_lan(now.checked_sub(Duration::from_secs(ago)).unwrap())
                .await;
        }
        for device in [friend.id(), stranger.id()] {
            sync.heard_on_lan(&device).await;
        }
    }

    let owner_id = owner.id();
    assert_eq!(
        guest.backend.sync().request_sites(&owner_id).await,
        Ok(Some(vec![friend.id()]))
    );
    // No answer at all about a folder it is not shared.
    let refused = tokio::time::timeout(
        Duration::from_secs(2),
        guest_private.backend.sync().request_sites(&owner_id),
    )
    .await;
    assert!(refused.is_err(), "answered {refused:?}");
}
