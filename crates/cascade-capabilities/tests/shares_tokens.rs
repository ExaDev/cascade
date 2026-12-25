#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::LOCAL_OWNER;
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Scope, token::CapabilityToken},
};
use chrono::{Duration, Utc};
use common::{call, device, grants, held, node, node_device, run, succeeded};
use herald::Outcome;
use serde_json::{Value, json};
use tempfile::TempDir;

fn register_p2p_folder(dir: &TempDir, name: &str) -> String {
    let id = cascade_engine::p2p::folder_id::folder_id_for(name);
    StateDb::open(&dir.path().join("state.db"))
        .unwrap()
        .register_backend(&id, "p2p", name, None, None)
        .unwrap();
    id
}

fn tokens(dir: &TempDir) -> Vec<CapabilityToken> {
    StateDb::open(&dir.path().join("state.db"))
        .unwrap()
        .list_tokens()
        .unwrap()
        .into_iter()
        .map(|record| record.token)
        .collect()
}

#[tokio::test]
async fn a_share_is_data_grants_over_the_folders_id_and_lists_as_its_posture() {
    let dir = TempDir::new().unwrap();
    let folder_id = register_p2p_folder(&dir, "work");
    let node = node(dir.path());
    let shared = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "share.add",
                json!({"peer": "phone", "folder": "work", "direction": "read-write"}),
            ),
        )
        .await,
    );
    assert_eq!(shared["folder_id"], json!(folder_id));
    let stored = grants(dir.path());
    assert_eq!(stored.len(), 2);
    assert!(
        stored
            .iter()
            .all(|grant| grant.scope == Scope::folder(folder_id.clone())
                && grant.granted_by == node_device())
    );

    let listed = succeeded(
        run(
            &node,
            call(None, LOCAL_OWNER, "share.list", json!({"folder": "work"})),
        )
        .await,
    );
    assert_eq!(listed["shares"][0]["posture"], json!("read-write"));

    // Withdrawing one direction leaves the other.
    let revoked = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "share.revoke",
                json!({"peer": "phone", "folder": "work", "direction": "write-only"}),
            ),
        )
        .await,
    );
    assert_eq!(revoked["revoked"], json!(1));
    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "share.list", json!({}))).await);
    assert_eq!(listed["shares"][0]["posture"], json!("read-only"));
}

#[tokio::test]
async fn a_share_over_a_folder_that_is_not_a_peer_to_peer_one_is_refused_and_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let outcome = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "share.add",
            json!({"peer": "phone", "folder": "work", "direction": "read-only"}),
        ),
    )
    .await;
    let Ok(Outcome::Error(failure)) = outcome else {
        panic!("expected a failure, got {outcome:?}");
    };
    assert_eq!(failure["code"], json!("not_found"));
    assert!(grants(dir.path()).is_empty());
}

#[tokio::test]
async fn a_delegate_shares_only_a_folder_it_administers_and_reads_itself() {
    let dir = TempDir::new().unwrap();
    let folder_id = register_p2p_folder(&dir, "work");
    register_p2p_folder(&dir, "other");
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    for capability in [Capability::GrantAdmin, Capability::DataRead] {
        db.insert_grant(&held("admin", capability, Scope::folder(folder_id.clone())))
            .unwrap();
    }
    let node = node(dir.path());
    let share = |folder: &str, direction: &str| {
        call(
            Some(device("admin")),
            "admin",
            "share.add",
            json!({"peer": "phone", "folder": folder, "direction": direction}),
        )
    };
    succeeded(run(&node, share("work", "read-only")).await);
    // It holds no write authority over the folder, and no authority at all over the other.
    for (folder, direction) in [("work", "write-only"), ("other", "read-only")] {
        let outcome = run(&node, share(folder, direction)).await;
        assert!(
            matches!(outcome, Ok(Outcome::Error(_))),
            "{folder} {direction}: {outcome:?}"
        );
    }
    let to_phone: Vec<_> = grants(dir.path())
        .into_iter()
        .filter(|grant| grant.grantee == DeviceId::new("phone"))
        .collect();
    assert_eq!(to_phone.len(), 1);
    assert_eq!(to_phone[0].granted_by, DeviceId::new("admin"));
}

#[tokio::test]
async fn an_issued_token_verifies_against_the_node_and_is_revoked_with_confirmation() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let issued = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "token.issue",
                json!({
                    "bearer": "phone",
                    "capability": "pin:write",
                    "scope": "/work",
                    "expires": "2099-01-01T00:00:00Z"
                }),
            ),
        )
        .await,
    );
    let stored = tokens(&dir);
    assert_eq!(stored.len(), 1);
    assert_eq!(issued["token_id"], json!(stored[0].claims.token_id));
    assert_eq!(
        serde_json::from_str::<CapabilityToken>(issued["token"].as_str().unwrap()).unwrap(),
        stored[0]
    );
    stored[0]
        .verify(&node_device(), &DeviceId::new("phone"), Utc::now(), &|_| {
            false
        })
        .unwrap();

    let id = stored[0].claims.token_id.clone();
    let revoked = succeeded(
        run(
            &node,
            call(None, LOCAL_OWNER, "token.revoke", json!({"token_id": id})),
        )
        .await,
    );
    assert_eq!(revoked["revoked"], json!(true));
    let listed = succeeded(run(&node, call(None, LOCAL_OWNER, "token.list", json!({}))).await);
    assert_eq!(listed["tokens"][0]["revoked"], json!(true));
}

#[tokio::test]
async fn a_token_over_the_whole_node_is_never_issued_for_a_dangerous_capability() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let outcome = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "token.issue",
            json!({
                "bearer": "phone",
                "capability": "backend:manage",
                "scope": "*",
                "expires": "2099-01-01T00:00:00Z"
            }),
        ),
    )
    .await;
    assert!(matches!(outcome, Ok(Outcome::Error(_))), "{outcome:?}");
    assert!(tokens(&dir).is_empty());
}

#[tokio::test]
async fn a_delegate_issues_no_more_than_it_holds_and_never_past_its_own_authority() {
    let dir = TempDir::new().unwrap();
    let soon = Utc::now() + Duration::hours(2);
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(
        "admin",
        Capability::GrantAdmin,
        Scope::folder("/work"),
    ))
    .unwrap();
    let mut pin = held("admin", Capability::PinWrite, Scope::folder("/work"));
    pin.expires = Some(soon);
    db.insert_grant(&pin).unwrap();
    let node = node(dir.path());
    let issue = |capability: &str, scope: &str| {
        call(
            Some(device("admin")),
            "admin",
            "token.issue",
            json!({
                "bearer": "phone",
                "capability": capability,
                "scope": scope,
                "expires": "2099-01-01T00:00:00Z"
            }),
        )
    };
    let issued: Value = succeeded(run(&node, issue("pin:write", "/work")).await);
    let lapses = chrono::DateTime::parse_from_rfc3339(issued["expires"].as_str().unwrap()).unwrap();
    assert!(
        lapses <= soon + Duration::seconds(1),
        "{lapses} outlives {soon}"
    );
    for (capability, scope) in [("status:read", "/work"), ("pin:write", "/other")] {
        let outcome = run(&node, issue(capability, scope)).await;
        assert!(
            !matches!(outcome, Ok(Outcome::Success(_))),
            "{capability} over {scope}: {outcome:?}"
        );
    }
    assert_eq!(tokens(&dir).len(), 1);
}

#[tokio::test]
async fn a_restricted_peer_is_listed_and_withdrawing_its_share_says_it_keeps_nothing() {
    let dir = TempDir::new().unwrap();
    register_p2p_folder(&dir, "work");
    let node = node(dir.path());
    let owner = |name: &'static str, input: Value| run(&node, call(None, LOCAL_OWNER, name, input));
    // The node has never met the peer.
    let restricted = succeeded(owner("share.restrict", json!({"peer": "guest"})).await);
    assert_eq!(
        restricted,
        json!({"peer": "guest", "restricted": true, "changed": true})
    );
    let again = succeeded(owner("share.restrict", json!({"peer": "guest"})).await);
    assert_eq!(again["changed"], json!(false));
    let listed = succeeded(owner("share.list", json!({})).await);
    assert_eq!(listed["restricted_peers"], json!(["guest"]));
    assert!(cascade_capabilities::shares::list_text(&listed).contains("guest"));

    for (peer, stays_closed) in [("guest", true), ("friend", false)] {
        succeeded(
            owner(
                "share.add",
                json!({"peer": peer, "folder": "work", "direction": "read-only"}),
            )
            .await,
        );
        let revoked =
            succeeded(owner("share.revoke", json!({"peer": peer, "folder": "work"})).await);
        assert_eq!(revoked["restricted"], json!(stays_closed));
        assert_eq!(
            cascade_capabilities::shares::revoked_text(&revoked).contains("full sharing"),
            !stays_closed
        );
    }

    let unrestricted = succeeded(owner("share.unrestrict", json!({"peer": "guest"})).await);
    assert_eq!(unrestricted["restricted"], json!(false));
    let listed = succeeded(owner("share.list", json!({})).await);
    assert_eq!(listed["restricted_peers"], json!([]));
}

#[tokio::test]
async fn only_the_nodes_own_authority_restricts_a_peer_or_lifts_that() {
    let dir = TempDir::new().unwrap();
    let folder_id = register_p2p_folder(&dir, "work");
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(
        "admin",
        Capability::GrantAdmin,
        Scope::folder(folder_id),
    ))
    .unwrap();
    db.restrict_peer("guest", Utc::now()).unwrap();
    let node = node(dir.path());
    for (name, peer) in [("share.unrestrict", "guest"), ("share.restrict", "friend")] {
        let outcome = run(
            &node,
            call(Some(device("admin")), "admin", name, json!({"peer": peer})),
        )
        .await;
        assert!(
            !matches!(outcome, Ok(Outcome::Success(_))),
            "{name}: {outcome:?}"
        );
    }
    assert_eq!(db.list_restricted_peers().unwrap(), ["guest"]);
}
