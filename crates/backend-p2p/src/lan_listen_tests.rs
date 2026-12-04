#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use tracing_subscriber::layer::SubscriberExt;

use super::*;

/// Attempts after which an injected listen cancels the loop, so a loop that never pauses ends with this many attempts instead of spinning forever.
const RUNAWAY_ATTEMPTS: u32 = 1_000;

/// Counts the warn and info events the loop logs.
#[derive(Clone, Default)]
struct LevelCounts {
    warn: Arc<AtomicUsize>,
    info: Arc<AtomicUsize>,
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for LevelCounts {
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        match *event.metadata().level() {
            tracing::Level::WARN => self.warn.fetch_add(1, Ordering::SeqCst),
            tracing::Level::INFO => self.info.fetch_add(1, Ordering::SeqCst),
            _ => 0,
        };
    }
}

/// The attempts `listen_with_backoff` makes over `span` of virtual time when every listen up to `failures` fails (then each succeeds with no peers), with the warn and info events it logged and the number of windows handed to `on_peers`.
async fn run(span: Duration, failures: u32) -> (u32, usize, usize, usize) {
    let counts = LevelCounts::default();
    let _guard =
        tracing::subscriber::set_default(tracing_subscriber::registry().with(counts.clone()));
    let (cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
    let cancel_tx = Arc::new(cancel_tx);
    let attempts = Arc::new(AtomicU32::new(0));
    let windows = Arc::new(AtomicUsize::new(0));
    let listen = {
        let attempts = Arc::clone(&attempts);
        let cancel_tx = Arc::clone(&cancel_tx);
        move || {
            let attempt = attempts.fetch_add(1, Ordering::SeqCst) + 1;
            if attempt >= RUNAWAY_ATTEMPTS {
                cancel_tx.send(true).unwrap();
            }
            let outcome = if attempt <= failures {
                Err(anyhow::anyhow!(
                    "binding discovery listener: Address already in use"
                ))
            } else {
                Ok(Vec::new())
            };
            async move {
                if outcome.is_ok() {
                    tokio::time::sleep(LAN_LISTEN_WINDOW).await;
                }
                outcome
            }
        }
    };
    let on_peers = {
        let windows = Arc::clone(&windows);
        move |_peers: Vec<DiscoveredPeer>| {
            windows.fetch_add(1, Ordering::SeqCst);
            async {}
        }
    };
    let task = tokio::spawn(listen_with_backoff(listen, on_peers, cancel_rx));
    tokio::time::sleep(span).await;
    let _ = cancel_tx.send(true);
    task.await.unwrap();
    (
        attempts.load(Ordering::SeqCst),
        counts.warn.load(Ordering::SeqCst),
        counts.info.load(Ordering::SeqCst),
        windows.load(Ordering::SeqCst),
    )
}

/// The pause doubles from the listen window and stops at the cap.
#[test]
fn the_retry_pause_doubles_from_the_window_up_to_the_cap() {
    assert_eq!(retry_pause(1), LAN_LISTEN_WINDOW);
    assert_eq!(retry_pause(2), LAN_LISTEN_WINDOW * 2);
    assert_eq!(retry_pause(3), LAN_LISTEN_WINDOW * 4);
    assert_eq!(retry_pause(u32::MAX), LAN_LISTEN_RETRY_MAX_PAUSE);
    let mut failures = 1;
    while retry_pause(failures) < LAN_LISTEN_RETRY_MAX_PAUSE {
        assert_eq!(
            retry_pause(failures + 1),
            (retry_pause(failures) * 2).min(LAN_LISTEN_RETRY_MAX_PAUSE)
        );
        failures += 1;
    }
}

/// A listen that always fails (the port is held) is attempted once per pause, and logged once.
#[tokio::test(start_paused = true)]
async fn a_failing_bind_is_retried_with_a_doubling_pause_and_logged_once() {
    // Ten windows of virtual time: attempts at 0 and then after pauses of 1, 2 and 4 windows (at 1, 3 and 7 windows; the next pause of 8 windows runs past the span), so four attempts begin before the span ends.
    let (attempts, warns, infos, windows) = run(LAN_LISTEN_WINDOW * 10, u32::MAX).await;
    assert_eq!(attempts, 4, "attempts over ten windows");
    assert_eq!(warns, 1, "one warning when listening starts failing");
    assert_eq!(infos, 0, "no recovery line while it still fails");
    assert_eq!(windows, 0);
}

/// A listen that fails three times then works is logged once when it starts failing and once when it recovers, and its windows reach the peer handler.
#[tokio::test(start_paused = true)]
async fn a_bind_that_recovers_is_logged_once_each_way() {
    // Failures at 0, 1 and 3 windows; the fourth attempt at 7 windows works, as does every later one, each taking a window: 7 + 3 working windows fit in ten windows and the fourth is still listening at the end.
    let (attempts, warns, infos, windows) =
        run(LAN_LISTEN_WINDOW * 10 + LAN_LISTEN_WINDOW / 2, 3).await;
    assert_eq!(attempts, 7, "three failures then four listens");
    assert_eq!(warns, 1);
    assert_eq!(infos, 1, "one line when listening works again");
    assert_eq!(windows, 3);
}
