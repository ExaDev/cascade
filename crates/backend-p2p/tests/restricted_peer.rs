#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A restricted peer over real mutual TLS, with a live [`Engine`](cascade_engine::engine::Engine) as the data-plane authority: it reads the one folder it is shared and no other, and nothing once the share is withdrawn, on the session that is already open.

mod p2p_harness;

use std::path::PathBuf;
use std::sync::Arc;

use cascade_engine::backend::{MountedBackend, NullBackend};
use cascade_engine::engine::{Engine, EngineConfig, NativeEngine};
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use p2p_harness::{FOLDER, Node, assert_eventually, link, trust_all};

const PRIVATE: &str = "private";

fn engine(dir: &tempfile::TempDir) -> Arc<NativeEngine> {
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
            backend_factory: None,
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
    trust_all(&[&owner, &guest]).await;
    trust_all(&[&owner_private, &guest_private]).await;
    owner_private.put("secret.txt", "not shared").await;
    let _link = link(&guest, &mut owner).await;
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

    assert!(engine.db().revoke_grant(grant).unwrap());
    owner.put("later.txt", "after the withdrawal").await;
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
