//! The site exchange (the `sites` capability domain): which devices this node
//! hears on its local link, and asking a peer the same.
//!
//! A node sends a `SitesRequest` only to a peer that advertised the domain, so
//! a peer that predates the exchange never sees its frames.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::time::Instant;

use cascade_engine::holdings::PeerQueryError;
use cascade_p2p::protocol::{BepMessage, CapabilityDomain};
use tokio::sync::{Mutex, mpsc, oneshot};

use super::{BLOCK_REQUEST_TIMEOUT, SyncEngine};
use crate::lan_listen::LAN_LISTEN_WINDOW;

/// How long a device stays heard after its last announcement: several listen
/// windows, so a lost datagram does not move it to another site.
const HEARD_FOR: std::time::Duration = LAN_LISTEN_WINDOW.saturating_mul(10);

/// The run of listen windows this node has completed without a gap.
#[derive(Debug, Clone, Copy)]
struct Listening {
    since: Instant,
    last: Instant,
}

impl Listening {
    /// The run after a window that completed at `at`: `previous` continued, or
    /// a new one when the gap was long enough for a device to have expired.
    fn after_window(previous: Option<Self>, at: Instant) -> Self {
        let since = previous
            .filter(|run| at.saturating_duration_since(run.last) < HEARD_FOR)
            .map_or(at, |run| run.since);
        Self { since, last: at }
    }

    /// Whether not having heard a device says anything at `now`: only after
    /// listening as long as a heard device is remembered, and while still
    /// listening.
    fn settled(self, now: Instant) -> bool {
        now.saturating_duration_since(self.since) >= HEARD_FOR
            && now.saturating_duration_since(self.last) < HEARD_FOR
    }
}

/// The site exchange's state on one engine.
#[derive(Debug, Default)]
pub struct SiteState {
    /// Requests awaiting an answer, keyed by peer and request id.
    waiters: Mutex<HashMap<(String, u64), oneshot::Sender<Option<Vec<String>>>>>,
    /// How long this node has been listening for LAN announcements.
    listening: Mutex<Option<Listening>>,
    /// When each trusted device was last heard announcing itself.
    heard: Mutex<HashMap<String, Instant>>,
}

impl SyncEngine {
    /// Record that a LAN listen window completed at `at`.
    pub async fn listened_on_lan(&self, at: Instant) {
        let mut listening = self.sites.listening.lock().await;
        *listening = Some(Listening::after_window(*listening, at));
    }

    /// Record that `device`, a trusted peer, was heard on the local link.
    pub async fn heard_on_lan(&self, device: &str) {
        self.sites
            .heard
            .lock()
            .await
            .insert(device.to_owned(), Instant::now());
    }

    /// The devices heard on the local link lately, or `None` when this node
    /// cannot say: it does not listen, or has not listened for long enough.
    pub async fn lan_neighbours(&self) -> Option<Vec<String>> {
        let listening = *self.sites.listening.lock().await;
        if !listening.is_some_and(|run| run.settled(Instant::now())) {
            return None;
        }
        let mut heard = self.sites.heard.lock().await;
        heard.retain(|_, at| at.elapsed() < HEARD_FOR);
        let mut devices: Vec<String> = heard.keys().cloned().collect();
        devices.sort();
        Some(devices)
    }

    /// Ask `peer` which devices it hears.
    ///
    /// # Errors
    ///
    /// [`PeerQueryError::NotConnected`] with no session to the peer,
    /// [`PeerQueryError::Unsupported`] when it did not advertise the exchange,
    /// [`PeerQueryError::Unanswered`] when the request got no answer.
    pub async fn request_sites(&self, peer: &str) -> Result<Option<Vec<String>>, PeerQueryError> {
        let handle = self
            .peers
            .lock()
            .await
            .get(peer)
            .cloned()
            .ok_or(PeerQueryError::NotConnected)?;
        if !handle.peer_domains.contains(&CapabilityDomain::Sites) {
            return Err(PeerQueryError::Unsupported);
        }
        let request_id = handle.next_request_id.fetch_add(1, Ordering::Relaxed);
        let key = (peer.to_owned(), request_id);
        let (tx, rx) = oneshot::channel();
        self.sites.waiters.lock().await.insert(key.clone(), tx);
        let sent = handle.outbound.send(BepMessage::SitesRequest {
            request_id,
            folder: self.folder_id.clone(),
        });
        let answer = match sent {
            Ok(()) => tokio::time::timeout(BLOCK_REQUEST_TIMEOUT, rx)
                .await
                .map_err(|_| PeerQueryError::Unanswered("timed out".into()))
                .and_then(|answer| {
                    answer.map_err(|_| PeerQueryError::Unanswered("session closed".into()))
                }),
            Err(_) => Err(PeerQueryError::Unanswered("session closed".into())),
        };
        self.sites.waiters.lock().await.remove(&key);
        answer
    }

    /// Answer a peer's `SitesRequest` on `outbound`. A peer that may not read
    /// this folder, or asks about another, gets no answer: which devices are
    /// near this one is only for a peer allowed the folder's data.
    pub(super) async fn answer_sites(
        &self,
        peer: &str,
        request_id: u64,
        folder: &str,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        if folder != self.folder_id || !self.data_access_for(peer).await.read {
            return;
        }
        let heard = match self.lan_neighbours().await {
            Some(devices) => {
                let mut shared = Vec::with_capacity(devices.len());
                for device in devices {
                    if self.data_access_for(&device).await.read {
                        shared.push(device);
                    }
                }
                Some(shared)
            }
            None => None,
        };
        outbound
            .send(BepMessage::SitesResponse { request_id, heard })
            .ok();
    }

    /// Hand a peer's `SitesResponse` to the request waiting for it; an answer
    /// nobody waits for is dropped.
    pub(super) async fn deliver_sites(
        &self,
        peer: &str,
        request_id: u64,
        heard: Option<Vec<String>>,
    ) {
        let waiter = self
            .sites
            .waiters
            .lock()
            .await
            .remove(&(peer.to_owned(), request_id));
        if let Some(waiter) = waiter {
            waiter.send(heard).ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{HEARD_FOR, Listening};
    use crate::lan_listen::LAN_LISTEN_WINDOW;

    fn after(start: Instant, offset: Duration, previous: Option<Listening>) -> Listening {
        Listening::after_window(previous, start + offset)
    }

    #[test]
    fn silence_means_nothing_until_the_node_has_listened_long_enough() {
        let start = Instant::now();
        let mut run = after(start, Duration::ZERO, None);
        let mut at = Duration::ZERO;
        while at < HEARD_FOR {
            assert!(!run.settled(start + at));
            at += LAN_LISTEN_WINDOW;
            run = after(start, at, Some(run));
        }
        assert!(run.settled(start + at));
        // Listening that stopped says nothing either.
        assert!(!run.settled(start + at + HEARD_FOR));
    }

    #[test]
    fn a_gap_starts_the_run_again() {
        let start = Instant::now();
        let run = after(start, Duration::ZERO, None);
        let resumed = after(start, HEARD_FOR, Some(run));
        assert!(!resumed.settled(start + HEARD_FOR));
    }
}
