//! Auth routes: the PWA's logins, each of which issues an owner session only on proof of control of the node.
//!
//! - `POST /v1/auth/pair`: redeem a pairing code that `cascade auth pair` printed on the node.
//! - `POST /v1/auth/secret`: present the shared secret that `cascade auth secret` printed on the node.
//! - `POST /v1/auth/device`, then `POST /v1/auth/device/poll`: request a device code, show it to the operator, and collect the session once it is approved. Approval is the proof of control and never comes from the requesting page: the operator runs `cascade auth device approve <code>` on the node, which writes the approval through the node's local state, or an existing owner session calls `POST /v1/auth/device/{code}/authorize`.
//!
//! The first four routes need no session; the API may be reachable by any local process (loopback) or any host on the bound network, so none of them may yield a session without a secret only the node's operator holds. Codes and secrets come from the operating system's random source, are stored only as hashes, and never appear in a log.
//!
//! Each of the four is rate-limited per requester address ([`LoginRequester`]) and takes only a JSON body, so a page on another origin cannot send it as a CORS simple request (one without a preflight) and cause a side effect. A failed login is not written to the audit log, since anyone who reaches the port could then grow that append-only table; issued sessions and every approval, allowed or denied, are.

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use cascade_engine::db::{AUDIT_ALLOWED, AUDIT_DENIED, Approver, AuditEntry};
use cascade_engine::manage::owner_session::{
    AuthCodeError, DeviceRequester, OwnerSessionSource, approve_device_code, issue_owner_session,
    poll_device_code, redeem_pairing_code, request_device_code, verify_shared_secret,
};
use cascade_engine::manage::{Capability, Scope};
use chrono::Utc;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::auth::{Session, SessionClass};
use crate::error::{ApiError, ErrorCode};
use crate::state::AppState;
use crate::throttle::LoginRequester;

/// The largest request body the auth routes accept. Their bodies carry one short code or secret; the API-wide limit is sized for file uploads, so an unauthenticated caller could otherwise make the server buffer and parse a large body.
const AUTH_BODY_LIMIT_BYTES: usize = 1024;

/// Register the auth routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/auth/pair", post(pair))
        .route("/v1/auth/secret", post(secret))
        .route("/v1/auth/device", post(device_request))
        .route("/v1/auth/device/poll", post(device_poll))
        .route("/v1/auth/device/{code}/authorize", post(device_authorize))
        .layer(DefaultBodyLimit::max(AUTH_BODY_LIMIT_BYTES))
}

// ── Request / response schemas ──

#[derive(Debug, Deserialize)]
struct PairRequest {
    code: String,
}

#[derive(Debug, Deserialize)]
struct SecretRequest {
    secret: String,
}

/// The optional body of a device-code request.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceRequest {
    /// A label the page gives itself, shown to the operator approving the code.
    client: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DevicePollRequest {
    poll_secret: String,
}

#[derive(Debug, Serialize)]
struct DeviceCodeResponse {
    /// The code the operator approves.
    code: String,
    /// The secret only the requesting page holds, presented to collect the session.
    poll_secret: String,
    /// Seconds until the code expires.
    expires_in: i64,
}

#[derive(Debug, Serialize)]
struct DevicePollResponse {
    status: &'static str,
    token: cascade_engine::manage::CapabilityToken,
}

// ── Helpers ──

/// Whether `headers` declare a JSON body (`application/json`, or a `+json` type), with any parameters.
fn declares_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(|mime| mime.trim().to_ascii_lowercase())
        .is_some_and(|mime| mime == "application/json" || mime.ends_with("+json"))
}

/// A login route's body: JSON, declared as JSON. A request that does not declare `Content-Type: application/json` is refused with `415 unsupported_media_type` before the handler runs, so a page on another origin, which can send a form or plain-text body without a CORS preflight, cannot reach a login's side effects. An empty body parses as JSON `null`, so `LoginBody<Option<T>>` accepts it; malformed JSON is `422 unprocessable`.
#[derive(Debug)]
struct LoginBody<T>(T);

impl<T: DeserializeOwned> FromRequest<AppState> for LoginBody<T> {
    type Rejection = Response;

    async fn from_request(req: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        if !declares_json(req.headers()) {
            return Err(ApiError::new(
                ErrorCode::UnsupportedMediaType,
                "a login request must be sent with Content-Type: application/json",
            )
            .into_response());
        }
        let body = Bytes::from_request(req, state)
            .await
            .map_err(IntoResponse::into_response)?;
        let json: &[u8] = if body.is_empty() { b"null" } else { &body };
        serde_json::from_slice(json).map(Self).map_err(|e| {
            ApiError::unprocessable(format!("invalid request body: {e}")).into_response()
        })
    }
}

/// Map a login-code failure to the contract's status codes. The messages name no code or secret.
fn code_error(error: AuthCodeError) -> ApiError {
    match error {
        AuthCodeError::NotFound => ApiError::not_found("code not found or expired"),
        AuthCodeError::Expired => ApiError::new(ErrorCode::Gone, "code expired"),
        AuthCodeError::AlreadyUsed => ApiError::new(ErrorCode::Gone, "code already used"),
        AuthCodeError::Pending => ApiError::new(
            ErrorCode::AuthorizationPending,
            "the code has not been approved yet",
        ),
        AuthCodeError::TooManyPending => ApiError::new(
            ErrorCode::RateLimited,
            "too many device codes are pending; wait for one to expire",
        ),
        AuthCodeError::TooManyPendingFromRequester => ApiError::new(
            ErrorCode::RateLimited,
            "too many device codes are pending from this address; use one of them or wait for it to expire",
        ),
        AuthCodeError::Session(e) => {
            ApiError::internal(format!("could not issue owner session: {e}"))
        }
    }
}

// ── Handlers ──

/// `POST /v1/auth/pair`: redeem a pairing code for an owner session (no session required). The code is single-use, even under concurrent submissions.
async fn pair(
    _requester: LoginRequester,
    State(state): State<AppState>,
    LoginBody(body): LoginBody<PairRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let token = redeem_pairing_code(
        state.engine.db(),
        state.identity.identity(),
        &body.code,
        Utc::now(),
    )
    .map_err(code_error)?;
    Ok((StatusCode::OK, Json(token)))
}

/// `POST /v1/auth/secret`: present the shared secret for an owner session (no session required). A wrong secret and an unset one get the same `401`, so the route does not reveal whether a secret is set.
async fn secret(
    _requester: LoginRequester,
    State(state): State<AppState>,
    LoginBody(body): LoginBody<SecretRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let db = state.engine.db();
    if !verify_shared_secret(db, body.secret.trim())
        .map_err(|e| ApiError::internal(format!("could not read the shared secret: {e}")))?
    {
        return Err(ApiError::unauthorised("invalid secret"));
    }

    let token = issue_owner_session(
        db,
        state.identity.identity(),
        OwnerSessionSource::SharedSecret,
        Utc::now(),
    )
    .map_err(|e| ApiError::internal(format!("could not issue owner session: {e}")))?;

    Ok((StatusCode::OK, Json(token)))
}

/// `POST /v1/auth/device`: request a device code (no session required). The body is JSON (`{}`, `null` or `{ "client": "<label>" }`) and may be empty, but it must be declared JSON ([`LoginBody`]). The label, the `User-Agent` and the requester's address are kept with the code and shown to the operator approving it. Refused with `429 rate_limited` while the node-wide or the per-address pending-code bound is reached.
async fn device_request(
    requester: LoginRequester,
    State(state): State<AppState>,
    headers: HeaderMap,
    LoginBody(request): LoginBody<Option<DeviceRequest>>,
) -> Result<impl IntoResponse, ApiError> {
    let request = request.unwrap_or_default();
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok());
    let now = Utc::now();
    let request = request_device_code(
        state.engine.db(),
        DeviceRequester {
            address: &requester.key,
            label: request.client.as_deref(),
            user_agent,
        },
        now,
    )
    .map_err(code_error)?;
    Ok((
        StatusCode::CREATED,
        Json(DeviceCodeResponse {
            code: request.user_code,
            poll_secret: request.poll_secret,
            expires_in: (request.expires_at - now).num_seconds(),
        }),
    ))
}

/// `POST /v1/auth/device/poll`: collect the owner session of an approved device code with its poll secret (no session required). `403 authorization_pending` until the code is approved; the session is returned exactly once, after which the code is `410 gone`.
async fn device_poll(
    _requester: LoginRequester,
    State(state): State<AppState>,
    LoginBody(body): LoginBody<DevicePollRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let token = poll_device_code(
        state.engine.db(),
        state.identity.identity(),
        &body.poll_secret,
        Utc::now(),
    )
    .map_err(code_error)?;
    Ok((
        StatusCode::OK,
        Json(DevicePollResponse {
            status: "authorised",
            token,
        }),
    ))
}

/// `POST /v1/auth/device/{code}/authorize`: approve a pending device code from an existing owner session, for signing in another device. The session extractor rejects an unauthenticated request before the code is read, and only an owner session may approve, since approval issues an owner session. The approving session is recorded as the new session's parent, so revoking it revokes the session it approved, and the approval is audited whether it is allowed or denied. The operator on the node approves with `cascade auth device approve <code>` instead, which does not go through this API.
async fn device_authorize(
    State(state): State<AppState>,
    session: Session,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let audit = |outcome: &str| {
        state
            .engine
            .db()
            .append_audit(&AuditEntry {
                timestamp: Utc::now(),
                actor_device: session.caller().clone(),
                capability: Capability::GrantAdmin,
                scope: Scope::Node,
                command: format!("device code approve by session {}", session.claims.token_id),
                outcome: outcome.to_owned(),
            })
            .map(drop)
            .map_err(|e| ApiError::internal(format!("could not record audit row: {e}")))
    };
    if session.class != SessionClass::Owner {
        audit(AUDIT_DENIED)?;
        return Err(ApiError::forbidden(
            "only an owner session may approve a device code",
        ));
    }
    approve_device_code(
        state.engine.db(),
        &code,
        Approver::Session(&session.claims.token_id),
        Utc::now(),
    )
    .map_err(|e| match e {
        AuthCodeError::AlreadyUsed => {
            ApiError::new(ErrorCode::Conflict, "code is already approved or used")
        }
        other => code_error(other),
    })?;
    audit(AUDIT_ALLOWED)?;
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({ "status": "approved" })),
    ))
}
