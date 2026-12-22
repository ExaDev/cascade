//! Per-route behaviour tests — error paths, validation, auth edge cases, and
//! malformed-input handling for the auth, backends, config, files, pins,
//! grants, and token routes.
//!
//! This file deliberately does not repeat the contract assertions already made
//! in `contract.rs` (happy-path shapes, request-id header, error envelope
//! structure). It focuses on the cases the contract test leaves blank: the
//! wrong capability, the wrong scope, malformed bodies, status transitions, and
//! the specific error codes each guard produces.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use cascade_engine::db::Approver;
use cascade_engine::engine::{Engine, EngineConfig};
use cascade_engine::manage::owner_session;
use cascade_engine::manage::{Capability, CapabilityToken, DeviceId, Scope};
use cascade_p2p::identity::DeviceIdentity;
use cascade_web_api::auth::BEARER_DEVICE_HEADER;
use cascade_web_api::state::{AppState, BindConfig, NodeIdentity, Readiness};
use chrono::{Duration, Utc};
use data_encoding::BASE64;
use serde_json::Value;
use tower::ServiceExt as _;

// ── Test harness (mirrors `contract.rs` — kept here so this file has no
//    dependency on the other test binary's internals) ──

struct Harness {
    router: Router,
    identity: DeviceIdentity,
    state: AppState,
    secret: std::sync::OnceLock<String>,
}

impl Harness {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::new(EngineConfig {
            db_path: dir.path().join("state.db"),
            mount_point: dir.path().join("mount"),
            backends: vec![cascade_engine::backend::MountedBackend::at_default(
                "null",
                Arc::new(cascade_engine::backend::NullBackend::new("root")),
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
        std::mem::forget(dir);

        let identity = engine.device_identity().expect("p2p identity").clone();
        let engine = Arc::new(engine);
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
            engine,
            NodeIdentity::new(identity.clone()),
            bind,
            Readiness::new(Utc::now()),
        );
        let router = cascade_web_api::build_router(state.clone());
        Self {
            router,
            identity,
            state,
            secret: std::sync::OnceLock::new(),
        }
    }

    /// The number of audit rows whose command and outcome satisfy `matches`.
    fn audit_rows(&self, matches: impl Fn(&str, &str) -> bool) -> usize {
        self.state
            .engine
            .db()
            .list_audit()
            .unwrap()
            .iter()
            .filter(|record| matches(&record.entry.command, &record.entry.outcome))
            .count()
    }

    fn node_id(&self) -> DeviceId {
        DeviceId::new(self.identity.device_id.clone())
    }

    fn set_ready(&self) {
        self.state.readiness.set_data_plane_ready(true);
    }

    fn issue(
        &self,
        label: &str,
        bearer: &DeviceId,
        cap: Capability,
        scope: Scope,
    ) -> CapabilityToken {
        let expires = Utc::now() + Duration::days(365);
        CapabilityToken::issue(
            label.to_owned(),
            &self.identity,
            bearer,
            cap,
            scope,
            expires,
        )
        .unwrap()
    }

    /// The node's shared secret, generated on first use as `cascade auth secret` does.
    fn shared_secret(&self) -> String {
        self.secret
            .get_or_init(|| {
                owner_session::create_shared_secret(self.state.engine.db(), Utc::now())
                    .unwrap()
                    .unwrap()
            })
            .clone()
    }

    /// Obtain an owner session the way the PWA does, through the shared-secret
    /// login, and return the token with the bearer device it must be presented
    /// as.
    async fn owner_session(&self) -> (CapabilityToken, DeviceId) {
        let secret = self.shared_secret();
        let req = Request::builder()
            .method("POST")
            .uri("/v1/auth/secret")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({ "secret": secret }).to_string(),
            ))
            .unwrap();
        let (status, _, body) = self.send(req).await;
        assert_eq!(status, StatusCode::OK, "secret login: {body}");
        let token: CapabilityToken = serde_json::from_value(body).unwrap();
        let bearer_device = token.claims.bearer.clone();
        (token, bearer_device)
    }

    /// Whether the node treats `token`, presented as `bearer_device`, as an owner session: only an owner approves a device code, so the answer is read from whether it may. Returns `"owner"` or `"other"`.
    async fn session_class(&self, token: &CapabilityToken, bearer_device: &DeviceId) -> String {
        let (code, _) = request_device_code(self).await;
        let (status, _, body) = self
            .send(authed_post(
                &format!("/v1/auth/device/{code}/authorize"),
                token,
                bearer_device,
                &Value::Null,
            ))
            .await;
        match status {
            StatusCode::OK => "owner",
            StatusCode::FORBIDDEN => "other",
            other => panic!("approval answered {other}: {body}"),
        }
        .to_owned()
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Option<String>, Value) {
        let response = self.router.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let request_id = response
            .headers()
            .get(cascade_web_api::request_id::REQUEST_ID_HEADER)
            .and_then(|v| v.to_str().ok())
            .map(ToOwned::to_owned);
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, request_id, body)
    }
}

fn bearer(token: &CapabilityToken) -> String {
    let json = serde_json::to_vec(token).unwrap();
    format!("Bearer {}", BASE64.encode(&json))
}

fn authed_get(uri: &str, token: &CapabilityToken, bearer_device: &DeviceId) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::AUTHORIZATION, bearer(token))
        .header(BEARER_DEVICE_HEADER, bearer_device.as_str())
        .body(Body::empty())
        .unwrap()
}

fn authed_post(
    uri: &str,
    token: &CapabilityToken,
    bearer_device: &DeviceId,
    body: &Value,
) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::AUTHORIZATION, bearer(token))
        .header(BEARER_DEVICE_HEADER, bearer_device.as_str())
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(body).unwrap()))
        .unwrap()
}

fn authed_delete(uri: &str, token: &CapabilityToken, bearer_device: &DeviceId) -> Request<Body> {
    Request::builder()
        .method("DELETE")
        .uri(uri)
        .header(header::AUTHORIZATION, bearer(token))
        .header(BEARER_DEVICE_HEADER, bearer_device.as_str())
        .body(Body::empty())
        .unwrap()
}

fn assert_error_code(body: &Value, expected: &str) {
    let code = body
        .pointer("/error/code")
        .and_then(Value::as_str)
        .unwrap_or("(no code)");
    assert_eq!(code, expected, "unexpected error code in body: {body}");
}

// ── Auth route tests ──────────────────────────────────────────────────────────

/// A JSON `POST` with no session.
fn anonymous_post(uri: &str, body: &Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(body).unwrap()))
        .unwrap()
}

/// `request` as if it arrived over a connection from `peer`.
fn from_peer(mut request: Request<Body>, peer: &str) -> Request<Body> {
    let peer: SocketAddr = peer.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    request
}

/// What a page sends with its device-code request through the engine, for tests that create codes directly.
const fn requester(address: &str) -> owner_session::DeviceRequester<'_> {
    owner_session::DeviceRequester {
        address,
        label: Some("test page"),
        user_agent: None,
    }
}

/// Request a device code through the API, returning the displayed code and the poll secret.
async fn request_device_code(h: &Harness) -> (String, String) {
    request_device_code_from(h, "192.0.2.1:40000").await
}

/// Request a device code through the API from `peer`.
async fn request_device_code_from(h: &Harness, peer: &str) -> (String, String) {
    let (status, _, body) = h
        .send(from_peer(
            anonymous_post(
                "/v1/auth/device",
                &serde_json::json!({ "client": "test page" }),
            ),
            peer,
        ))
        .await;
    assert_eq!(status, StatusCode::CREATED, "device request: {body}");
    let code = body.get("code").and_then(Value::as_str).unwrap().to_owned();
    let poll_secret = body
        .get("poll_secret")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    (code, poll_secret)
}

/// Poll a device code with its poll secret.
async fn poll_device(h: &Harness, poll_secret: &str) -> (StatusCode, Value) {
    let (status, _, body) = h
        .send(anonymous_post(
            "/v1/auth/device/poll",
            &serde_json::json!({ "poll_secret": poll_secret }),
        ))
        .await;
    (status, body)
}

/// Approve a device code from an owner session.
async fn owner_approves(h: &Harness, code: &str) -> (StatusCode, Value) {
    let (owner_token, owner) = h.owner_session().await;
    let (status, _, body) = h
        .send(authed_post(
            &format!("/v1/auth/device/{code}/authorize"),
            &owner_token,
            &owner,
            &Value::Null,
        ))
        .await;
    (status, body)
}

#[tokio::test]
async fn auth_pair_missing_code_returns_not_found() {
    let h = Harness::new();
    let (status, _, body) = h
        .send(anonymous_post(
            "/v1/auth/pair",
            &serde_json::json!({ "code": "DOESNOTEXIST" }),
        ))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "body: {body}");
    assert_error_code(&body, "not_found");
}

#[tokio::test]
async fn auth_pair_code_is_single_use_and_yields_an_owner_session() {
    let h = Harness::new();
    let code = owner_session::create_pairing_code(h.state.engine.db(), Utc::now()).unwrap();
    let pair = serde_json::json!({ "code": code });

    let (status, _, body) = h.send(anonymous_post("/v1/auth/pair", &pair)).await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let token: CapabilityToken = serde_json::from_value(body).unwrap();
    let bearer_device = token.claims.bearer.clone();
    assert_eq!(h.session_class(&token, &bearer_device).await, "owner");

    let (again, _, again_body) = h.send(anonymous_post("/v1/auth/pair", &pair)).await;
    assert_eq!(again, StatusCode::GONE, "body: {again_body}");
    assert_error_code(&again_body, "gone");
}

#[tokio::test]
async fn auth_pair_expired_code_returns_gone() {
    let h = Harness::new();
    let long_ago = Utc::now() - Duration::hours(1);
    let code = owner_session::create_pairing_code(h.state.engine.db(), long_ago).unwrap();
    let (status, _, body) = h
        .send(anonymous_post(
            "/v1/auth/pair",
            &serde_json::json!({ "code": code }),
        ))
        .await;
    assert_eq!(status, StatusCode::GONE, "body: {body}");
    assert_error_code(&body, "gone");
    assert!(h.state.engine.db().list_tokens().unwrap().is_empty());
}

#[tokio::test]
async fn auth_pair_malformed_json_returns_error() {
    let h = Harness::new();
    let req = Request::builder()
        .method("POST")
        .uri("/v1/auth/pair")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("not json"))
        .unwrap();
    let (status, _, _) = h.send(req).await;
    assert!(
        status.is_client_error(),
        "expected a client error, got {status}"
    );
}

#[tokio::test]
async fn auth_bodies_are_bounded() {
    // The logins need no session, so they must not buffer an upload-sized body.
    let h = Harness::new();
    let huge = "A".repeat(64 * 1024);
    let (status, _, body) = h
        .send(anonymous_post(
            "/v1/auth/secret",
            &serde_json::json!({ "secret": huge }),
        ))
        .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "body: {body}");
}

#[tokio::test]
async fn auth_device_request_returns_a_code_and_a_separate_poll_secret() {
    let h = Harness::new();
    let (status, _, body) = h
        .send(anonymous_post("/v1/auth/device", &Value::Null))
        .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let code = body.get("code").and_then(Value::as_str).unwrap();
    let poll_secret = body.get("poll_secret").and_then(Value::as_str).unwrap();
    assert_ne!(code, poll_secret);
    assert_eq!(
        body.get("expires_in").and_then(Value::as_i64),
        Some(owner_session::DEVICE_CODE_TTL_SECONDS)
    );
}

#[tokio::test]
async fn auth_device_poll_before_approval_is_pending_and_never_carries_a_token() {
    let h = Harness::new();
    let (_, poll_secret) = request_device_code(&h).await;
    for _ in 0..3 {
        let (status, body) = poll_device(&h, &poll_secret).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "body: {body}");
        assert_error_code(&body, "authorization_pending");
        assert!(body.get("token").is_none(), "{body}");
    }
    assert!(h.state.engine.db().list_tokens().unwrap().is_empty());
}

#[tokio::test]
async fn auth_device_poll_unknown_secret_returns_not_found() {
    let h = Harness::new();
    let unknown = "A".repeat(owner_session::POLL_SECRET_CHARS);
    let (status, body) = poll_device(&h, &unknown).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "body: {body}");
    assert_error_code(&body, "not_found");
}

#[tokio::test]
async fn auth_device_poll_with_the_displayed_code_collects_nothing() {
    // The displayed code may be seen by others (a terminal, a process list), so
    // it must not work as the poll secret, even after approval.
    let h = Harness::new();
    let (code, _) = request_device_code(&h).await;
    let (approved, approve_body) = owner_approves(&h, &code).await;
    assert_eq!(approved, StatusCode::OK, "approve: {approve_body}");
    let tokens_before = h.state.engine.db().list_tokens().unwrap().len();
    let (status, body) = poll_device(&h, &code).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "body: {body}");
    assert_eq!(
        h.state.engine.db().list_tokens().unwrap().len(),
        tokens_before
    );
}

#[tokio::test]
async fn auth_device_poll_expired_code_returns_gone() {
    let h = Harness::new();
    let long_ago = Utc::now() - Duration::hours(1);
    let request =
        owner_session::request_device_code(h.state.engine.db(), requester("192.0.2.1"), long_ago)
            .unwrap();
    let (status, body) = poll_device(&h, &request.poll_secret).await;
    assert_eq!(status, StatusCode::GONE, "body: {body}");
    assert_error_code(&body, "gone");
}

#[tokio::test]
async fn auth_device_authorize_without_a_session_is_refused_and_issues_nothing() {
    let h = Harness::new();
    let (code, poll_secret) = request_device_code(&h).await;
    let (status, _, body) = h
        .send(anonymous_post(
            &format!("/v1/auth/device/{code}/authorize"),
            &Value::Null,
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
    assert!(h.state.engine.db().list_tokens().unwrap().is_empty());
    let (poll_status, poll_body) = poll_device(&h, &poll_secret).await;
    assert_eq!(poll_status, StatusCode::FORBIDDEN, "poll: {poll_body}");
    assert_error_code(&poll_body, "authorization_pending");
}

#[tokio::test]
async fn auth_device_authorize_by_a_non_owner_session_is_forbidden() {
    let h = Harness::new();
    let (code, poll_secret) = request_device_code(&h).await;
    let (token, peer) = node_issued_peer_token(&h);
    let (status, _, body) = h
        .send(authed_post(
            &format!("/v1/auth/device/{code}/authorize"),
            &token,
            &peer,
            &Value::Null,
        ))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "body: {body}");
    assert_error_code(&body, "forbidden");
    let (poll_status, _) = poll_device(&h, &poll_secret).await;
    assert_eq!(poll_status, StatusCode::FORBIDDEN);
    let denied = h.audit_rows(|command, outcome| {
        command.starts_with("device code approve") && outcome == "denied"
    });
    assert_eq!(denied, 1);
}

#[tokio::test]
async fn auth_device_cross_origin_requests_cannot_approve() {
    let h = Harness::new();
    let (code, poll_secret) = request_device_code(&h).await;
    let uri = format!("/v1/auth/device/{code}/authorize");
    for origin in ["https://attacker.example", "http://localhost:9999"] {
        // A preflight is answered by the CORS layer and never reaches the handler.
        let preflight = Request::builder()
            .method("OPTIONS")
            .uri(&uri)
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type")
            .body(Body::empty())
            .unwrap();
        let (preflight_status, _, _) = h.send(preflight).await;
        assert!(
            !preflight_status.is_server_error(),
            "{origin}: {preflight_status}"
        );
        // A page's request carries no owner token, so it is refused.
        let request = Request::builder()
            .method("POST")
            .uri(&uri)
            .header(header::ORIGIN, origin)
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Body::empty())
            .unwrap();
        let (status, _, body) = h.send(request).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{origin}: {body}");
    }
    let (poll_status, poll_body) = poll_device(&h, &poll_secret).await;
    assert_eq!(poll_status, StatusCode::FORBIDDEN, "poll: {poll_body}");
    assert_error_code(&poll_body, "authorization_pending");
}

#[tokio::test]
async fn auth_device_authorize_unknown_code_returns_not_found() {
    let h = Harness::new();
    let (status, body) = owner_approves(&h, "AAAAAAAA").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "body: {body}");
    assert_error_code(&body, "not_found");
}

#[tokio::test]
async fn auth_device_authorize_twice_returns_conflict() {
    let h = Harness::new();
    let (code, _) = request_device_code(&h).await;
    let (first, first_body) = owner_approves(&h, &code).await;
    assert_eq!(first, StatusCode::OK, "body: {first_body}");
    let (second, second_body) = owner_approves(&h, &code).await;
    assert_eq!(second, StatusCode::CONFLICT, "body: {second_body}");
    assert_error_code(&second_body, "conflict");
}

#[tokio::test]
async fn auth_device_expired_code_cannot_be_approved() {
    let h = Harness::new();
    let long_ago = Utc::now() - Duration::hours(1);
    let request =
        owner_session::request_device_code(h.state.engine.db(), requester("192.0.2.1"), long_ago)
            .unwrap();
    let (status, body) = owner_approves(&h, &request.user_code).await;
    assert_eq!(status, StatusCode::GONE, "body: {body}");
    assert_error_code(&body, "gone");
    // The CLI path refuses it the same way.
    assert!(matches!(
        owner_session::approve_device_code(
            h.state.engine.db(),
            &request.user_code,
            Approver::Cli,
            Utc::now()
        ),
        Err(owner_session::AuthCodeError::Expired)
    ));
}

#[tokio::test]
async fn auth_device_pending_codes_are_bounded_per_requester_and_per_node() {
    let h = Harness::new();
    let per_requester = owner_session::MAX_PENDING_PER_REQUESTER;
    let mut codes = Vec::new();
    for _ in 0..per_requester {
        codes.push(request_device_code_from(&h, "192.0.2.1:40000").await.0);
    }
    // The same address, from another port, is the same requester.
    let refused = from_peer(
        anonymous_post("/v1/auth/device", &Value::Null),
        "192.0.2.1:40001",
    );
    let (status, _, body) = h.send(refused).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "body: {body}");
    assert_error_code(&body, "rate_limited");
    // Another requester is not locked out by the first.
    request_device_code_from(&h, "192.0.2.2:40000").await;

    // An approved code no longer counts as pending, so the bound frees a place.
    owner_session::approve_device_code(h.state.engine.db(), &codes[0], Approver::Cli, Utc::now())
        .unwrap();
    request_device_code_from(&h, "192.0.2.1:40000").await;

    // The node-wide bound holds whatever the number of requesters.
    let db = h.state.engine.db();
    let mut requester_index = 0u32;
    loop {
        requester_index += 1;
        let address = format!("198.51.100.{requester_index}");
        match owner_session::request_device_code(db, requester(&address), Utc::now()) {
            Ok(_) => {}
            Err(owner_session::AuthCodeError::TooManyPending) => break,
            Err(other) => panic!("{other}"),
        }
        assert!(requester_index <= owner_session::MAX_PENDING_DEVICE_CODES);
    }
}

#[tokio::test]
async fn every_login_route_refuses_a_body_not_declared_as_json() {
    let h = Harness::new();
    let secret = h.shared_secret();
    for (uri, body) in [
        ("/v1/auth/pair", serde_json::json!({ "code": "AAAAAAAA" })),
        ("/v1/auth/secret", serde_json::json!({ "secret": secret })),
        (
            "/v1/auth/device/poll",
            serde_json::json!({ "poll_secret": "x" }),
        ),
    ] {
        let request = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Body::from(body.to_string()))
            .unwrap();
        let (status, _, response) = h.send(request).await;
        assert_eq!(
            status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "{uri}: {response}"
        );
        assert_error_code(&response, "unsupported_media_type");
    }
    // The secret was right, but no session was issued without a JSON content type.
    assert!(h.state.engine.db().list_tokens().unwrap().is_empty());
}

#[tokio::test]
async fn auth_device_request_needs_a_json_content_type_and_records_nothing_without_one() {
    let h = Harness::new();
    // A page on another origin can send a form or plain-text POST without a preflight; it must change nothing.
    for content_type in [
        None,
        Some("text/plain"),
        Some("application/x-www-form-urlencoded"),
    ] {
        let mut request = Request::builder()
            .method("POST")
            .uri("/v1/auth/device")
            .header(header::ORIGIN, "https://attacker.example");
        if let Some(content_type) = content_type {
            request = request.header(header::CONTENT_TYPE, content_type);
        }
        let (status, _, body) = h.send(request.body(Body::empty()).unwrap()).await;
        assert_eq!(
            status,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "{content_type:?}: {body}"
        );
        assert_error_code(&body, "unsupported_media_type");
    }
    // None of them recorded a code: the same requester still has its whole per-requester share. An empty JSON-typed body is accepted, as older pages send.
    let json_request = || {
        Request::builder()
            .method("POST")
            .uri("/v1/auth/device")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::empty())
            .unwrap()
    };
    for _ in 0..owner_session::MAX_PENDING_PER_REQUESTER {
        let (status, _, body) = h.send(json_request()).await;
        assert_eq!(status, StatusCode::CREATED, "body: {body}");
    }
    let (status, _, body) = h.send(json_request()).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "body: {body}");
}

#[tokio::test]
async fn login_routes_are_rate_limited_per_requester() {
    let h = Harness::new();
    let attempt = |peer: &str| {
        from_peer(
            anonymous_post("/v1/auth/pair", &serde_json::json!({ "code": "AAAAAAAA" })),
            peer,
        )
    };
    for _ in 0..cascade_web_api::throttle::LOGIN_BURST {
        let (status, _, body) = h.send(attempt("203.0.113.9:1000")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "body: {body}");
    }
    let response = h
        .router
        .clone()
        .oneshot(attempt("203.0.113.9:1001"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry_after: u64 = response
        .headers()
        .get(header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .unwrap();
    assert!(retry_after >= 1);
    // The bucket is the requester's own.
    let (status, _, _) = h.send(attempt("203.0.113.10:1000")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn requests_naming_a_foreign_host_are_refused_before_any_route() {
    let h = Harness::new();
    let secret = h.shared_secret();
    for (host, allowed) in [
        ("rebind.example:7842", false),
        ("127.0.0.1.rebind.example", false),
        ("localhost:7842", true),
        ("127.0.0.1:7842", true),
        ("[::1]:7842", true),
    ] {
        let mut request = secret_login(&secret);
        request
            .headers_mut()
            .insert(header::HOST, host.parse().unwrap());
        let (status, _, body) = h.send(request).await;
        if allowed {
            assert_eq!(status, StatusCode::OK, "{host}: {body}");
        } else {
            assert_eq!(status, StatusCode::FORBIDDEN, "{host}: {body}");
        }
    }
}

#[tokio::test]
async fn only_the_bundle_origin_and_configured_origins_may_read_responses() {
    let h = Harness::new();
    for (origin, allowed) in [
        ("https://pwa.example.com", true),
        ("http://localhost:9999", false),
        ("http://127.0.0.1:5173", false),
        ("https://attacker.example", false),
    ] {
        let preflight = Request::builder()
            .method("OPTIONS")
            .uri("/v1/auth/pair")
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type")
            .body(Body::empty())
            .unwrap();
        let response = h.router.clone().oneshot(preflight).await.unwrap();
        let granted = response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_some_and(|value| value == origin);
        assert_eq!(granted, allowed, "{origin}");
    }
}

#[tokio::test]
async fn auth_device_approved_by_an_owner_yields_one_owner_session() {
    let h = Harness::new();
    let (code, poll_secret) = request_device_code(&h).await;
    let (approved, approve_body) = owner_approves(&h, &code).await;
    assert_eq!(approved, StatusCode::OK, "approve: {approve_body}");
    let tokens_after_approval = h.state.engine.db().list_tokens().unwrap().len();

    let (status, body) = poll_device(&h, &poll_secret).await;
    assert_eq!(status, StatusCode::OK, "poll: {body}");
    assert_eq!(
        body.get("status").and_then(Value::as_str),
        Some("authorised")
    );
    let token: CapabilityToken =
        serde_json::from_value(body.get("token").cloned().unwrap()).unwrap();
    assert_eq!(
        h.state.engine.db().list_tokens().unwrap().len(),
        tokens_after_approval + 1,
        "exactly one token is issued"
    );
    let bearer_device = token.claims.bearer.clone();
    assert_eq!(h.session_class(&token, &bearer_device).await, "owner");

    let (again, again_body) = poll_device(&h, &poll_secret).await;
    assert_eq!(again, StatusCode::GONE, "second poll: {again_body}");
    assert_error_code(&again_body, "gone");
    assert!(again_body.get("token").is_none());
}

#[tokio::test]
async fn auth_device_approved_by_the_cli_yields_an_owner_session() {
    // `cascade auth device approve` approves through the node's state database.
    let h = Harness::new();
    let (code, poll_secret) = request_device_code(&h).await;
    owner_session::approve_device_code(h.state.engine.db(), &code, Approver::Cli, Utc::now())
        .unwrap();
    let (status, body) = poll_device(&h, &poll_secret).await;
    assert_eq!(status, StatusCode::OK, "poll: {body}");
    let token: CapabilityToken =
        serde_json::from_value(body.get("token").cloned().unwrap()).unwrap();
    let bearer_device = token.claims.bearer.clone();
    assert_eq!(h.session_class(&token, &bearer_device).await, "owner");
}

/// A shared-secret login with `secret`.
fn secret_login(secret: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/v1/auth/secret")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "secret": secret }).to_string(),
        ))
        .unwrap()
}

#[tokio::test]
async fn auth_secret_answers_the_same_whether_or_not_a_secret_is_set() {
    let h = Harness::new();
    let (unset_status, _, unset_body) = h.send(secret_login("any-value")).await;
    h.shared_secret();
    let (wrong_status, _, wrong_body) = h.send(secret_login("any-value")).await;
    assert_eq!(unset_status, StatusCode::UNAUTHORIZED, "body: {unset_body}");
    assert_eq!(wrong_status, StatusCode::UNAUTHORIZED, "body: {wrong_body}");
    assert_eq!(
        unset_body.pointer("/error/message"),
        wrong_body.pointer("/error/message")
    );
    assert_error_code(&unset_body, "unauthorised");
}

#[tokio::test]
async fn auth_secret_correct_secret_issues_token() {
    let h = Harness::new();
    let secret = h.shared_secret();
    let (status, _, body) = h.send(secret_login(&secret)).await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    // The response body is a `CapabilityToken` JSON object.
    assert!(
        body.get("claims").is_some(),
        "expected token in body: {body}"
    );
}

#[tokio::test]
async fn auth_secret_refuses_the_stored_hash() {
    let h = Harness::new();
    h.shared_secret();
    let stored = h.state.engine.db().shared_secret_hash().unwrap().unwrap();
    let (status, _, body) = h.send(secret_login(&stored)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
}

// ── Backends route tests ──────────────────────────────────────────────────────

// ── Config route tests ────────────────────────────────────────────────────────

// ── Files / folders route tests ───────────────────────────────────────────────

#[tokio::test]
async fn file_get_requires_data_plane_ready() {
    // Before the readiness bit flips, data routes return 503.
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue(
        "dr",
        &node,
        Capability::DataRead,
        Scope::folder("p2p-shared"),
    );
    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/any.txt",
            &token,
            &node,
        ))
        .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "body: {body}");
    assert_error_code(&body, "data_plane_not_ready");
}

#[tokio::test]
async fn file_get_requires_data_read_not_status_read() {
    // A status:read token does not satisfy data:read.
    let h = Harness::new();
    let node = h.node_id();
    h.set_ready();
    let token = h.issue(
        "sr",
        &node,
        Capability::StatusRead,
        Scope::folder("p2p-shared"),
    );
    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/any.txt",
            &token,
            &node,
        ))
        .await;
    // 401 because the bearer does not hold data:read at all.
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn file_get_wrong_folder_scope_is_forbidden() {
    // The token holds data:read, but only over a different folder.
    let h = Harness::new();
    let node = h.node_id();
    h.set_ready();
    let token = h.issue(
        "dr",
        &node,
        Capability::DataRead,
        Scope::folder("p2p-other"),
    );
    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/any.txt",
            &token,
            &node,
        ))
        .await;
    // 403 because the caller holds data:read, just not over p2p-shared.
    assert_eq!(status, StatusCode::FORBIDDEN, "body: {body}");
    assert_error_code(&body, "forbidden");
}

#[tokio::test]
async fn file_delete_requires_data_plane_ready() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue(
        "dw",
        &node,
        Capability::DataWrite,
        Scope::folder("p2p-shared"),
    );
    let (status, _, body) = h
        .send(authed_delete(
            "/v1/files/p2p-shared/entries/any.txt",
            &token,
            &node,
        ))
        .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "body: {body}");
    assert_error_code(&body, "data_plane_not_ready");
}

#[tokio::test]
async fn archive_requires_data_plane_ready() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue(
        "dr",
        &node,
        Capability::DataRead,
        Scope::folder("p2p-shared"),
    );
    let (status, _, body) = h
        .send(authed_get("/v1/folders/p2p-shared/archive", &token, &node))
        .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "body: {body}");
    assert_error_code(&body, "data_plane_not_ready");
}

// ── Pins route tests ──────────────────────────────────────────────────────────

// ── Grants route tests ────────────────────────────────────────────────────────

// ── Token route tests ─────────────────────────────────────────────────────────

// ── Owner session derivation ──────────────────────────────────────────────────
//
// Owner is the class that may mint any token and revoke any token, so it must
// follow only from proof of control of the node: a login through a pairing code,
// the shared secret, or an approved device code. A token the node signed for a
// peer, or one a peer delegated, must never reach it.

/// A peer holding a narrow token the node signed for it (as `cascade token
/// issue` and `token.issue` both produce) together with the request that
/// peer could make with it.
fn node_issued_peer_token(h: &Harness) -> (CapabilityToken, DeviceId) {
    let peer = DeviceIdentity::generate().unwrap();
    let peer_id = DeviceId::new(peer.device_id);
    let token = h.issue(
        "peer-pin",
        &peer_id,
        Capability::PinWrite,
        Scope::folder("p2p-shared"),
    );
    (token, peer_id)
}

#[tokio::test]
async fn a_node_issued_peer_token_is_not_an_owner_session() {
    let h = Harness::new();
    let (token, peer) = node_issued_peer_token(&h);
    assert_ne!(h.session_class(&token, &peer).await, "owner");
}

#[tokio::test]
async fn a_token_the_node_issued_to_itself_is_not_an_owner_session() {
    // Owner follows from a login, not from the shape of the claims: a bounded
    // caller must not be able to obtain owner by naming the node as a bearer.
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("self", &node, Capability::StatusRead, Scope::Node);
    assert_ne!(h.session_class(&token, &node).await, "owner");
}

#[tokio::test]
async fn an_owner_session_from_a_login_is_an_owner() {
    let h = Harness::new();
    let (token, owner) = h.owner_session().await;
    assert_eq!(h.session_class(&token, &owner).await, "owner");
}

#[tokio::test]
async fn a_token_signed_by_another_node_is_refused() {
    let h = Harness::new();
    let other = DeviceIdentity::generate().unwrap();
    let node = h.node_id();
    let token = CapabilityToken::issue(
        "foreign".to_owned(),
        &other,
        &node,
        Capability::StatusRead,
        Scope::Node,
        Utc::now() + Duration::days(1),
    )
    .unwrap();
    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/probe",
            &token,
            &node,
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn an_owner_token_with_altered_claims_is_refused() {
    // Widening a signed owner token's claims after the fact breaks its signature.
    let h = Harness::new();
    let (mut token, owner) = h.owner_session().await;
    token.claims.capability = Capability::GrantAdmin;
    token.claims.scope = Scope::folder("p2p-shared");
    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/probe",
            &token,
            &owner,
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

// ── Auth edge cases ───────────────────────────────────────────────────────────

#[tokio::test]
async fn expired_token_is_rejected() {
    let h = Harness::new();
    // Issue a token that is already expired.
    let node = h.node_id();
    let past = Utc::now() - Duration::seconds(1);
    let token = CapabilityToken::issue(
        "expired".to_owned(),
        &h.identity,
        &node,
        Capability::StatusRead,
        Scope::Node,
        past,
    )
    .unwrap();

    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/probe",
            &token,
            &node,
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn malformed_bearer_is_rejected() {
    let h = Harness::new();
    let node = h.node_id();
    let req = Request::builder()
        .uri("/v1/files/p2p-shared/entries/probe")
        .header(header::AUTHORIZATION, "Bearer !!not-base64!!")
        .header(BEARER_DEVICE_HEADER, node.as_str())
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn wrong_bearer_device_header_returns_401() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("sr", &node, Capability::StatusRead, Scope::Node);
    // The token was issued to `node` but we present a different device id.
    let wrong_device = DeviceId::new("some-other-device".to_owned());
    let req = Request::builder()
        .uri("/v1/files/p2p-shared/entries/probe")
        .header(header::AUTHORIZATION, bearer(&token))
        .header(BEARER_DEVICE_HEADER, wrong_device.as_str())
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    // The bearer-device mismatch returns "bearer_mismatch", not "unauthorised".
    assert_error_code(&body, "bearer_mismatch");
}

#[tokio::test]
async fn non_bearer_scheme_returns_401() {
    let h = Harness::new();
    let node = h.node_id();
    let req = Request::builder()
        .uri("/v1/files/p2p-shared/entries/probe")
        .header(header::AUTHORIZATION, "Basic dXNlcjpwYXNz")
        .header(BEARER_DEVICE_HEADER, node.as_str())
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn revoked_token_is_rejected() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("sr", &node, Capability::StatusRead, Scope::Node);

    // Record the token in the DB and then revoke it.
    let db = h.state.engine.db();
    db.insert_token(&token, Utc::now()).unwrap();
    let token_id = &token.claims.token_id;
    db.revoke_token(token_id, Utc::now()).unwrap();

    let (status, _, body) = h
        .send(authed_get(
            "/v1/files/p2p-shared/entries/probe",
            &token,
            &node,
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

// ── File write-op route tests (create-dir, move) ──────────────────────────────

fn authed_put(
    uri: &str,
    token: &CapabilityToken,
    bearer_device: &DeviceId,
    body: &[u8],
) -> Request<Body> {
    Request::builder()
        .method("PUT")
        .uri(uri)
        .header(header::AUTHORIZATION, bearer(token))
        .header(BEARER_DEVICE_HEADER, bearer_device.as_str())
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(body.to_vec()))
        .unwrap()
}

#[tokio::test]
async fn put_file_requires_data_write() {
    let h = Harness::new();
    let node = h.node_id();
    h.set_ready();
    let token = h.issue(
        "sr",
        &node,
        Capability::StatusRead,
        Scope::folder("p2p-shared"),
    );
    let req = authed_put(
        "/v1/files/p2p-shared/entries/test.txt",
        &token,
        &node,
        b"hello",
    );
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn put_file_requires_data_plane_ready() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue(
        "dw",
        &node,
        Capability::DataWrite,
        Scope::folder("p2p-shared"),
    );
    let req = authed_put(
        "/v1/files/p2p-shared/entries/test.txt",
        &token,
        &node,
        b"hello",
    );
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "body: {body}");
    assert_error_code(&body, "data_plane_not_ready");
}

// ── Exec websocket route tests ────────────────────────────────────────────────
//
// The websocket upgrade (`WebSocketUpgrade`) needs a live connection's
// `OnUpgrade` extension, which a request driven through `oneshot` lacks, so a
// request that gets past the ticket check is answered `426` by the upgrade.
// The handler checks the ticket first, so a request without a valid ticket is
// `401` whether or not it is a well-formed upgrade, and a request that reaches
// `426` has passed every authority check.

/// A well-formed websocket upgrade request for `uri`.
fn upgrade_request(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::UPGRADE, "websocket")
        .header(header::CONNECTION, "upgrade")
        .header(header::SEC_WEBSOCKET_KEY, "dGhlIHNhbXBsZSBub25jZQ==")
        .header(header::SEC_WEBSOCKET_VERSION, "13")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn exec_ws_refuses_an_upgrade_without_a_valid_ticket() {
    let h = Harness::new();
    for uri in [
        "/v1/exec/ws?folder=work",
        "/v1/exec/ws?folder=work&ticket=",
        "/v1/exec/ws?folder=work&ticket=not-a-ticket-this-node-issued",
    ] {
        let (status, _, body) = h.send(upgrade_request(uri)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}: {body}");
        assert_error_code(&body, "unauthorised");
    }
}

/// A ticket for an `exec:pty` session over `work`, issued to a token that carries the capability itself (no on-node grant).
async fn exec_ticket(h: &Harness) -> (String, CapabilityToken) {
    let node = h.node_id();
    let token = h.issue("exec", &node, Capability::ExecPty, Scope::folder("work"));
    let (status, _, body) = h
        .send(authed_post(
            "/v1/exec/ticket",
            &token,
            &node,
            &serde_json::json!({"folder": "work"}),
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "ticket: {body}");
    let ticket = body
        .get("ticket")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    (ticket, token)
}

#[tokio::test]
async fn exec_ws_redeems_a_ticket_on_the_authority_it_was_issued_on() {
    // The token alone carries `exec:pty`, as at issue, so the redeem passes every check and reaches the upgrade.
    let h = Harness::new();
    let (ticket, _) = exec_ticket(&h).await;
    let (status, _, body) = h
        .send(upgrade_request(&format!(
            "/v1/exec/ws?folder=work&ticket={ticket}"
        )))
        .await;
    assert_eq!(status, StatusCode::UPGRADE_REQUIRED, "body: {body}");
    // The ticket is single-use.
    let (status, _, _) = h
        .send(upgrade_request(&format!(
            "/v1/exec/ws?folder=work&ticket={ticket}"
        )))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn exec_ws_refuses_a_ticket_whose_token_was_revoked_after_issue() {
    let h = Harness::new();
    let (ticket, token) = exec_ticket(&h).await;
    h.state
        .engine
        .db()
        .revoke_token(&token.claims.token_id, Utc::now())
        .unwrap();
    let (status, _, body) = h
        .send(upgrade_request(&format!(
            "/v1/exec/ws?folder=work&ticket={ticket}"
        )))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
}

#[tokio::test]
async fn exec_ws_refuses_a_ticket_once_a_token_it_was_delegated_from_is_revoked() {
    // The session presents a delegated token; revoking its parent after issue must refuse the ticket, though the leaf itself is not revoked.
    let h = Harness::new();
    let delegator = DeviceIdentity::generate().unwrap();
    let delegator_id = DeviceId::new(delegator.device_id.clone());
    let parent = h.issue(
        "exec-parent",
        &delegator_id,
        Capability::ExecPty,
        Scope::folder("work"),
    );
    let leaf_bearer = DeviceId::new("leaf-device".to_owned());
    let leaf = parent
        .delegate(
            "exec-leaf",
            &delegator,
            &leaf_bearer,
            Capability::ExecPty,
            Scope::folder("work"),
            Utc::now() + Duration::days(1),
        )
        .unwrap();
    let (status, _, body) = h
        .send(authed_post(
            "/v1/exec/ticket",
            &leaf,
            &leaf_bearer,
            &serde_json::json!({"folder": "work"}),
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "ticket: {body}");
    let ticket = body
        .get("ticket")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    h.state
        .engine
        .db()
        .revoke_token(&parent.claims.token_id, Utc::now())
        .unwrap();
    let (status, _, body) = h
        .send(upgrade_request(&format!(
            "/v1/exec/ws?folder=work&ticket={ticket}"
        )))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
}

// ── Exec ticket route tests ──────────────────────────────────────────────────

#[tokio::test]
async fn exec_ticket_without_auth_returns_401() {
    let h = Harness::new();
    let req = Request::builder()
        .method("POST")
        .uri("/v1/exec/ticket")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"folder":"work"}"#))
        .unwrap();
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn exec_ticket_without_folder_returns_422() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("exec", &node, Capability::ExecPty, Scope::folder("work"));
    let req = authed_post("/v1/exec/ticket", &token, &node, &serde_json::json!({}));
    let (status, _, body) = h.send(req).await;
    // Missing folder field: axum's Json extractor returns 422 for a missing
    // required field before the handler runs.
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
}

#[tokio::test]
async fn exec_ticket_without_exec_capability_returns_401() {
    let h = Harness::new();
    let node = h.node_id();
    // A token with only status:read cannot satisfy exec:pty.
    let token = h.issue("sr", &node, Capability::StatusRead, Scope::Node);
    let req = authed_post(
        "/v1/exec/ticket",
        &token,
        &node,
        &serde_json::json!({"folder": "work"}),
    );
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body: {body}");
    assert_error_code(&body, "unauthorised");
}

#[tokio::test]
async fn exec_ticket_with_node_wide_exec_returns_403() {
    // A dangerous capability is never satisfied node-wide, even if the bearer
    // holds a node-wide exec:pty grant. The folder must be a real subdirectory.
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("exec-node", &node, Capability::ExecPty, Scope::Node);
    let req = authed_post(
        "/v1/exec/ticket",
        &token,
        &node,
        &serde_json::json!({"folder": "/"}),
    );
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "body: {body}");
    assert_error_code(&body, "forbidden");
}

#[tokio::test]
async fn exec_ticket_with_right_capability_and_folder_succeeds() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("exec", &node, Capability::ExecPty, Scope::folder("work"));
    let req = authed_post(
        "/v1/exec/ticket",
        &token,
        &node,
        &serde_json::json!({"folder": "work"}),
    );
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(
        body.get("ticket").and_then(Value::as_str).is_some(),
        "expected ticket in body: {body}"
    );
    assert!(
        body.get("expires_at").and_then(Value::as_str).is_some(),
        "expected expires_at in body: {body}"
    );
}

#[tokio::test]
async fn exec_ticket_wrong_folder_scope_returns_403() {
    // The bearer holds exec:pty over "work" but asks for a ticket for "other".
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("exec", &node, Capability::ExecPty, Scope::folder("work"));
    let req = authed_post(
        "/v1/exec/ticket",
        &token,
        &node,
        &serde_json::json!({"folder": "other"}),
    );
    let (status, _, body) = h.send(req).await;
    // Holds the capability but not over "other" -> forbidden.
    assert_eq!(status, StatusCode::FORBIDDEN, "body: {body}");
    assert_error_code(&body, "forbidden");
}

#[tokio::test]
async fn exec_ticket_is_stored_and_single_use() {
    // Issue a ticket via the HTTP route, then redeem it twice through the
    // store on AppState. The first redeem succeeds; the second fails because
    // the ticket is single-use.
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("exec", &node, Capability::ExecPty, Scope::folder("work"));
    let req = authed_post(
        "/v1/exec/ticket",
        &token,
        &node,
        &serde_json::json!({"folder": "work"}),
    );
    let (status, _, body) = h.send(req).await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let ticket = body
        .get("ticket")
        .and_then(Value::as_str)
        .expect("ticket in body")
        .to_owned();

    let first = h.state.exec_tickets.redeem(&ticket);
    assert!(first.is_ok(), "first redeem should succeed");
    let second = h.state.exec_tickets.redeem(&ticket);
    assert!(second.is_err(), "second redeem should fail (single-use)");
}

#[tokio::test]
async fn exec_ticket_route_is_registered() {
    let h = Harness::new();
    let req = Request::builder()
        .method("POST")
        .uri("/v1/exec/ticket")
        .body(Body::empty())
        .unwrap();
    let (status, _, _body) = h.send(req).await;
    // Not 404: the route is wired. (401 or 422 is fine.)
    assert_ne!(status, StatusCode::NOT_FOUND, "route should be registered");
}

// ── Route authentication guard ────────────────────────────────────────────────
//
// Every route carries one guard class in `ROUTE_GUARDS`, and the test checks
// each route answers as its class requires. The router cannot list its routes,
// so the test reads every `.route(...)` registration from every source file of
// the crate, router included, checks that every `.merge(` merges a route
// module and that every module with routes is merged, and fails on any route
// without a class. A new route that issues, widens or revokes authority, or
// changes grants or shares, therefore has to be classified, and fails here
// unless it refuses a request without a session (and, for an owner route, a
// session that is not an owner's).

/// How a route is guarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Guard {
    /// Answers without a session: health, the bundle manifest, and the logins,
    /// each of which issues an owner session only on proof of control of the node.
    Public,
    /// Authorised by a single-use ticket from the authenticated
    /// `POST /v1/exec/ticket` instead of a session.
    Ticket,
    /// Needs a verified session, then the capability the route names.
    Session,
    /// Needs an owner session: the routes that confer or end owner authority.
    Owner,
}

/// Every route's guard class.
const ROUTE_GUARDS: &[(&str, &str, Guard)] = &[
    ("GET", "/v1/health", Guard::Public),
    ("GET", "/v1/bundle", Guard::Public),
    ("GET", "/v1/ready", Guard::Session),
    ("POST", "/v1/auth/pair", Guard::Public),
    ("POST", "/v1/auth/secret", Guard::Public),
    ("POST", "/v1/auth/device", Guard::Public),
    ("POST", "/v1/auth/device/poll", Guard::Public),
    ("POST", "/v1/auth/device/{code}/authorize", Guard::Owner),
    ("POST", "/v1/exec/ticket", Guard::Session),
    ("GET", "/v1/exec/ws", Guard::Ticket),
    ("GET", "/v1/folders/{folder}/archive", Guard::Session),
    ("GET", "/v1/files/{folder}/entries/{*path}", Guard::Session),
    ("HEAD", "/v1/files/{folder}/entries/{*path}", Guard::Session),
    ("PUT", "/v1/files/{folder}/entries/{*path}", Guard::Session),
    (
        "DELETE",
        "/v1/files/{folder}/entries/{*path}",
        Guard::Session,
    ),
];

/// The HTTP methods a method router can register.
const ROUTE_METHODS: &[&str] = &["get", "head", "post", "put", "delete", "patch", "options"];

/// Registrations the scan cannot see through; routes must be registered with
/// `.route(path, methods)` and modules combined with
/// `.merge(routes::<module>::routes())` only.
const OPAQUE_REGISTRATIONS: &[&str] =
    &[".nest(", ".nest_service(", ".route_service(", ".fallback("];

/// The form every `.merge(` call must take.
const MERGE_PREFIX: &str = ".merge(routes::";

/// The text of the method-router expression that starts at `rest`, up to the
/// `)` closing the `.route(` call.
fn method_router_expression(rest: &str) -> &str {
    let mut depth = 0usize;
    for (index, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' if depth == 0 => return rest.get(..index).unwrap(),
            ')' => depth -= 1,
            _ => {}
        }
    }
    panic!("unterminated .route( call");
}

/// The methods a method-router expression registers (`get(list).post(create)`,
/// `axum::routing::delete(remove)`).
fn methods_in(expression: &str) -> Vec<String> {
    let mut methods = Vec::new();
    for method in ROUTE_METHODS {
        let call = format!("{method}(");
        let mut from = 0;
        while let Some(found) = expression.get(from..).and_then(|tail| tail.find(&call)) {
            let at = from + found;
            let preceding = expression.get(..at).and_then(|head| head.chars().last());
            if preceding.is_none_or(|c| c == '.' || c == ':' || c.is_whitespace()) {
                methods.push(method.to_ascii_uppercase());
            }
            from = at + call.len();
        }
    }
    methods
}

/// What the scan read from the crate's sources.
#[derive(Debug, Default)]
struct RouteScan {
    /// Every `(method, path)` registered, with the module that registers it.
    routes: Vec<(String, String, String)>,
    /// The modules `.merge(routes::<module>::` names.
    merged: std::collections::BTreeSet<String>,
    /// The number of `.merge(` calls in any form.
    merge_calls: usize,
    /// Problems that make the scan incomplete.
    problems: Vec<String>,
}

/// Scan `sources`, each a module name (the file stem; `router` for the
/// router) and its text.
fn scan_sources(sources: &[(String, String)]) -> RouteScan {
    let mut scan = RouteScan::default();
    for (module, source) in sources {
        let source = source.replace("\r\n", "\n");
        for opaque in OPAQUE_REGISTRATIONS {
            if source.contains(opaque) {
                scan.problems.push(format!(
                    "{module}.rs registers routes with `{opaque}`, which this guard cannot enumerate"
                ));
            }
        }
        // The module that joins Herald's registry to the router merges routes this scan cannot read, since the registry registers them inside Herald, behind Herald's own boundary: `tests/capabilities.rs` checks that guard. It registers no route by hand, so anything it did would still be found by the scan of `.route(` below.
        if module != "capabilities" {
            scan.merge_calls += source.matches(".merge(").count();
        }
        for tail in source.split(MERGE_PREFIX).skip(1) {
            scan.merged
                .insert(tail.split("::").next().unwrap().to_owned());
        }
        for registration in source.split(".route(").skip(1) {
            let Some((path, rest)) = registration
                .trim_start()
                .strip_prefix('"')
                .and_then(|text| text.split_once('"'))
            else {
                scan.problems.push(format!(
                    "{module}.rs registers a route whose path is not a string literal"
                ));
                continue;
            };
            let Some(expression) = rest.trim_start().strip_prefix(',') else {
                scan.problems
                    .push(format!("{module}.rs: no method router for {path}"));
                continue;
            };
            let methods = methods_in(method_router_expression(expression));
            if methods.is_empty() {
                scan.problems
                    .push(format!("{module}.rs: no methods found for {path}"));
            }
            for method in methods {
                scan.routes.push((method, path.to_owned(), module.clone()));
            }
        }
    }
    if scan.merge_calls != scan.merged.len() {
        scan.problems.push(format!(
            "{} `.merge(` calls but {} distinct `{MERGE_PREFIX}<module>::` merges: merge each route module once, in that form",
            scan.merge_calls,
            scan.merged.len()
        ));
    }
    let registering: std::collections::BTreeSet<String> = scan
        .routes
        .iter()
        .map(|(_, _, module)| module.clone())
        .filter(|module| module != "router")
        .collect();
    if registering != scan.merged {
        scan.problems.push(format!(
            "modules that register routes {registering:?} differ from the modules merged {:?}",
            scan.merged
        ));
    }
    scan
}

/// Every source file of this crate, as (module name, text).
fn crate_sources() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let module = path.file_stem().unwrap().to_string_lossy().into_owned();
                out.push((module, std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let mut sources = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut sources,
    );
    assert!(!sources.is_empty());
    sources
}

/// A concrete URI for a route path, filling each `{param}` and `{*wildcard}`.
fn concrete_uri(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            if segment.starts_with("{*") {
                "placeholder/nested"
            } else if segment.starts_with('{') {
                "placeholder"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[test]
fn the_route_scan_reads_methods_from_every_registration_shape() {
    assert_eq!(methods_in("get(list).post(create)"), ["GET", "POST"]);
    assert_eq!(methods_in("axum::routing::delete(remove)"), ["DELETE"]);
    assert_eq!(
        methods_in("get(get_file)\n.head(head_file)\n.put(put_file)"),
        ["GET", "HEAD", "PUT"]
    );
    assert!(methods_in("post(target_post)").contains(&"POST".to_owned()));
    assert_eq!(
        concrete_uri("/v1/files/{folder}/entries/{*path}"),
        "/v1/files/placeholder/entries/placeholder/nested"
    );
}

#[test]
fn the_route_scan_fails_on_what_it_cannot_see() {
    let module = |name: &str, text: &str| (name.to_owned(), text.to_owned());
    let routes = module("things", r#"Router::new().route("/v1/things", get(list))"#);

    // The shape the crate uses scans cleanly.
    let clean = scan_sources(&[
        module("router", "Router::new().merge(routes::things::routes())"),
        routes.clone(),
    ]);
    assert!(clean.problems.is_empty(), "{:?}", clean.problems);

    // A route registered in the router itself is found, so it must be classified.
    let in_router = scan_sources(&[
        module(
            "router",
            r#"Router::new().route("/v1/direct", post(direct)).merge(routes::things::routes())"#,
        ),
        routes.clone(),
    ]);
    assert!(
        in_router
            .routes
            .iter()
            .any(|(method, path, _)| method == "POST" && path == "/v1/direct")
    );

    // A merge written another way, a module with routes that is never merged, and an opaque registration are problems.
    for sources in [
        vec![
            module(
                "router",
                "Router::new().merge(crate::routes::things::routes())",
            ),
            routes.clone(),
        ],
        vec![module("router", "Router::new()"), routes],
        vec![
            module("router", "Router::new().merge(routes::things::routes())"),
            module("things", r#"Router::new().nest("/v1", inner())"#),
        ],
    ] {
        assert!(!scan_sources(&sources).problems.is_empty(), "{sources:?}");
    }
}

#[test]
fn every_registered_route_has_exactly_one_guard_class() {
    let scan = scan_sources(&crate_sources());
    assert!(scan.problems.is_empty(), "{:#?}", scan.problems);
    for (method, path, module) in &scan.routes {
        let classes = ROUTE_GUARDS
            .iter()
            .filter(|(m, p, _)| m == method && p == path)
            .count();
        assert_eq!(
            classes, 1,
            "{method} {path} ({module}.rs) must appear exactly once in ROUTE_GUARDS"
        );
    }
    for (method, path, _) in ROUTE_GUARDS {
        assert!(
            scan.routes.iter().any(|(m, p, _)| m == method && p == path),
            "ROUTE_GUARDS lists {method} {path}, which is not registered"
        );
    }
}

#[tokio::test]
async fn every_route_is_guarded_as_its_class_requires() {
    let h = Harness::new();
    h.set_ready();
    // A verified session that is not an owner but holds grant administration node-wide, so only the owner check can refuse it.
    let admin = DeviceId::new(DeviceIdentity::generate().unwrap().device_id);
    let admin_token = h.issue("admin", &admin, Capability::GrantAdmin, Scope::Node);
    let bare = |method: &str, path: &str| {
        Request::builder()
            .method(method)
            .uri(concrete_uri(path))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap()
    };

    let mut wrong = Vec::new();
    for (method, path, guard) in ROUTE_GUARDS {
        let (status, _, _) = h.send(bare(method, path)).await;
        match guard {
            Guard::Public => {
                // A public route must really answer without a session, or the class hides a gated route.
                if [
                    StatusCode::UNAUTHORIZED,
                    StatusCode::NOT_FOUND,
                    StatusCode::METHOD_NOT_ALLOWED,
                ]
                .contains(&status)
                {
                    wrong.push(format!("public {method} {path} -> {status}"));
                }
            }
            Guard::Ticket | Guard::Session | Guard::Owner => {
                if status != StatusCode::UNAUTHORIZED {
                    wrong.push(format!("{method} {path} without a session -> {status}"));
                }
            }
        }
        if *guard == Guard::Owner {
            let mut request = bare(method, path);
            request
                .headers_mut()
                .insert(header::AUTHORIZATION, bearer(&admin_token).parse().unwrap());
            request
                .headers_mut()
                .insert(BEARER_DEVICE_HEADER, admin.as_str().parse().unwrap());
            let (status, _, body) = h.send(request).await;
            if status != StatusCode::FORBIDDEN {
                wrong.push(format!(
                    "owner route {method} {path} with a session that is not an owner -> {status} {body}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The redeem step re-checks the authority the issue step checked: authority held only by a token redeems the ticket it was issued, and a token revoked in between is refused.
#[tokio::test]
async fn exec_ticket_redeem_rechecks_the_token_grant_and_its_revocation() {
    let h = Harness::new();
    let node = h.node_id();
    let token = h.issue("exec", &node, Capability::ExecPty, Scope::folder("work"));
    let request = authed_post(
        "/v1/exec/ticket",
        &token,
        &node,
        &serde_json::json!({"folder": "work"}),
    );
    let (status, _, body) = h.send(request).await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    let issued = body["ticket"].as_str().unwrap().to_owned();
    let authority = h.state.exec_tickets.redeem(&issued).unwrap();
    let scope = Scope::folder("work");

    // No on-node grant exists: only the token carries exec:pty, and that is enough.
    cascade_web_api::routes::exec::recheck_ticket_authority(&h.state, &authority, "work", &scope)
        .expect("token-only authority redeems the ticket it was issued");

    // Revoke the token between issue and redeem.
    h.state
        .engine
        .db()
        .revoke_token(&authority.claims.token_id, chrono::Utc::now())
        .unwrap();
    let refused = cascade_web_api::routes::exec::recheck_ticket_authority(
        &h.state, &authority, "work", &scope,
    )
    .expect_err("a revoked token no longer redeems");
    assert_eq!(refused.code.status(), StatusCode::UNAUTHORIZED);
}
