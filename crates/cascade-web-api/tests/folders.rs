#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The file and holdings routes serve every backend the engine mounts, by the
//! type the engine registers it under: a P2P backend as `p2p-<name>`, any
//! other backend as its name, each resolved to the prefix it is mounted at.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use cascade_engine::backend::{Backend, MountedBackend};
use cascade_engine::engine::{Engine, EngineConfig, NativeEngine};
use cascade_engine::manage::{Capability, CapabilityToken, DeviceId, Grant, Scope};
use cascade_web_api::auth::BEARER_DEVICE_HEADER;
use cascade_web_api::state::{AppState, BindConfig, NodeIdentity, Readiness};
use chrono::{Duration, Utc};
use data_encoding::BASE64;
use tower::ServiceExt as _;

struct Api {
    router: Router,
    engine: Arc<NativeEngine>,
    token: String,
    node: DeviceId,
    _dir: tempfile::TempDir,
}

fn local_backend(dir: &std::path::Path, id: &str) -> Arc<dyn Backend> {
    let root = dir.join(id);
    std::fs::create_dir_all(&root).unwrap();
    let config: toml::Value = toml::from_str(&format!(
        "root_path = {:?}\nid = {id:?}",
        root.to_str().unwrap()
    ))
    .unwrap();
    Arc::from(cascade_backend_local::create_backend(&config).unwrap())
}

impl Api {
    /// An API over the backends `mounts` builds, the caller granted
    /// `data:read`, `data:write` and `status:read` over each folder id in
    /// `folders`.
    fn new(mounts: impl FnOnce(&std::path::Path) -> Vec<MountedBackend>, folders: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let backends = mounts(dir.path());
        let engine = Arc::new(
            Engine::new(EngineConfig {
                db_path: dir.path().join("state.db"),
                mount_point: dir.path().join("mount"),
                backends,
                cache_dir: None,
                enable_p2p: true,
                p2p_data_dir: Some(dir.path().join("p2p")),
                p2p_posture: None,
                p2p_relay_endpoints: Vec::new(),
                p2p_relay_shared_secret: None,
                backend_factory: None,
            })
            .unwrap(),
        );
        let identity = engine.device_identity().unwrap().clone();
        let node = DeviceId::new(identity.device_id.clone());
        for folder in folders {
            for capability in [
                Capability::DataRead,
                Capability::DataWrite,
                Capability::StatusRead,
            ] {
                engine
                    .db()
                    .insert_grant(&Grant {
                        grantee: node.clone(),
                        capability,
                        scope: Scope::folder(*folder),
                        expires: None,
                        granted_by: node.clone(),
                    })
                    .unwrap();
            }
        }
        let token = CapabilityToken::issue(
            "sr".to_owned(),
            &identity,
            &node,
            Capability::StatusRead,
            Scope::Node,
            Utc::now() + Duration::days(1),
        )
        .unwrap();
        let bind = BindConfig::new(
            "127.0.0.1:0".parse().unwrap(),
            Some("https://pwa.example.com".to_owned()),
            Vec::new(),
            Vec::new(),
            3600,
            1024 * 1024,
            "test-version".to_owned(),
            None,
        )
        .unwrap();
        let state = AppState::new(
            Arc::clone(&engine),
            NodeIdentity::new(identity),
            bind,
            Readiness::new(Utc::now()),
        );
        state.readiness.set_data_plane_ready(true);
        Self {
            router: cascade_web_api::build_router(state),
            engine,
            token: format!(
                "Bearer {}",
                BASE64.encode(&serde_json::to_vec(&token).unwrap())
            ),
            node,
            _dir: dir,
        }
    }

    async fn send(&self, method: &str, uri: &str, body: &str) -> (StatusCode, Vec<u8>) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, &self.token)
            .header(BEARER_DEVICE_HEADER, self.node.as_str())
            .body(Body::from(body.to_owned()))
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, bytes.to_vec())
    }
}

/// A non-P2P backend is served under its own name, through every route the
/// acceptance harness drives: create a directory, write a file into it, read
/// it back and ask for its holdings.
#[tokio::test]
async fn a_non_p2p_backend_is_served_under_its_name() {
    let api = Api::new(
        |dir| {
            vec![MountedBackend::at_default(
                "local",
                local_backend(dir, "vault"),
            )]
        },
        &["vault", "p2p-vault"],
    );
    let (status, _) = api.send("POST", "/v1/folders/vault/dirs/docs", "").await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, body) = api
        .send("PUT", "/v1/files/vault/entries/docs/a.txt", "held")
        .await;
    assert!(
        status.is_success(),
        "{status} {}",
        String::from_utf8_lossy(&body)
    );
    let (status, body) = api
        .send("GET", "/v1/files/vault/entries/docs/a.txt", "")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"held");
    let (status, _) = api
        .send("GET", "/v1/folders/vault/holdings/docs/a.txt", "")
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = api
        .send("GET", "/v1/files/p2p-vault/entries/docs/a.txt", "")
        .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "a non-P2P backend has no p2p- id"
    );
}

/// The engine records the type each mount was configured with, which is what
/// the routes read; a re-start does not overwrite it.
#[tokio::test]
async fn the_engine_registers_each_backend_under_its_configured_type() {
    let api = Api::new(
        |dir| {
            vec![
                MountedBackend::at_default("local", local_backend(dir, "vault")),
                MountedBackend::at_default("composite", local_backend(dir, "all")),
            ]
        },
        &[],
    );
    let mut types: Vec<(String, String)> = api
        .engine
        .db()
        .list_backends()
        .unwrap()
        .into_iter()
        .map(|record| (record.id, record.backend_type))
        .collect();
    types.sort();
    assert_eq!(
        types,
        [
            ("all".to_owned(), "composite".to_owned()),
            ("vault".to_owned(), "local".to_owned())
        ]
    );
}

/// A folder resolves to the prefix its backend is mounted at, not to its
/// name: a backend `vault` mounted at `work/vault` is read there.
#[tokio::test]
async fn a_folder_resolves_to_its_mount_prefix() {
    let api = Api::new(
        |dir| {
            vec![
                MountedBackend::new(
                    Some("work/vault".to_owned()),
                    "local",
                    local_backend(dir, "vault"),
                ),
                MountedBackend::at_default("local", local_backend(dir, "work")),
            ]
        },
        &["vault"],
    );
    let (status, body) = api
        .send("PUT", "/v1/files/vault/entries/a.txt", "in vault")
        .await;
    assert!(
        status.is_success(),
        "{status} {}",
        String::from_utf8_lossy(&body)
    );
    let (status, body) = api.send("GET", "/v1/files/vault/entries/a.txt", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"in vault");
}

/// A P2P backend keeps its canonical BEP id, and a non-P2P backend whose name
/// starts with `p2p-` is served under that name and its own mount.
#[tokio::test]
async fn p2p_ids_stay_canonical_and_a_p2p_prefixed_name_is_its_own_folder() {
    let api = Api::new(
        |dir| {
            vec![
                MountedBackend::at_default(
                    "p2p",
                    Arc::new(
                        cascade_backend_p2p::P2pBackend::open(
                            cascade_backend_p2p::P2pBackendConfig {
                                instance_id: cascade_p2p::folder_id::folder_id_for("shared"),
                                folder_id: cascade_p2p::folder_id::folder_id_for("shared"),
                                display_name: "shared".into(),
                                index_path: dir.join("index.db"),
                                block_store_root: dir.join("blocks"),
                                identity_dir: dir.join("identity"),
                                ..Default::default()
                            },
                        )
                        .unwrap(),
                    ),
                ),
                MountedBackend::at_default("local", local_backend(dir, "p2p-notes")),
            ]
        },
        &["p2p-shared", "shared", "p2p-notes"],
    );
    let (status, body) = api
        .send("PUT", "/v1/files/p2p-shared/entries/a.txt", "mesh")
        .await;
    assert!(
        status.is_success(),
        "{status} {}",
        String::from_utf8_lossy(&body)
    );
    let (status, _) = api.send("GET", "/v1/files/shared/entries/a.txt", "").await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "a P2P backend is served only as p2p-<name>"
    );
    let (status, body) = api
        .send("PUT", "/v1/files/p2p-notes/entries/b.txt", "notes")
        .await;
    assert!(
        status.is_success(),
        "{status} {}",
        String::from_utf8_lossy(&body)
    );
    let (status, body) = api
        .send("GET", "/v1/files/p2p-notes/entries/b.txt", "")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"notes");
}

/// An id no mounted backend has is `404`.
#[tokio::test]
async fn an_unknown_folder_is_not_found() {
    let api = Api::new(
        |dir| {
            vec![MountedBackend::at_default(
                "local",
                local_backend(dir, "vault"),
            )]
        },
        &["elsewhere"],
    );
    let (status, _) = api
        .send("GET", "/v1/files/elsewhere/entries/a.txt", "")
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
