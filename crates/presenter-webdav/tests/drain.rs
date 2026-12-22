#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Stopping the server answers the uploads in flight before it returns, so the backends are closed only once what was acknowledged is stored (cascade issue 257).

#[path = "../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::ScopedBackend;
use cascade_engine::db::StateDb;
use cascade_presenter_webdav::server::WebDavServer;
use p2p_harness::{Node, assert_eventually};
use reqwest::{Method, StatusCode};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

/// The length of each upload: several blocks.
const LENGTH: usize = 1024 * 1024;

const UPLOADS: [&str; 3] = ["one.bin", "two.bin", "three.bin"];

/// The content of the upload named `name`.
fn content(name: &str) -> Vec<u8> {
    name.bytes().cycle().take(LENGTH).collect()
}

async fn serve(node: &Node, cache: &Path, state: &Path) -> WebDavServer {
    let db = StateDb::open(&state.join("state.db")).unwrap();
    db.register_backend("mesh", "p2p", "Mesh", Some("shared"), None)
        .unwrap();
    let store: Arc<dyn Backend> = node.backend.clone();
    let backend: Arc<dyn Backend> = Arc::new(ScopedBackend::reading_own_policy(store, "test"));
    WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        cache.to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(&backend)])),
        Arc::new(tokio::sync::RwLock::new(vec![(
            PathBuf::from("shared"),
            backend,
        )])),
        Some(Arc::new(db)),
    )
    .await
    .unwrap()
}

/// Send the head of a `PUT` of `name` and the first half of its body.
async fn begin_put(port: u16, name: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let head = format!(
        "PUT /shared/{name} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {LENGTH}\r\nIf-None-Match: *\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream
        .write_all(&content(name)[..LENGTH / 2])
        .await
        .unwrap();
    stream
}

/// How many bodies the server is receiving: each has a temporary file in the cache directory.
fn receiving(cache: &Path) -> usize {
    std::fs::read_dir(cache)
        .unwrap()
        .filter(|entry| {
            let name = entry.as_ref().unwrap().file_name();
            name.to_string_lossy().starts_with(".partial-")
        })
        .count()
}

#[tokio::test]
async fn uploads_in_flight_at_shutdown_are_answered_and_kept() {
    let (cache, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut node = Node::new("mesh");
    let server = serve(&node, cache.path(), state.path()).await;
    let port = server.port();

    let mut streams = Vec::new();
    for name in UPLOADS {
        streams.push((name, begin_put(port, name).await));
    }
    assert_eventually("every body is arriving", || {
        std::future::ready(receiving(cache.path()) == UPLOADS.len())
    })
    .await;

    let stopping = tokio::spawn(server.stop());
    // No new request is accepted once the server is stopping.
    let mut refused = false;
    for _ in 0..200 {
        refused = TcpStream::connect(("127.0.0.1", port)).await.is_err();
        if refused {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(refused, "the server still accepts connections");
    assert!(!stopping.is_finished(), "stopped with uploads in flight");

    for (name, stream) in &mut streams {
        stream
            .write_all(&content(name)[LENGTH / 2..])
            .await
            .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 201"), "{name}: {response:?}");
    }
    stopping.await.unwrap().unwrap();

    node.restart("mesh").await;
    let cache = tempfile::tempdir().unwrap();
    let server = serve(&node, cache.path(), state.path()).await;
    let client = reqwest::Client::new();
    let url = |path: &str| format!("http://127.0.0.1:{}/shared/{path}", server.port());
    for name in UPLOADS {
        let response = client.get(url(name)).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{name}");
        assert_eq!(response.bytes().await.unwrap(), content(name), "{name}");
    }
    let listing = client
        .request(Method::from_bytes(b"PROPFIND").unwrap(), url(""))
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert_eq!(
        listing.matches("<D:href>").count(),
        UPLOADS.len() + 1,
        "{listing}"
    );
    server.stop().await.unwrap();
}

/// A body that never finishes arriving holds the stop only for the server's drain grace.
#[tokio::test]
async fn a_stalled_upload_holds_the_stop_for_no_longer_than_the_grace() {
    let (cache, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let node = Node::new("mesh");
    let server = serve(&node, cache.path(), state.path()).await;
    let _stalled = begin_put(server.port(), "stalled.bin").await;
    assert_eventually("the body is arriving", || {
        std::future::ready(receiving(cache.path()) == 1)
    })
    .await;

    // With the clock paused and nothing left to do, time runs straight to the grace.
    tokio::time::pause();
    let error = server.stop().await.unwrap_err();
    assert!(error.to_string().contains("still in flight"), "{error}");
}
