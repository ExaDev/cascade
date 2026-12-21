//! Rate limiting for the routes that answer without a session: the logins.
//!
//! Anything that reaches the API port can call the logins, so each requester address gets a token bucket: [`LOGIN_BURST`] requests at once, then one more every [`LOGIN_REFILL_INTERVAL`]. The table of buckets is bounded by [`MAX_TRACKED_REQUESTERS`]; when it is full, buckets that have refilled completely are dropped (a full bucket is the same as a new one), and if none has, a new requester is refused until one does, so a flood from many addresses costs bounded memory and cannot evict the buckets of the addresses already throttled.
//!
//! A requester is keyed by its IPv4 address, or by the /64 prefix of its IPv6 address, since one host is commonly given a whole /64. Every process on the node's own machine shares the loopback address and so one bucket. Behind a reverse proxy every request carries the proxy's address, so the bucket and the per-requester device-code bound apply to all clients of that proxy together.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};

use crate::error::{ApiError, ErrorCode};
use crate::state::AppState;

/// Login requests a requester may make at once. The web UI's device-code login polls every three seconds and a person types a code or secret a few times at most, so a burst of this size never throttles a person while it caps a script.
pub const LOGIN_BURST: u32 = 30;

/// How often a requester's bucket regains one request: faster than the web UI polls a device code, so polling never drains it.
pub const LOGIN_REFILL_INTERVAL: Duration = Duration::from_secs(1);

/// The most requester addresses tracked at once; each costs one small map entry.
pub const MAX_TRACKED_REQUESTERS: usize = 4096;

/// The requester key of a request that carries no peer address, as when a test drives the router directly: every such request shares one bucket.
const UNKNOWN_REQUESTER: &str = "unknown";

#[derive(Debug, Clone, Copy)]
struct Bucket {
    tokens: u32,
    /// When `tokens` was last brought up to date; refills accrue from here.
    updated: Instant,
}

impl Bucket {
    /// Add the requests that have accrued by `now`, keeping the part of an interval not yet complete.
    fn refill(&mut self, now: Instant) {
        let elapsed = now.saturating_duration_since(self.updated);
        let accrued = elapsed.as_nanos() / LOGIN_REFILL_INTERVAL.as_nanos();
        if accrued == 0 {
            return;
        }
        let room = LOGIN_BURST - self.tokens;
        let added = u32::try_from(accrued).map_or(room, |accrued| accrued.min(room));
        self.tokens += added;
        self.updated = if self.tokens == LOGIN_BURST {
            now
        } else {
            self.updated + LOGIN_REFILL_INTERVAL * added
        };
    }

    /// How long until this bucket next holds a request.
    fn wait(&self, now: Instant) -> Duration {
        (self.updated + LOGIN_REFILL_INTERVAL).saturating_duration_since(now)
    }
}

/// The per-requester token buckets of the login routes.
#[derive(Debug, Default)]
pub struct LoginThrottle {
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl LoginThrottle {
    /// Take one request from `requester`'s bucket at `now`. On refusal, returns how long until the requester may try again.
    pub fn take(&self, requester: &str, now: Instant) -> Result<(), Duration> {
        let mut buckets = self
            .buckets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !buckets.contains_key(requester) && buckets.len() >= MAX_TRACKED_REQUESTERS {
            buckets.retain(|_, bucket| {
                bucket.refill(now);
                bucket.tokens < LOGIN_BURST
            });
            if buckets.len() >= MAX_TRACKED_REQUESTERS {
                return Err(buckets
                    .values()
                    .map(|bucket| bucket.wait(now))
                    .min()
                    .unwrap_or(LOGIN_REFILL_INTERVAL));
            }
        }
        let bucket = buckets.entry(requester.to_owned()).or_insert(Bucket {
            tokens: LOGIN_BURST,
            updated: now,
        });
        bucket.refill(now);
        if bucket.tokens == 0 {
            return Err(bucket.wait(now));
        }
        bucket.tokens -= 1;
        Ok(())
    }
}

/// The key a requester at `peer` is throttled and bounded by: the IPv4 address, or the /64 prefix of an IPv6 address (`::1` for loopback); `unknown` when the request carries no peer address.
#[must_use]
pub fn requester_key(peer: Option<SocketAddr>) -> String {
    match peer.map(|peer| peer.ip().to_canonical()) {
        Some(IpAddr::V4(address)) => address.to_string(),
        Some(IpAddr::V6(address)) if address.is_loopback() => address.to_string(),
        Some(IpAddr::V6(address)) => {
            let [a, b, c, d, ..] = address.segments();
            format!("{a:x}:{b:x}:{c:x}:{d:x}::/64")
        }
        None => UNKNOWN_REQUESTER.to_owned(),
    }
}

/// A login request that its requester's bucket allowed: extracting it takes one request from the bucket, and refuses the request with `429 rate_limited` and `Retry-After` when the bucket is empty. Put it first in a login handler's arguments, so a refused request does no other work.
#[derive(Debug, Clone)]
pub struct LoginRequester {
    /// The requester's key ([`requester_key`]).
    pub key: String,
}

impl FromRequestParts<AppState> for LoginRequester {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(peer)| *peer);
        let key = requester_key(peer);
        match state.login_throttle.take(&key, Instant::now()) {
            Ok(()) => Ok(Self { key }),
            Err(wait) => Err(rate_limited(wait)),
        }
    }
}

/// A `429 rate_limited` response telling the requester to wait `wait`, rounded up to whole seconds.
fn rate_limited(wait: Duration) -> Response {
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let mut response = ApiError::new(
        ErrorCode::RateLimited,
        "too many login requests from this address; wait and try again",
    )
    .into_response();
    response
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(seconds.max(1)));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bucket_allows_its_burst_then_one_request_per_interval() {
        let throttle = LoginThrottle::default();
        let start = Instant::now();
        for _ in 0..LOGIN_BURST {
            throttle.take("a", start).unwrap();
        }
        assert_eq!(throttle.take("a", start), Err(LOGIN_REFILL_INTERVAL));
        // Another requester has its own bucket.
        throttle.take("b", start).unwrap();

        let later = start + LOGIN_REFILL_INTERVAL;
        throttle.take("a", later).unwrap();
        assert!(throttle.take("a", later).is_err());
    }

    #[test]
    fn a_bucket_refills_to_its_burst_and_no_further() {
        let throttle = LoginThrottle::default();
        let start = Instant::now();
        throttle.take("a", start).unwrap();
        let much_later = start + LOGIN_REFILL_INTERVAL * (LOGIN_BURST * 10);
        for _ in 0..LOGIN_BURST {
            throttle.take("a", much_later).unwrap();
        }
        assert!(throttle.take("a", much_later).is_err());
    }

    #[test]
    fn the_table_of_requesters_is_bounded() {
        let throttle = LoginThrottle::default();
        let start = Instant::now();
        for requester in 0..MAX_TRACKED_REQUESTERS {
            throttle.take(&requester.to_string(), start).unwrap();
        }
        // Every tracked bucket is in use, so a new requester waits rather than evicting one.
        assert!(throttle.take("newcomer", start).is_err());
        assert_eq!(
            throttle.buckets.lock().unwrap().len(),
            MAX_TRACKED_REQUESTERS
        );

        // Once the buckets have refilled they are dropped to make room.
        let refilled = start + LOGIN_REFILL_INTERVAL;
        throttle.take("newcomer", refilled).unwrap();
        assert!(throttle.buckets.lock().unwrap().len() <= MAX_TRACKED_REQUESTERS);
    }

    #[test]
    fn requesters_are_keyed_by_address_and_ipv6_prefix() {
        let key = |address: &str| requester_key(Some(address.parse().unwrap()));
        assert_eq!(key("192.0.2.7:5000"), "192.0.2.7");
        assert_eq!(key("[::ffff:192.0.2.7]:5000"), "192.0.2.7");
        assert_eq!(key("[::1]:5000"), "::1");
        assert_eq!(
            key("[2001:db8:1:2:aaaa::1]:5000"),
            key("[2001:db8:1:2:bbbb::2]:6000")
        );
        assert_ne!(key("[2001:db8:1:2::1]:5000"), key("[2001:db8:1:3::1]:5000"));
        assert_eq!(requester_key(None), UNKNOWN_REQUESTER);
    }
}
