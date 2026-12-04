//! The fence exchange (the `fences` capability domain): carry each fence
//! scope's high-water mark, the highest fencing token recorded for it, between
//! peers, so a lease holder's raised fence is refused by every peer of the
//! folder and not only by the node that raised it.
//!
//! Marks travel three ways, all as `FenceAdvance` frames answered by
//! `FenceAck`:
//!
//! - [`SyncEngine::advance_fence_on_peers`] raises one scope's mark on every
//!   connected peer that advertised the domain and waits for each answer, so
//!   once a new lease holder's advance returns, no connected peer accepts the
//!   old holder's token.
//! - At session open each side sends every mark it holds, before its index, so
//!   once a peer that was away holds this node's rows it holds its marks too,
//!   and its next local commit is checked against them. A write it accepted
//!   while away is an ordinary row and syncs like any other.
//! - [`SyncEngine::broadcast_fence`] sends a mark a fenced commit raised,
//!   without waiting.
//!
//! A mark only ever rises. A node raises its marks from a peer's frames only
//! when that peer may write to this folder (the same gate as its index rows);
//! a peer that may not is answered with no token for any scope, and the
//! sender does not count it as a target of the scope.

use std::collections::HashMap;
use std::sync::atomic::Ordering;

use anyhow::{Context, Result};
use cascade_engine::commit::{CommitError, Fence, FencingToken};
use cascade_p2p::protocol::{BepMessage, CapabilityDomain, FenceMark, MAX_FENCE_MARKS};
use futures_util::future::join_all;
use tokio::sync::{Mutex, mpsc, oneshot};
use tracing::{debug, warn};

use super::{BLOCK_REQUEST_TIMEOUT, CallerAuthentication, PeerHandle, SyncEngine};

/// The fence exchange's state on one engine: advances awaiting an answer,
/// keyed by peer and request id.
#[derive(Debug, Default)]
pub struct FenceState {
    waiters: Mutex<HashMap<(String, u64), oneshot::Sender<Vec<FenceMark>>>>,
}

impl SyncEngine {
    /// Raise `fence.scope`'s mark to `fence.token` on every connected peer
    /// that advertised [`CapabilityDomain::Fences`], and wait for each to
    /// answer. Peers that are not connected learn the mark when they next
    /// connect; a peer that may not write to this folder is not a target of
    /// the scope and is passed over.
    ///
    /// # Errors
    ///
    /// [`CommitError::StaleFence`] when a peer holds a higher token for the
    /// scope (the mark this node holds is raised to it as well), or an error
    /// naming a peer that did not answer or did not record the mark.
    pub async fn advance_fence_on_peers(&self, fence: &Fence) -> Result<()> {
        let handles: Vec<(String, PeerHandle)> = self
            .peers
            .lock()
            .await
            .iter()
            .filter(|(_, h)| h.peer_domains.contains(&CapabilityDomain::Fences))
            .map(|(id, h)| (id.clone(), h.clone()))
            .collect();
        let answers = join_all(
            handles
                .iter()
                .map(|(peer, handle)| self.advance_on_peer(peer, handle, fence)),
        )
        .await;
        let mut stale = None;
        for ((peer, _), answer) in handles.iter().zip(answers) {
            match answer
                .with_context(|| format!("raising the fence for {} on peer {peer}", fence.scope))?
            {
                None => debug!(
                    target: "cascade::backend::p2p",
                    peer = %peer,
                    scope = %fence.scope,
                    "peer did not record the fence: it does not take this node's writes",
                ),
                Some(highest) if highest > fence.token.0 => {
                    stale = Some(stale.map_or(highest, |s: u64| s.max(highest)));
                }
                Some(highest) if highest < fence.token.0 => anyhow::bail!(
                    "peer {peer} answered the fence for {} with token {highest}, below {}",
                    fence.scope,
                    fence.token.0
                ),
                Some(_) => {}
            }
        }
        stale.map_or_else(
            || Ok(()),
            |highest| {
                Err(CommitError::StaleFence {
                    scope: fence.scope.clone(),
                    presented: fence.token,
                    highest: FencingToken(highest),
                }
                .into())
            },
        )
    }

    /// Send one `FenceAdvance` for `fence` to `peer` and wait for its answer:
    /// the peer's token for the scope, or `None` when it recorded none.
    async fn advance_on_peer(
        &self,
        peer: &str,
        handle: &PeerHandle,
        fence: &Fence,
    ) -> Result<Option<u64>> {
        let request_id = handle.next_request_id.fetch_add(1, Ordering::Relaxed);
        let key = (peer.to_owned(), request_id);
        let (tx, rx) = oneshot::channel();
        self.fences.waiters.lock().await.insert(key.clone(), tx);
        let sent = handle.outbound.send(BepMessage::FenceAdvance {
            request_id,
            folder: self.folder_id.clone(),
            marks: vec![FenceMark {
                scope: fence.scope.clone(),
                token: Some(fence.token.0),
            }],
        });
        if sent.is_err() {
            self.fences.waiters.lock().await.remove(&key);
            anyhow::bail!("the session closed");
        }
        let answer = tokio::time::timeout(BLOCK_REQUEST_TIMEOUT, rx).await;
        self.fences.waiters.lock().await.remove(&key);
        let marks = answer
            .map_err(|_| anyhow::anyhow!("no answer within {BLOCK_REQUEST_TIMEOUT:?}"))?
            .map_err(|_| anyhow::anyhow!("the session closed"))?;
        Ok(marks
            .into_iter()
            .find(|mark| mark.scope == fence.scope)
            .and_then(|mark| mark.token))
    }

    /// Send `fence`'s mark to every connected peer that advertised
    /// [`CapabilityDomain::Fences`], without waiting for answers. For a mark a
    /// fenced commit raised: the answers, when they come, still raise this
    /// node's mark if a peer holds a higher one.
    pub(crate) async fn broadcast_fence(&self, fence: &Fence) {
        let peers = self.peers.lock().await;
        for handle in peers
            .values()
            .filter(|h| h.peer_domains.contains(&CapabilityDomain::Fences))
        {
            handle
                .outbound
                .send(BepMessage::FenceAdvance {
                    request_id: handle.next_request_id.fetch_add(1, Ordering::Relaxed),
                    folder: self.folder_id.clone(),
                    marks: vec![FenceMark {
                        scope: fence.scope.clone(),
                        token: Some(fence.token.0),
                    }],
                })
                .ok();
        }
    }

    /// Queue every mark this node holds on a newly opened session's
    /// `outbound`, in frames of at most [`MAX_FENCE_MARKS`], without waiting
    /// for answers. Called before the session's index is sent, so once the
    /// peer holds this node's rows it holds its marks too.
    ///
    /// # Errors
    ///
    /// Any error reading the marks from the index.
    pub(super) fn send_fence_marks(
        &self,
        handle_request_ids: &std::sync::atomic::AtomicU64,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) -> Result<()> {
        let marks: Vec<FenceMark> = self
            .index
            .fences()?
            .into_iter()
            .map(|(scope, token)| FenceMark {
                scope,
                token: Some(token),
            })
            .collect();
        for chunk in marks.chunks(MAX_FENCE_MARKS as usize) {
            outbound
                .send(BepMessage::FenceAdvance {
                    request_id: handle_request_ids.fetch_add(1, Ordering::Relaxed),
                    folder: self.folder_id.clone(),
                    marks: chunk.to_vec(),
                })
                .ok();
        }
        Ok(())
    }

    /// Raise this node's marks to a peer's `marks` and return, per scope, the
    /// token this node then holds.
    fn raise_marks(&self, marks: Vec<FenceMark>) -> Result<Vec<FenceMark>> {
        marks
            .into_iter()
            .map(|mark| {
                let token = match mark.token {
                    Some(token) => {
                        let prior = self.index.advance_fence(&mark.scope, token)?;
                        Some(prior.map_or(token, |prior| prior.max(token)))
                    }
                    None => self.index.fence(&mark.scope)?,
                };
                Ok(FenceMark {
                    scope: mark.scope,
                    token,
                })
            })
            .collect()
    }

    /// Answer a peer's `FenceAdvance` on `outbound`: raise this node's marks
    /// and report the tokens it then holds. A peer that may not write to this
    /// folder, or names another folder, raises nothing and is answered with
    /// no token for any scope. A failure reading or writing the index is
    /// logged and left unanswered, so a waiting sender reports it.
    pub(super) async fn answer_fence_advance(
        &self,
        peer: &str,
        caller_auth: CallerAuthentication,
        request_id: u64,
        folder: &str,
        marks: Vec<FenceMark>,
        outbound: &mpsc::UnboundedSender<BepMessage>,
    ) {
        let writable =
            folder == self.folder_id && self.data_access_for(peer, caller_auth).await.write;
        let answer = if writable {
            match self.raise_marks(marks) {
                Ok(answer) => answer,
                Err(error) => {
                    warn!(
                        target: "cascade::backend::p2p",
                        peer = %peer,
                        %error,
                        "could not record a peer's fence marks",
                    );
                    return;
                }
            }
        } else {
            marks
                .into_iter()
                .map(|mark| FenceMark {
                    scope: mark.scope,
                    token: None,
                })
                .collect()
        };
        outbound
            .send(BepMessage::FenceAck {
                request_id,
                marks: answer,
            })
            .ok();
    }

    /// Take a peer's `FenceAck`: raise this node's marks to any higher token
    /// it reports (when the peer may write to this folder), then hand it to
    /// the advance waiting for it. An answer nobody waits for (to a session
    /// open's marks, or after the timeout) still raises the marks.
    pub(super) async fn deliver_fence_ack(
        &self,
        peer: &str,
        caller_auth: CallerAuthentication,
        request_id: u64,
        marks: Vec<FenceMark>,
    ) {
        if self.data_access_for(peer, caller_auth).await.write {
            let learned: Vec<FenceMark> = marks
                .iter()
                .filter(|mark| mark.token.is_some())
                .cloned()
                .collect();
            if let Err(error) = self.raise_marks(learned) {
                warn!(
                    target: "cascade::backend::p2p",
                    peer = %peer,
                    %error,
                    "could not record the fence marks a peer answered with",
                );
            }
        }
        let waiter = self
            .fences
            .waiters
            .lock()
            .await
            .remove(&(peer.to_owned(), request_id));
        if let Some(waiter) = waiter {
            waiter.send(marks).ok();
        }
    }
}
