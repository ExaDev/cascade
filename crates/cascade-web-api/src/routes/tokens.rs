//! Token routes — list issued tokens, issue a new one, and revoke one.

use std::collections::HashSet;

use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use cascade_engine::db::{AUDIT_ALLOWED, AUDIT_DENIED, AuditEntry};
use cascade_engine::manage::{Capability, CapabilityToken, DeviceId, Scope, derive_token_id};
use chrono::{DateTime, Utc};

use crate::auth::{Session, SessionClass};
use crate::error::{ApiError, ErrorCode};
use crate::schemas::tokens::{TokenPost, TokenRevokeResponse, TokenView, TokensResponse};
use crate::state::AppState;

/// Register the token routes.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/tokens", get(list).post(issue))
        .route("/v1/tokens/{id}/revoke", post(revoke))
}

/// `GET /v1/tokens` — capability: any verified session. An owner session sees
/// every token the node issued; any other session sees only the tokens issued
/// to its own bearer and those it minted, so it learns nothing of the owner
/// sessions or of other bearers.
async fn list(
    State(state): State<AppState>,
    session: Session,
) -> Result<Json<TokensResponse>, ApiError> {
    let db = state.engine.db();
    let revoked: HashSet<String> = db
        .revoked_token_ids()
        .map_err(|e| ApiError::internal(format!("could not read revocation list: {e}")))?;
    let tokens = db
        .list_tokens()
        .map_err(|e| ApiError::internal(format!("could not list tokens: {e}")))?
        .into_iter()
        .filter(|record| {
            session.class == SessionClass::Owner
                || record.token.claims.bearer == *session.caller()
                || record.minted_by.as_deref() == Some(session.claims.token_id.as_str())
        })
        .map(|record| {
            let claims = &record.token.claims;
            TokenView {
                token_id: claims.token_id.clone(),
                issuer: claims.issuer.as_str().to_owned(),
                bearer: claims.bearer.as_str().to_owned(),
                capability: claims.capability,
                scope: claims.scope.clone(),
                expires: claims.expires,
                issued_at: record.issued_at,
                revoked: revoked.contains(&claims.token_id),
            }
        })
        .collect();
    Ok(Json(TokensResponse { tokens }))
}

/// Whether the caller's verified claims contain the requested authority — the
/// `claims.contains` rule `CapabilityToken::delegate` enforces, applied to a
/// non-owner issuing a node-signed token.
fn caller_contains(
    session: &Session,
    capability: Capability,
    scope: &Scope,
    expires: DateTime<Utc>,
) -> bool {
    session.claims.capability == capability
        && session.claims.scope.covers(scope)
        && expires <= session.claims.expires
}

/// `POST /v1/tokens` — capability: the conferred capability, plus
/// grant-admin-equivalent authority. An owner may issue any token; any other
/// session may only confer authority it itself holds.
async fn issue(
    State(state): State<AppState>,
    session: Session,
    Json(body): Json<TokenPost>,
) -> Result<impl IntoResponse, ApiError> {
    // F4: a data verb is never issued over a node-wide scope.
    if body.capability.is_data_verb() && body.scope.is_node_wide() {
        return Err(ApiError::new(
            ErrorCode::DataVerbNodeWideForbidden,
            format!(
                "capability `{}` cannot be issued over a node-wide scope; name an explicit folder",
                body.capability.as_wire()
            ),
        ));
    }

    // Only an owner may mint authority beyond its own claims; anyone else is
    // bounded by what they hold.
    if session.class != SessionClass::Owner
        && !caller_contains(&session, body.capability, &body.scope, body.expires)
    {
        return Err(ApiError::new(
            ErrorCode::DelegationExceedsParent,
            "the issued token exceeds the authority the caller holds",
        ));
    }

    let now = Utc::now();
    let bearer = DeviceId::new(body.bearer);
    let identity = state.identity.identity();
    let token_id = derive_token_id(
        &session.node_device_id,
        &bearer,
        body.capability,
        &body.scope,
        body.expires,
        now,
    );
    let token = CapabilityToken::issue(
        token_id,
        identity,
        &bearer,
        body.capability,
        body.scope,
        body.expires,
    )
    .map_err(|e| ApiError::internal(format!("could not sign capability token: {e}")))?;

    let db = state.engine.db();
    db.insert_minted_token(&token, now, &session.claims.token_id)
        .map_err(|e| ApiError::internal(format!("could not record issued token: {e}")))?;
    audit(
        &state,
        &session,
        token.claims.capability,
        token.claims.scope.clone(),
        format!(
            "token mint {} to {} by session {}",
            token.claims.token_id,
            token.claims.bearer.as_str(),
            session.claims.token_id
        ),
        AUDIT_ALLOWED,
    )?;

    Ok((StatusCode::CREATED, Json(token)))
}

/// `POST /v1/tokens/{id}/revoke` — capability: `Owner`. Revokes the token with
/// every owner session it approved and every token it minted, transitively,
/// and audits the revocation, or the refusal of a session that is not an owner.
async fn revoke(
    State(state): State<AppState>,
    session: Session,
    Path(id): Path<String>,
) -> Result<Json<TokenRevokeResponse>, ApiError> {
    if session.class != SessionClass::Owner {
        audit(
            &state,
            &session,
            Capability::GrantAdmin,
            Scope::Node,
            format!("token revoke {id} by session {}", session.claims.token_id),
            AUDIT_DENIED,
        )?;
        return Err(ApiError::forbidden(
            "only an owner session may revoke a token",
        ));
    }
    let db = state.engine.db();
    if db
        .is_token_revoked(&id)
        .map_err(|e| ApiError::internal(format!("could not read revocation state: {e}")))?
    {
        return Err(ApiError::new(
            ErrorCode::Gone,
            format!("token {id} is already revoked"),
        ));
    }
    let now = Utc::now();
    let revocation = db
        .revoke_token_tree(&id, now)
        .map_err(|e| ApiError::internal(format!("could not revoke token {id}: {e}")))?;
    if !revocation.newly_revoked {
        return Err(ApiError::not_found(format!("no token with id {id}")));
    }
    audit(
        &state,
        &session,
        Capability::GrantAdmin,
        Scope::Node,
        format!(
            "token revoke {id} and {} it created by session {}",
            revocation.descendants_revoked, session.claims.token_id
        ),
        AUDIT_ALLOWED,
    )?;
    Ok(Json(TokenRevokeResponse {
        token_id: id,
        revoked_at: now,
    }))
}

/// Append a token-route audit row with the verified bearer as actor.
fn audit(
    state: &AppState,
    session: &Session,
    capability: Capability,
    scope: Scope,
    command: String,
    outcome: &str,
) -> Result<(), ApiError> {
    state
        .engine
        .db()
        .append_audit(&AuditEntry {
            timestamp: Utc::now(),
            actor_device: session.caller().clone(),
            capability,
            scope,
            command,
            outcome: outcome.to_owned(),
        })
        .map(drop)
        .map_err(|e| ApiError::internal(format!("could not record audit row: {e}")))
}
