#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{Caller, LOCAL_OWNER, Node, OwnerDevice, Ports, id, registry};
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Grant, Scope},
};
use chrono::{Duration, Utc};
use herald::{Context, DispatchError, Outcome, Request, Resource, cancellation};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc};
use tempfile::TempDir;

const fn dead(_: u32) -> bool {
    false
}

fn node(dir: &Path) -> Arc<Node> {
    Arc::new(
        Node::new(dir.to_path_buf(), dead)
            .with_owner(OwnerDevice::new(|| Ok(DeviceId::new("node-device")))),
    )
}

fn held(device: &str, capability: Capability, scope: Scope) -> Grant {
    Grant {
        grantee: DeviceId::new(device),
        capability,
        scope,
        granted_by: DeviceId::new("node-device"),
        expires: None,
    }
}

fn call(caller: Option<Caller>, who: &str, name: &str, input: Value) -> Request {
    Request {
        capability: id(name),
        identity: who.to_owned(),
        input,
        // The local operator's `--yes`; a network caller's claim is never read.
        confirmed: true,
        confirmation: None,
        context: caller.map(Context::new),
        resource: Resource::Unscoped,
    }
}

async fn run(node: &Arc<Node>, request: Request) -> Result<Outcome, DispatchError> {
    registry(node, &Arc::new(Ports::new(Arc::clone(node))))
        .unwrap()
        .dispatch(request, cancellation().1)
        .await
}

/// A network caller's request, confirmed the way a client does: refused with a challenge, then resubmitted with it. One registry serves both calls, since the challenge key belongs to its ports.
async fn confirmed(node: &Arc<Node>, request: Request) -> Result<Outcome, DispatchError> {
    let dispatcher = registry(node, &Arc::new(Ports::new(Arc::clone(node)))).unwrap();
    let mut request = request;
    request.confirmed = false;
    let Err(DispatchError::ConfirmationChallenged(challenge)) =
        dispatcher.dispatch(request.clone(), cancellation().1).await
    else {
        panic!("expected a confirmation challenge");
    };
    request.confirmation = Some(challenge);
    dispatcher.dispatch(request, cancellation().1).await
}

fn device(id: &str) -> Caller {
    Caller {
        device: DeviceId::new(id),
        token: None,
        owner: false,
    }
}

fn succeeded(outcome: Result<Outcome, DispatchError>) -> Value {
    match outcome {
        Ok(Outcome::Success(value)) => value,
        other => panic!("expected success, got {other:?}"),
    }
}

fn grants(dir: &Path) -> Vec<Grant> {
    StateDb::open(&dir.join("state.db"))
        .unwrap()
        .list_grants()
        .unwrap()
        .into_iter()
        .map(|record| record.grant)
        .collect()
}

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
    assert!(
        stored
            .iter()
            .all(|grant| grant.granted_by == DeviceId::new("node-device")
                && grant.grantee == DeviceId::new("phone")
                && grant.expires.is_some())
    );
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
    assert_eq!(
        grants(dir.path())[0].granted_by,
        DeviceId::new("node-device")
    );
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
