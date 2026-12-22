#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::{LOCAL_OWNER, Ports, registry};
use cascade_engine::{
    manage::{Capability, Scope},
    types::{Change, FileEntry, ItemId},
    vfs::tree::resolve_listing_native_id,
};
use common::{call, device, held, node_and_engine_with_folders};
use herald::{DispatchError, Subscription, cancellation};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc, time::Duration};
use tempfile::TempDir;

/// The next event, or a panic when none comes: a subscription that never reports is the failure under test.
async fn next(subscription: &mut Subscription) -> Value {
    tokio::time::timeout(Duration::from_secs(30), subscription.recv())
        .await
        .expect("the subscription should report")
        .expect("the subscription ended")
        .expect("the event should be valid")
}

#[tokio::test]
async fn sync_progress_reports_each_cycle_and_failure_as_the_sync_runner_files_it() {
    let dir = TempDir::new().unwrap();
    let (node, engine) = node_and_engine_with_folders(dir.path(), &["vault"], &[]);
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    let mut subscription = dispatcher
        .subscribe(
            call(None, LOCAL_OWNER, "sync.progress", json!({})),
            cancellation().1,
        )
        .await
        .unwrap();
    // The state when the subscription opened.
    assert_eq!(next(&mut subscription).await["backends"], json!([]));

    let feed = engine.change_feed();
    feed.record("vault", &[]);
    let after_cycle = next(&mut subscription).await;
    assert_eq!(after_cycle["backends"][0]["backend"], "vault");
    assert_eq!(after_cycle["backends"][0]["cycles"], 1);

    feed.record_failure("vault", "the backend is down");
    let after_failure = next(&mut subscription).await;
    assert_eq!(after_failure["backends"][0]["failures"], 1);
    assert_eq!(
        after_failure["backends"][0]["last_error"],
        "the backend is down"
    );
}

#[tokio::test]
async fn folder_changes_reports_what_is_filed_under_the_directory_after_the_cursor() {
    let dir = TempDir::new().unwrap();
    let (node, engine) = node_and_engine_with_folders(dir.path(), &["vault"], &[]);
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    let (backend, backend_path) = {
        let vfs = engine.vfs();
        let tree = vfs.read().unwrap();
        let (backend, backend_path, _) = tree.resolve_listing(Path::new("vault")).unwrap();
        (backend, backend_path)
    };
    let root = ItemId::new(
        backend.id(),
        &resolve_listing_native_id(backend.as_ref(), &backend_path)
            .await
            .unwrap(),
    );
    let entry = |native: &str, name: &str| {
        FileEntry::file(ItemId::new("vault", native), root.clone(), name.to_owned())
    };
    let mut subscription = dispatcher
        .subscribe(
            call(
                None,
                LOCAL_OWNER,
                "folder.changes",
                json!({"folder": "vault"}),
            ),
            cancellation().1,
        )
        .await
        .unwrap();

    let feed = engine.change_feed();
    feed.record("vault", &[Change::Created(entry("a", "a.txt"))]);
    let first = next(&mut subscription).await;
    assert_eq!(first["resync"], false);
    assert_eq!(first["changes"][0]["kind"], "created");
    assert_eq!(first["changes"][0]["name"], "a.txt");
    let cursor = first["cursor"].clone();

    feed.record(
        "vault",
        &[
            Change::Created(entry("b", "b.txt")),
            Change::Deleted(entry("a", "a.txt")),
        ],
    );
    let second = next(&mut subscription).await;
    assert_eq!(
        second["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|change| change["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["created", "deleted"]
    );

    // A client resuming from the first event's cursor is told of both later changes at once.
    let mut resumed = dispatcher
        .subscribe(
            call(
                None,
                LOCAL_OWNER,
                "folder.changes",
                json!({"folder": "vault", "cursor": cursor}),
            ),
            cancellation().1,
        )
        .await
        .unwrap();
    assert_eq!(
        next(&mut resumed).await["changes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test]
async fn a_folder_that_places_no_copies_has_no_replication_to_watch_and_authority_is_per_folder() {
    let dir = TempDir::new().unwrap();
    let (node, _) = node_and_engine_with_folders(dir.path(), &["vault", "other"], &[]);
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&held(
        "watcher",
        Capability::StatusRead,
        Scope::folder("vault"),
    ))
    .unwrap();
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();

    let refused = dispatcher
        .subscribe(
            call(
                None,
                LOCAL_OWNER,
                "folder.replication.watch",
                json!({"folder": "vault"}),
            ),
            cancellation().1,
        )
        .await;
    let Err(DispatchError::SubscriptionSource(failure)) = refused else {
        panic!("expected a refusal from the source");
    };
    assert_eq!(failure["code"], "not_found");

    let watch = |folder: &str| {
        call(
            Some(device("watcher")),
            "watcher",
            "folder.changes",
            json!({"folder": folder}),
        )
    };
    assert!(
        dispatcher
            .subscribe(watch("vault"), cancellation().1)
            .await
            .is_ok()
    );
    assert!(matches!(
        dispatcher.subscribe(watch("other"), cancellation().1).await,
        Err(DispatchError::Denied)
    ));
}
