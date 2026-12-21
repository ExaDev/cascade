//! Which `Host` a request may name and which browser origins may read the API's responses.
//!
//! **Host.** A page on any domain can make its name resolve to the node's address (DNS rebinding) and then call the API as if it were same-origin, which CORS cannot stop. A rebinding page's requests always carry its own domain in `Host`, so [`host_guard`] refuses every request whose `Host` names a domain the operator did not allow: the API answers to an IP literal, to `localhost`, and to the names in `[web].allowed_hosts`. A request with no `Host` cannot come from a browser and is not checked.
//!
//! **Origins.** [`allowed_origins`] lists the browser origins the CORS layer lets read responses: the operator's `[web].cors_origins`, the origin of the advertised PWA bundle, and the API's own loopback origins on its bound port. Other local pages, on other loopback ports, get no access: the PWA is served from the bundle URL (and in development through a same-origin proxy), so nothing needs them.

use std::net::IpAddr;

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;
use crate::state::{AppState, BindConfig};

/// The host name every loopback address also answers to.
const LOCALHOST: &str = "localhost";

/// The host part of a `Host` header or URI authority (`name`, `name:port`, `[v6]` or `[v6]:port`), lower-cased and without a trailing dot.
fn host_name(authority: &str) -> String {
    let host = authority.strip_prefix('[').map_or_else(
        || match authority.rsplit_once(':') {
            Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
            _ => authority,
        },
        |bracketed| bracketed.split(']').next().unwrap_or(bracketed),
    );
    host.trim_end_matches('.').to_ascii_lowercase()
}

/// Whether a request naming `authority` in its `Host` may reach the API.
#[must_use]
pub fn host_allowed(authority: &str, allowed_hosts: &[String]) -> bool {
    let name = host_name(authority);
    name.parse::<IpAddr>().is_ok()
        || name == LOCALHOST
        || allowed_hosts
            .iter()
            .any(|allowed| host_name(allowed) == name)
}

/// Middleware: refuse a request whose `Host` (or, over HTTP/2, URI authority) names a host the API does not answer to, before any handler runs.
pub async fn host_guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let authority = req
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned)
        .or_else(|| req.uri().authority().map(ToString::to_string));
    if let Some(authority) = authority
        && !host_allowed(&authority, &state.bind.allowed_hosts)
    {
        return ApiError::forbidden(format!(
            "this API does not answer to the host `{}`; add it to [web].allowed_hosts if it is this node's name",
            host_name(&authority)
        ))
        .into_response();
    }
    next.run(req).await
}

/// The origin (`scheme://host[:port]`) of `url`, lower-cased, without a default port; `None` when `url` has no scheme and host.
fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() {
        return None;
    }
    let scheme = scheme.to_ascii_lowercase();
    let authority = authority.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "https" => ":443",
        "http" => ":80",
        _ => "",
    };
    let authority = if default_port.is_empty() {
        authority.as_str()
    } else {
        authority.strip_suffix(default_port).unwrap_or(&authority)
    };
    Some(format!("{scheme}://{authority}"))
}

/// The browser origins allowed to read the API's responses (see the module documentation).
#[must_use]
pub fn allowed_origins(bind: &BindConfig) -> Vec<String> {
    let mut origins = bind.cors_origins.clone();
    origins.extend(bind.bundle_url.as_deref().and_then(origin_of));
    let port = bind.bind.port();
    if port != 0 {
        for host in [LOCALHOST, "127.0.0.1", "[::1]"] {
            origins.push(format!("http://{host}:{port}"));
        }
    }
    origins
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_are_allowed_only_by_ip_literal_localhost_or_configuration() {
        let configured = vec!["node.example.net".to_owned()];
        for allowed in [
            "127.0.0.1:7842",
            "localhost:7842",
            "LOCALHOST",
            "localhost.:7842",
            "[::1]:7842",
            "192.0.2.10:7842",
            "Node.Example.Net:443",
            "node.example.net",
        ] {
            assert!(host_allowed(allowed, &configured), "{allowed}");
        }
        for refused in [
            "rebind.example:7842",
            "node.example.net.attacker.example",
            "localhost.attacker.example",
            "127.0.0.1.attacker.example:7842",
        ] {
            assert!(!host_allowed(refused, &configured), "{refused}");
        }
    }

    #[test]
    fn origins_are_the_allow_list_the_bundle_and_the_api_itself() {
        let bind = BindConfig::new(
            "127.0.0.1:7842".parse().unwrap(),
            Some("https://pwa.example.com:443/app/".to_owned()),
            vec!["https://other.example".to_owned()],
            Vec::new(),
            3600,
            1024,
            "test".to_owned(),
            None,
        )
        .unwrap();
        let origins = allowed_origins(&bind);
        for expected in [
            "https://other.example",
            "https://pwa.example.com",
            "http://localhost:7842",
            "http://127.0.0.1:7842",
            "http://[::1]:7842",
        ] {
            assert!(origins.iter().any(|o| o == expected), "{expected}");
        }
        assert!(!origins.iter().any(|o| o == "http://localhost:9999"));
    }
}
