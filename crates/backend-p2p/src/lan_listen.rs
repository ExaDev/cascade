//! The LAN discovery listen loop: listen for announcements in windows, hand
//! each window's peers on, and pause between attempts that fail.

use std::future::Future;
use std::time::Duration;

use cascade_p2p::discovery::{DISCOVERY_PORT, DiscoveredPeer};

/// Window each [`cascade_p2p::discovery::LanDiscovery::listen_all`] call listens for before returning the peers seen.
pub(crate) const LAN_LISTEN_WINDOW: Duration = Duration::from_secs(15);

/// Pause after the first failed listen. A failed bind returns at once rather than after the window, so the loop waits the window a working listen would have taken: a failing listen never retries faster than a working one.
const LAN_LISTEN_RETRY_FIRST_PAUSE: Duration = LAN_LISTEN_WINDOW;

/// Longest pause between failed listens: the DHT republish interval, the slowest cadence at which the node refreshes its discovery state, so a listener that can bind again is back within the horizon of the node's other discovery.
const LAN_LISTEN_RETRY_MAX_PAUSE: Duration = cascade_p2p::discovery::DHT_REPUBLISH_INTERVAL;

/// The pause after the `consecutive_failures`-th failed listen in a row (counting from 1): [`LAN_LISTEN_RETRY_FIRST_PAUSE`] doubled per earlier failure, at most [`LAN_LISTEN_RETRY_MAX_PAUSE`].
fn retry_pause(consecutive_failures: u32) -> Duration {
    2_u32
        .checked_pow(consecutive_failures.saturating_sub(1))
        .and_then(|factor| LAN_LISTEN_RETRY_FIRST_PAUSE.checked_mul(factor))
        .map_or(LAN_LISTEN_RETRY_MAX_PAUSE, |pause| {
            pause.min(LAN_LISTEN_RETRY_MAX_PAUSE)
        })
}

/// Listen with `listen` in a loop and pass each window's peers to `on_peers`, until `cancel` flips to `true`.
///
/// A failed listen is retried after [`retry_pause`], so a discovery port another process holds costs one attempt per pause rather than a busy loop. The first failure of a run is logged once at warn with the port and the error; the first listen that works again is logged once at info with the number of attempts that failed. Cancellation is observed while a listen or a pause is in flight.
pub(crate) async fn listen_with_backoff<L, F, P, G>(
    mut listen: L,
    mut on_peers: P,
    mut cancel: tokio::sync::watch::Receiver<bool>,
) where
    L: FnMut() -> F,
    F: Future<Output = anyhow::Result<Vec<DiscoveredPeer>>>,
    P: FnMut(Vec<DiscoveredPeer>) -> G,
    G: Future<Output = ()>,
{
    let mut consecutive_failures: u32 = 0;
    loop {
        if *cancel.borrow() {
            return;
        }
        let outcome = tokio::select! {
            res = cancel.changed() => {
                if res.is_err() || *cancel.borrow() {
                    tracing::debug!(
                        target: "cascade::backend::p2p",
                        "discovery listen loop cancelled",
                    );
                    return;
                }
                continue;
            }
            outcome = listen() => outcome,
        };
        match outcome {
            Ok(peers) => {
                if consecutive_failures > 0 {
                    tracing::info!(
                        target: "cascade::backend::p2p",
                        port = DISCOVERY_PORT,
                        failed_attempts = consecutive_failures,
                        "LAN discovery listening again",
                    );
                    consecutive_failures = 0;
                }
                on_peers(peers).await;
            }
            Err(error) => {
                consecutive_failures = consecutive_failures.saturating_add(1);
                let pause = retry_pause(consecutive_failures);
                if consecutive_failures == 1 {
                    tracing::warn!(
                        target: "cascade::backend::p2p",
                        port = DISCOVERY_PORT,
                        error = %format!("{error:#}"),
                        first_pause_secs = pause.as_secs(),
                        max_pause_secs = LAN_LISTEN_RETRY_MAX_PAUSE.as_secs(),
                        "LAN discovery cannot listen; retrying with a doubling pause",
                    );
                }
                tokio::select! {
                    () = tokio::time::sleep(pause) => {}
                    res = cancel.changed() => {
                        if res.is_err() || *cancel.borrow() {
                            return;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "lan_listen_tests.rs"]
mod tests;
