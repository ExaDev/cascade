//! Which peers are members of a [wire-mesh](https://github.com/ExaDev/wire-mesh) group, so that one removal from the group ends what a peer was granted here.
//!
//! The owner *links* a peer to a group ([`Membership::link`]). From then on the peer has what it was granted only while it is a member by records that a statement of the group's freshness signers says are the last (`conformance/spec/groups.md` and `freshness.md` of wire-mesh). Every doubt refuses: a group whose records were never imported, a statement that ended, a certificate that lapsed, a store that cannot be read.
//!
//! **Identity.** Cascade names a device by the hash of its TLS certificate, wire-mesh by the hash of its public key. A link is made from the certificate itself, so both ids are derived from it and nobody can state one for the other. The mutual-TLS handshake proves the peer holds the certificate's key. When the group's member is a person with several devices, a wire-mesh device certificate, signed with the member's key, says the peer is one of theirs.
//!
//! **Records** prove themselves, so whatever holds them may hand them over ([`Membership::import`]), as may a program that exchanges them over wire-mesh sessions. Nothing here connects to anybody. A node that is handed no further records refuses the group's members once the last statement ends, and so also someone whose removal it never heard of.
//!
//! **Several processes** (the daemon and the command line) use the same store. An import takes an exclusive lock and changes the store's revision before it writes, and a reader whose copy has another revision reads the store again under a shared lock, so an import by any of them counts from the next decision of each.

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)
)]

mod error;
mod store;

use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use cascade_engine::db::{PeerLink, StateDb};
use cascade_engine::manage::{DeviceId, PeerMembership};
use cascade_engine::p2p::identity::PeerCertificate;
use wire_mesh_group::{Gate, GroupId, Standing};
use wire_mesh_invite::verify_device_certificate;
use wire_mesh_kernel::adapters::SystemClock;
use wire_mesh_kernel::adapters::node_identity::derive_device_id_from_public_key;
use wire_mesh_kernel::domain::{RevocationView, device_id_from_hex, device_id_to_hex};
use wire_mesh_kernel::ports::Clock;
use wire_mesh_kernel::wire::identity::DeviceId as MeshId;
use wire_mesh_kernel::wire::tokens::CoseSign1;

pub use error::MembershipError;
use store::Store;

/// What to take over from whoever has a group's records. Each entry is one encoded record.
#[derive(Debug, Clone, Default)]
pub struct Import {
    /// `group-record`s: the admin chain and the admins' logs. The founding record has to be among them the first time.
    pub records: Vec<Vec<u8>>,
    /// `group-signer-record`s: statements, acknowledgements and stops of the freshness signers.
    pub signer_records: Vec<Vec<u8>>,
    /// `revocation-entry`s, which end device certificates.
    pub revocations: Vec<Vec<u8>>,
}

/// An entry of an [`Import`] that was not taken, which stops none of the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotTaken {
    /// Which list it was in: `records`, `signer_records` or `revocations`.
    pub list: &'static str,
    /// Its place in the list, from 0.
    pub index: usize,
    /// Why.
    pub reason: String,
}

/// A group as this node holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupState {
    /// The group's id, in lowercase hexadecimal.
    pub group: String,
    /// The wire-mesh ids of its members.
    pub members: Vec<String>,
    /// Until when its records are known to be the last, in milliseconds since the Unix epoch. `None` when they are not, and then none of its members is admitted.
    pub current_until: Option<u64>,
}

/// What an import did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// The group afterwards.
    pub state: GroupState,
    /// How many entries were new here.
    pub new: usize,
    /// The entries that were not taken.
    pub not_taken: Vec<NotTaken>,
}

/// A linked peer and whether it is admitted now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkState {
    /// The peer's Cascade device id.
    pub peer: String,
    /// The group it is linked to.
    pub group: String,
    /// The wire-mesh id of the peer's key.
    pub key_id: String,
    /// Whether a device certificate says whose device it is. Without one the peer's own key has to be the member's.
    pub has_device_certificate: bool,
    /// `None` when it is admitted, otherwise why it is not.
    pub refusal: Option<String>,
}

/// The membership of the node whose state is in one configuration directory.
pub struct Membership {
    db_path: PathBuf,
    db: Arc<std::sync::Mutex<Option<Arc<StateDb>>>>,
    store: Store,
    clock: Arc<dyn Clock>,
}

impl std::fmt::Debug for Membership {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Membership")
            .field("db_path", &self.db_path)
            .finish_non_exhaustive()
    }
}

fn group_id(text: &str) -> Result<GroupId, MembershipError> {
    // A group's id has the form of a device id: 32 bytes, in lowercase hexadecimal.
    device_id_from_hex(text)
        .map(|id| GroupId(id.0))
        .ok_or_else(|| MembershipError::Group(text.to_owned()))
}

/// The wire-mesh id of the key in a peer's certificate.
fn key_id(certificate: &PeerCertificate) -> MeshId {
    derive_device_id_from_public_key(&certificate.public_key)
}

impl Membership {
    /// The membership of the node whose files are in `config_dir`. Nothing is read or created until it is used.
    #[must_use]
    pub fn new(config_dir: &std::path::Path) -> Self {
        Self::with_clock(config_dir, Arc::new(SystemClock))
    }

    /// [`Membership::new`], telling the time by `clock`.
    #[must_use]
    pub fn with_clock(config_dir: &std::path::Path, clock: Arc<dyn Clock>) -> Self {
        Self {
            db_path: config_dir.join("state.db"),
            db: Arc::default(),
            store: Store::new(config_dir.join("membership"), Arc::clone(&clock)),
            clock,
        }
    }

    /// Runs `read` on the state database, off the async executor. The database is opened once and kept, since this is asked for every frame a linked peer sends.
    async fn db<T: Send + 'static>(
        &self,
        read: impl FnOnce(&StateDb) -> anyhow::Result<T> + Send + 'static,
    ) -> Result<T, MembershipError> {
        let (slot, path) = (Arc::clone(&self.db), self.db_path.clone());
        tokio::task::spawn_blocking(move || {
            let db = {
                let mut slot = slot
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                match slot.as_ref() {
                    Some(db) => Arc::clone(db),
                    None => Arc::clone(slot.insert(Arc::new(StateDb::open(&path)?))),
                }
            };
            read(&db)
        })
        .await
        .map_err(|error| MembershipError::Storage(error.to_string()))?
        .map_err(|error| MembershipError::Storage(format!("{error:#}")))
    }

    /// Takes over what `import` holds of `group`, and tells how the group then stands.
    ///
    /// Everything in it proves itself, so it does not matter who hands it over. What a removed admin's log voids, a removal made again puts back, so hand over all there is at once.
    ///
    /// # Errors
    ///
    /// [`MembershipError`]: `group` is no group id, its founding record is neither held nor in the import, or storage failed.
    pub async fn import(&self, group: &str, import: &Import) -> Result<Imported, MembershipError> {
        let id = group_id(group)?;
        let (new, not_taken) = self.store.import(id, import).await?;
        let state = self
            .group(group)
            .await?
            .ok_or_else(|| MembershipError::Unfounded(group.to_owned()))?;
        Ok(Imported {
            state,
            new,
            not_taken,
        })
    }

    /// How `group` stands here, or `None` when its records were never imported.
    ///
    /// # Errors
    ///
    /// [`MembershipError`].
    pub async fn group(&self, group: &str) -> Result<Option<GroupState>, MembershipError> {
        let id = group_id(group)?;
        let Some(held) = self.store.group(id).await? else {
            return Ok(None);
        };
        let members = held.freshness.store().group().await.members();
        Ok(Some(GroupState {
            group: group.to_owned(),
            members: members.iter().map(device_id_to_hex).collect(),
            current_until: match held.freshness.standing().await {
                Standing::Current { until } => Some(until),
                Standing::Lapsed { .. } | Standing::Unstated => None,
            },
        }))
    }

    /// Links the peer whose TLS certificate is `certificate_pem` to `group`, replacing an earlier link, and restricts it: it has only what it is granted, and that only while it is a member. `device_certificate` is an encoded wire-mesh device certificate for the peer's key. Linking again renews it.
    ///
    /// # Errors
    ///
    /// [`MembershipError`]: the certificate or the group id cannot be read, the device certificate does not hold for this peer, or storage failed.
    pub async fn link(
        &self,
        certificate_pem: &str,
        group: &str,
        device_certificate: Option<&[u8]>,
    ) -> Result<LinkState, MembershipError> {
        group_id(group)?;
        let certificate = PeerCertificate::from_pem(certificate_pem)
            .map_err(|error| MembershipError::Certificate(error.to_string()))?;
        let key = key_id(&certificate);
        if let Some(encoded) = device_certificate {
            let refused = |why: String| MembershipError::DeviceCertificate(why);
            let token =
                CoseSign1::decode_bytes(encoded).map_err(|error| refused(error.to_string()))?;
            // Whether it was revoked is asked each time the link is used.
            verify_device_certificate(
                self.store.verifier(),
                &*self.clock,
                &RevocationView::new(),
                &token,
                key,
            )
            .await
            .map_err(|refusal| refused(refusal.to_string()))?;
        }
        let link = PeerLink {
            peer_device: certificate.device_id,
            group_id: group.to_owned(),
            key_id: device_id_to_hex(&key),
            device_certificate: device_certificate.map(<[u8]>::to_vec),
        };
        let stored = link.clone();
        self.db(move |db| db.link_peer(&stored, chrono::Utc::now()))
            .await?;
        self.state(link).await
    }

    /// Ends the link of `peer`, which stays restricted. Returns `false` when it had none.
    ///
    /// # Errors
    ///
    /// [`MembershipError::Storage`].
    pub async fn unlink(&self, peer: &str) -> Result<bool, MembershipError> {
        let peer = peer.to_owned();
        self.db(move |db| db.unlink_peer(&peer)).await
    }

    /// Every linked peer.
    ///
    /// # Errors
    ///
    /// [`MembershipError`].
    pub async fn links(&self) -> Result<Vec<LinkState>, MembershipError> {
        let mut states = Vec::new();
        for link in self.db(StateDb::list_peer_links).await? {
            states.push(self.state(link).await?);
        }
        Ok(states)
    }

    async fn state(&self, link: PeerLink) -> Result<LinkState, MembershipError> {
        Ok(LinkState {
            refusal: self.refusal(&link).await?,
            peer: link.peer_device,
            group: link.group_id,
            key_id: link.key_id,
            has_device_certificate: link.device_certificate.is_some(),
        })
    }

    /// Why the linked peer is not admitted, or `None` when it is.
    async fn refusal(&self, link: &PeerLink) -> Result<Option<String>, MembershipError> {
        let Some(held) = self.store.group(group_id(&link.group_id)?).await? else {
            return Ok(Some("the group's records were never imported".to_owned()));
        };
        let key = device_id_from_hex(&link.key_id).ok_or_else(|| {
            MembershipError::Storage(format!("{} is not a wire-mesh id", link.key_id))
        })?;
        let gate = Gate::new(held.freshness, held.revocations);
        let cleared = match &link.device_certificate {
            None => gate.member(key).await,
            Some(encoded) => {
                let certificate = CoseSign1::decode_bytes(encoded)
                    .map_err(|error| MembershipError::DeviceCertificate(error.to_string()))?;
                gate.device(key, &certificate).await
            }
        };
        Ok(cleared.err().map(|refusal| refusal.to_string()))
    }
}

#[async_trait]
impl PeerMembership for Membership {
    async fn admits(&self, peer: &DeviceId) -> anyhow::Result<bool> {
        let device = peer.as_str().to_owned();
        let Some(link) = self.db(move |db| db.peer_link(&device)).await? else {
            return Ok(true);
        };
        let refusal = self.refusal(&link).await?;
        if let Some(reason) = &refusal {
            tracing::debug!(
                target: "cascade::membership",
                peer = %peer,
                group = %link.group_id,
                reason,
                "a linked peer is not admitted",
            );
        }
        Ok(refusal.is_none())
    }
}
