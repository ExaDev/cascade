#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A conditional `PUT` (`If-Match`) is checked and written in one step by the
//! backend's commit, so of several writers that read the same version exactly
//! one lands and the rest get `412`. Run against the local and P2P backends.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use cascade_engine::backend::{Backend, MountedBackend};
use cascade_engine::engine::{Engine, EngineConfig};
use cascade_engine::manage::{Capability, CapabilityToken, DeviceId, Scope};
use cascade_web_api::auth::BEARER_DEVICE_HEADER;
use cascade_web_api::state::{AppState, BindConfig, NodeIdentity, Readiness};
use chrono::{Duration, Utc};
use data_encoding::BASE64;
use serde_json::Value;
use tower::ServiceExt as _;

/// Writers racing on one base version in each round.
const WRITERS: usize = 8;
/// Rounds per backend, each on a fresh file.
const ROUNDS: usize = 20;

struct Api {
    router: Router,
    /// The folder id the file routes serve the backend under.
    folder: &'static str,
    token: String,
    node: DeviceId,
    _dir: tempfile::TempDir,
}

impl Api {
    /// An API over one backend of `backend_type` mounted at `shared`, which the
    /// engine registers under that type: a P2P backend is served as folder
    /// `p2p-shared`, any other as `shared`.
    fn new(
        backend_type: &str,
        make_backend: impl FnOnce(&std::path::Path) -> Arc<dyn Backend>,
    ) -> Self {
        let folder = if backend_type == "p2p" {
            "p2p-shared"
        } else {
            "shared"
        };
        let dir = tempfile::tempdir().unwrap();
        let backend = make_backend(dir.path());
        let engine = Engine::new(EngineConfig {
            db_path: dir.path().join("state.db"),
            mount_point: dir.path().join("mount"),
            backends: vec![MountedBackend::new(
                Some("shared".into()),
                backend_type,
                backend,
            )],
            cache_dir: None,
            enable_p2p: true,
            p2p_data_dir: Some(dir.path().join("p2p")),
            p2p_posture: None,
            p2p_relay_endpoints: Vec::new(),
            p2p_relay_shared_secret: None,
            backend_factory: None,
        })
        .unwrap();
        let identity = engine.device_identity().unwrap().clone();
        let node = DeviceId::new(identity.device_id.clone());
        let token = CapabilityToken::issue(
            "dw".to_owned(),
            &identity,
            &node,
            Capability::DataWrite,
            Scope::folder(folder),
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
            Arc::new(engine),
            NodeIdentity::new(identity),
            bind,
            Readiness::new(Utc::now()),
        );
        state.readiness.set_data_plane_ready(true);
        Self {
            router: cascade_web_api::build_router(state),
            folder,
            token: format!(
                "Bearer {}",
                BASE64.encode(&serde_json::to_vec(&token).unwrap())
            ),
            node,
            _dir: dir,
        }
    }

    fn put(&self, path: &str, body: &str, if_match: Option<&str>) -> Request<Body> {
        let mut req = Request::builder()
            .method("PUT")
            .uri(format!("/v1/files/{}/entries/{path}", self.folder))
            .header(header::AUTHORIZATION, &self.token)
            .header(BEARER_DEVICE_HEADER, self.node.as_str());
        if let Some(etag) = if_match {
            req = req.header(header::IF_MATCH, format!("\"{etag}\""));
        }
        req.body(Body::from(body.to_owned())).unwrap()
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Value) {
        send(self.router.clone(), req).await
    }
}

async fn send(router: Router, req: Request<Body>) -> (StatusCode, Value) {
    let response = router.oneshot(req).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// In every round, `WRITERS` conditional PUTs on the version the first PUT
/// returned: exactly one gets 200 and the rest 412.
async fn exactly_one_conditional_put_wins(api: &Api) {
    for round in 0..ROUNDS {
        let path = format!("race-{round}.txt");
        let (status, created) = api.send(api.put(&path, "base", None)).await;
        assert_eq!(status, StatusCode::OK, "round {round}: {created}");
        let etag = created["etag"].as_str().unwrap().to_owned();
        let barrier = Arc::new(tokio::sync::Barrier::new(WRITERS));
        let mut writers = Vec::new();
        for writer in 0..WRITERS {
            let (router, barrier) = (api.router.clone(), Arc::clone(&barrier));
            let req = api.put(&path, &format!("writer {writer}"), Some(&etag));
            writers.push(tokio::spawn(async move {
                barrier.wait().await;
                send(router, req).await
            }));
        }
        let mut statuses = Vec::new();
        for writer in writers {
            statuses.push(writer.await.unwrap().0);
        }
        let won = statuses.iter().filter(|s| **s == StatusCode::OK).count();
        let refused = statuses
            .iter()
            .filter(|s| **s == StatusCode::PRECONDITION_FAILED)
            .count();
        assert_eq!(
            (won, refused),
            (1, WRITERS - 1),
            "round {round}: {statuses:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_conditional_puts_on_a_local_backend() {
    let api = Api::new("local", |dir| {
        let root = dir.join("local");
        std::fs::create_dir_all(&root).unwrap();
        let config: toml::Value = toml::from_str(&format!(
            "root_path = {:?}\nid = \"shared\"",
            root.to_str().unwrap()
        ))
        .unwrap();
        Arc::from(cascade_backend_local::create_backend(&config).unwrap())
    });
    exactly_one_conditional_put_wins(&api).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_conditional_puts_on_a_p2p_backend() {
    let api = Api::new("p2p", |dir| {
        Arc::new(
            cascade_backend_p2p::P2pBackend::open(cascade_backend_p2p::P2pBackendConfig {
                instance_id: cascade_p2p::folder_id::folder_id_for("shared"),
                folder_id: cascade_p2p::folder_id::folder_id_for("shared"),
                display_name: "shared".into(),
                index_path: dir.join("index.db"),
                block_store_root: dir.join("blocks"),
                identity_dir: dir.join("identity"),
                ..Default::default()
            })
            .unwrap(),
        )
    });
    exactly_one_conditional_put_wins(&api).await;
}

/// An `If-Match` naming a version the file no longer has, or a file that does
/// not exist, is refused with 412 and writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_or_absent_if_match_is_412() {
    let api = Api::new("local", |dir| {
        let root = dir.join("local");
        std::fs::create_dir_all(&root).unwrap();
        let config: toml::Value = toml::from_str(&format!(
            "root_path = {:?}\nid = \"shared\"",
            root.to_str().unwrap()
        ))
        .unwrap();
        Arc::from(cascade_backend_local::create_backend(&config).unwrap())
    });
    let (_, first) = api.send(api.put("doc.txt", "one", None)).await;
    let stale = first["etag"].as_str().unwrap().to_owned();
    let (status, second) = api.send(api.put("doc.txt", "two", Some(&stale))).await;
    assert_eq!(status, StatusCode::OK, "{second}");
    assert_ne!(second["etag"].as_str(), Some(stale.as_str()));
    let (status, _) = api.send(api.put("doc.txt", "late", Some(&stale))).await;
    assert_eq!(status, StatusCode::PRECONDITION_FAILED);
    let (status, _) = api.send(api.put("absent.txt", "x", Some(&stale))).await;
    assert_eq!(status, StatusCode::PRECONDITION_FAILED);
}
