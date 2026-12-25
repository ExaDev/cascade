//! An owner's side of the store: what it has placed, with whom, and how that is made, read, shared and ended.
//!
//! [`Owner`] does it all through [`Peers`], so it is the application that says who may be sent anything and over what.

use crate::{
    content::Hash,
    holder::{
        Copies, Fault, FetchError, Holder, HolderError, PlaceError, Placement, fetch, listed,
        place, withdraw,
    },
    kept::{Kept, KeptContent},
    pack::{PackError, Packed},
    seal::{ContentKey, NoRandomness},
};
use async_trait::async_trait;
use data_encoding::BASE64URL_NOPAD;
use serde::{Deserialize, Serialize};
use std::{
    num::NonZeroU32,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::io::AsyncWriteExt as _;

/// The holders that may be asked, and why the others may not.
#[derive(Default)]
pub struct Reachable {
    /// In the order they were named in.
    pub holders: Vec<Arc<dyn Holder>>,
    /// Those that are to be sent nothing. A copy that one of them has counts as lost.
    pub left_out: Vec<Fault>,
}

impl std::fmt::Debug for Reachable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let holders: Vec<&str> = self.holders.iter().map(|holder| holder.id()).collect();
        f.debug_struct("Reachable")
            .field("holders", &holders)
            .field("left_out", &self.left_out)
            .finish()
    }
}

/// How an owner gets to the machines that keep its content.
#[async_trait]
pub trait Peers: Send + Sync {
    /// The holders with these ids. One that does not answer is in [`Reachable::holders`] all the same, and says so when it is asked.
    ///
    /// # Errors
    ///
    /// When it cannot be told who may be asked.
    async fn with_ids(&self, ids: &[String]) -> anyhow::Result<Reachable>;
}

/// Why something an owner asked for was not done.
#[derive(Debug, thiserror::Error)]
pub enum OwnerError {
    #[error("this machine has no record of storing {0}")]
    NotKept(Hash),
    #[error("no peer took the content{}", listed(.0))]
    NoneTook(Vec<Fault>),
    /// The record of the content is kept, so that it can be forgotten once those that have part of it can be asked.
    #[error("no peer took all of {content}, and {} may have part of it{}", .left.len(), listed(.faults))]
    PartlyTaken {
        content: Hash,
        /// The ids of those that may have part of it.
        left: Vec<String>,
        faults: Vec<Fault>,
    },
    #[error("no peer that has a copy lets {reader} read it{}", listed(.faults))]
    NotShared { reader: String, faults: Vec<Fault> },
    /// The key is kept, so that this can be asked for again.
    #[error("{} peer(s) may still have a copy, so the key is kept{}", .left.len(), listed(.faults))]
    StillHeld {
        /// Their ids.
        left: Vec<String>,
        faults: Vec<Fault>,
    },
    #[error("no peer to ask is named, and none is recorded for this content")]
    NobodyToAsk,
    #[error("{} exists", .0.display())]
    Exists(PathBuf),
    #[error("{} cannot be written: {error}", .path.display())]
    Write {
        path: PathBuf,
        error: std::io::Error,
    },
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error(transparent)]
    Random(#[from] NoRandomness),
    #[error(transparent)]
    Place(#[from] PlaceError),
    #[error(transparent)]
    Fetch(#[from] FetchError),
    /// This machine's record failed, or [`Peers`] did.
    #[error("{0:#}")]
    Failed(#[from] anyhow::Error),
}

/// Where a content is after it was stored or repaired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub content: Hash,
    /// How many copies there are to be. Fewer were made when [`Placement::on`] is shorter.
    pub wanted: u32,
    pub placement: Placement,
}

impl Placed {
    /// Whether there are as many copies as there are to be.
    #[must_use]
    pub fn is_enough(&self) -> bool {
        u64::try_from(self.placement.on.len()).is_ok_and(|made| made >= u64::from(self.wanted))
    }
}

/// What a peer needs to read a content that was shared with it: its name, its key and who has it. Whoever has the text of one and is let read by a holder can read the content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub content: Hash,
    pub key: ContentKey,
    /// The ids of the holders that let it read the content.
    pub holders: Vec<String>,
}

/// [`Reference`] as text.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    content: String,
    /// In URL-safe base64 without padding.
    key: String,
    holders: Vec<String>,
}

/// The text is not a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("it is not a reference to a content")]
pub struct NotAReference;

impl Reference {
    /// The reference as JSON, which holds the key.
    ///
    /// # Errors
    ///
    /// When it cannot be written as JSON.
    pub fn to_text(&self) -> serde_json::Result<String> {
        serde_json::to_string(&Written {
            content: self.content.to_string(),
            key: BASE64URL_NOPAD.encode(self.key.reveal()),
            holders: self.holders.clone(),
        })
    }

    /// Reads what [`to_text`](Self::to_text) wrote.
    ///
    /// # Errors
    ///
    /// [`NotAReference`], which says nothing of the text, since that may hold a key.
    pub fn parse(text: &str) -> Result<Self, NotAReference> {
        let written: Written = serde_json::from_str(text).map_err(|_| NotAReference)?;
        let key = BASE64URL_NOPAD
            .decode(written.key.as_bytes())
            .ok()
            .and_then(|bytes| ContentKey::from_bytes(&bytes));
        Ok(Self {
            content: Hash::parse(&written.content).ok_or(NotAReference)?,
            key: key.ok_or(NotAReference)?,
            holders: written.holders,
        })
    }
}

/// What an owner has placed, and how it gets to who has it.
#[derive(Clone)]
pub struct Owner {
    kept: Arc<Kept>,
    peers: Arc<dyn Peers>,
}

impl std::fmt::Debug for Owner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Owner")
            .field("kept", &self.kept)
            .finish_non_exhaustive()
    }
}

/// The ids in `first` and then those in `then`, each once.
fn joined(first: Vec<String>, then: &[String]) -> Vec<String> {
    let mut all: Vec<String> = Vec::with_capacity(first.len() + then.len());
    for id in first.into_iter().chain(then.iter().cloned()) {
        if !all.contains(&id) {
            all.push(id);
        }
    }
    all
}

/// The same holders with the first that can be reached in front, so that reading from it does not wait for those that are gone.
async fn answering_first(holders: Vec<Arc<dyn Holder>>) -> Vec<Arc<dyn Holder>> {
    let mut reaching = tokio::task::JoinSet::new();
    for (place, holder) in holders.iter().cloned().enumerate() {
        reaching.spawn(async move { holder.reach().await.is_ok().then_some(place) });
    }
    let mut first = None;
    while let Some(reached) = reaching.join_next().await {
        if let Ok(Some(place)) = reached {
            first = Some(place);
            break;
        }
    }
    let (mut ordered, rest): (Vec<_>, Vec<_>) = holders
        .into_iter()
        .enumerate()
        .partition(|(place, _)| Some(*place) == first);
    ordered.extend(rest);
    ordered.into_iter().map(|(_, holder)| holder).collect()
}

/// Runs `work` where it may wait for the disk.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> anyhow::Result<T> {
    Ok(tokio::task::spawn_blocking(work).await?)
}

impl Owner {
    /// The owner whose record is `kept`, and who gets to holders through `peers`.
    #[must_use]
    pub fn new(kept: Kept, peers: Arc<dyn Peers>) -> Self {
        Self {
            kept: Arc::new(kept),
            peers,
        }
    }

    async fn on_record<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Kept) -> anyhow::Result<T> + Send + 'static,
    ) -> anyhow::Result<T> {
        let kept = Arc::clone(&self.kept);
        blocking(move || work(&kept)).await?
    }

    async fn record(&self, content: &KeptContent) -> anyhow::Result<()> {
        let content = content.clone();
        self.on_record(move |kept| kept.record(&content)).await
    }

    async fn erase(&self, content: Hash) -> anyhow::Result<bool> {
        self.on_record(move |kept| kept.forget(content)).await
    }

    async fn of_ours(&self, content: Hash) -> Result<KeptContent, OwnerError> {
        self.on_record(move |kept| kept.get(content))
            .await?
            .ok_or(OwnerError::NotKept(content))
    }

    /// Everything this owner has placed, by what it calls it.
    ///
    /// # Errors
    ///
    /// When the record cannot be read.
    pub async fn list(&self) -> anyhow::Result<Vec<KeptContent>> {
        self.on_record(Kept::list).await
    }

    /// Seals the file at `path` and stores it with the first `copies` of the holders `on` that take it. `name` is for this owner's record alone.
    ///
    /// Fewer may have taken it: see [`Placed::is_enough`].
    ///
    /// # Errors
    ///
    /// [`OwnerError`]. Nothing is left anywhere unless it is [`OwnerError::PartlyTaken`], or the record or the file failed half way.
    pub async fn keep(
        &self,
        path: PathBuf,
        name: String,
        on: Vec<String>,
        copies: NonZeroU32,
    ) -> Result<Placed, OwnerError> {
        let key = ContentKey::generate()?;
        let sealing = key.clone();
        let packed = blocking(move || Packed::sealed(&path, &sealing)).await??;
        let mut content = KeptContent {
            content: packed.name(),
            name,
            key,
            copies: copies.get(),
            holders: joined(on, &[]),
        };
        // Before anything is sent, so that no copy is anywhere without its key here.
        self.record(&content).await?;
        let Reachable { holders, left_out } = self.peers.with_ids(&content.holders).await?;
        let mut placement = place(&packed, &holders, copies.get()).await?;
        placement.faults.splice(0..0, left_out);
        content.holders = joined(placement.on.clone(), &placement.partly);
        self.record(&content).await?;
        if !placement.on.is_empty() {
            return Ok(Placed {
                content: content.content,
                wanted: content.copies,
                placement,
            });
        }
        // The file is still here, so storing it later starts anew, and nothing is to be left of this.
        let begun: Vec<Arc<dyn Holder>> = holders
            .into_iter()
            .filter(|holder| placement.partly.iter().any(|id| id == holder.id()))
            .collect();
        let left = withdraw(content.content, &begun).await;
        if left.is_empty() {
            self.erase(content.content).await?;
            return Err(OwnerError::NoneTook(placement.faults));
        }
        Err(OwnerError::PartlyTaken {
            content: content.content,
            left: left.into_iter().map(|fault| fault.holder).collect(),
            faults: placement.faults,
        })
    }

    /// Makes the copies of `content` that are missing, from one that is left. The holders `on` are used after those that are to have a copy already, and `copies` changes how many there are to be.
    ///
    /// # Errors
    ///
    /// [`OwnerError`].
    pub async fn repair(
        &self,
        content: Hash,
        on: &[String],
        copies: Option<NonZeroU32>,
    ) -> Result<Placed, OwnerError> {
        let mut content = self.of_ours(content).await?;
        content.copies = copies.map_or(content.copies, NonZeroU32::get);
        let had = content.holders.clone();
        content.holders = joined(content.holders, on);
        let Reachable { holders, left_out } = self.peers.with_ids(&content.holders).await?;
        let left = Copies::open(content.content, answering_first(holders.clone()).await).await?;
        self.record(&content).await?;
        let mut placement = place(&left, &holders, content.copies).await?;
        placement.faults.splice(0..0, left_out);
        // One that had a copy and is not reached may have it still.
        content.holders = joined(joined(had, &placement.on), &placement.partly);
        self.record(&content).await?;
        Ok(Placed {
            content: content.content,
            wanted: content.copies,
            placement,
        })
    }

    /// Has the holders of `content` let `reader` read it. Returns what `reader` needs besides, which holds the key, and what went wrong at the holders that do not let it.
    ///
    /// # Errors
    ///
    /// [`OwnerError`].
    pub async fn share(
        &self,
        content: Hash,
        reader: &str,
    ) -> Result<(Reference, Vec<Fault>), OwnerError> {
        let content = self.of_ours(content).await?;
        let Reachable {
            holders,
            left_out: mut faults,
        } = self.peers.with_ids(&content.holders).await?;
        let mut letting = Vec::new();
        for holder in holders {
            match holder.share(content.content, reader).await {
                Ok(()) => letting.push(holder.id().to_owned()),
                Err(error) => faults.push(Fault::new(holder.id(), &error)),
            }
        }
        if letting.is_empty() {
            return Err(OwnerError::NotShared {
                reader: reader.to_owned(),
                faults,
            });
        }
        let reference = Reference {
            content: content.content,
            key: content.key,
            holders: letting,
        };
        Ok((reference, faults))
    }

    /// Has the holders of `content` stop letting `reader` read it. Returns what each did: whether it let it until now, or why it may let it still.
    ///
    /// # Errors
    ///
    /// [`OwnerError`].
    pub async fn unshare(
        &self,
        content: Hash,
        reader: &str,
    ) -> Result<Vec<(String, Result<bool, HolderError>)>, OwnerError> {
        let content = self.of_ours(content).await?;
        let Reachable { holders, left_out } = self.peers.with_ids(&content.holders).await?;
        let mut answers: Vec<_> = left_out
            .into_iter()
            .map(|fault| (fault.holder, Err(HolderError::Unreachable(fault.reason))))
            .collect();
        for holder in holders {
            let answer = holder.unshare(content.content, reader).await;
            answers.push((holder.id().to_owned(), answer));
        }
        Ok(answers)
    }

    /// Reads what this owner placed under the name `content`, or a content that needs no key, into a new file at `out`. The holders `from` are asked before those the record names. Returns what went wrong at holders on the way.
    ///
    /// # Errors
    ///
    /// [`OwnerError`], and then there is nothing at `out`.
    pub async fn fetch(
        &self,
        content: Hash,
        from: Vec<String>,
        out: &Path,
    ) -> Result<Vec<Fault>, OwnerError> {
        let kept = self.on_record(move |kept| kept.get(content)).await?;
        let (key, holders) = kept.map(|kept| (kept.key, kept.holders)).unzip();
        self.read(
            content,
            key,
            joined(from, &holders.unwrap_or_default()),
            out,
        )
        .await
    }

    /// Reads a content that was shared with this owner, as [`fetch`](Self::fetch) does.
    ///
    /// # Errors
    ///
    /// [`OwnerError`], and then there is nothing at `out`.
    pub async fn fetch_shared(
        &self,
        reference: Reference,
        from: Vec<String>,
        out: &Path,
    ) -> Result<Vec<Fault>, OwnerError> {
        let holders = joined(from, &reference.holders);
        self.read(reference.content, Some(reference.key), holders, out)
            .await
    }

    async fn read(
        &self,
        content: Hash,
        key: Option<ContentKey>,
        ids: Vec<String>,
        out: &Path,
    ) -> Result<Vec<Fault>, OwnerError> {
        if ids.is_empty() {
            return Err(OwnerError::NobodyToAsk);
        }
        let Reachable { holders, left_out } = self.peers.with_ids(&ids).await?;
        let copies = Copies::open(content, answering_first(holders).await)
            .await
            .map_err(|error| match error {
                FetchError::Unavailable(faults) => {
                    FetchError::Unavailable(left_out.iter().cloned().chain(faults).collect())
                }
                other => other,
            })?;
        write_new(&copies, key.as_ref(), out).await?;
        let mut faults = left_out;
        faults.extend(copies.faults());
        Ok(faults)
    }

    /// Has every copy of `content` removed and destroys its key. With `anyway` the key goes although a holder could not be asked, and then nobody can read what that holder has.
    ///
    /// # Errors
    ///
    /// [`OwnerError`].
    pub async fn forget(&self, content: Hash, anyway: bool) -> Result<Vec<Fault>, OwnerError> {
        let mut content = self.of_ours(content).await?;
        let Reachable {
            holders,
            left_out: mut faults,
        } = self.peers.with_ids(&content.holders).await?;
        faults.extend(withdraw(content.content, &holders).await);
        if !faults.is_empty() && !anyway {
            let left: Vec<String> = faults.iter().map(|fault| fault.holder.clone()).collect();
            content.holders.clone_from(&left);
            self.record(&content).await?;
            return Err(OwnerError::StillHeld { left, faults });
        }
        self.erase(content.content).await?;
        Ok(faults)
    }
}

/// Writes the content to a new file at `out`, which has its name only once it is whole.
async fn write_new(
    copies: &Copies,
    key: Option<&ContentKey>,
    out: &Path,
) -> Result<(), OwnerError> {
    let failed = |error| OwnerError::Write {
        path: out.to_owned(),
        error,
    };
    if tokio::fs::try_exists(out).await.map_err(failed)? {
        return Err(OwnerError::Exists(out.to_owned()));
    }
    let mut arriving = out.as_os_str().to_owned();
    arriving.push(format!(".{}.arriving", std::process::id()));
    let arriving = PathBuf::from(arriving);
    let mut file = tokio::fs::File::create_new(&arriving)
        .await
        .map_err(failed)?;
    let read = async {
        fetch(copies, key, &mut file).await?;
        file.shutdown().await.map_err(failed)?;
        drop(file);
        tokio::fs::rename(&arriving, out).await.map_err(failed)
    }
    .await;
    if read.is_err() {
        // What arrived is a beginning. That it cannot be removed is less to say than why it is only that.
        tokio::fs::remove_file(&arriving).await.ok();
    }
    read
}
