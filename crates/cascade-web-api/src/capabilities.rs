//! The capability registry on the HTTP surface.
//!
//! Herald serves the registry at `/v1/capabilities`, `/v1/operations`, `/v1/streams` and `/v1/openapi.json` (and, with the `mcp` feature, to agents at `/mcp`), next to the routes this crate defines by hand, behind Herald's boundary and not the extractor those routes use. The boundary asks `SessionAuthenticator` who the caller is, and the answer is the same one a hand-written route gets, since it is the same verification: the signed token, the bearer-device header, the revocation list and the owner-session registry. What a caller may then do is decided by the registry's authoriser, from the [`Caller`] the authenticator attaches.

use crate::auth::Session;
use crate::state::AppState;
use axum::http::HeaderMap;
use cascade_capabilities::{Caller, Withdrawal};
use herald::{
    Context, PortFuture,
    service::{Principal, Service},
};
use herald_boundary::{Authentication, Authenticator, Boundary, Limits, OriginPolicy};
use herald_http::Tickets;
use std::{sync::Arc, time::Duration};

/// How long a stream's ticket lives between being issued and being used.
const TICKET_TTL: Duration = Duration::from_secs(30);

/// Requests served at once across all callers, and by any one caller.
const MAX_IN_FLIGHT: usize = 256;
const MAX_IN_FLIGHT_PER_CALLER: usize = 64;

/// The registry's service, and the tickets that open its streams.
#[derive(Clone)]
pub struct Capabilities {
    service: Arc<Service>,
    tickets: Tickets,
}

impl std::fmt::Debug for Capabilities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Capabilities").finish_non_exhaustive()
    }
}

impl Capabilities {
    /// The registry served by `service`.
    #[must_use]
    pub fn new(service: Arc<Service>) -> Self {
        Self {
            service,
            tickets: Tickets::new(TICKET_TTL),
        }
    }
}

/// Verifies a request as a hand-written route does, and names its caller for the registry.
#[derive(Clone)]
struct SessionAuthenticator {
    state: AppState,
}

impl Authenticator for SessionAuthenticator {
    fn authenticate<'a>(&'a self, headers: &'a HeaderMap) -> PortFuture<'a, Authentication> {
        Box::pin(async move {
            let session = match Session::from_headers(&self.state, headers) {
                Ok(session) => session,
                // A credential that does not verify is a rejection. A fault reading the node's own state is not the caller's.
                Err(error) if error.is_server_fault() => return Authentication::Unavailable,
                Err(_) => return Authentication::Rejected,
            };
            // A stream's ticket is redeemed, and a recorded operation replayed, after this verification, so every decision asks again whether any token in the presented chain has been revoked since.
            let (engine, chain) = (
                Arc::clone(&self.state.engine),
                session.chain_token_ids.clone(),
            );
            let caller = Caller {
                device: session.caller().clone(),
                token: Some(session.claims.to_grant()),
                owner: session.is_owner(),
                withdrawal: Some(Withdrawal::new(move || {
                    engine
                        .db()
                        .revoked_token_ids()
                        .ok()
                        .is_none_or(|revoked| chain.iter().any(|id| revoked.contains(id)))
                })),
            };
            Principal::new(session.caller().as_str()).map_or(
                Authentication::Rejected,
                |principal| {
                    Authentication::Authenticated(principal.with_context(Context::new(caller)))
                },
            )
        })
    }
}

/// The capabilities that move file bytes: the F3 rule holds them until the data plane is ready, as it held the hand-written file routes, while every other capability answers at once.
const DATA_PLANE_CAPABILITIES: [&str; 3] = ["file.read", "file.write", "file.archive"];

/// Refuses a request for file content with `503 data_plane_not_ready` until the data plane is ready.
async fn data_plane_gate(
    axum::extract::State(state): axum::extract::State<AppState>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse as _;
    let moves_bytes = request
        .uri()
        .path()
        .strip_prefix("/v1/capabilities/")
        .and_then(|rest| rest.split('/').next())
        .is_some_and(|name| DATA_PLANE_CAPABILITIES.contains(&name));
    if moves_bytes && !state.readiness.data_plane_ready() {
        return crate::error::ApiError::data_plane_not_ready(
            "the data plane is not yet ready to serve file content",
        )
        .into_response();
    }
    next.run(request).await
}

/// Adds the routes Herald serves to `app`, behind its boundary, when the node serves a registry, and returns `app` as it was when it does not.
///
/// # Errors
///
/// A message naming what is wrong with the configuration the boundary is built from.
pub fn mount(app: axum::Router, state: &AppState) -> Result<axum::Router, String> {
    let Some(capabilities) = state.capabilities.as_ref() else {
        return Ok(app);
    };
    let bind = state.bind.bind;
    let mut hosts = vec![bind.to_string()];
    if bind.ip().is_loopback() {
        hosts.push(format!("localhost:{}", bind.port()));
    }
    // Herald's boundary matches the whole `Host` value, where `[web].allowed_hosts` names hosts for any port, so each name is served bare (a proxy's default port) and on the port this node listens on.
    for name in &state.bind.allowed_hosts {
        let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
        hosts.push(format!("{name}:{}", bind.port()));
        hosts.push(name);
    }
    let policy = OriginPolicy::new(hosts, state.bind.cors_origins.iter().cloned())
        .map_err(|error| format!("the served hosts and origins are not usable: {}", error.0))?
        .allowing_loopback_origins();
    let limits = Limits::new(
        Duration::from_secs(state.bind.request_timeout_secs),
        MAX_IN_FLIGHT,
        MAX_IN_FLIGHT_PER_CALLER,
    )
    .map_err(|error| format!("the request limits are not usable: {}", error.0))?;
    let authenticator = herald_http::ticketed(
        Arc::new(SessionAuthenticator {
            state: state.clone(),
        }),
        capabilities.tickets.clone(),
    );
    let boundary = Boundary::new(authenticator, policy, limits)
        .map_err(|error| format!("the boundary is not usable: {}", error.0))?;
    let routes = herald_http::routes_with_streams(
        Arc::clone(&capabilities.service),
        &boundary,
        capabilities.tickets.clone(),
    )
    .map_err(|error| error.to_string())?;
    // Agents reach the same registry, through the same boundary, at `/mcp`.
    #[cfg(feature = "mcp")]
    let routes = routes.merge(
        herald_mcp::routes(Arc::clone(&capabilities.service), &boundary)
            .map_err(|error| error.to_string())?,
    );
    // The gate sits inside the boundary, so a caller with no credential is refused before it learns the readiness.
    let routes = routes.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        data_plane_gate,
    ));
    Ok(app.merge(herald_boundary::guard_routes(routes, boundary)))
}
