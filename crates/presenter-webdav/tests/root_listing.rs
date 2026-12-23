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
use cascade_engine::types::{CacheState, ItemId, VfsItem};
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

/// An item as the sync runner hands it over: with the ids the backend and the engine give it.
fn item(id: &str, parent: &str, path: &str, is_dir: bool) -> VfsItem {
    VfsItem {
        id: ItemId(id.to_owned()),
        parent_id: ItemId(parent.to_owned()),
        name: path.rsplit('/').next().unwrap().to_owned(),
        path: path.to_owned(),
        is_dir,
        size: None,
        mod_time: None,
        cache_state: CacheState::Online,
        mime_type: None,
    }
}

/// The engine hands the server a mount point under the backend's root id, `/` for a local backend, and files under that id; a directory made through the server is listed beside them.
#[tokio::test]
async fn a_mount_point_held_under_the_root_id_lists_the_whole_top_level() {
    let (store, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::write(store.path().join("synced.txt"), "out").unwrap();
    let backend: Arc<dyn Backend> = Arc::from(
        cascade_backend_local::create_backend(&toml::Value::Table(
            toml::toml! { root_path = (store.path().to_str().unwrap()) id = "files" },
        ))
        .unwrap(),
    );
    let items = Arc::new(tokio::sync::RwLock::new(Default::default()));
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::clone(&items),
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
    for held in [
        item("files:/", "root:root", "files", true),
        item("files:synced.txt", "files:/", "files/synced.txt", false),
    ] {
        items.write().await.insert(held.id.0.clone(), held);
    }

    let client = reqwest::Client::new();
    let url = format!("http://127.0.0.1:{}/files", server.port());
    let request = |method: &str, path: &str| {
        client
            .request(
                Method::from_bytes(method.as_bytes()).unwrap(),
                format!("{url}{path}"),
            )
            .header("Depth", "1")
            .send()
    };
    assert!(
        request("MKCOL", "/made")
            .await
            .unwrap()
            .status()
            .is_success()
    );
    let listing = request("PROPFIND", "").await.unwrap().text().await.unwrap();

    assert!(listing.contains("/files/synced.txt"), "{listing}");
    assert!(listing.contains("/files/made"), "{listing}");
    server.stop().await.unwrap();
}
