#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::{Caller, LOCAL_OWNER, Node};
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Scope},
};
use chrono::{Duration, Utc};
use common::{call, confirmed, dead, device, grants, held, node, node_device, run, succeeded};
use herald::{DispatchError, Outcome};
use serde_json::json;
use std::sync::Arc;
use tempfile::TempDir;

#[tokio::test]
async fn the_local_operator_confers_each_capability_stamped_with_the_nodes_device() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let result = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "grant.add",
                json!({
                    "grantee": "phone",
                    "capabilities": ["status:read", "pin:write"],
                    "scope": "*",
                    "expires": "2099-01-01T00:00:00Z"
                }),
            ),
        )
        .await,
    );
    assert_eq!(result["grants"].as_array().unwrap().len(), 2);
    let stored = grants(dir.path());
    assert_eq!(stored.len(), 2);
    assert!(stored.iter().all(|grant| grant.granted_by == node_device()
        && grant.grantee == DeviceId::new("phone")
        && grant.expires.is_some()));
}

#[tokio::test]
async fn a_dangerous_or_data_capability_is_never_conferred_node_wide_and_nothing_is_written() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    for capability in ["backend:manage", "grant:admin", "data:read"] {
        let outcome = run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "grant.add",
                json!({"grantee": "phone", "capabilities": ["status:read", capability], "scope": "*"}),
            ),
        )
        .await;
        assert!(
            matches!(outcome, Ok(Outcome::Error(_))),
            "{capability}: {outcome:?}"
        );
    }
    // All or nothing: the status:read listed beside each refused capability was not written either.
    assert!(grants(dir.path()).is_empty());
}

#[tokio::test]
async fn a_delegate_confers_no_more_than_it_holds_and_never_for_longer() {
    let dir = TempDir::new().unwrap();
    let soon = Utc::now() + Duration::hours(2);
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(
        "admin",
        Capability::GrantAdmin,
        Scope::folder("/work"),
    ))
    .unwrap();
    let mut backed = held("admin", Capability::PinWrite, Scope::folder("/work"));
    backed.expires = Some(soon);
    db.insert_grant(&backed).unwrap();
    drop(db);
    let node = node(dir.path());
    let add = |capability: &str, scope: &str| {
        call(
            Some(device("admin")),
            "admin",
            "grant.add",
            json!({"grantee": "friend", "capabilities": [capability], "scope": scope}),
        )
    };

    // Within its own authority, and capped at the end of it.
    let result = succeeded(run(&node, add("pin:write", "/work")).await);
    let expires = result["grants"][0]["expires"].as_str().unwrap();
    assert_eq!(
        chrono::DateTime::parse_from_rfc3339(expires)
            .unwrap()
            .timestamp(),
        soon.timestamp()
    );
    // A capability it does not hold, and a scope wider than the one it holds, are refused.
    let not_held = run(&node, add("status:read", "/work")).await;
    assert!(matches!(not_held, Ok(Outcome::Error(_))), "{not_held:?}");
    // A scope the caller has no authority over at all is refused before the handler runs, as an unknown capability would be.
    assert_eq!(
        run(&node, add("pin:write", "/other")).await,
        Err(DispatchError::Denied)
    );
    let to_friend = grants(dir.path())
        .into_iter()
        .filter(|grant| grant.grantee == DeviceId::new("friend"))
        .count();
    assert_eq!(to_friend, 1);
}

#[tokio::test]
async fn an_owner_session_confers_with_the_nodes_own_authority() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    let owner = Caller {
        device: DeviceId::new("browser"),
        token: None,
        owner: true,
        withdrawal: None,
    };
    succeeded(
        run(
            &node,
            call(
                Some(owner),
                "browser",
                "grant.add",
                json!({"grantee": "phone", "capabilities": ["status:read"], "scope": "*"}),
            ),
        )
        .await,
    );
    assert_eq!(grants(dir.path())[0].granted_by, node_device());
}

#[tokio::test]
async fn a_folder_administrator_revokes_only_grants_over_its_folder() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(
        "admin",
        Capability::GrantAdmin,
        Scope::folder("/work"),
    ))
    .unwrap();
    let inside = db
        .insert_grant(&held(
            "friend",
            Capability::PinWrite,
            Scope::folder("/work"),
        ))
        .unwrap();
    let outside = db
        .insert_grant(&held(
            "friend",
            Capability::PinWrite,
            Scope::folder("/other"),
        ))
        .unwrap();
    drop(db);
    let node = node(dir.path());
    let revoke = |id: i64| {
        call(
            Some(device("admin")),
            "admin",
            "grant.revoke",
            json!({"id": id}),
        )
    };
    assert_eq!(
        succeeded(confirmed(&node, revoke(inside)).await)["revoked"],
        json!(true)
    );
    let refused = confirmed(&node, revoke(outside)).await;
    assert!(matches!(refused, Ok(Outcome::Error(_))), "{refused:?}");
    assert_eq!(grants(dir.path()).len(), 2);
}

#[tokio::test]
async fn without_the_nodes_device_identity_a_conferral_fails_rather_than_inventing_one() {
    let dir = TempDir::new().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), dead));
    let outcome = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "grant.add",
            json!({"grantee": "phone", "capabilities": ["status:read"], "scope": "*"}),
        ),
    )
    .await;
    assert!(matches!(outcome, Ok(Outcome::Error(_))), "{outcome:?}");
    assert!(grants(dir.path()).is_empty());
}
