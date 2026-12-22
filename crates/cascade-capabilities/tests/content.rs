#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::{LOCAL_OWNER, Ports, id, registry};
use cascade_engine::manage::{Capability, DeviceId, Grant, Scope};
use common::{device, node_device, node_with_folders};
use herald::{
    DispatchError, Request, Resource, cancellation,
    content::{ContentError, ContentFailure, Download, Precondition, Upload},
};
use serde_json::{Value, json};
use std::io::Read as _;
use std::sync::Arc;
use tempfile::TempDir;

fn request(
    caller: Option<cascade_capabilities::Caller>,
    who: &str,
    name: &str,
    input: Value,
) -> Request {
    Request {
        capability: id(name),
        identity: who.to_owned(),
        input,
        confirmed: true,
        confirmation: None,
        context: caller.map(herald::Context::new),
        resource: Resource::Unscoped,
    }
}

fn dispatcher(node: &Arc<cascade_capabilities::Node>) -> herald::Dispatcher {
    registry(node, &Arc::new(Ports::new(Arc::clone(node)))).unwrap()
}

async fn upload(bytes: &[u8]) -> Upload {
    let (sender, body) = tokio::sync::mpsc::channel(4);
    sender.send(Ok(bytes.to_vec())).await.unwrap();
    Upload {
        media_type: "text/plain".to_owned(),
        length: Some(bytes.len() as u64),
        body,
    }
}

async fn body(download: Download) -> (herald::content::ContentMeta, Vec<u8>) {
    let Download::Body { meta, mut body } = download else {
        panic!("expected a body");
    };
    let mut bytes = Vec::new();
    while let Some(chunk) = body.recv().await {
        bytes.extend(chunk.unwrap());
    }
    (meta, bytes)
}

#[tokio::test]
async fn a_file_is_written_read_back_and_not_sent_again_to_a_reader_that_holds_it() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[]);
    let registry = dispatcher(&node);
    let at = |name: &str| {
        request(
            None,
            LOCAL_OWNER,
            name,
            json!({"folder": "vault", "path": "note.txt"}),
        )
    };
    let written = registry
        .write_content(
            at("file.write"),
            Precondition::default(),
            upload(b"hello").await,
            cancellation().1,
        )
        .await
        .unwrap();
    assert_eq!(written.length, Some(5));
    assert!(written.location.is_none());
    let tag = written.etag.clone().unwrap();

    let (meta, bytes) = body(
        registry
            .read_content(at("file.read"), Precondition::default(), cancellation().1)
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(bytes, b"hello");
    assert_eq!(meta.etag.as_deref(), Some(tag.as_str()));

    let unchanged = registry
        .read_content(
            at("file.read"),
            Precondition {
                if_match: None,
                if_none_match: Some(tag.clone()),
            },
            cancellation().1,
        )
        .await
        .unwrap();
    assert!(matches!(unchanged, Download::NotModified(_)));

    // A write that names a version that is not current is refused and changes nothing.
    let stale = registry
        .write_content(
            at("file.write"),
            Precondition {
                if_match: Some("\"stale\"".to_owned()),
                if_none_match: None,
            },
            upload(b"lost").await,
            cancellation().1,
        )
        .await;
    assert!(matches!(
        stale,
        Err(ContentError::Failed(ContentFailure::PreconditionFailed))
    ));
    let (_, bytes) = body(
        registry
            .read_content(at("file.read"), Precondition::default(), cancellation().1)
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(bytes, b"hello");

    // A write that names the version it holds lands.
    registry
        .write_content(
            at("file.write"),
            Precondition {
                if_match: Some(tag),
                if_none_match: None,
            },
            upload(b"second").await,
            cancellation().1,
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn creating_a_file_that_exists_is_refused_when_the_write_says_it_must_not() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[("vault", "a.txt", "x")]);
    let outcome = dispatcher(&node)
        .write_content(
            request(
                None,
                LOCAL_OWNER,
                "file.write",
                json!({"folder": "vault", "path": "a.txt"}),
            ),
            Precondition {
                if_match: None,
                if_none_match: Some("*".to_owned()),
            },
            upload(b"y").await,
            cancellation().1,
        )
        .await;
    assert!(matches!(
        outcome,
        Err(ContentError::Failed(ContentFailure::PreconditionFailed))
    ));
}

#[tokio::test]
async fn a_missing_file_or_a_directory_is_not_a_readable_file() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(dir.path(), &["vault"], &[("vault", "a.txt", "x")]);
    let registry = dispatcher(&node);
    let missing = registry
        .read_content(
            request(
                None,
                LOCAL_OWNER,
                "file.read",
                json!({"folder": "vault", "path": "nothing"}),
            ),
            Precondition::default(),
            cancellation().1,
        )
        .await;
    assert!(matches!(
        missing,
        Err(ContentError::Failed(ContentFailure::NotFound))
    ));
    let root = registry
        .read_content(
            request(
                None,
                LOCAL_OWNER,
                "file.read",
                json!({"folder": "vault", "path": ""}),
            ),
            Precondition::default(),
            cancellation().1,
        )
        .await;
    assert!(matches!(
        root,
        Err(ContentError::Failed(ContentFailure::Source(_)))
    ));
}

#[tokio::test]
async fn a_directory_is_archived_with_every_file_beneath_it() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(
        dir.path(),
        &["vault"],
        &[("vault", "a.txt", "one"), ("vault", "b.txt", "two")],
    );
    let registry = dispatcher(&node);
    registry
        .write_content(
            request(
                None,
                LOCAL_OWNER,
                "file.write",
                json!({"folder": "vault", "path": "c.txt"}),
            ),
            Precondition::default(),
            upload(b"three").await,
            cancellation().1,
        )
        .await
        .unwrap();
    let (meta, bytes) = body(
        registry
            .read_content(
                request(
                    None,
                    LOCAL_OWNER,
                    "file.archive",
                    json!({"folder": "vault", "path": ""}),
                ),
                Precondition::default(),
                cancellation().1,
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(meta.media_type, "application/gzip");
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes.as_slice()));
    let mut found: Vec<(String, String)> = archive
        .entries()
        .unwrap()
        .map(|entry| {
            let mut entry = entry.unwrap();
            let mut text = String::new();
            entry.read_to_string(&mut text).unwrap();
            (entry.path().unwrap().to_string_lossy().into_owned(), text)
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            ("a.txt".to_owned(), "one".to_owned()),
            ("b.txt".to_owned(), "two".to_owned()),
            ("c.txt".to_owned(), "three".to_owned()),
        ]
    );
}

#[tokio::test]
async fn a_device_reads_what_data_read_covers_and_writes_only_with_data_write() {
    let dir = TempDir::new().unwrap();
    let node = node_with_folders(
        dir.path(),
        &["vault", "other"],
        &[("vault", "a.txt", "x"), ("other", "b.txt", "y")],
    );
    let db = cascade_engine::db::StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert_grant(&Grant {
        grantee: DeviceId::new("reader"),
        capability: Capability::DataRead,
        scope: Scope::folder("vault"),
        granted_by: node_device(),
        expires: None,
    })
    .unwrap();
    let registry = dispatcher(&node);
    let read = |folder: &str, path: &str| {
        request(
            Some(device("reader")),
            "reader",
            "file.read",
            json!({"folder": folder, "path": path}),
        )
    };
    body(
        registry
            .read_content(
                read("vault", "a.txt"),
                Precondition::default(),
                cancellation().1,
            )
            .await
            .unwrap(),
    )
    .await;
    assert!(matches!(
        registry
            .read_content(
                read("other", "b.txt"),
                Precondition::default(),
                cancellation().1
            )
            .await,
        Err(ContentError::Refused(DispatchError::Denied))
    ));
    let write = registry
        .write_content(
            request(
                Some(device("reader")),
                "reader",
                "file.write",
                json!({"folder": "vault", "path": "a.txt"}),
            ),
            Precondition::default(),
            upload(b"z").await,
            cancellation().1,
        )
        .await;
    assert!(matches!(
        write,
        Err(ContentError::Refused(DispatchError::Denied))
    ));
}
