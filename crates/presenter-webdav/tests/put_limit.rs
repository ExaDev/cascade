#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The largest `PUT` body a `WebDAV` server accepts is a setting of the server, so a deployment that adopts files larger than the default can raise it and one that wants a tighter bound can lower it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use cascade_backend_local::create_backend;
use cascade_engine::backend::Backend;
use cascade_presenter_webdav::server::WebDavServer;
use reqwest::StatusCode;

struct Dav {
    server: WebDavServer,
    client: reqwest::Client,
    _root: tempfile::TempDir,
    _cache: tempfile::TempDir,
}

impl Dav {
    async fn serve(max_put_body_bytes: usize) -> Self {
        let root = tempfile::tempdir().unwrap();
        let mut table = toml::map::Map::new();
        table.insert(
            "root_path".to_string(),
            toml::Value::String(root.path().to_str().unwrap().to_string()),
        );
        let config = toml::Value::Table(table);
        let backend: Arc<dyn Backend> = Arc::from(create_backend(&config).unwrap());
        let cache = tempfile::tempdir().unwrap();
        let server = WebDavServer::start_with_max_put_body(
            "127.0.0.1:0",
            Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            cache.path().to_path_buf(),
            Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(&backend)])),
            Arc::new(tokio::sync::RwLock::new(vec![(
                PathBuf::from("shared"),
                backend,
            )])),
            None,
            max_put_body_bytes,
        )
        .await
        .unwrap();
        Self {
            server,
            client: reqwest::Client::new(),
            _root: root,
            _cache: cache,
        }
    }

    fn url(&self, name: &str) -> String {
        format!("http://127.0.0.1:{}/shared/{name}", self.server.port())
    }

    async fn put(&self, name: &str, len: usize) -> StatusCode {
        self.client
            .put(self.url(name))
            .body(vec![b'x'; len])
            .send()
            .await
            .unwrap()
            .status()
    }
}

#[tokio::test]
async fn a_body_over_the_configured_limit_is_refused() {
    let dav = Dav::serve(1024 * 1024).await;
    assert_eq!(
        dav.put("big.bin", 2 * 1024 * 1024).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(dav.put("small.bin", 512 * 1024).await, StatusCode::CREATED);
}

#[tokio::test]
async fn a_raised_limit_accepts_a_body_the_default_would_refuse() {
    let size = cascade_presenter_webdav::server::DEFAULT_MAX_PUT_BODY_BYTES + 1024 * 1024;
    let dav = Dav::serve(size + 1).await;
    assert_eq!(dav.put("large.bin", size).await, StatusCode::CREATED);
    let stored = dav.client.get(dav.url("large.bin")).send().await.unwrap();
    assert_eq!(stored.status(), StatusCode::OK);
    assert_eq!(stored.bytes().await.unwrap().len(), size);
}
