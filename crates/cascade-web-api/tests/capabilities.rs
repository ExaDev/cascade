#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! The capability registry on the daemon's HTTP surface: the same verification as the hand-written routes, the registry's own authorisation, durable operations, and the boundary's origin and host rules.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use cascade_capabilities::{Node, Ports, Reach, exposure, registry};
use cascade_engine::engine::{Engine, EngineConfig};
use cascade_engine::manage::{Capability, CapabilityToken, DeviceId, Scope, owner_session};
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_web_api::{
    auth::BEARER_DEVICE_HEADER,
    capabilities::Capabilities,
    state::{AppState, BindConfig, NodeIdentity, Readiness},
};
use chrono::{Duration, Utc};
use data_encoding::BASE64;
use herald::{
    runtime::{RunningLimit, Runtime, StoreBounds},
    service::Service,
};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc};
use tower::ServiceExt;

const HOST: &str = "127.0.0.1:7842";

const fn alive(_: &std::path::Path, _: u32) -> bool {
    false
}

struct Harness {
    router: Router,
    identity: DeviceIdentity,
    state: AppState,
    dir: PathBuf,
}

impl Harness {
    async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let dir_path = dir.path().to_path_buf();
        std::mem::forget(dir);
        let engine = Engine::new(EngineConfig {
            db_path: dir_path.join("state.db"),
            mount_point: dir_path.join("mount"),
            backends: vec![cascade_engine::backend::MountedBackend::at_default(
                "null",
                Arc::new(cascade_engine::backend::NullBackend::new("root")),
            )],
            cache_dir: None,
            enable_p2p: true,
            p2p_data_dir: Some(dir_path.join("p2p")),
            p2p_posture: None,
            p2p_relay_endpoints: Vec::new(),
            p2p_relay_shared_secret: None,
            backend_factory: None,
        })
        .unwrap();
        let identity = engine.device_identity().expect("p2p identity").clone();

        // The registry the daemon serves, over the same directory the engine keeps its state in.
        let node = Arc::new(Node::new(dir_path.clone(), alive));
        let ports = Arc::new(Ports::new(Arc::clone(&node)));
        let dispatcher = Arc::new(registry(&node, &ports).unwrap());
        let exposure = exposure(&dispatcher, Reach::Network);
        let (runtime, _) = Runtime::open_limited(
            dispatcher,
            Arc::new(herald_sqlite::SqliteStore::bounded(
                dir_path.join("operations.db"),
                StoreBounds::new(1_000, 1_000_000).unwrap(),
                ports,
            )),
            RunningLimit::new(8, 4, std::time::Duration::from_mins(5)).unwrap(),
        )
        .await
        .unwrap();
        let capabilities = Capabilities::new(Arc::new(Service::new(Arc::new(runtime), exposure)));

        let bind = BindConfig::new(
            HOST.parse().unwrap(),
            None,
            vec!["https://pwa.example.com".to_owned()],
            vec![],
            3600,
            1024 * 1024,
            "test-version".to_owned(),
            None,
        )
        .unwrap();
        let state = AppState::new(
            Arc::new(engine),
            NodeIdentity::new(identity.clone()),
            bind,
            Readiness::new(Utc::now()),
        )
        .with_capabilities(capabilities);
        Self {
            router: cascade_web_api::build_router(state.clone()),
            identity,
            state,
            dir: dir_path,
        }
    }

    fn node_id(&self) -> DeviceId {
        DeviceId::new(self.identity.device_id.clone())
    }

    fn issue(&self, label: &str, capability: Capability, scope: Scope) -> CapabilityToken {
        CapabilityToken::issue(
            label.to_owned(),
            &self.identity,
            &self.node_id(),
            capability,
            scope,
            Utc::now() + Duration::days(365),
        )
        .unwrap()
    }

    /// An owner session, as the PWA obtains one with the node's shared secret.
    async fn owner(&self) -> CapabilityToken {
        let db = self.state.engine.db();
        let secret = owner_session::create_shared_secret(db, Utc::now())
            .unwrap()
            .unwrap_or_else(|| {
                owner_session::rotate_shared_secret(db, Utc::now())
                    .unwrap()
                    .secret
            });
        let request = Request::builder()
            .method("POST")
            .uri("/v1/auth/secret")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "secret": secret }).to_string()))
            .unwrap();
        let (status, _, body) = self.send(request).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        serde_json::from_value(body).unwrap()
    }

    async fn send(&self, request: Request<Body>) -> (StatusCode, header::HeaderMap, Value) {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, headers, body)
    }

    fn request(
        method: &str,
        uri: &str,
        token: Option<&CapabilityToken>,
        body: Option<&Value>,
    ) -> Request<Body> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::HOST, HOST);
        if let Some(token) = token {
            builder = builder
                .header(
                    header::AUTHORIZATION,
                    format!(
                        "Bearer {}",
                        BASE64.encode(&serde_json::to_vec(token).unwrap())
                    ),
                )
                .header(BEARER_DEVICE_HEADER, token.claims.bearer.as_str());
        }
        match body {
            Some(body) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        }
    }
}

fn names(listed: &Value) -> Vec<String> {
    let mut names: Vec<String> = listed["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"]["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn an_owner_session_sees_every_capability_the_network_may_be_offered() {
    let h = Harness::new().await;
    let owner = h.owner().await;
    let (status, _, listed) = h
        .send(Harness::request(
            "GET",
            "/v1/capabilities",
            Some(&owner),
            None,
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let seen = names(&listed);
    assert!(seen.contains(&"pin.add".to_owned()));
    assert!(seen.contains(&"node.status".to_owned()));
    // Planning an adoption walks this host's own files, so it is never offered to the network.
    assert!(!seen.contains(&"adopt.plan".to_owned()));
}

#[tokio::test]
async fn a_token_sees_only_what_its_capability_reaches() {
    let h = Harness::new().await;
    let reader = h.issue("reader", Capability::StatusRead, Scope::Node);
    let (status, _, listed) = h
        .send(Harness::request(
            "GET",
            "/v1/capabilities",
            Some(&reader),
            None,
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let seen = names(&listed);
    assert!(seen.contains(&"node.status".to_owned()));
    assert!(seen.contains(&"pin.list".to_owned()));
    assert!(!seen.contains(&"pin.add".to_owned()), "{seen:?}");

    // What it cannot see it cannot call, and cannot tell exists.
    let body = json!({"input": {"path_glob": "Photos"}, "idempotency_key": "k"});
    let (denied, _, denial) = h
        .send(Harness::request(
            "POST",
            "/v1/capabilities/pin.add/1/call",
            Some(&reader),
            Some(&body),
        ))
        .await;
    let (unknown, _, absence) = h
        .send(Harness::request(
            "POST",
            "/v1/capabilities/nothing/1/call",
            Some(&reader),
            Some(&body),
        ))
        .await;
    assert_eq!(denied, StatusCode::NOT_FOUND);
    assert_eq!((denied, &denial), (unknown, &absence));
}

#[tokio::test]
async fn a_change_through_the_registry_is_recorded_replayed_and_audited() {
    let h = Harness::new().await;
    let owner = h.owner().await;
    let body = json!({"input": {"path_glob": "Photos"}, "idempotency_key": "pin-1"});
    let (status, _, first) = h
        .send(Harness::request(
            "POST",
            "/v1/capabilities/pin.add/1/call",
            Some(&owner),
            Some(&body),
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["outcome"]["Success"]["changed"], true);
    let operation = first["operation"].as_str().unwrap().to_owned();

    // The same key replays the recorded outcome rather than running again, which would say nothing changed.
    let (_, _, replay) = h
        .send(Harness::request(
            "POST",
            "/v1/capabilities/pin.add/1/call",
            Some(&owner),
            Some(&body),
        ))
        .await;
    assert_eq!(replay["outcome"], first["outcome"]);

    // The operation can be read back by id, and the pin is really on the node.
    let (status, _, view) = h
        .send(Harness::request(
            "GET",
            &format!("/v1/operations/{operation}"),
            Some(&owner),
            None,
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{view}");
    let pins = h.state.engine.db().list_pin_rules().unwrap();
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].path_glob, "Photos");

    // The owner's change is on the record as the device that made it, naming the capability and not its input.
    let audit = h.state.engine.db().list_audit().unwrap();
    assert!(
        audit
            .iter()
            .any(|row| row.entry.command == "pin.add" && row.entry.outcome == "allowed")
    );
    assert!(!audit.iter().any(|row| row.entry.command.contains("Photos")));
}

#[tokio::test]
async fn the_routes_defined_by_hand_are_untouched_and_the_registrys_need_a_credential() {
    let h = Harness::new().await;
    // A probe answers with no credential at all, as before.
    let (status, _, _) = h
        .send(Harness::request("GET", "/v1/health", None, None))
        .await;
    assert_eq!(status, StatusCode::OK);
    // The registry does not.
    let (status, headers, body) = h
        .send(Harness::request("GET", "/v1/capabilities", None, None))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert!(headers.contains_key(header::WWW_AUTHENTICATE));
    // A credential for another node is refused the same way.
    let other = DeviceIdentity::generate().unwrap();
    let forged = CapabilityToken::issue(
        "forged".to_owned(),
        &other,
        &DeviceId::new(other.device_id.clone()),
        Capability::StatusRead,
        Scope::Node,
        Utc::now() + Duration::days(1),
    )
    .unwrap();
    let (status, _, _) = h
        .send(Harness::request(
            "GET",
            "/v1/capabilities",
            Some(&forged),
            None,
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_foreign_host_or_origin_is_refused_and_a_loopback_or_listed_origin_is_served() {
    let h = Harness::new().await;
    let reader = h.issue("reader", Capability::StatusRead, Scope::Node);
    let with = |extra: (&str, &str)| {
        let mut request = Harness::request("GET", "/v1/capabilities", Some(&reader), None);
        request.headers_mut().insert(
            extra.0.parse::<header::HeaderName>().unwrap(),
            extra.1.parse().unwrap(),
        );
        request
    };
    for origin in ["https://evil.example", "null"] {
        let (status, _, _) = h.send(with(("origin", origin))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{origin}");
    }
    for origin in ["http://localhost:5173", "https://pwa.example.com"] {
        let (status, _, _) = h.send(with(("origin", origin))).await;
        assert_eq!(status, StatusCode::OK, "{origin}");
    }
    // A host the daemon does not serve is refused, against DNS rebinding.
    let mut rebound = Harness::request("GET", "/v1/capabilities", Some(&reader), None);
    rebound
        .headers_mut()
        .insert(header::HOST, "attacker.example".parse().unwrap());
    let (status, _, _) = h.send(rebound).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let _ = &h.dir;
}

/// A JSON-RPC call to the MCP endpoint, as an agent's client makes it.
#[cfg(feature = "mcp")]
fn mcp_call(token: Option<&CapabilityToken>, method: &str, params: &Value) -> Request<Body> {
    let mut request = Harness::request(
        "POST",
        "/mcp",
        token,
        Some(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})),
    );
    request.headers_mut().insert(
        header::ACCEPT,
        "application/json, text/event-stream".parse().unwrap(),
    );
    request
}

#[cfg(feature = "mcp")]
fn tools(listed: &Value) -> Vec<String> {
    listed["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("no tools in {listed}"))
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect()
}

#[cfg(feature = "mcp")]
#[tokio::test]
async fn an_agent_over_mcp_sees_what_the_token_reaches_and_nothing_without_one() {
    let h = Harness::new().await;
    let (status, _, _) = h.send(mcp_call(None, "tools/list", &json!({}))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let reader = h.issue("reader", Capability::StatusRead, Scope::Node);
    let (status, _, listed) = h
        .send(mcp_call(Some(&reader), "tools/list", &json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let seen = tools(&listed);
    assert!(
        seen.iter().any(|name| name.contains("node.status")),
        "{seen:?}"
    );
    assert!(
        !seen.iter().any(|name| name.contains("pin.add")),
        "{seen:?}"
    );

    let owner = h.owner().await;
    let (_, _, listed) = h
        .send(mcp_call(Some(&owner), "tools/list", &json!({})))
        .await;
    let names = tools(&listed);
    assert!(
        names.iter().any(|name| name.contains("pin.add")),
        "{names:?}"
    );

    // A call runs the capability as the caller the token names.
    let status_tool = names
        .iter()
        .find(|name| name.contains("node.status"))
        .unwrap();
    let (status, _, called) = h
        .send(mcp_call(
            Some(&owner),
            "tools/call",
            &json!({"name": status_tool, "arguments": {}}),
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{called}");
    assert_ne!(called["result"]["isError"], json!(true), "{called}");
}

#[tokio::test]
async fn file_content_waits_for_the_data_plane_and_nothing_else_does() {
    let h = Harness::new().await;
    let owner = h.owner().await;
    let content = "/v1/capabilities/file.read/1/content?input=%7B%22folder%22%3A%22x%22%2C%22path%22%3A%22a%22%7D";

    // No credential is refused before the readiness is told.
    let (status, _, _) = h.send(Harness::request("GET", content, None, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, body) = h
        .send(Harness::request("GET", content, Some(&owner), None))
        .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(
        body["error"]["code"],
        json!("data_plane_not_ready"),
        "{body}"
    );

    // A capability that moves no bytes answers meanwhile.
    let (status, _, body) = h
        .send(Harness::request(
            "POST",
            "/v1/capabilities/node.status/1/call",
            Some(&owner),
            Some(&json!({"input": {}})),
        ))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    h.state.readiness.set_data_plane_ready(true);
    let (status, _, _) = h
        .send(Harness::request("GET", content, Some(&owner), None))
        .await;
    assert_ne!(status, StatusCode::SERVICE_UNAVAILABLE);
}

// ── Terminal streams ──────────────────────────────────────────────────────────
//
// A terminal is opened in two steps, because a browser cannot set headers on a WebSocket: the caller asks, with its credential, for a single-use ticket, and offers only the ticket to open the stream. A WebSocket upgrade needs a live connection, which a request driven through `oneshot` lacks, so these tests serve the router on a loopback socket and read the status line of a real upgrade.

impl Harness {
    /// The status of a WebSocket upgrade to `/v1/streams` offering `ticket` and no credential: `101` when the stream opens.
    async fn upgrade(&self, ticket: &str) -> u16 {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(axum::serve(listener, self.router.clone()).into_future());
        let mut socket = tokio::net::TcpStream::connect(address).await.unwrap();
        let request = format!(
            "GET /v1/streams HTTP/1.1\r\nHost: {HOST}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Protocol: herald.ticket.{ticket}\r\n\r\n"
        );
        socket.write_all(request.as_bytes()).await.unwrap();
        let mut head = vec![0_u8; 64];
        let read = socket.read(&mut head).await.unwrap();
        server.abort();
        let line = String::from_utf8_lossy(&head[..read]).into_owned();
        line.split_whitespace().nth(1).unwrap().parse().unwrap()
    }

    /// A ticket for a terminal in `work`, asked for with `token` as `token`'s bearer.
    async fn terminal_ticket(&self, token: &CapabilityToken) -> (StatusCode, Value) {
        let (status, _, body) = self
            .send(Self::request(
                "POST",
                "/v1/capabilities/terminal.open/1/stream",
                Some(token),
                Some(&json!({"folder": "work"})),
            ))
            .await;
        (status, body)
    }
}

#[tokio::test]
async fn a_terminal_stream_needs_a_ticket_this_node_issued() {
    let h = Harness::new().await;
    for ticket in ["", "not-a-ticket-this-node-issued"] {
        assert_eq!(h.upgrade(ticket).await, 401, "{ticket:?}");
    }
}

#[tokio::test]
async fn a_ticket_opens_the_stream_once_on_the_authority_it_was_issued_on() {
    let h = Harness::new().await;
    // The token alone carries `exec:pty`, with no on-node grant.
    let token = h.issue("exec", Capability::ExecPty, Scope::folder("work"));
    let (status, body) = h.terminal_ticket(&token).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let ticket = body["ticket"].as_str().unwrap().to_owned();
    assert_eq!(h.upgrade(&ticket).await, 101);
    // The ticket is single-use.
    assert_eq!(h.upgrade(&ticket).await, 401);
}

#[tokio::test]
async fn a_ticket_is_refused_to_a_caller_without_the_capability_over_the_folder() {
    let h = Harness::new().await;
    for (label, capability, scope) in [
        ("other", Capability::ExecPty, Scope::folder("elsewhere")),
        ("node-wide", Capability::ExecPty, Scope::Node),
        ("status", Capability::StatusRead, Scope::folder("work")),
    ] {
        let token = h.issue(label, capability, scope);
        let (status, body) = h.terminal_ticket(&token).await;
        assert!(
            status == StatusCode::NOT_FOUND || status == StatusCode::FORBIDDEN,
            "{label}: {status} {body}"
        );
        assert!(body.get("ticket").is_none(), "{label}: {body}");
    }
    let (status, _, _) = h
        .send(Harness::request(
            "POST",
            "/v1/capabilities/terminal.open/1/stream",
            None,
            Some(&json!({"folder": "work"})),
        ))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_ticket_is_refused_when_its_token_is_revoked_after_issue() {
    let h = Harness::new().await;
    let token = h.issue("exec", Capability::ExecPty, Scope::folder("work"));
    let (_, body) = h.terminal_ticket(&token).await;
    let ticket = body["ticket"].as_str().unwrap().to_owned();
    h.state
        .engine
        .db()
        .revoke_token(&token.claims.token_id, Utc::now())
        .unwrap();
    // A caller whose authority was withdrawn is told no more than one who never held it: the stream is not found.
    assert_eq!(h.upgrade(&ticket).await, 404);
}

#[tokio::test]
async fn a_ticket_is_refused_once_a_token_it_was_delegated_from_is_revoked() {
    // The caller presents a delegated token; revoking its parent after issue must refuse the ticket, though the leaf itself is not revoked.
    let h = Harness::new().await;
    let delegator = DeviceIdentity::generate().unwrap();
    let delegator_id = DeviceId::new(delegator.device_id.clone());
    let parent = CapabilityToken::issue(
        "exec-parent".to_owned(),
        &h.identity,
        &delegator_id,
        Capability::ExecPty,
        Scope::folder("work"),
        Utc::now() + Duration::days(1),
    )
    .unwrap();
    let leaf = parent
        .delegate(
            "exec-leaf",
            &delegator,
            &DeviceId::new("leaf-device".to_owned()),
            Capability::ExecPty,
            Scope::folder("work"),
            Utc::now() + Duration::hours(1),
        )
        .unwrap();
    let (status, body) = h.terminal_ticket(&leaf).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let ticket = body["ticket"].as_str().unwrap().to_owned();
    h.state
        .engine
        .db()
        .revoke_token(&parent.claims.token_id, Utc::now())
        .unwrap();
    // A caller whose authority was withdrawn is told no more than one who never held it: the stream is not found.
    assert_eq!(h.upgrade(&ticket).await, 404);
}
