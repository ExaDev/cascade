#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The `WebDAV` presenter over a composite store (a P2P store and a whole-object target, behind the scope-policy layer the daemon puts in front of every backend), the shape an adoption writes into.
//!
//! A client makes the collections of a nested path with `MKCOL`, stores a file there with a create-only `PUT`, and then, from a server started afresh over the same state, asks for the file directly, as `cascade adopt run` does after a daemon restart: no listing comes first. `GET`, `HEAD` and `PROPFIND` must find what the create-only `PUT` reports as taken, and each collection must sit where the client made it, not at the store's root.

#[path = "../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cascade_backend_composite::{CompositeBackend, CompositeConfig, FixedPolicy, ResolvedScope};
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::ScopedBackend;
use cascade_engine::db::StateDb;
use cascade_engine::replication::{ReplicationPolicy, Target};
use cascade_presenter_webdav::server::WebDavServer;
use p2p_harness::Node;
use reqwest::{Method, StatusCode};

const STORE: &str = "store";
const CONTENT: &str = "hello";

/// What a daemon holds across restarts: the P2P node's files, the whole-object target's directory and the state database.
struct Store {
    node: Node,
    vault_dir: tempfile::TempDir,
    state_dir: tempfile::TempDir,
}

impl Store {
    fn new() -> Self {
        Self {
            node: Node::new("mesh"),
            vault_dir: tempfile::tempdir().unwrap(),
            state_dir: tempfile::tempdir().unwrap(),
        }
    }

    /// The mounted backend as the daemon builds it: the composite of the node and the target, wrapped in the scope layer.
    fn backend(&self) -> Arc<dyn Backend> {
        let vault: Arc<dyn Backend> = Arc::from(
            cascade_backend_local::create_backend(&toml::Value::Table(
                toml::toml! { root_path = (self.vault_dir.path().to_str().unwrap()) id = "vault" },
            ))
            .unwrap(),
        );
        let targets = vec![
            Target {
                name: "mesh".into(),
                class: TargetClass::Fast,
                role: TargetRole::Store,
                zone: None,
                capacity: None,
                device: Some(self.node.id()),
            },
            Target {
                name: "vault".into(),
                class: TargetClass::Slow,
                role: TargetRole::Store,
                zone: None,
                capacity: None,
                device: None,
            },
        ];
        let policy = Arc::new(FixedPolicy(ResolvedScope {
            replication: ReplicationPolicy {
                min_copies: 1,
                min_zones: 1,
                max_copies: None,
                must_hold: Vec::new(),
            },
            ..ResolvedScope::default()
        }));
        let children: Vec<(String, Arc<dyn Backend>)> = vec![
            ("mesh".into(), self.node.backend.clone()),
            ("vault".into(), vault),
        ];
        let composite: Arc<dyn Backend> = Arc::new(
            CompositeBackend::new(CompositeConfig {
                id: STORE.into(),
                display_name: "Store".into(),
                children,
                targets,
                policy,
            })
            .unwrap(),
        );
        Arc::new(ScopedBackend::reading_own_policy(composite, "test"))
    }

    fn db(&self) -> Arc<StateDb> {
        let db = StateDb::open(&self.state_dir.path().join("state.db")).unwrap();
        db.register_backend(STORE, "composite", "Store", Some("shared"), None)
            .unwrap();
        Arc::new(db)
    }

    /// A server started as the daemon starts one: an empty item map, the store mounted at `/shared`, and the state database.
    async fn serve(&self, backend: &Arc<dyn Backend>) -> Dav {
        let cache = tempfile::tempdir().unwrap();
        let server = WebDavServer::start(
            "127.0.0.1:0",
            Arc::new(tokio::sync::RwLock::new(Default::default())),
            cache.path().to_path_buf(),
            Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(backend)])),
            Arc::new(tokio::sync::RwLock::new(vec![(
                PathBuf::from("shared"),
                Arc::clone(backend),
            )])),
            Some(self.db()),
        )
        .await
        .unwrap();
        Dav {
            server,
            client: reqwest::Client::new(),
            _cache: cache,
        }
    }
}

struct Dav {
    server: WebDavServer,
    client: reqwest::Client,
    _cache: tempfile::TempDir,
}

impl Dav {
    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}/shared/{path}", self.server.port())
    }

    async fn send(&self, method: &str, path: &str) -> reqwest::Response {
        self.client
            .request(
                Method::from_bytes(method.as_bytes()).unwrap(),
                self.url(path),
            )
            .send()
            .await
            .unwrap()
    }

    async fn mkcol(&self, path: &str) -> StatusCode {
        self.send("MKCOL", path).await.status()
    }

    async fn put_create_only(&self, path: &str, body: &str) -> StatusCode {
        self.client
            .put(self.url(path))
            .header("If-None-Match", "*")
            .body(body.to_owned())
            .send()
            .await
            .unwrap()
            .status()
    }

    async fn propfind(&self, path: &str, depth: &str) -> (StatusCode, String) {
        let response = self
            .client
            .request(Method::from_bytes(b"PROPFIND").unwrap(), self.url(path))
            .header("Depth", depth)
            .send()
            .await
            .unwrap();
        (response.status(), response.text().await.unwrap())
    }
}

/// The names the store holds directly under its root.
async fn root_names(backend: &Arc<dyn Backend>) -> Vec<String> {
    let mut names: Vec<String> = backend
        .list_children(backend.root_native_id())
        .await
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    names.sort();
    names
}

/// Make `a/b` with `MKCOL`, one level at a time as a client does, and store `a/b/f.txt` in it with a create-only `PUT`.
async fn write_nested(dav: &Dav) {
    assert_eq!(dav.mkcol("a").await, StatusCode::CREATED, "MKCOL a");
    assert_eq!(dav.mkcol("a/b").await, StatusCode::CREATED, "MKCOL a/b");
    assert_eq!(
        dav.put_create_only("a/b/f.txt", CONTENT).await,
        StatusCode::CREATED,
        "PUT a/b/f.txt"
    );
}

/// A collection made inside another with `MKCOL` is made there, not at the store's root.
#[tokio::test(flavor = "multi_thread")]
async fn mkcol_makes_a_nested_collection_inside_its_parent() {
    let store = Store::new();
    let backend = store.backend();
    let dav = store.serve(&backend).await;
    write_nested(&dav).await;

    assert_eq!(root_names(&backend).await, vec!["a".to_owned()]);
    let nested = backend.metadata(Path::new("a/b")).await.unwrap();
    assert!(nested.is_dir, "a/b is a directory: {nested:?}");
    let file = backend.metadata(Path::new("a/b/f.txt")).await.unwrap();
    assert_eq!(file.size, Some(CONTENT.len() as u64));
}

/// A file written by an earlier server is served by a new one over the same state, when the client asks for it directly, and every method agrees with the create-only `PUT` that it exists.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_written_before_a_restart_is_served_without_a_listing() {
    let mut store = Store::new();
    {
        let backend = store.backend();
        let dav = store.serve(&backend).await;
        write_nested(&dav).await;
        dav.server.stop().await.unwrap();
    }
    store.node.restart("mesh").await;
    let backend = store.backend();
    let dav = store.serve(&backend).await;

    assert_eq!(
        dav.put_create_only("a/b/f.txt", "other").await,
        StatusCode::PRECONDITION_FAILED,
        "the create-only PUT finds the file"
    );

    let head = dav.send("HEAD", "a/b/f.txt").await;
    assert_eq!(head.status(), StatusCode::OK, "HEAD a/b/f.txt");
    assert_eq!(
        head.headers()
            .get(reqwest::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok()),
        Some("5"),
    );

    let get = dav.send("GET", "a/b/f.txt").await;
    assert_eq!(get.status(), StatusCode::OK, "GET a/b/f.txt");
    assert_eq!(get.text().await.unwrap(), CONTENT);

    let (status, body) = dav.propfind("a/b/f.txt", "0").await;
    assert_eq!(status, StatusCode::MULTI_STATUS, "PROPFIND a/b/f.txt");
    assert!(body.contains("/shared/a/b/f.txt"), "{body}");

    let (status, body) = dav.propfind("a/b/", "1").await;
    assert_eq!(status, StatusCode::MULTI_STATUS, "PROPFIND a/b/");
    assert!(body.contains("/shared/a/b/f.txt"), "{body}");

    let (status, body) = dav.propfind("", "1").await;
    assert_eq!(status, StatusCode::MULTI_STATUS, "PROPFIND /shared/");
    assert!(body.contains("/shared/a"), "{body}");
    assert!(
        !body.contains("/shared/b"),
        "b is listed at the root: {body}"
    );
}

/// A path the store does not hold is still not found, from a cold server too.
#[tokio::test(flavor = "multi_thread")]
async fn a_missing_path_is_not_found_from_a_cold_server() {
    let store = Store::new();
    let backend = store.backend();
    let dav = store.serve(&backend).await;
    for method in ["GET", "HEAD"] {
        assert_eq!(
            dav.send(method, "a/missing.txt").await.status(),
            StatusCode::NOT_FOUND,
            "{method}"
        );
    }
    assert_eq!(
        dav.propfind("a/missing.txt", "0").await.0,
        StatusCode::NOT_FOUND
    );
}
