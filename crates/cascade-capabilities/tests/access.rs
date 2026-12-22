#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{Caller, LOCAL_OWNER, Node, Ports, id, registry};
use cascade_engine::{
    db::StateDb,
    manage::{Capability, DeviceId, Grant, Scope},
};
use chrono::{Duration, Utc};
use herald::{Context, DispatchError, Outcome, Request, Resource, cancellation};
use serde_json::json;
use std::{path::Path, sync::Arc};
use tempfile::TempDir;

const fn dead(_: &std::path::Path, _: u32) -> bool {
    false
}

fn node(dir: &Path) -> Arc<Node> {
    Arc::new(Node::new(dir.to_path_buf(), dead))
}

fn grant(device: &str, capability: Capability, scope: Scope) -> Grant {
    Grant {
        grantee: DeviceId::new(device),
        capability,
        scope,
        granted_by: DeviceId::new("owner"),
        expires: None,
    }
}

fn request(caller: Option<Caller>, who: &str, name: &str) -> Request {
    Request {
        capability: id(name),
        identity: who.to_owned(),
        input: json!({}),
        confirmed: false,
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

fn device(id: &str) -> Caller {
    Caller {
        device: DeviceId::new(id),
        token: None,
        owner: false,
        withdrawal: None,
    }
}

fn audit(dir: &Path) -> Vec<(String, String, String)> {
    StateDb::open(&dir.join("state.db"))
        .unwrap()
        .list_audit()
        .unwrap()
        .into_iter()
        .map(|row| {
            (
                row.entry.actor_device.as_str().to_owned(),
                row.entry.command,
                row.entry.outcome,
            )
        })
        .collect()
}

#[tokio::test]
async fn a_device_reads_only_what_a_grant_for_it_covers() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&grant("phone", Capability::StatusRead, Scope::Node))
        .unwrap();
    drop(db);
    let node = node(dir.path());

    let allowed = run(
        &node,
        request(Some(device("phone")), "phone", "node.status"),
    )
    .await;
    assert!(matches!(allowed, Ok(Outcome::Success(_))), "{allowed:?}");
    // A device with no grant, and a grant for another capability, are both refused as an unknown capability would be.
    let nothing = run(
        &node,
        request(Some(device("laptop")), "laptop", "node.status"),
    )
    .await;
    assert_eq!(nothing, Err(DispatchError::Denied));
}

#[tokio::test]
async fn an_expired_grant_confers_nothing_and_a_token_grant_is_folded_in() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    let mut old = grant("phone", Capability::StatusRead, Scope::Node);
    old.expires = Some(Utc::now() - Duration::hours(1));
    db.insert_grant(&old).unwrap();
    drop(db);
    let node = node(dir.path());
    assert_eq!(
        run(
            &node,
            request(Some(device("phone")), "phone", "node.status")
        )
        .await,
        Err(DispatchError::Denied)
    );
    // The grant a verified token carries counts as one the node holds.
    let token = Caller {
        device: DeviceId::new("phone"),
        token: Some(grant("phone", Capability::StatusRead, Scope::Node)),
        owner: false,
        withdrawal: None,
    };
    assert!(matches!(
        run(&node, request(Some(token), "phone", "node.status")).await,
        Ok(Outcome::Success(_))
    ));
}

#[tokio::test]
async fn the_local_owner_identity_confers_nothing_on_a_verified_device() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    // A network caller that names itself the owner is still judged by its grants, since the verified device takes precedence over the identity string.
    let spoof = run(
        &node,
        request(Some(device("stranger")), LOCAL_OWNER, "node.status"),
    )
    .await;
    assert_eq!(spoof, Err(DispatchError::Denied));
    // Without a verified caller the owner is the owner.
    assert!(matches!(
        run(&node, request(None, LOCAL_OWNER, "node.status")).await,
        Ok(Outcome::Success(_))
    ));
    assert_eq!(
        run(&node, request(None, "anyone", "node.status")).await,
        Err(DispatchError::Denied)
    );
}

#[tokio::test]
async fn refusals_and_a_devices_reads_are_audited_and_a_local_read_is_not() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&grant("phone", Capability::StatusRead, Scope::Node))
        .unwrap();
    drop(db);
    let node = node(dir.path());

    run(&node, request(None, LOCAL_OWNER, "node.status"))
        .await
        .unwrap();
    assert!(
        audit(dir.path()).is_empty(),
        "a plain local read leaves no row"
    );

    run(
        &node,
        request(Some(device("phone")), "phone", "node.status"),
    )
    .await
    .unwrap();
    let _ = run(
        &node,
        request(Some(device("laptop")), "laptop", "node.status"),
    )
    .await;
    assert_eq!(
        audit(dir.path()),
        [
            (
                "phone".to_owned(),
                "node.status".to_owned(),
                "allowed".to_owned()
            ),
            (
                "laptop".to_owned(),
                "node.status".to_owned(),
                "denied".to_owned()
            ),
        ]
    );
}

#[tokio::test]
async fn a_request_stops_when_its_audit_row_cannot_be_written() {
    let dir = TempDir::new().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&grant("phone", Capability::StatusRead, Scope::Node))
        .unwrap();
    drop(db);
    // A node whose database path is a directory can be neither read nor written.
    let unusable = TempDir::new().unwrap();
    std::fs::create_dir(unusable.path().join("state.db")).unwrap();
    let broken = Arc::new(Node::new(unusable.path().to_path_buf(), dead));
    let result = run(
        &broken,
        request(Some(device("phone")), "phone", "node.status"),
    )
    .await;
    assert!(
        matches!(result, Err(DispatchError::Denied | DispatchError::Audit(_))),
        "{result:?}"
    );
}

#[tokio::test]
async fn a_verified_owner_has_the_authority_of_the_node_and_nobody_else_does() {
    let dir = TempDir::new().unwrap();
    let node = node(dir.path());
    // The owner holds no grant at all.
    let owner = Caller {
        device: DeviceId::new("browser"),
        token: None,
        owner: true,
        withdrawal: None,
    };
    for name in ["node.status", "pin.add"] {
        let mut request = request(Some(owner.clone()), "browser", name);
        if name == "pin.add" {
            request.input = json!({"path_glob": "Photos"});
        }
        let result = run(&node, request).await;
        assert!(
            matches!(result, Ok(Outcome::Success(_))),
            "{name}: {result:?}"
        );
    }
    // The same device without the owner flag is judged by its grants, which are none.
    let mut plain = request(Some(device("browser")), "browser", "pin.add");
    plain.input = json!({"path_glob": "Photos"});
    assert_eq!(run(&node, plain).await, Err(DispatchError::Denied));
    // The owner's actions are on the record, as the device that took them.
    assert!(
        audit(dir.path())
            .iter()
            .any(|row| row.0 == "browser" && row.1 == "pin.add")
    );
}
