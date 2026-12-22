//! `docs/pwa/api-contract.md` lists the hand-written routes, and this test fails when the document and the router disagree: a route the router mounts that the document does not name, and a route the document names that the router does not answer. The routes the capability registry serves are documented by `docs/capability-reference.md` and `/v1/openapi.json`, which are generated.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use cascade_engine::engine::{Engine, EngineConfig};
use cascade_web_api::state::{AppState, BindConfig, NodeIdentity, Readiness};
use std::{collections::BTreeSet, path::PathBuf, sync::Arc};
use tower::ServiceExt as _;

/// The paths Herald serves for the capability registry.
const REGISTRY_ROUTES: &[&str] = &["/v1/capabilities", "/v1/operations", "/v1/openapi.json"];

fn crate_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// A path with each `{name}` or `{*name}` parameter reduced to `{}`, so a document and a router that name a parameter differently still agree.
fn normal(path: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in path.chars() {
        match c {
            '{' => {
                inside = true;
                out.push_str("{}");
            }
            '}' => inside = false,
            _ if inside => {}
            _ => out.push(c),
        }
    }
    out
}

/// Every `(method, path)` the document names in backticks as `METHOD /v1/path`, query strings left off.
fn documented() -> BTreeSet<(String, String)> {
    let text = std::fs::read_to_string(crate_path("../../docs/pwa/api-contract.md")).unwrap();
    let mut found = BTreeSet::new();
    for span in text.split('`').skip(1).step_by(2) {
        let Some((method, rest)) = span.split_once(' ') else {
            continue;
        };
        if !matches!(method, "GET" | "HEAD" | "POST" | "PUT" | "DELETE")
            || !rest.starts_with("/v1/")
        {
            continue;
        }
        let path = rest.split('?').next().unwrap();
        found.insert((method.to_owned(), normal(path)));
    }
    found
}

/// Every `/v1/...` path the router's route modules mount, read from their source.
fn mounted() -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    let mut files = vec![crate_path("src/router.rs")];
    for entry in std::fs::read_dir(crate_path("src/routes")).unwrap() {
        files.push(entry.unwrap().path());
    }
    for file in files {
        let text = std::fs::read_to_string(file).unwrap();
        let mut rest = text.as_str();
        while let Some(at) = rest.find(".route(") {
            rest = &rest[at + ".route(".len()..];
            let literal = rest.trim_start();
            if let Some(body) = literal.strip_prefix('"')
                && let Some(end) = body.find('"')
                && body.starts_with("/v1/")
            {
                paths.insert(normal(&body[..end]));
            }
        }
    }
    paths
}

fn router() -> axum::Router {
    let dir = tempfile::tempdir().unwrap();
    let identity = cascade_p2p::identity::DeviceIdentity::generate().unwrap();
    let engine = Engine::new(EngineConfig {
        db_path: dir.path().join("state.db"),
        mount_point: dir.path().join("mount"),
        backends: vec![cascade_engine::backend::MountedBackend::at_default(
            "null",
            Arc::new(cascade_engine::backend::NullBackend::new("root")),
        )],
        cache_dir: None,
        enable_p2p: false,
        p2p_data_dir: None,
        p2p_posture: None,
        p2p_relay_endpoints: Vec::new(),
        p2p_relay_shared_secret: None,
        backend_factory: None,
    })
    .unwrap();
    std::mem::forget(dir);
    let bind = BindConfig::new(
        "127.0.0.1:0".parse().unwrap(),
        None,
        Vec::new(),
        Vec::new(),
        3600,
        1024 * 1024,
        "test".to_owned(),
        None,
    )
    .unwrap();
    let state = AppState::new(
        Arc::new(engine),
        NodeIdentity::new(identity),
        bind,
        Readiness::new(chrono::Utc::now()),
    );
    cascade_web_api::build_router(state)
}

#[test]
fn every_mounted_route_is_documented() {
    let documented: BTreeSet<String> = documented().into_iter().map(|(_, path)| path).collect();
    let missing: Vec<_> = mounted().difference(&documented).cloned().collect();
    assert!(
        missing.is_empty(),
        "docs/pwa/api-contract.md does not name these routes: {missing:?}"
    );
}

#[tokio::test]
async fn every_documented_route_is_answered_by_the_router() {
    let router = router();
    let mut unanswered = Vec::new();
    for (method, path) in documented() {
        // Served by the registry's own routes, which this router mounts only for a node that has one.
        if REGISTRY_ROUTES
            .iter()
            .any(|prefix| path.starts_with(prefix))
        {
            continue;
        }
        let uri = path.replace("{}", "x");
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method(method.as_str())
                    .uri(&uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), 64 * 1024)
            .await
            .unwrap();
        // The router's own answer to a path it does not mount is an empty 404, and to a method it does not allow a 405. A handler's 404 carries the error envelope.
        if status == StatusCode::METHOD_NOT_ALLOWED
            || (status == StatusCode::NOT_FOUND && body.is_empty())
        {
            unanswered.push(format!("{method} {path}"));
        }
    }
    assert!(
        unanswered.is_empty(),
        "docs/pwa/api-contract.md names routes the router does not answer: {unanswered:?}"
    );
}
