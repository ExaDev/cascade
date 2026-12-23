//! Request routing for the WASM engine.
//!
//! The browser node's surface over the worker's postMessage protocol: a
//! [`WorkerRequest`] (method + path) routes to a handler that returns a
//! [`WorkerResponse`] (status + body). The shapes match
//! `apps/web/src/wasm/messages.ts` so the worker forwards them to the main
//! thread unchanged.
//!
//! Node verbs are capability calls, answered as the daemon answers them. The other routes are the browser's own: liveness, what the browser supports, and the file handles and sign-in the page holds. Session data (auth tokens,
//! peer connections, opaque JS handles) is read from [`crate::state`]
//! accessors. The remaining unrecognised routes return `404`; routes that
//! depend on async browser interop return `501`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::caps;
use crate::state::EngineState;

/// A request from the worker: an HTTP-shaped method, path, and optional body.
#[derive(Debug, Deserialize)]
pub struct WorkerRequest {
    pub id: String,
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: Option<Value>,
    #[serde(default)]
    #[allow(dead_code)]
    pub headers: Option<std::collections::HashMap<String, String>>,
}

/// A response to the worker. `error` is omitted from the wire form when absent.
#[derive(Debug, Serialize)]
pub struct WorkerResponse {
    pub id: String,
    pub status: u16,
    pub body: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Route a parsed request to its handler.
pub fn route(request: &WorkerRequest, engine: &EngineState) -> WorkerResponse {
    // The worker sends the path and any query as one string, and no route reads a query.
    let path_part = request.path.split('?').next().unwrap_or_default();
    let segments: Vec<&str> = path_part.split('/').filter(|s| !s.is_empty()).collect();

    match (request.method.as_str(), segments.as_slice()) {
        ("GET", ["health"] | ["v1", "health"]) => {
            ok(&request.id, json!({ "status": "ok", "mode": "wasm" }))
        }
        ("GET", ["v1", "capabilities"]) => ok(&request.id, caps::detect()),

        // ── Capabilities: the contracts the daemon registers, answered from the worker's own state ──
        ("POST", ["v1", "capabilities", name, version, "call"]) => {
            handle_capability_call(request, engine, name, version)
        }

        // ── Session: the sign-ins and file handles the page holds, not the caller's abilities that `session.describe` answers ──
        ("GET", ["v1", "session"]) => handle_session(&request.id, engine),

        // ── Backends: registering a browser handle, and which handles the page holds, which no capability carries ──
        ("GET", ["v1", "backends"]) => handle_list_backends(&request.id, engine),
        ("POST", ["v1", "backends"]) => handle_create_backend(request, engine),
        ("DELETE", ["v1", "backends", id]) => handle_delete_backend(&request.id, engine, id),

        // ── Auth ──
        ("POST", ["v1", "auth", "gdrive"]) => handle_auth_gdrive(&request.id),

        // ── Not yet wired ──
        ("POST", ["v1", "fsaccess", "pick"]) => {
            not_implemented(&request.id, &request.method, &request.path)
        }
        _ => not_found(&request.id, &request.method, &request.path),
    }
}

// ─────────────────────────── Handlers ───────────────────────────

/// `POST /v1/capabilities/:name/:version/call`: run a capability the way the daemon's route does, over the same contracts.
fn handle_capability_call(
    request: &WorkerRequest,
    engine: &EngineState,
    name: &str,
    version: &str,
) -> WorkerResponse {
    let Ok(version) = version.parse::<u32>() else {
        return bad_request("the capability version is not a number");
    };
    let dispatcher = match engine.capabilities() {
        Ok(dispatcher) => dispatcher,
        Err(message) => {
            return error_response(&request.id, 500, "capabilities_unavailable", message);
        }
    };
    let body = request.body.clone().unwrap_or_else(|| json!({}));
    let (status, body) = crate::capability::call(dispatcher, name, version, &body);
    WorkerResponse {
        id: request.id.clone(),
        status,
        body,
        error: None,
    }
}

/// `GET /v1/session` — merge engine backends with auth-token session state.
fn handle_session(id: &str, engine: &EngineState) -> WorkerResponse {
    let (established, session_body) = engine.session.session();
    let backends = engine.storage.list_backends_sync();
    let files = engine.storage.list_all_files_sync();

    // Enrich session body with engine data.
    let online = files.iter().filter(|f| !f.is_dir).count();
    let cache_body = json!({
        "online": online,
        "cached": 0,
        "pinned": 0,
        "totalBytes": 0,
    });

    let mut body = session_body;
    if let Some(map) = body.as_object_mut() {
        map.insert("cache".to_owned(), cache_body);
        map.insert("backendCount".to_owned(), json!(backends.len()));
    }

    if established || !backends.is_empty() {
        ok(id, body)
    } else {
        error_response(id, 401, "no_session", "no active session")
    }
}

/// `GET /v1/backends` — list backends from engine storage merged with session
/// state's JS handle info.
fn handle_list_backends(id: &str, engine: &EngineState) -> WorkerResponse {
    let backends = engine.storage.list_backends_sync();
    let session_backends = engine.session.list_backends();

    // Build a lookup of session-state handles by backend id.
    let session_map: std::collections::HashMap<String, bool> = session_backends
        .get("backends")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|b| {
                    let bid = b.get("id")?.as_str()?;
                    let has_handle = b.get("hasHandle")?.as_bool()?;
                    Some((bid.to_owned(), has_handle))
                })
                .collect()
        })
        .unwrap_or_default();

    let backends_json: Vec<Value> = backends
        .iter()
        .map(|b| {
            json!({
                "id": b.id,
                "type": b.backend_type,
                "display_name": b.display_name,
                "hasHandle": session_map.get(&b.id).copied().unwrap_or(false),
            })
        })
        .collect();

    ok(id, json!({ "backends": backends_json }))
}

/// `POST /v1/backends` — register a backend through engine storage and session
/// state. Body: `{ "id": "...", "type": "..." }`.
fn handle_create_backend(request: &WorkerRequest, engine: &EngineState) -> WorkerResponse {
    let Some(ref body) = request.body else {
        return error_response(
            &request.id,
            400,
            "bad_request",
            "POST /v1/backends requires a JSON body with 'id' and 'type'",
        );
    };

    let id_val = body.get("id").and_then(Value::as_str);
    let type_val = body.get("type").and_then(Value::as_str);

    match (id_val, type_val) {
        (Some(backend_id), Some(backend_type)) => {
            // Persist to engine storage.
            engine
                .storage
                .register_backend_sync(backend_id, backend_type, backend_id, None, None);
            // Record in session state (no JS handle for HTTP-created backends).
            engine
                .session
                .set_backend(backend_id.to_owned(), backend_type.to_owned(), None);
            created(
                &request.id,
                json!({ "id": backend_id, "type": backend_type }),
            )
        }
        _ => error_response(
            &request.id,
            400,
            "bad_request",
            "body must include string 'id' and 'type' fields",
        ),
    }
}

/// `DELETE /v1/backends/:id` — remove from engine storage and session state.
fn handle_delete_backend(id: &str, engine: &EngineState, backend_id: &str) -> WorkerResponse {
    let storage_removed = engine.storage.remove_backend_sync(backend_id);
    let session_removed = engine.session.remove_backend(backend_id);

    if storage_removed || session_removed {
        ok(id, json!({ "removed": backend_id }))
    } else {
        error_response(
            id,
            404,
            "not_found",
            &format!("no backend with id '{backend_id}'"),
        )
    }
}

/// `POST /v1/auth/gdrive` — return the auth configuration the main thread
/// needs to initiate the Google Drive OAuth PKCE redirect flow. The engine
/// declares what it needs; the main thread executes the browser-specific bits
/// (PKCE generation, popup/redirect, code exchange) and posts the resulting
/// token metadata back via the `store_auth_token` mutator.
fn handle_auth_gdrive(id: &str) -> WorkerResponse {
    ok(
        id,
        json!({
            "action": "oauth_redirect",
            "provider": "gdrive",
            "auth_endpoint": "https://accounts.google.com/o/oauth2/v2/auth",
            "token_endpoint": "https://oauth2.googleapis.com/token",
            "scopes": [
                "https://www.googleapis.com/auth/drive",
                "https://www.googleapis.com/auth/drive.file",
            ],
            "response_type": "code",
            "pkce_required": true,
            "extra_params": {
                "access_type": "offline",
                "prompt": "consent",
            },
        }),
    )
}

// ─────────────────────────── Response helpers ───────────────────────────

/// Build a `400 Bad Request` response for a message that could not be parsed.
/// The id is unknown because parsing is what failed.
pub fn bad_request(message: &str) -> WorkerResponse {
    error_response("unknown", 400, "bad_request", message)
}

/// A `200 OK` response carrying `body`.
fn ok(id: &str, body: Value) -> WorkerResponse {
    WorkerResponse {
        id: id.to_string(),
        status: 200,
        body,
        error: None,
    }
}

/// A `201 Created` response carrying `body`.
fn created(id: &str, body: Value) -> WorkerResponse {
    WorkerResponse {
        id: id.to_string(),
        status: 201,
        body,
        error: None,
    }
}

/// An error response whose body matches the daemon's `{ error: { code,
/// message, request_id } }` envelope.
fn error_response(id: &str, status: u16, code: &str, message: &str) -> WorkerResponse {
    WorkerResponse {
        id: id.to_string(),
        status,
        body: json!({
            "error": {
                "code": code,
                "message": message,
                "request_id": id,
            }
        }),
        error: None,
    }
}

fn not_found(id: &str, method: &str, path: &str) -> WorkerResponse {
    error_response(
        id,
        404,
        "not_found",
        &format!("no WASM handler for {method} {path}"),
    )
}

fn not_implemented(id: &str, method: &str, path: &str) -> WorkerResponse {
    error_response(
        id,
        501,
        "not_implemented",
        &format!("{method} {path} is not yet implemented in the WASM engine"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a request with no body.
    fn get(path: &str) -> WorkerRequest {
        WorkerRequest {
            id: "req".to_owned(),
            method: "GET".to_owned(),
            path: path.to_owned(),
            body: None,
            headers: None,
        }
    }

    /// Build a request with a method and an optional JSON body.
    fn request(method: &str, path: &str, body: Option<Value>) -> WorkerRequest {
        WorkerRequest {
            id: "req".to_owned(),
            method: method.to_owned(),
            path: path.to_owned(),
            body,
            headers: None,
        }
    }

    /// Read the error code out of an error-envelope response body.
    fn error_code(resp: &WorkerResponse) -> &str {
        resp.body
            .pointer("/error/code")
            .and_then(Value::as_str)
            .expect("error envelope has a string code")
    }

    #[test]
    fn a_capability_call_runs_through_the_shared_contracts() {
        let engine = EngineState::new();
        let call = request(
            "POST",
            "/v1/capabilities/pin.add/1/call",
            Some(json!({"input": {"path_glob": "Photos"}})),
        );
        let resp = route(&call, &engine);
        assert_eq!(resp.status, 200, "{}", resp.body);
        assert_eq!(
            resp.body["outcome"]["Success"],
            json!({"path_glob": "Photos", "changed": true})
        );
        assert_eq!(engine.storage.list_pin_rules_sync().len(), 1);

        let missing = request("POST", "/v1/capabilities/token.issue/1/call", None);
        assert_eq!(route(&missing, &engine).status, 404);
        let version = request("POST", "/v1/capabilities/pin.add/x/call", None);
        assert_eq!(route(&version, &engine).status, 400);
    }

    #[test]
    fn health_reports_wasm_mode() {
        let engine = EngineState::new();
        let resp = route(&get("/v1/health"), &engine);
        assert_eq!(resp.status, 200);
        assert_eq!(
            resp.body.pointer("/status").and_then(Value::as_str),
            Some("ok")
        );
        assert_eq!(
            resp.body.pointer("/mode").and_then(Value::as_str),
            Some("wasm")
        );
    }

    #[test]
    fn capabilities_are_all_absent_off_wasm() {
        let engine = EngineState::new();
        let resp = route(&get("/v1/capabilities"), &engine);
        assert_eq!(resp.status, 200);
        // The host projection reports every capability false.
        for key in [
            "fileSystemAccess",
            "webRtc",
            "serviceWorker",
            "wasm",
            "indexedDb",
        ] {
            assert_eq!(
                resp.body.get(key).and_then(Value::as_bool),
                Some(false),
                "capability {key} should be false off-wasm"
            );
        }
    }

    #[test]
    fn unknown_route_is_not_found() {
        let engine = EngineState::new();
        let resp = route(&get("/v1/nonexistent"), &engine);
        assert_eq!(resp.status, 404);
        assert_eq!(error_code(&resp), "not_found");
    }

    #[test]
    fn fsaccess_pick_is_not_implemented() {
        let engine = EngineState::new();
        let resp = route(&request("POST", "/v1/fsaccess/pick", None), &engine);
        assert_eq!(resp.status, 501);
        assert_eq!(error_code(&resp), "not_implemented");
    }

    #[test]
    fn malformed_request_helper_is_bad_request() {
        let resp = bad_request("could not parse");
        assert_eq!(resp.status, 400);
        assert_eq!(error_code(&resp), "bad_request");
        // The id is unknown because parsing the request is what failed.
        assert_eq!(resp.id, "unknown");
    }

    // ── Backends ──

    #[test]
    fn create_then_list_backends_round_trips() {
        let engine = EngineState::new();
        let body = json!({ "id": "gdrive-1", "type": "gdrive" });
        let created = route(&request("POST", "/v1/backends", Some(body)), &engine);
        assert_eq!(created.status, 201);

        let listed = route(&get("/v1/backends"), &engine);
        assert_eq!(listed.status, 200);
        let backends = listed
            .body
            .get("backends")
            .and_then(Value::as_array)
            .expect("backends array");
        assert_eq!(backends.len(), 1);
        assert_eq!(
            backends[0].get("id").and_then(Value::as_str),
            Some("gdrive-1")
        );
        assert_eq!(
            backends[0].get("type").and_then(Value::as_str),
            Some("gdrive")
        );
        // An HTTP-created backend carries no JS handle.
        assert_eq!(
            backends[0].get("hasHandle").and_then(Value::as_bool),
            Some(false)
        );
    }

    #[test]
    fn create_backend_without_body_is_bad_request() {
        let engine = EngineState::new();
        let resp = route(&request("POST", "/v1/backends", None), &engine);
        assert_eq!(resp.status, 400);
        assert_eq!(error_code(&resp), "bad_request");
    }

    #[test]
    fn create_backend_missing_type_is_bad_request() {
        let engine = EngineState::new();
        let resp = route(
            &request("POST", "/v1/backends", Some(json!({ "id": "x" }))),
            &engine,
        );
        assert_eq!(resp.status, 400);
        assert_eq!(error_code(&resp), "bad_request");
    }

    #[test]
    fn delete_backend_removes_then_404s() {
        let engine = EngineState::new();
        route(
            &request(
                "POST",
                "/v1/backends",
                Some(json!({ "id": "b", "type": "gdrive" })),
            ),
            &engine,
        );
        let removed = route(&request("DELETE", "/v1/backends/b", None), &engine);
        assert_eq!(removed.status, 200);
        assert_eq!(
            removed.body.get("removed").and_then(Value::as_str),
            Some("b")
        );

        let again = route(&request("DELETE", "/v1/backends/b", None), &engine);
        assert_eq!(again.status, 404);
        assert_eq!(error_code(&again), "not_found");
    }

    // ── Folders / files ──

    // ── Pins ──

    // ── Policies ──

    // ── Peers ──

    // ── Auth ──

    #[test]
    fn auth_gdrive_returns_a_config() {
        let engine = EngineState::new();
        let resp = route(&request("POST", "/v1/auth/gdrive", None), &engine);
        assert_eq!(resp.status, 200);
    }

    // ── Session ──

    #[test]
    fn query_string_is_split_from_the_path() {
        let resp = route(&get("/v1/health?probe=1"), &EngineState::new());
        assert_eq!(resp.status, 200);
    }

    #[test]
    fn session_is_401_until_a_token_is_stored() {
        let engine = EngineState::new();
        let empty = route(&get("/v1/session"), &engine);
        assert_eq!(empty.status, 401);
        assert_eq!(error_code(&empty), "no_session");

        engine
            .session
            .set_token("gdrive".to_owned(), "drive.file".to_owned(), 42);
        let active = route(&get("/v1/session"), &engine);
        assert_eq!(active.status, 200);
        assert_eq!(
            active.body.get("authenticated").and_then(Value::as_bool),
            Some(true)
        );
    }

    /// Every route the worker answers, and why it is not a capability call. A verb a capability covers is called through `/v1/capabilities/...`, so a new arm in `route` fails here until it is listed with a reason.
    const ROUTES_THAT_ARE_NOT_CAPABILITIES: &[(&str, &str)] = &[
        (
            r#""GET", ["health"] | ["v1", "health"]"#,
            "liveness, answered before any caller exists",
        ),
        (
            r#""GET", ["v1", "capabilities"]"#,
            "what this browser supports",
        ),
        (
            r#""POST", ["v1", "capabilities", name, version, "call"]"#,
            "the capability route itself",
        ),
        (
            r#""GET", ["v1", "session"]"#,
            "the sign-ins and file handles the page holds",
        ),
        (
            r#""GET", ["v1", "backends"]"#,
            "which browser file handles the page holds",
        ),
        (
            r#""POST", ["v1", "backends"]"#,
            "registers a browser file handle",
        ),
        (
            r#""DELETE", ["v1", "backends", id]"#,
            "drops a browser file handle",
        ),
        (
            r#""POST", ["v1", "auth", "gdrive"]"#,
            "the sign-in flow the main thread runs",
        ),
        (
            r#""POST", ["v1", "fsaccess", "pick"]"#,
            "a file picker only the main thread can open",
        ),
    ];

    #[test]
    fn every_route_is_the_capability_route_or_a_listed_exception() {
        let source = include_str!("router.rs");
        let table = source
            .split_once("match (request.method.as_str(), segments.as_slice()) {")
            .and_then(|(_, rest)| rest.split_once("_ => not_found"))
            .map(|(arms, _)| arms)
            .expect("the route table");
        let routes: Vec<&str> = table
            .lines()
            .filter_map(|line| line.trim().strip_prefix('(')?.split_once(") =>"))
            .map(|(route, _)| route)
            .collect();
        let listed: Vec<&str> = ROUTES_THAT_ARE_NOT_CAPABILITIES
            .iter()
            .map(|(route, _)| *route)
            .collect();
        assert_eq!(routes, listed);
    }
}
