//! Router assembly, CORS, and the serve entry point.
//!
//! [`build_router`] composes every resource's routes, wraps them in the
//! request-id middleware, the CORS layer, and the body-size limit, and binds the
//! [`AppState`]. [`serve`] binds the configured socket and spawns the server,
//! returning a [`RouterHandle`] the daemon stops on shutdown.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, HeaderValue, Method, header};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::auth::BEARER_DEVICE_HEADER;
use crate::origin;
use crate::request_id::{self, REQUEST_ID_HEADER};
use crate::routes;
use crate::state::AppState;

/// The CORS preflight cache lifetime, in seconds.
const CORS_MAX_AGE_SECS: u64 = 600;

/// Compose the full `/v1` router over `state`, with CORS, request-id, and
/// body-limit layers applied.
pub fn build_router(state: AppState) -> Router {
    match try_build_router(state) {
        Ok(router) => router,
        // A node without a registry cannot fail here, and one with a registry is built by a daemon that reports the same error at start: this is for a caller that has no way to report it.
        Err(error) => panic!("the capability registry could not be mounted: {error}"),
    }
}

/// As [`build_router`], with an error where that would panic.
///
/// The registry cannot be mounted when its configuration is wrong: a served host that is not a host name, or a limit of nothing.
///
/// # Errors
///
/// A message naming what could not be mounted.
pub fn try_build_router(state: AppState) -> Result<Router, String> {
    let max_body = state.bind.max_body_bytes;
    let cors = build_cors(&state);

    let app = Router::new()
        .merge(routes::auth::routes())
        .merge(routes::health::routes())
        .merge(routes::session::routes())
        .merge(routes::files::routes())
        .merge(routes::exec::routes())
        .merge(routes::shares::routes())
        .merge(routes::tokens::routes())
        .merge(routes::grants::routes())
        .merge(routes::audit::routes())
        .merge(routes::peers::routes())
        .merge(routes::pins::routes())
        .merge(routes::policies::routes())
        .merge(routes::backends::routes())
        .merge(routes::cache::routes())
        .merge(routes::config::routes())
        .with_state(state.clone());
    // The registry's routes join before the layers, so CORS, the request id and the body limit cover them too.
    let app = crate::capabilities::mount(app, &state)?;
    Ok(app
        .layer(DefaultBodyLimit::max(max_body))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            origin::host_guard,
        ))
        .layer(cors)
        .layer(axum::middleware::from_fn(request_id::middleware)))
}

/// Build the CORS layer over [`origin::allowed_origins`]: the operator allowlist
/// (which provably contains no wildcard; that is refused at config-parse time),
/// the PWA bundle's origin, and the API's own loopback origins.
fn build_cors(state: &AppState) -> CorsLayer {
    let allowed = origin::allowed_origins(&state.bind);
    let allow_origin = AllowOrigin::predicate(move |origin: &HeaderValue, _parts| {
        origin
            .to_str()
            .is_ok_and(|origin| allowed.iter().any(|allowed| allowed == origin))
    });

    CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods([
            Method::GET,
            Method::HEAD,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static(BEARER_DEVICE_HEADER),
            HeaderName::from_static(REQUEST_ID_HEADER),
        ])
        .expose_headers([header::RETRY_AFTER])
        .allow_credentials(false)
        .max_age(Duration::from_secs(CORS_MAX_AGE_SECS))
}

/// A handle to a running server, returned by [`serve`].
#[derive(Debug)]
pub struct RouterHandle {
    local_addr: SocketAddr,
    shutdown: watch::Sender<bool>,
    join: JoinHandle<std::io::Result<()>>,
}

impl RouterHandle {
    /// The address the server bound (resolves an ephemeral `:0` port to the
    /// concrete one).
    #[must_use]
    pub const fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Signal a graceful shutdown and await the server task.
    pub async fn stop(self) {
        let _ = self.shutdown.send(true);
        let _ = self.join.await;
    }

    /// Abort the server task immediately, without a graceful drain.
    pub fn abort(&self) {
        self.join.abort();
    }
}

/// Bind the configured socket and spawn the server, returning a handle.
///
/// Runs in the caller's `tokio` runtime as a second task alongside the
/// presenter, exactly as the contract's process model prescribes.
pub async fn serve(state: AppState) -> std::io::Result<RouterHandle> {
    let bind = state.bind.bind;
    let app = try_build_router(state).map_err(std::io::Error::other)?;
    let listener = tokio::net::TcpListener::bind(bind).await?;
    let local_addr = listener.local_addr()?;

    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let join = tokio::spawn(async move {
        // The peer address is the key the login routes are rate-limited by.
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move {
            // Resolve when the shutdown flag flips to true, or when the
            // sender is dropped.
            while shutdown_rx.changed().await.is_ok() {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
        })
        .await
    });

    Ok(RouterHandle {
        local_addr,
        shutdown: shutdown_tx,
        join,
    })
}
