//! The other end of the peers' side of the store: a [`Holder`] that calls a node over a connection to it.

use super::{
    ContentRef, NOT_HELD, StoreBegin, StoreKept, StoreMissing, StorePart, StorePut, StoreRead,
    StoreReader, StoreRemoved, StoreShared,
};
use crate::schema::Failure;
use async_trait::async_trait;
use cascade_peer_store::{Hash, Holder, HolderError};
use data_encoding::{BASE64, HEXLOWER};
use herald::{
    Outcome,
    frames::{ClientFrame, ServerFrame},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};
use tokio::sync::{mpsc, oneshot};

/// How long a node has to answer one call. A call carries at most one blob either way.
const ANSWER_WITHIN: Duration = Duration::from_mins(1);

/// Requests waiting for the connection. The callers send few at once and wait for the answers.
const REQUESTS_WAITING: usize = 16;

/// A connection to a node's capability registry, over which the node knows this device: what `capability_channel` of the peer-to-peer backend opens.
#[async_trait]
pub trait Frames: Send + 'static {
    /// Sends one request frame.
    ///
    /// # Errors
    ///
    /// Why the connection cannot take it.
    fn send(&self, frame: Vec<u8>) -> Result<(), String>;

    /// The next frame from the node, or `None` once the connection has ended.
    async fn recv(&mut self) -> Option<Vec<u8>>;
}

struct Request {
    capability: &'static str,
    payload: Value,
    answer: oneshot::Sender<Result<Value, HolderError>>,
}

/// A node that stores content, as this device reaches it.
#[derive(Debug)]
pub struct PeerHolder {
    id: String,
    requests: mpsc::Sender<Request>,
}

fn no_answer(reason: impl Into<String>) -> HolderError {
    HolderError::NoAnswer(reason.into())
}

/// What a call came to.
fn answered(frame: ServerFrame) -> Option<(u64, Result<Value, HolderError>)> {
    match frame {
        ServerFrame::Result { id, body } => {
            let outcome = body.get("outcome").cloned().unwrap_or_default();
            let result = match serde_json::from_value::<Outcome>(outcome) {
                Ok(Outcome::Success(value)) => Ok(value),
                Ok(Outcome::Error(error)) => Err(match serde_json::from_value::<Failure>(error) {
                    Ok(failure) if failure.code == NOT_HELD => HolderError::NotHeld,
                    Ok(failure) => HolderError::Refused(failure.message),
                    Err(error) => HolderError::Refused(error.to_string()),
                }),
                Ok(Outcome::Unknown(_)) => Err(no_answer("the outcome is unknown")),
                Err(error) => Err(HolderError::Refused(format!(
                    "its answer cannot be read: {error}"
                ))),
            };
            Some((id, result))
        }
        // What a caller may not use is not there, so a node that offers this device nothing answers so.
        ServerFrame::Error { id, error } => Some((
            id,
            Err(HolderError::Refused(format!(
                "it offers this device nothing: {}",
                error.message
            ))),
        )),
        _ => None,
    }
}

/// Sends requests and gives each answer to whoever waits for it, until the holder is dropped or the connection ends.
async fn serve(mut frames: impl Frames, mut requests: mpsc::Receiver<Request>) {
    let mut waiting: HashMap<u64, oneshot::Sender<Result<Value, HolderError>>> = HashMap::new();
    for id in 1.. {
        let request = loop {
            tokio::select! {
                request = requests.recv() => match request {
                    Some(request) => break request,
                    None => return,
                },
                // Whoever still waits learns of the end when its sender is dropped with `waiting`.
                frame = frames.recv() => {
                    let Some(frame) = frame else { return };
                    if let Some((id, result)) = serde_json::from_slice(&frame).ok().and_then(answered)
                        && let Some(answer) = waiting.remove(&id)
                    {
                        // The caller may have stopped waiting.
                        answer.send(result).ok();
                    }
                }
            }
        };
        waiting.retain(|_, answer| !answer.is_closed());
        let frame = serde_json::to_vec(&ClientFrame::Call {
            id,
            capability: crate::id(request.capability),
            payload: request.payload,
        });
        let sent = frame
            .map_err(|error| error.to_string())
            .and_then(|frame| frames.send(frame));
        match sent {
            Ok(()) => {
                waiting.insert(id, request.answer);
            }
            Err(reason) => {
                request
                    .answer
                    .send(Err(HolderError::Unreachable(reason)))
                    .ok();
            }
        }
    }
}

impl PeerHolder {
    /// The node whose device id is `id`, over a connection to it. Must be called in a Tokio runtime, whose task ends with this value or the connection.
    #[must_use]
    pub fn new(id: String, frames: impl Frames) -> Self {
        let (requests, received) = mpsc::channel(REQUESTS_WAITING);
        tokio::spawn(serve(frames, received));
        Self { id, requests }
    }

    async fn call<O: DeserializeOwned>(
        &self,
        capability: &'static str,
        input: &(impl Serialize + Sync),
        key: Option<String>,
    ) -> Result<O, HolderError> {
        let input =
            serde_json::to_value(input).map_err(|error| HolderError::Source(error.to_string()))?;
        let payload = key.map_or_else(
            || json!({ "input": input }),
            |key| json!({ "input": input, "idempotency_key": key }),
        );
        let (answer, answered) = oneshot::channel();
        let request = Request {
            capability,
            payload,
            answer,
        };
        let closed = "the connection closed";
        self.requests
            .send(request)
            .await
            .map_err(|_| HolderError::Unreachable(closed.to_owned()))?;
        let value = tokio::time::timeout(ANSWER_WITHIN, answered)
            .await
            .map_err(|_| no_answer(format!("{ANSWER_WITHIN:?} passed")))?
            .map_err(|_| no_answer(closed))??;
        serde_json::from_value(value)
            .map_err(|error| HolderError::Refused(format!("its answer cannot be read: {error}")))
    }

    /// A call that the node records, under a key of its own.
    async fn operate<O: DeserializeOwned>(
        &self,
        capability: &'static str,
        input: &(impl Serialize + Sync),
    ) -> Result<O, HolderError> {
        let mut key = [0_u8; 16];
        getrandom::fill(&mut key).map_err(|error| HolderError::Source(error.to_string()))?;
        self.call(capability, input, Some(HEXLOWER.encode(&key)))
            .await
    }
}

#[async_trait]
impl Holder for PeerHolder {
    fn id(&self) -> &str {
        &self.id
    }

    /// The connection was there when this was made.
    async fn reach(&self) -> Result<(), HolderError> {
        if self.requests.is_closed() {
            return Err(HolderError::Unreachable("the connection closed".to_owned()));
        }
        Ok(())
    }

    async fn begin(&self, root: &[u8]) -> Result<Vec<u64>, HolderError> {
        let root = BASE64.encode(root);
        self.call::<StoreMissing>("store.begin", &StoreBegin { root }, None)
            .await
            .map(|answer| answer.missing)
    }

    async fn put(&self, content: Hash, part: u64, bytes: &[u8]) -> Result<(), HolderError> {
        let put = StorePut {
            content: content.to_string(),
            part,
            bytes: BASE64.encode(bytes),
        };
        self.call::<StoreKept>("store.put", &put, None)
            .await
            .map(drop)
    }

    async fn read(&self, content: Hash, part: u64) -> Result<Vec<u8>, HolderError> {
        let read = StoreRead {
            content: content.to_string(),
            part,
        };
        let answer: StorePart = self.call("store.read", &read, None).await?;
        BASE64
            .decode(answer.bytes.as_bytes())
            .map_err(|error| HolderError::Refused(format!("its answer cannot be read: {error}")))
    }

    async fn share(&self, content: Hash, reader: &str) -> Result<(), HolderError> {
        let share = StoreReader {
            content: content.to_string(),
            reader: reader.to_owned(),
        };
        self.operate::<StoreShared>("store.share", &share)
            .await
            .map(drop)
    }

    async fn unshare(&self, content: Hash, reader: &str) -> Result<bool, HolderError> {
        let share = StoreReader {
            content: content.to_string(),
            reader: reader.to_owned(),
        };
        self.operate::<StoreShared>("store.unshare", &share)
            .await
            .map(|answer| answer.changed)
    }

    async fn remove(&self, content: Hash) -> Result<bool, HolderError> {
        let content = ContentRef {
            content: content.to_string(),
        };
        self.operate::<StoreRemoved>("store.remove", &content)
            .await
            .map(|answer| answer.removed)
    }
}
