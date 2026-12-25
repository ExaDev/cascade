//! Storing content with this node, and what its operator offers and publishes.
//!
//! The operator's side (`store.offer`, `store.status` and so on) is reached on this machine only. The peers' side (`store.begin`, `store.put`, `store.read` and so on) is reached over a connection that proved which device calls, and [`PeerHolder`] is its other end. [`cascade_peer_store`] decides everything; here are the names, the schemas and the encoding.
//!
//! `store.begin` and `store.put` are queries although they store something. An operation's input is kept in the operation log, which is outside the peer's cap and holds so many records per caller, and these carry the content. They need no record: the content's own hash names what is stored, so a call that is cut off or made twice leaves the same thing as one.

mod client;

pub use client::{Frames, PeerHolder};

use crate::{
    Acting, Declaration, Flags, act_query,
    grants::{input, out, refused},
    node::Node,
    operation, operation_as, query_as,
    schema::{Failure, Nothing},
};
use async_trait::async_trait;
use cascade_config::MaxSize;
use cascade_engine::manage::{DeviceId, PeerMembership};
use cascade_peer_store::{Admission, Contents, Hash, HeldContent, Refusal, StoreError};
use data_encoding::BASE64;
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::PathBuf, sync::Arc};

/// The store's admission by the groups that peers are linked to. A peer that is linked to none is admitted, and a failure to tell is a refusal.
#[derive(Debug)]
pub(crate) struct Admitted(pub(crate) Arc<dyn PeerMembership>);

#[async_trait]
impl Admission for Admitted {
    async fn admits(&self, peer: &str) -> bool {
        self.0.admits(&DeviceId::new(peer)).await.unwrap_or(false)
    }

    /// Membership is read from this node's own records, so it is the same whether the peer is there or not.
    async fn stands(&self, owner: &str) -> bool {
        self.admits(owner).await
    }
}

/// Space to offer a peer.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreOffer {
    /// The device id of the peer.
    #[schemars(length(min = 1))]
    pub peer: String,
    /// The most its content may take here, such as `200GB` or `512MiB`. A plain number is bytes. It replaces what the peer was offered before, and removes nothing when that is less than it uses.
    #[schemars(length(min = 1))]
    pub cap: String,
}

/// What a peer is offered.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StoreOffered {
    pub peer: String,
    /// The most bytes its content may take here.
    pub cap: u64,
    /// How many it takes.
    pub used: u64,
}

/// A peer to stop offering space to.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreWithdraw {
    /// The device id of the peer.
    #[schemars(length(min = 1))]
    pub peer: String,
}

/// What withdrawing an offer did.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct StoreWithdrawn {
    /// Whether the peer had an offer.
    pub withdrawn: bool,
}

/// One content that is stored.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StoredContent {
    /// Its name: the hash that fixes every byte of it, in lowercase hexadecimal.
    pub content: String,
    /// How many bytes it takes here.
    pub charge: u64,
    /// Whether all of it is here.
    pub complete: bool,
    /// The device ids of the peers its owner lets read it, or `*` for every trusted peer.
    pub readers: Vec<String>,
}

/// What is stored for one peer.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StoredFor {
    /// The device id of the peer.
    pub owner: String,
    /// The group the peer is linked to does not admit it, so nobody reads this, changes it or removes it until the peer is admitted again or you evict it.
    pub frozen: bool,
    pub contents: Vec<StoredContent>,
}

/// What this node offers, stores and publishes.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StoreStatus {
    pub offers: Vec<StoreOffered>,
    pub stored: Vec<StoredFor>,
    /// What this node publishes itself.
    pub published: Vec<StoredContent>,
}

/// A peer's content to remove.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreEvict {
    /// The device id of the peer that stored it.
    #[schemars(length(min = 1))]
    pub owner: String,
    /// The content's name.
    #[schemars(length(min = 1))]
    pub content: String,
    /// Remove it although it is frozen. Its owner may be admitted again, and then finds it gone.
    #[serde(default)]
    pub frozen: bool,
}

/// What removing a content did.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct StoreRemoved {
    /// Whether there was one to remove.
    pub removed: bool,
}

/// A file to publish.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StorePublish {
    /// The file on this machine. A copy of it is kept, so it may change or go afterwards.
    #[schemars(length(min = 1))]
    pub path: String,
}

/// A content by its name.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentRef {
    /// The content's name.
    #[schemars(length(min = 1))]
    pub content: String,
}

/// A content to begin storing.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreBegin {
    /// The content's root in base64, whose hash is the content's name.
    pub root: String,
}

/// What is still to send.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StoreMissing {
    /// The numbers of the parts that are missing, or of the first of them. All of the content is here when there are none.
    pub missing: Vec<u64>,
}

/// One part of a content to store.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StorePut {
    pub content: String,
    /// The part's number.
    pub part: u64,
    /// Its bytes in base64.
    pub bytes: String,
}

/// The part is stored.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct StoreKept {
    pub part: u64,
}

/// One part of a content to read.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreRead {
    pub content: String,
    /// The part's number.
    pub part: u64,
}

/// One part of a content.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StorePart {
    /// Its bytes in base64. Compare their hash with the one that names the part.
    pub bytes: String,
}

/// What the calling peer stores here.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StoreHeld {
    /// The most bytes it may store, or nothing when it has no offer.
    pub cap: Option<u64>,
    /// How many it does.
    pub used: u64,
    pub contents: Vec<StoredContent>,
}

/// A content and who else reads it.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoreReader {
    pub content: String,
    /// The device id of the peer that reads it.
    pub reader: String,
}

/// Whether a peer reads a content.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct StoreShared {
    /// It can read it now.
    pub shared: bool,
    /// That is a change.
    pub changed: bool,
}

fn failed(refusal: &Refusal) -> Failure {
    let code = match refusal {
        Refusal::NotAdmitted => "denied",
        Refusal::Frozen => "frozen",
        Refusal::Store(error) => match error {
            StoreError::NoOffer => "no_offer",
            StoreError::OverCap { .. } => "over_cap",
            StoreError::NotHeld => NOT_HELD,
            StoreError::WrongPart => "wrong_part",
            StoreError::Open
            | StoreError::Format(_)
            | StoreError::Device(_)
            | StoreError::Pack(_) => "invalid_input",
            StoreError::Storage(_) => "store",
        },
    };
    refused(code, refusal.to_string())
}

/// The code that says there is no such content, or no such part of it.
const NOT_HELD: &str = "not_found";

fn name(text: &str) -> Result<Hash, Failure> {
    Hash::parse(text).ok_or_else(|| {
        refused(
            "invalid_input",
            format!("`{text}` is not the name of a content"),
        )
    })
}

fn bytes(text: &str) -> Result<Vec<u8>, Failure> {
    BASE64
        .decode(text.as_bytes())
        .map_err(|error| refused("invalid_input", error.to_string()))
}

/// The device a proven connection belongs to. The operator is no peer of its own node.
fn peer(acting: &Acting) -> Result<&str, Failure> {
    acting
        .caller
        .as_ref()
        .map(|caller| caller.device.as_str())
        .ok_or_else(|| {
            refused(
                "denied",
                "only another device stores content here".to_owned(),
            )
        })
}

fn views(contents: Vec<HeldContent>) -> Vec<StoredContent> {
    contents
        .into_iter()
        .map(|held| StoredContent {
            content: held.content.to_string(),
            charge: held.charge,
            complete: held.complete,
            readers: held.readers,
        })
        .collect()
}

async fn offer(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let StoreOffer { peer, cap } = input(value)?;
    let cap = input::<MaxSize>(Value::String(cap))?.as_bytes();
    let store = node.store();
    store
        .offer(peer.clone(), cap)
        .await
        .map_err(|e| failed(&e))?;
    let used = store
        .status()
        .await
        .map_err(|e| failed(&e))?
        .offers
        .iter()
        .find(|offer| offer.peer == peer)
        .map_or(0, |offer| offer.used);
    out(&StoreOffered { peer, cap, used })
}

async fn withdraw(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let StoreWithdraw { peer } = input(value)?;
    let withdrawn = node.store().withdraw(peer).await.map_err(|e| failed(&e))?;
    out(&StoreWithdrawn { withdrawn })
}

async fn status(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    let status = node.store().status().await.map_err(|e| failed(&e))?;
    let mut view = StoreStatus {
        offers: status
            .offers
            .into_iter()
            .map(|offer| StoreOffered {
                peer: offer.peer,
                cap: offer.cap,
                used: offer.used,
            })
            .collect(),
        stored: Vec::new(),
        published: Vec::new(),
    };
    for (Contents { owner, contents }, frozen) in status.contents {
        match owner {
            Some(owner) => view.stored.push(StoredFor {
                owner,
                frozen,
                contents: views(contents),
            }),
            None => view.published = views(contents),
        }
    }
    out(&view)
}

async fn evict(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let StoreEvict {
        owner,
        content,
        frozen,
    } = input(value)?;
    let removed = node
        .store()
        .evict(owner, name(&content)?, frozen)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreRemoved { removed })
}

async fn publish(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let StorePublish { path } = input(value)?;
    let content = node
        .store()
        .publish(PathBuf::from(path))
        .await
        .map_err(|e| failed(&e))?;
    out(&ContentRef {
        content: content.to_string(),
    })
}

async fn unpublish(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ContentRef { content } = input(value)?;
    let removed = node
        .store()
        .unpublish(name(&content)?)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreRemoved { removed })
}

async fn begin(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let StoreBegin { root } = input(value)?;
    let missing = node
        .store()
        .begin(peer(&acting)?, bytes(&root)?)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreMissing { missing })
}

async fn put(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let StorePut {
        content,
        part,
        bytes: text,
    } = input(value)?;
    node.store()
        .put(peer(&acting)?, name(&content)?, part, bytes(&text)?)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreKept { part })
}

async fn read(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let StoreRead { content, part } = input(value)?;
    let bytes = node
        .store()
        .read(peer(&acting)?, name(&content)?, part)
        .await
        .map_err(|e| failed(&e))?;
    out(&StorePart {
        bytes: BASE64.encode(&bytes),
    })
}

async fn held(node: Arc<Node>, _: Value, acting: Acting) -> Result<Value, Failure> {
    let (usage, contents) = node
        .store()
        .held(peer(&acting)?)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreHeld {
        cap: usage.cap,
        used: usage.used,
        contents: views(contents),
    })
}

async fn share(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let StoreReader { content, reader } = input(value)?;
    let changed = node
        .store()
        .share(peer(&acting)?, name(&content)?, reader)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreShared {
        shared: true,
        changed,
    })
}

async fn unshare(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let StoreReader { content, reader } = input(value)?;
    let changed = node
        .store()
        .unshare(peer(&acting)?, name(&content)?, reader)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreShared {
        shared: false,
        changed,
    })
}

async fn remove(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let ContentRef { content } = input(value)?;
    let removed = node
        .store()
        .remove(peer(&acting)?, name(&content)?)
        .await
        .map_err(|e| failed(&e))?;
    out(&StoreRemoved { removed })
}

/// The store capabilities with their handlers.
#[must_use]
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let mut all = operators(node);
    all.extend(peers(node));
    all
}

/// What this machine's operator does with its store.
fn operators(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        operation::<StoreOffer, StoreOffered, _, _>(
            node,
            &Declaration {
                name: "store.offer",
                title: "Offer a peer space",
                description: "Let a peer store content on this machine, up to a cap. It stores ciphertext and keeps the key, so this machine cannot read it, and sees only its size and when it is used. A peer has nothing until it is offered some.",
                needed: "store:use",
            },
            Flags::IDEMPOTENT,
            offer,
        ),
        operation::<StoreWithdraw, StoreWithdrawn, _, _>(
            node,
            &Declaration {
                name: "store.withdraw",
                title: "Withdraw an offer of space",
                description: "Let a peer store nothing more here. What it stored stays, and it can still read and remove it, until you evict it.",
                needed: "store:use",
            },
            Flags::IDEMPOTENT,
            withdraw,
        ),
        act_query::<Nothing, StoreStatus, _, _>(
            node,
            &Declaration {
                name: "store.status",
                title: "Show the store",
                description: "What this machine offers its peers, what each stores and whether that is frozen, and what this machine publishes.",
                needed: "store:use",
            },
            status,
        ),
        operation::<StoreEvict, StoreRemoved, _, _>(
            node,
            &Declaration {
                name: "store.evict",
                title: "Evict a peer's content",
                description: "Remove one content that a peer stored here, to have the space back. Its owner is not asked, and may have no other copy.",
                needed: "store:use",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            evict,
        ),
        operation::<StorePublish, ContentRef, _, _>(
            node,
            &Declaration {
                name: "store.publish",
                title: "Publish a file",
                description: "Let every peer this machine trusts read a file, by the name this answers with, which is a hash that fixes every byte of it. It is not encrypted: publish what may be public, such as model weights. A restricted peer reads it too, and one that its group does not admit does not.",
                needed: "store:use",
            },
            Flags::IDEMPOTENT,
            publish,
        ),
        operation::<ContentRef, StoreRemoved, _, _>(
            node,
            &Declaration {
                name: "store.unpublish",
                title: "Stop publishing a file",
                description: "Stop publishing a content and remove this machine's copy of it. Peers that read it keep theirs.",
                needed: "store:use",
            },
            Flags::IDEMPOTENT,
            unpublish,
        ),
    ]
}

/// What a peer does with this machine's store.
fn peers(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        query_as::<StoreBegin, StoreMissing, _, _>(
            node,
            &Declaration {
                name: "store.begin",
                title: "Begin storing a content",
                description: "Set aside the space for a sealed content, or resume one, and learn which parts to send. Call it again once they are sent, until none is missing.",
                needed: "store:use",
            },
            begin,
        ),
        query_as::<StorePut, StoreKept, _, _>(
            node,
            &Declaration {
                name: "store.put",
                title: "Store one part",
                description: "Store one part of a content that was begun. Its hash has to be the one that names it, so the pages go before the chunks they name.",
                needed: "store:use",
            },
            put,
        ),
        query_as::<StoreRead, StorePart, _, _>(
            node,
            &Declaration {
                name: "store.read",
                title: "Read one part",
                description: "Read one part of a content that you stored here, that its owner shared with you, or that this machine publishes.",
                needed: "store:use",
            },
            read,
        ),
        query_as::<Nothing, StoreHeld, _, _>(
            node,
            &Declaration {
                name: "store.held",
                title: "List what you store here",
                description: "What you may store on this machine, how much of that you use, and the contents.",
                needed: "store:use",
            },
            held,
        ),
        operation_as::<StoreReader, StoreShared, _, _>(
            node,
            &Declaration {
                name: "store.share",
                title: "Share a content",
                description: "Let another device read a content that you stored here. It needs the key as well, which you give it yourself, and this machine has to trust it.",
                needed: "store:use",
            },
            Flags::IDEMPOTENT,
            share,
        ),
        operation_as::<StoreReader, StoreShared, _, _>(
            node,
            &Declaration {
                name: "store.unshare",
                title: "Stop sharing a content",
                description: "Stop a device reading a content that you stored here. It keeps the key and whatever it read.",
                needed: "store:use",
            },
            Flags::IDEMPOTENT,
            unshare,
        ),
        operation_as::<ContentRef, StoreRemoved, _, _>(
            node,
            &Declaration {
                name: "store.remove",
                title: "Remove a content",
                description: "Remove a content that you stored here. That it was removed cannot be proven to you: a copy that is left is unreadable once you destroy the key.",
                needed: "store:use",
            },
            Flags::DESTRUCTIVE,
            remove,
        ),
    ]
}

/// `store.offer` as text for a terminal.
#[must_use]
pub fn offered_text(result: &Value) -> String {
    match StoreOffered::deserialize(result) {
        Ok(StoreOffered { peer, cap, used }) => {
            format!("{peer} may store {cap} bytes, and stores {used}.")
        }
        // Only an answer this capability did not make.
        Err(error) => error.to_string(),
    }
}

/// `store.withdraw` as text for a terminal.
#[must_use]
pub fn withdrawn_text(result: &Value) -> String {
    if result["withdrawn"] == Value::Bool(true) {
        "The offer is withdrawn. What the peer stored stays until you evict it.".to_owned()
    } else {
        "The peer had no offer.".to_owned()
    }
}

/// `store.evict` and `store.unpublish` as text for a terminal.
#[must_use]
pub fn removed_text(result: &Value) -> String {
    if result["removed"] == Value::Bool(true) {
        "Removed.".to_owned()
    } else {
        "There was no such content.".to_owned()
    }
}

/// `store.publish` as text for a terminal: the name alone, so it can be piped.
#[must_use]
pub fn published_text(result: &Value) -> String {
    result["content"].as_str().unwrap_or_default().to_owned()
}

/// `store.status` as text for a terminal.
#[must_use]
pub fn status_text(status: &Value) -> String {
    let status = match StoreStatus::deserialize(status) {
        Ok(status) => status,
        // Only an answer this capability did not make.
        Err(error) => return error.to_string(),
    };
    let contents = |contents: &[StoredContent]| {
        contents
            .iter()
            .map(|content| {
                let state = if content.complete {
                    ""
                } else {
                    ", still arriving"
                };
                format!("  {} ({} bytes{state})", content.content, content.charge)
            })
            .collect::<Vec<_>>()
    };
    let mut lines: Vec<String> = status
        .offers
        .iter()
        .map(|offer| format!("{} uses {} of {} bytes", offer.peer, offer.used, offer.cap))
        .collect();
    for stored in &status.stored {
        let frozen = if stored.frozen {
            " (frozen: its group does not admit it)"
        } else {
            ""
        };
        lines.push(format!("Stored for {}{frozen}:", stored.owner));
        lines.extend(contents(&stored.contents));
    }
    if !status.published.is_empty() {
        lines.push("Published:".to_owned());
        lines.extend(contents(&status.published));
    }
    if lines.is_empty() {
        "This machine offers nobody space and publishes nothing.".to_owned()
    } else {
        lines.join("\n")
    }
}
