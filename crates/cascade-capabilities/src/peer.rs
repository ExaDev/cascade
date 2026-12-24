//! A peer's conversation with the registry, over the node protocol's `capabilities` domain.
//!
//! The transport hands a session ([`PeerService::open`](CapabilityService::open)) each frame the peer sends, with the capability token the peer presented for it, and relays what the session sends back. A frame is the JSON of one [`herald::frames::ClientFrame`], answered by [`herald::frames::ServerFrame`]s that carry its id.
//!
//! The caller is the peer's device id, which the mutual-TLS handshake proved and no frame can change. A token confers authority beside the peer's on-node grants after it is verified for that peer (issuer, expiry, revocation, bearer), exactly as the management plane verifies one. The peer is never the node's owner: it holds what grants and tokens give it.

use crate::{Caller, Withdrawal, node::Node};
use cascade_engine::manage::{
    CapabilityAnswers, CapabilityService, CapabilitySession, DeviceId,
    token::{CapabilityToken, MAX_TOKEN_JSON_BYTES},
};
use chrono::Utc;
use herald::{
    Context,
    exposure::Surface,
    frames::{ClientFrame, ServerFrame, Session},
    service::{Principal, Service},
    wire::{ErrorCode, WireError},
};
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc;

/// The most different tokens one peer may present at once. Each owns a herald session with its in-flight requests, so the bound keeps a peer from holding the node's memory with a stream of fresh tokens; a peer needing more closes its connection and opens another.
const MAX_TOKENS_PER_PEER: usize = 8;

/// Answers queued between the herald sessions and the transport, so a subscription whose reader is slow slows its producer a little before the queue behind the transport takes over.
const ANSWER_QUEUE: usize = 16;

/// The registry offered to peers.
pub struct PeerService {
    node: Arc<Node>,
    service: Arc<Service>,
}

impl std::fmt::Debug for PeerService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PeerService").finish_non_exhaustive()
    }
}

impl PeerService {
    /// Offer the registry `service` to peers of `node`.
    #[must_use]
    pub const fn new(node: Arc<Node>, service: Arc<Service>) -> Self {
        Self { node, service }
    }
}

impl CapabilityService for PeerService {
    fn open(
        &self,
        peer: &DeviceId,
        verified: bool,
        answers: Arc<dyn CapabilityAnswers>,
    ) -> Arc<dyn CapabilitySession> {
        let (out, mut replies) = mpsc::channel::<ServerFrame>(ANSWER_QUEUE);
        let (requests, inbox) = mpsc::unbounded_channel();
        let relay = Arc::clone(&answers);
        let (node, caller) = (Arc::clone(&self.node), peer.clone());
        tokio::spawn(async move {
            while let Some(mut reply) = replies.recv().await {
                // The registry decides when a subscription opens and never again, so one from before the peer's group removed it would go on telling it what changes.
                if let Some(id) = told(&reply)
                    && !node.admits(&caller).await
                {
                    reply = ServerFrame::Error {
                        id,
                        error: WireError::new(
                            ErrorCode::NotFound,
                            "the group this peer is linked to does not admit it",
                        ),
                    };
                }
                // A frame that cannot be written is a bug in herald's types, not a state of the peer, so it is dropped rather than ending the conversation.
                let Ok(bytes) = serde_json::to_vec(&reply) else {
                    continue;
                };
                if !relay.send(bytes) {
                    break;
                }
            }
        });
        let worker = Worker {
            node: Arc::clone(&self.node),
            service: Arc::clone(&self.service),
            peer: peer.clone(),
            verified,
            out,
            sessions: HashMap::new(),
        };
        tokio::spawn(worker.run(inbox));
        Arc::new(PeerSession {
            requests: Mutex::new(Some(requests)),
        })
    }
}

/// The request that `reply` tells the peer something of the node for, or `None` when it only says that the request failed or ended.
const fn told(reply: &ServerFrame) -> Option<u64> {
    match reply {
        ServerFrame::Listed { id, .. }
        | ServerFrame::Result { id, .. }
        | ServerFrame::Operation { id, .. }
        | ServerFrame::Events { id, .. }
        | ServerFrame::Event { id, .. } => Some(*id),
        ServerFrame::Cancelled { .. } | ServerFrame::End { .. } | ServerFrame::Error { .. } => None,
    }
}

/// One peer's open conversation.
struct PeerSession {
    /// Where frames go to the worker; `None` once closed.
    requests: Mutex<Option<mpsc::UnboundedSender<(Option<String>, Vec<u8>)>>>,
}

impl CapabilitySession for PeerSession {
    fn handle(&self, token: Option<String>, frame: Vec<u8>) {
        let requests = self
            .requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(requests) = requests.as_ref() {
            // The worker only stops once the session is closed, so a failed send is a frame that arrived after the close.
            requests.send((token, frame)).ok();
        }
    }

    fn close(&self) {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
    }
}

/// Serves one peer's frames in the order they arrive, so a subscription is open before the frame that stops it is read.
struct Worker {
    node: Arc<Node>,
    service: Arc<Service>,
    peer: DeviceId,
    verified: bool,
    out: mpsc::Sender<ServerFrame>,
    /// The herald session of each token the peer has presented, `None` for none.
    sessions: HashMap<Option<String>, Session>,
}

impl Worker {
    async fn run(mut self, mut inbox: mpsc::UnboundedReceiver<(Option<String>, Vec<u8>)>) {
        while let Some((token, bytes)) = inbox.recv().await {
            let id = frame_id(&bytes);
            let frame = match serde_json::from_slice::<ClientFrame>(&bytes) {
                Ok(frame) => frame,
                Err(error) => {
                    self.refuse(
                        id,
                        ErrorCode::BadRequest,
                        format!("not a capability frame: {error}"),
                    )
                    .await;
                    continue;
                }
            };
            if !self.verified {
                // The device id was asserted on the wire, not proven, so nothing it names is acted on.
                self.refuse(
                    id,
                    ErrorCode::Unauthenticated,
                    "capabilities need a mutually authenticated connection".to_owned(),
                )
                .await;
                continue;
            }
            match self.session_for(token) {
                Ok(session) => session.handle(frame),
                Err((code, message)) => self.refuse(id, code, message).await,
            }
        }
        // The peer is gone: cancel every call and subscription still running for it.
        for session in self.sessions.values() {
            session.close();
        }
    }

    async fn refuse(&self, id: u64, code: ErrorCode, message: String) {
        self.out
            .send(ServerFrame::Error {
                id,
                error: WireError::new(code, message),
            })
            .await
            .ok();
    }

    /// The herald session for requests presenting `token`, opened on first use.
    fn session_for(&mut self, token: Option<String>) -> Result<&Session, (ErrorCode, String)> {
        if !self.sessions.contains_key(&token) {
            if self.sessions.len() >= MAX_TOKENS_PER_PEER {
                return Err((
                    ErrorCode::TooLarge,
                    format!(
                        "a connection may present at most {MAX_TOKENS_PER_PEER} different tokens"
                    ),
                ));
            }
            let (grant, withdrawal) = match token.as_deref() {
                Some(json) => {
                    let (grant, withdrawal) = self.verify(json)?;
                    (Some(grant), Some(withdrawal))
                }
                None => (None, None),
            };
            let caller = Caller {
                device: self.peer.clone(),
                token: grant,
                owner: false,
                withdrawal,
            };
            let principal = Principal::new(self.peer.as_str())
                .map_err(|error| (ErrorCode::Unauthenticated, error.to_string()))?
                .with_context(Context::new(caller));
            let session = Session::new(
                Arc::clone(&self.service),
                Surface::Peer,
                principal,
                self.out.clone(),
            );
            self.sessions.insert(token.clone(), session);
        }
        self.sessions
            .get(&token)
            .ok_or_else(|| (ErrorCode::Store, "the session was lost".to_owned()))
    }

    /// The grant `json` carries, once the token verifies for the peer, with the means of learning that any token in its chain has been revoked since: the session outlives the verification.
    fn verify(
        &self,
        json: &str,
    ) -> Result<(cascade_engine::manage::Grant, Withdrawal), (ErrorCode, String)> {
        let rejected = |message: String| (ErrorCode::Unauthenticated, message);
        if json.len() > MAX_TOKEN_JSON_BYTES {
            return Err(rejected(format!(
                "the presented token exceeds {MAX_TOKEN_JSON_BYTES} bytes"
            )));
        }
        let token: CapabilityToken = serde_json::from_str(json)
            .map_err(|error| rejected(format!("the presented token cannot be read: {error}")))?;
        let node = self
            .node
            .owner_device()
            .map_err(|failure| (ErrorCode::Store, failure.message))?;
        let revoked = self
            .node
            .open_db()
            .and_then(|db| {
                db.revoked_token_ids()
                    .map_err(|error| crate::schema::Failure::store(&error))
            })
            .map_err(|failure| (ErrorCode::Store, failure.message))?;
        let grant = token
            .verify(&node, &self.peer, Utc::now(), &|id| revoked.contains(id))
            .map(cascade_engine::manage::TokenClaims::to_grant)
            .map_err(|error| rejected(format!("the presented token is rejected: {error}")))?;
        let chain: Vec<String> = std::iter::successors(Some(&token), |link| link.parent.as_deref())
            .map(|link| link.claims.token_id.clone())
            .collect();
        let node = Arc::clone(&self.node);
        let withdrawal = Withdrawal::new(move || {
            node.open_db()
                .ok()
                .and_then(|db| db.revoked_token_ids().ok())
                .is_none_or(|revoked| chain.iter().any(|id| revoked.contains(id)))
        });
        Ok((grant, withdrawal))
    }
}

/// The request id a frame carries, or zero when it names none, so an answer to a frame that cannot be read still says which it answers when it can.
fn frame_id(bytes: &[u8]) -> u64 {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|frame| frame.get("id").and_then(Value::as_u64))
        .unwrap_or(0)
}
