//! The budget exchange (the `budget` capability domain): ask a peer how many
//! bytes it stores and how many its disk has free, and answer the same
//! question about this node.
//!
//! A node always advertises the domain and sends a `BudgetRequest` only to a
//! peer that advertised it, so a peer that predates the exchange never sees
//! its frames.

use std::collections::HashMap;
use std::sync::atomic::Ordering;

use cascade_engine::holdings::{PeerQueryError, StorageBudget};
use cascade_p2p::protocol::{BepMessage, CapabilityDomain};
use tokio::sync::{Mutex, mpsc, oneshot};

use super::{BLOCK_REQUEST_TIMEOUT, CallerAuthentication, SyncEngine};

/// The budget exchange's state on one engine.
#[derive(Debug, Default)]
pub struct BudgetState {
    /// Requests awaiting an answer, keyed by peer and request id.
    waiters: Mutex<HashMap<(String, u64), oneshot::Sender<StorageBudget>>>,
}

impl SyncEngine {
    /// This node's own budget, read from its block store and disk.
    ///
    /// # Errors
    ///
    /// The block store or the disk cannot be read.
    pub fn own_budget(&self) -> anyhow::Result<StorageBudget> {
        Ok(StorageBudget {
            stored_bytes: self.blocks.stored_bytes()?,
            free_bytes: self.blocks.free_bytes()?,
        })
    }

    /// Ask `peer` for its budget.
    ///
    /// # Errors
    ///
    /// [`PeerQueryError::NotConnected`] with no session to the peer,
    /// [`PeerQueryError::Unsupported`] when it did not advertise the exchange,
    /// [`PeerQueryError::Unanswered`] when the request got no answer.
    pub async fn request_budget(&self, peer: &str) -> Result<StorageBudget, PeerQueryError> {
        let handle = self
            .peers
            .lock()
            .await
            .get(peer)
            .cloned()
            .ok_or(PeerQueryError::NotConnected)?;
        if !handle.peer_domains.contains(&CapabilityDomain::Budget) {
            return Err(PeerQueryError::Unsupported);
        }
        let request_id = handle.next_request_id.fetch_add(1, Ordering::Relaxed);
        let key = (peer.to_owned(), request_id);
        let (tx, rx) = oneshot::channel();
        self.budget.waiters.lock().await.insert(key.clone(), tx);
        let sent = handle.outbound.send(BepMessage::BudgetRequest {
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
        self.budget.waiters.lock().await.remove(&key);
        answer
    }

    /// Answer a peer's `BudgetRequest` on `outbound`. A peer that may not
    /// read this folder, or asks about another, gets no answer: the figures
    /// describe this node's disk, which only a peer allowed the folder's data
    /// may learn.
    pub(super) async fn answer_budget(
        &self,
        peer: &str,
        caller_auth: CallerAuthentication,
        request_id: u64,
        folder: &str,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        if folder != self.folder_id || !self.data_access_for(peer, caller_auth).await.read {
            return;
        }
        match self.own_budget() {
            Ok(budget) => {
                outbound
                    .send(BepMessage::BudgetResponse {
                        request_id,
                        stored_bytes: budget.stored_bytes,
                        free_bytes: budget.free_bytes,
                    })
                    .ok();
            }
            Err(error) => tracing::warn!(
                target: "cascade::backend::p2p",
                %error,
                "could not read this node's storage budget",
            ),
        }
    }

    /// Hand a peer's `BudgetResponse` to the request waiting for it; an
    /// answer nobody waits for (it came after the timeout) is dropped.
    pub(super) async fn deliver_budget(
        &self,
        peer: &str,
        request_id: u64,
        budget: StorageBudget,
    ) {
        let waiter = self
            .budget
            .waiters
            .lock()
            .await
            .remove(&(peer.to_owned(), request_id));
        if let Some(waiter) = waiter {
            waiter.send(budget).ok();
        }
    }
}
