#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::{EngineSource, LOCAL_OWNER, Node, Reach, exposure, registry};
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use common::{call, confirmed, dead, device, node_device, node_with_folders, run, succeeded};
use herald::{DispatchError, Outcome};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;

fn failed(outcome: Result<Outcome, DispatchError>) -> Value {
    match outcome {
        Ok(Outcome::Error(failure)) => failure,
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[tokio::test]
async fn a_running_daemon_is_stopped_restarted_and_has_backends_removed_and_refused_without_a_factory()
 {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let restarted = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "daemon.restart",
                json!({"scope": "vault"}),
            ),
        )
        .await,
    );
    assert!(restarted["summary"].as_str().unwrap().contains("restarted"));
    let stopped = succeeded(
        run(
            &node,
            call(None, LOCAL_OWNER, "daemon.stop", json!({"scope": "vault"})),
        )
        .await,
    );
    assert!(stopped["summary"].as_str().unwrap().contains("stop"));

    let removed = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "backend.remove",
                json!({"name": "absent", "mount_path": "/absent"}),
            ),
        )
        .await,
    );
    assert!(removed["summary"].as_str().unwrap().contains("absent"));

    // The test engine was given no backend factory, so a mount cannot be built.
    let refused = failed(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "backend.add",
                json!({"name": "x", "backend_type": "local", "mount_path": "/x", "config_toml": "root_path = '/tmp'"}),
            ),
        )
        .await,
    );
    assert_eq!(refused["code"], json!("store"));
}

#[tokio::test]
async fn a_node_without_a_daemon_has_nothing_to_stop() {
    let dir = TempDir::new().unwrap();
    let node = Arc::new(
        Node::new(dir.path().to_path_buf(), dead)
            .with_engine(EngineSource::new(|| Err("not started".to_owned()))),
    );
    let outcome = run(
        &node,
        call(None, LOCAL_OWNER, "daemon.stop", json!({"scope": "vault"})),
    )
    .await;
    let failure = failed(outcome);
    assert_eq!(failure["code"], json!("unavailable"));
    assert!(failure["message"].as_str().unwrap().contains("no daemon"));
}

#[tokio::test]
async fn only_a_network_surface_offers_what_acts_on_a_daemon() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let dispatcher = registry(
        &node,
        &Arc::new(cascade_capabilities::Ports::new(Arc::clone(&node))),
    )
    .unwrap();
    for name in [
        "daemon.stop",
        "daemon.restart",
        "backend.add",
        "backend.remove",
    ] {
        let id = cascade_capabilities::id(name);
        assert!(
            exposure(&dispatcher, Reach::Network).exposes(herald::exposure::Surface::Api, &id),
            "{name} on the API"
        );
        assert!(
            !exposure(&dispatcher, Reach::Local).exposes(herald::exposure::Surface::Cli, &id),
            "{name} on the command line"
        );
    }
}

#[tokio::test]
async fn lifecycle_control_is_held_over_a_named_folder_and_a_stop_is_confirmed() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("ops"),
        capability: Capability::LifecycleControl,
        scope: Scope::folder("vault"),
        granted_by: node_device(),
        expires: None,
    })
    .unwrap();
    let stop = |scope: &str| {
        call(
            Some(device("ops")),
            "ops",
            "daemon.stop",
            json!({"scope": scope}),
        )
    };
    assert!(matches!(
        run(&node, stop("*")).await,
        Err(DispatchError::Denied)
    ));
    let mut unconfirmed = stop("vault");
    unconfirmed.confirmed = false;
    assert!(matches!(
        run(&node, unconfirmed).await,
        Err(DispatchError::ConfirmationChallenged(_))
    ));
    succeeded(confirmed(&node, stop("vault")).await);
}
