#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A backend's top level is listed by the backend's own root id: a local backend's is `/`, and `root` there is a user's directory of that name (cascade issue 266).

use std::path::PathBuf;
use std::sync::Arc;

use cascade_engine::backend::Backend;
use cascade_presenter_webdav::server::WebDavServer;
use reqwest::Method;

/// A server started over what is already there lists the mount's top level, not the inside of a directory called `root`.
#[tokio::test]
async fn a_mount_lists_its_top_level_beside_a_directory_called_root() {
    let (store, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(store.path().join("root")).unwrap();
    std::fs::write(store.path().join("root/inside.txt"), "in").unwrap();
    std::fs::write(store.path().join("beside.txt"), "out").unwrap();
    let backend: Arc<dyn Backend> = Arc::from(
        cascade_backend_local::create_backend(&toml::Value::Table(
            toml::toml! { root_path = (store.path().to_str().unwrap()) id = "files" },
        ))
        .unwrap(),
    );
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(tokio::sync::RwLock::new(Default::default())),
        cache.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(&backend)])),
        Arc::new(tokio::sync::RwLock::new(vec![(
            PathBuf::from("files"),
            backend,
        )])),
        None,
    )
    .await
    .unwrap();

    let listing = reqwest::Client::new()
        .request(
            Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{}/files", server.port()),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    assert!(listing.contains("/files/beside.txt"), "{listing}");
    assert!(!listing.contains("inside.txt"), "{listing}");
    server.stop().await.unwrap();
}
