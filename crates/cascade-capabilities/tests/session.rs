#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::LOCAL_OWNER;
use cascade_engine::manage::{Capability, Scope};
use common::{call, device, held, node_with_folders, run, succeeded};
use herald::{DispatchError, Outcome};
use serde_json::json;
use tempfile::TempDir;

#[tokio::test]
async fn a_session_describes_the_authority_it_holds_and_the_local_operator_holds_all_of_it() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    for grant in [
        held("reader", Capability::StatusRead, Scope::Node),
        held("reader", Capability::DataRead, Scope::folder("vault")),
        // A wildcard never satisfies a dangerous capability, so it does not show as held.
        held("reader", Capability::GrantAdmin, Scope::Node),
        // Another device's grant is not this device's.
        held("someone-else", Capability::PinWrite, Scope::Node),
    ] {
        db.insert_grant(&grant).unwrap();
    }

    let described = succeeded(
        run(
            &node,
            call(
                Some(device("reader")),
                "reader",
                "session.describe",
                json!({}),
            ),
        )
        .await,
    );
    assert_eq!(described["session"]["class"], "device");
    assert_eq!(described["session"]["device"], "reader");
    assert_eq!(described["token"], json!(null));
    assert_eq!(
        described["abilities"]["capabilities"],
        json!(["status:read"])
    );
    assert_eq!(described["abilities"]["data_read"], json!(["vault"]));
    assert_eq!(described["abilities"]["data_write"], json!([]));

    let local = succeeded(
        run(
            &node,
            call(None, LOCAL_OWNER, "session.describe", json!({})),
        )
        .await,
    );
    assert_eq!(local["session"]["class"], "local");
    assert_eq!(local["abilities"]["data_write"], json!(["*"]));
    assert_eq!(
        local["abilities"]["capabilities"].as_array().unwrap().len(),
        8
    );

    // A device holding nothing learns nothing, not even that the capability exists.
    assert!(matches!(
        run(
            &node,
            call(
                Some(device("nobody")),
                "nobody",
                "session.describe",
                json!({})
            )
        )
        .await,
        Err(DispatchError::Denied)
    ));
}

#[tokio::test]
async fn a_fragment_is_merged_into_the_folder_it_is_rooted_at_and_only_by_a_device_holding_config_push_there()
 {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault", "other"], &[]);
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(
        "pusher",
        Capability::ConfigPush,
        Scope::folder("vault"),
    ))
    .unwrap();
    let body = "[[pin]]\npath = \"reports\"\n\n[[lifecycle]]\npath = \"tmp\"\nmax_age = \"7d\"\npriority = 3\n";
    let push = |folder: &str| {
        call(
            Some(device("pusher")),
            "pusher",
            "config.push",
            json!({"folder": folder, "format": "toml", "body": body}),
        )
    };
    let pushed = succeeded(run(&node, push("vault")).await);
    assert!(!pushed["summary"].as_str().unwrap().is_empty());
    let pins = succeeded(run(&node, call(None, LOCAL_OWNER, "pin.list", json!({}))).await);
    assert!(
        pins.to_string().contains("vault/reports"),
        "the pin is rooted under the folder: {pins}"
    );
    assert!(matches!(
        run(&node, push("other")).await,
        Err(DispatchError::Denied)
    ));

    let refused = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "config.push",
            json!({"folder": "vault", "format": "toml", "body": "this is not toml ["}),
        ),
    )
    .await;
    let Ok(Outcome::Error(failure)) = refused else {
        panic!("expected a refusal, got {refused:?}");
    };
    assert_eq!(failure["code"], "rejected");
}

#[tokio::test]
async fn peers_are_listed_with_what_each_may_do_in_each_folder() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.upsert_peer("peer-a", "127.0.0.1:9", chrono::Utc::now())
        .unwrap();
    db.insert_grant(&held(
        "peer-a",
        Capability::DataRead,
        Scope::folder("vault"),
    ))
    .unwrap();
    db.insert_grant(&held(
        "peer-a",
        Capability::DataWrite,
        Scope::folder("vault"),
    ))
    .unwrap();
    // Another device's grants do not appear under this peer.
    db.insert_grant(&held(
        "peer-b",
        Capability::DataRead,
        Scope::folder("vault"),
    ))
    .unwrap();
    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "peer.list", json!({}))).await);
    let peers = listed["peers"].as_array().unwrap();
    assert_eq!(peers.len(), 1);
    assert_eq!(peers[0]["device_id"], "peer-a");
    assert_eq!(peers[0]["online"], true);
    assert_eq!(peers[0]["restricted"], false);
    assert_eq!(
        peers[0]["data_verb_grants"],
        json!([{"folder": "vault", "data_read": true, "data_write": true}])
    );
}

#[tokio::test]
async fn a_device_its_group_does_not_admit_calls_nothing_whatever_it_was_granted() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[("vault", "a.txt", "mine")]);
    let guest = cascade_engine::p2p::identity::DeviceIdentity::generate().unwrap();
    let id = guest.device_id.as_str();
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    for grant in [
        held(id, Capability::StatusRead, Scope::Node),
        held(id, Capability::DataRead, Scope::folder("vault")),
    ] {
        db.insert_grant(&grant).unwrap();
    }
    let entry = || {
        run(
            &node,
            call(
                Some(device(id)),
                id,
                "folder.entry",
                json!({"folder": "vault", "path": "a.txt"}),
            ),
        )
    };
    succeeded(entry().await);

    let linked = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "membership.link",
                json!({"certificate": guest.cert_pem, "group": "ab".repeat(32)}),
            ),
        )
        .await,
    );
    assert_eq!(linked["peer"], json!(id));
    assert_eq!(linked["admitted"], json!(false));
    assert!(!matches!(entry().await, Ok(Outcome::Success(_))));

    // Full sharing cannot be given back while the group decides.
    let unrestricted = run(
        &node,
        call(None, LOCAL_OWNER, "share.unrestrict", json!({"peer": id})),
    )
    .await;
    let Ok(Outcome::Error(failure)) = unrestricted else {
        panic!("expected a failure, got {unrestricted:?}");
    };
    assert_eq!(failure["code"], json!("linked"));

    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "membership.list", json!({}))).await);
    assert_eq!(listed["links"][0]["peer"], json!(id));
    succeeded(
        run(
            &node,
            call(None, LOCAL_OWNER, "membership.unlink", json!({"peer": id})),
        )
        .await,
    );
    succeeded(entry().await);
}
