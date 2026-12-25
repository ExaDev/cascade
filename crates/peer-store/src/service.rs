//! The store as peers reach it. Whoever carries the requests says which peer it proved, and everything else is decided here.

use crate::{
    content::Hash,
    store::{Contents, HeldContent, Offer, Store, StoreError, Usage},
};
use cascade_engine::manage::{DeviceId, PeerMembership};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// Why a request was refused.
#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    /// The group the peer is linked to does not admit it.
    #[error("the group this peer is linked to does not admit it")]
    NotAdmitted,
    /// The content's owner is not admitted, and the request did not say to remove what is frozen.
    #[error(
        "the group the owner of this content is linked to does not admit it, so the content is frozen"
    )]
    Frozen,
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// What the store holds, for this machine's owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// What it offers, by peer.
    pub offers: Vec<Offer>,
    /// What it holds, by owner, and whether it is frozen because its owner is not admitted.
    pub contents: Vec<(Contents, bool)>,
}

/// A [`Store`] with the membership that says whose contents are frozen.
#[derive(Debug, Clone)]
pub struct Service {
    store: Arc<Store>,
    members: Arc<dyn PeerMembership>,
}

impl Service {
    /// The service of the store in `directory`, which the first offer or publication creates.
    #[must_use]
    pub fn new(directory: &Path, members: Arc<dyn PeerMembership>) -> Self {
        Self {
            store: Arc::new(Store::new(directory)),
            members,
        }
    }

    /// Whether the group `peer` is linked to admits it, or it is linked to none. A failure to tell is a refusal.
    async fn admits(&self, peer: &str) -> bool {
        self.members
            .admits(&DeviceId::new(peer))
            .await
            .unwrap_or(false)
    }

    async fn on_store<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Store) -> Result<T, StoreError> + Send + 'static,
    ) -> Result<T, Refusal> {
        let store = Arc::clone(&self.store);
        tokio::task::spawn_blocking(move || work(&store))
            .await
            .map_err(|error| StoreError::Storage(error.into()))?
            .map_err(Refusal::Store)
    }

    /// Runs `work` for a peer that is admitted.
    async fn as_peer<T: Send + 'static>(
        &self,
        peer: &str,
        work: impl FnOnce(&Store, &str) -> Result<T, StoreError> + Send + 'static,
    ) -> Result<T, Refusal> {
        if !self.admits(peer).await {
            return Err(Refusal::NotAdmitted);
        }
        let peer = peer.to_owned();
        self.on_store(move |store| work(store, &peer)).await
    }

    /// Whether `peer` may use the store for anything at all.
    ///
    /// # Errors
    ///
    /// [`Refusal::Store`] when the store fails.
    pub async fn is_open_to(&self, peer: &str) -> Result<bool, Refusal> {
        match self.as_peer(peer, Store::concerns).await {
            Err(Refusal::NotAdmitted) => Ok(false),
            other => other,
        }
    }

    /// `peer` begins or resumes storing the content with this root, see [`Store::begin`].
    ///
    /// # Errors
    ///
    /// [`Refusal`].
    pub async fn begin(&self, peer: &str, root: Vec<u8>) -> Result<Vec<u64>, Refusal> {
        self.as_peer(peer, move |store, peer| store.begin(peer, &root))
            .await
    }

    /// `peer` stores one part, see [`Store::put`].
    ///
    /// # Errors
    ///
    /// [`Refusal`].
    pub async fn put(
        &self,
        peer: &str,
        content: Hash,
        part: u64,
        bytes: Vec<u8>,
    ) -> Result<(), Refusal> {
        self.as_peer(peer, move |store, peer| {
            store.put(peer, content, part, &bytes)
        })
        .await
    }

    /// `peer` reads one part of content that is its own, that its owner shared with it, or that this machine publishes. What an owner that is not admitted has here is frozen for those it shared it with too.
    ///
    /// # Errors
    ///
    /// [`Refusal`]. Content the peer may not read is [`StoreError::NotHeld`], as content that is not here.
    pub async fn read(&self, peer: &str, content: Hash, part: u64) -> Result<Vec<u8>, Refusal> {
        let owners = self
            .as_peer(peer, move |store, peer| store.owners_open_to(peer, content))
            .await?;
        for owner in owners {
            if let Some(owner) = &owner
                && !self.admits(owner).await
            {
                continue;
            }
            match self
                .on_store(move |store| store.read(owner.as_deref(), content, part))
                .await
            {
                // Another owner's copy may have the part.
                Err(Refusal::Store(StoreError::NotHeld)) => {}
                other => return other,
            }
        }
        Err(StoreError::NotHeld.into())
    }

    /// What `peer` stores here and how much of its cap that uses.
    ///
    /// # Errors
    ///
    /// [`Refusal`].
    pub async fn held(&self, peer: &str) -> Result<(Usage, Vec<HeldContent>), Refusal> {
        self.as_peer(peer, |store, peer| {
            Ok((store.usage(peer)?, store.contents_of(peer)?))
        })
        .await
    }

    /// `peer` lets `reader` read its content, see [`Store::share`].
    ///
    /// # Errors
    ///
    /// [`Refusal`].
    pub async fn share(&self, peer: &str, content: Hash, reader: String) -> Result<bool, Refusal> {
        self.as_peer(peer, move |store, peer| store.share(peer, content, &reader))
            .await
    }

    /// `peer` stops `reader` reading its content, see [`Store::unshare`].
    ///
    /// # Errors
    ///
    /// [`Refusal`].
    pub async fn unshare(
        &self,
        peer: &str,
        content: Hash,
        reader: String,
    ) -> Result<bool, Refusal> {
        self.as_peer(peer, move |store, peer| {
            store.unshare(peer, content, &reader)
        })
        .await
    }

    /// `peer` removes its content from here, see [`Store::remove`].
    ///
    /// # Errors
    ///
    /// [`Refusal`].
    pub async fn remove(&self, peer: &str, content: Hash) -> Result<bool, Refusal> {
        self.as_peer(peer, move |store, peer| store.remove(Some(peer), content))
            .await
    }

    /// This machine's owner offers `peer` space, see [`Store::offer`].
    ///
    /// # Errors
    ///
    /// [`Refusal::Store`].
    pub async fn offer(&self, peer: String, cap: u64) -> Result<(), Refusal> {
        self.on_store(move |store| store.offer(&peer, cap)).await
    }

    /// This machine's owner withdraws an offer, see [`Store::withdraw`].
    ///
    /// # Errors
    ///
    /// [`Refusal::Store`].
    pub async fn withdraw(&self, peer: String) -> Result<bool, Refusal> {
        self.on_store(move |store| store.withdraw(&peer)).await
    }

    /// What this machine offers and holds.
    ///
    /// # Errors
    ///
    /// [`Refusal::Store`].
    pub async fn status(&self) -> Result<Status, Refusal> {
        let (offers, held) = self
            .on_store(|store| Ok((store.offers()?, store.contents()?)))
            .await?;
        let mut contents = Vec::with_capacity(held.len());
        for owned in held {
            let frozen = match &owned.owner {
                Some(owner) => !self.admits(owner).await,
                None => false,
            };
            contents.push((owned, frozen));
        }
        Ok(Status { offers, contents })
    }

    /// This machine's owner removes a peer's content, to have the space back. What is frozen goes only when `frozen` says so, since its owner may be admitted again.
    ///
    /// # Errors
    ///
    /// [`Refusal::Frozen`], or [`Refusal::Store`].
    pub async fn evict(&self, owner: String, content: Hash, frozen: bool) -> Result<bool, Refusal> {
        if !frozen && !self.admits(&owner).await {
            return Err(Refusal::Frozen);
        }
        self.on_store(move |store| store.remove(Some(&owner), content))
            .await
    }

    /// This machine publishes a file, see [`Store::publish`].
    ///
    /// # Errors
    ///
    /// [`Refusal::Store`].
    pub async fn publish(&self, path: PathBuf) -> Result<Hash, Refusal> {
        self.on_store(move |store| store.publish(&path)).await
    }

    /// This machine stops publishing a content and removes its copy.
    ///
    /// # Errors
    ///
    /// [`Refusal::Store`].
    pub async fn unpublish(&self, content: Hash) -> Result<bool, Refusal> {
        self.on_store(move |store| store.remove(None, content))
            .await
    }
}
