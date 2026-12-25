//! Placing content with holders and reading it back, trusting none of them.

use crate::{
    content::{Hash, Part, Root, name_in},
    seal::{Cipher, ContentKey, WrongKey},
};
use async_trait::async_trait;
use futures_util::{StreamExt as _, TryStreamExt as _, stream};
use std::{
    collections::{HashMap, HashSet},
    fmt,
    sync::{Arc, Mutex, PoisonError},
};
use tokio::io::{AsyncWrite, AsyncWriteExt as _};

/// How many chunks are on their way to or from holders at once.
const CHUNKS_AT_ONCE: usize = 4;

/// Why a holder did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HolderError {
    /// It has no such part, or does not say that it has.
    #[error("it does not have it")]
    NotHeld,
    /// It refused, saying why.
    #[error("{0}")]
    Refused(String),
    /// It cannot be reached, so it was not asked.
    #[error("it cannot be reached: {0}")]
    Unreachable(String),
    /// It was asked and did not answer, so it may have done it.
    #[error("it did not answer: {0}")]
    NoAnswer(String),
    /// Where the content comes from failed, which is no fault of the holder.
    #[error("the content cannot be read: {0}")]
    Source(String),
}

/// A machine that keeps content, as its owner and its readers reach it. No request carries a key.
#[async_trait]
pub trait Holder: Send + Sync {
    /// The holder's device id.
    fn id(&self) -> &str;

    /// Connects to the holder if that is yet to be done, so that the first to answer of several can be found. Asking it for anything does the same.
    async fn reach(&self) -> Result<(), HolderError>;

    /// Begins or resumes storing the content with this root. Returns the numbers of missing parts, or of the first few thousand.
    async fn begin(&self, root: &[u8]) -> Result<Vec<u64>, HolderError>;

    /// Stores one part.
    async fn put(&self, content: Hash, part: u64, bytes: &[u8]) -> Result<(), HolderError>;

    /// Reads one part. The bytes are whatever the holder sent.
    async fn read(&self, content: Hash, part: u64) -> Result<Vec<u8>, HolderError>;

    /// Lets the device `reader` read the caller's content.
    async fn share(&self, content: Hash, reader: &str) -> Result<(), HolderError>;

    /// Stops the device `reader` reading the caller's content. Returns `false` when it could not.
    async fn unshare(&self, content: Hash, reader: &str) -> Result<bool, HolderError>;

    /// Removes the caller's content. Returns `false` when there was none.
    async fn remove(&self, content: Hash) -> Result<bool, HolderError>;
}

/// Where the parts of a content come from: a file, or copies that are left.
#[async_trait]
pub trait Parts: Send + Sync {
    /// The content's root.
    fn root(&self) -> &Root;

    /// Part `number`, checked against the content's name.
    ///
    /// # Errors
    ///
    /// [`HolderError::NotHeld`] when it is nowhere to be had, or [`HolderError::Source`].
    async fn part(&self, number: u64) -> Result<Vec<u8>, HolderError>;
}

/// What went wrong at one holder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// The holder's device id.
    pub holder: String,
    /// What it did.
    pub reason: String,
}

impl Fault {
    pub(crate) fn new(holder: &str, error: &HolderError) -> Self {
        Self {
            holder: holder.to_owned(),
            reason: error.to_string(),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.holder, self.reason)
    }
}

/// Where a content is after [`place`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Placement {
    /// The device ids of the holders that say they have every part.
    pub on: Vec<String>,
    /// The device ids of holders that may have part of it, and set space aside for all of it: they failed after they were asked to begin.
    pub partly: Vec<String>,
    /// What went wrong at the others that were asked.
    pub faults: Vec<Fault>,
}

/// Why content was placed nowhere.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlaceError {
    #[error("only sealed content is stored with a peer")]
    Open,
    #[error("{0}")]
    Source(String),
}

/// Stores a sealed content with the first `copies` of `holders` that take it.
///
/// A holder that has all of it already counts, and one that has some of it gets the rest, so this is also how a copy that was lost is made again: `parts` then are the [`Copies`] that are left.
///
/// Fewer holders than `copies` may have taken it: compare the length of [`Placement::on`].
///
/// # Errors
///
/// [`PlaceError`]: the content is not sealed, or `parts` failed, and then what was sent stays where it is.
pub async fn place(
    parts: &dyn Parts,
    holders: &[Arc<dyn Holder>],
    copies: u32,
) -> Result<Placement, PlaceError> {
    if !parts.root().is_sealed() {
        return Err(PlaceError::Open);
    }
    let mut placement = Placement::default();
    let mut asked = HashSet::new();
    for holder in holders {
        if u64::try_from(placement.on.len()).is_ok_and(|made| made >= u64::from(copies)) {
            break;
        }
        if !asked.insert(holder.id()) {
            continue;
        }
        let mut begun = false;
        match upload(parts, &**holder, &mut begun).await {
            Ok(()) => placement.on.push(holder.id().to_owned()),
            Err(HolderError::Source(reason)) => return Err(PlaceError::Source(reason)),
            Err(error) => {
                if begun || matches!(error, HolderError::NoAnswer(_)) {
                    placement.partly.push(holder.id().to_owned());
                }
                placement.faults.push(Fault::new(holder.id(), &error));
            }
        }
    }
    Ok(placement)
}

/// Asks `holders` to remove the caller's `content`. Returns what went wrong at those that may still have it.
pub async fn withdraw(content: Hash, holders: &[Arc<dyn Holder>]) -> Vec<Fault> {
    let mut left = Vec::new();
    for holder in holders {
        if let Err(error) = holder.remove(content).await {
            left.push(Fault::new(holder.id(), &error));
        }
    }
    left
}

/// Sends `holder` the parts it lacks until it lacks none. Sets `begun` once the holder has set space aside.
async fn upload(
    parts: &dyn Parts,
    holder: &dyn Holder,
    begun: &mut bool,
) -> Result<(), HolderError> {
    let root = parts.root();
    let root_bytes = root.encode();
    let content = Hash::of(&root_bytes);
    let first_chunk = root.chunk_part(0);
    let send = |part: u64| async move {
        let bytes = parts.part(part).await.map_err(|error| match error {
            HolderError::Source(reason) => HolderError::Source(reason),
            other => HolderError::Source(other.to_string()),
        })?;
        holder.put(content, part, &bytes).await
    };
    let mut asked_for = 0;
    loop {
        let missing = holder.begin(&root_bytes).await?;
        *begun = true;
        if missing.is_empty() {
            return Ok(());
        }
        asked_for += missing.len() as u64;
        // A holder may lose a part and ask again. One that goes on asking keeps nothing.
        if asked_for > 2 * root.parts() || missing.iter().any(|part| *part >= root.parts()) {
            return Err(HolderError::Refused(
                "it asks for parts it was sent, or that there are not".to_owned(),
            ));
        }
        // A holder checks a chunk against its page, so the pages go first.
        let (pages, chunks): (Vec<u64>, Vec<u64>) =
            missing.into_iter().partition(|part| *part < first_chunk);
        for page in pages {
            send(page).await?;
        }
        stream::iter(chunks)
            .map(send)
            .buffer_unordered(CHUNKS_AT_ONCE)
            .try_collect::<()>()
            .await?;
    }
}

/// Why a content could not be read.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    /// No holder has it, or part of it.
    #[error("no holder that was asked has all of the content{}", listed(.0))]
    Unavailable(Vec<Fault>),
    #[error("the content is sealed and there is no key for it")]
    NeedsKey,
    #[error(transparent)]
    WrongKey(#[from] WrongKey),
    #[error("writing the content failed: {0}")]
    Write(#[from] std::io::Error),
}

/// Each fault on a line of its own, after whatever it is appended to.
pub fn listed(faults: &[Fault]) -> String {
    faults.iter().fold(String::new(), |mut lines, fault| {
        lines.push_str("\n  ");
        lines.push_str(&fault.to_string());
        lines
    })
}

/// What is known of the holders so far.
#[derive(Default)]
struct Known {
    faults: Vec<Fault>,
    /// The holders that are asked for nothing more: they sent wrong bytes, refused, or do not answer.
    out: HashSet<String>,
}

/// A content as the holders that have a copy give it. Every part is checked against the name, and a holder that sends anything else is asked for nothing more.
pub struct Copies {
    content: Hash,
    root: Root,
    holders: Vec<Arc<dyn Holder>>,
    known: Mutex<Known>,
    /// The pages read so far, by part number. Held while one is read, so that each is read once.
    pages: tokio::sync::Mutex<HashMap<u64, Arc<Vec<u8>>>>,
}

impl fmt::Debug for Copies {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Copies")
            .field("content", &self.content)
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

fn locked(known: &Mutex<Known>) -> std::sync::MutexGuard<'_, Known> {
    known.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The part from the first holder that sends the blob named `expected`.
async fn ask(
    holders: &[Arc<dyn Holder>],
    known: &Mutex<Known>,
    (content, part, expected): (Hash, u64, Hash),
) -> Option<Vec<u8>> {
    for holder in holders {
        if locked(known).out.contains(holder.id()) {
            continue;
        }
        let (reason, out) = match holder.read(content, part).await {
            Ok(bytes) if Hash::of(&bytes) == expected => return Some(bytes),
            Ok(_) => (
                format!("it sent bytes for part {part} that do not have the hash that names them"),
                true,
            ),
            // It may have the others.
            Err(HolderError::NotHeld) => (format!("it does not have part {part}"), false),
            Err(error) => (error.to_string(), true),
        };
        let mut known = locked(known);
        let holder = holder.id().to_owned();
        if out {
            known.out.insert(holder.clone());
        }
        // One that lacks a part may lack thousands, which is one thing to tell.
        if out || known.faults.iter().all(|fault| fault.holder != holder) {
            known.faults.push(Fault { holder, reason });
        }
    }
    None
}

impl Copies {
    /// The content named `content`, from `holders`, which are asked in this order.
    ///
    /// # Errors
    ///
    /// [`FetchError::Unavailable`] when none of them has its root.
    pub async fn open(content: Hash, holders: Vec<Arc<dyn Holder>>) -> Result<Self, FetchError> {
        let known = Mutex::default();
        let root = ask(&holders, &known, (content, 0, content))
            .await
            .and_then(|bytes| Root::decode(&bytes).ok());
        match root {
            Some(root) => Ok(Self {
                content,
                root,
                holders,
                known,
                pages: tokio::sync::Mutex::default(),
            }),
            None => Err(FetchError::Unavailable(std::mem::take(
                &mut locked(&known).faults,
            ))),
        }
    }

    /// What went wrong at the holders so far.
    #[must_use]
    pub fn faults(&self) -> Vec<Fault> {
        locked(&self.known).faults.clone()
    }

    async fn page(&self, part: u64, index: usize) -> Option<Arc<Vec<u8>>> {
        let mut pages = self.pages.lock().await;
        if let Some(page) = pages.get(&part) {
            return Some(Arc::clone(page));
        }
        let expected = self.root.page(index)?;
        let page = Arc::new(ask(&self.holders, &self.known, (self.content, part, expected)).await?);
        pages.insert(part, Arc::clone(&page));
        Some(page)
    }

    async fn checked(&self, number: u64) -> Option<Vec<u8>> {
        match self.root.part(number)? {
            Part::Root => Some(self.root.encode()),
            Part::Page { index, .. } => self
                .page(number, index)
                .await
                .map(|page| page.as_ref().clone()),
            Part::Chunk { page, slot, .. } => {
                let index = usize::try_from(page.checked_sub(1)?).ok()?;
                let expected = name_in(&self.page(page, index).await?, slot)?;
                ask(&self.holders, &self.known, (self.content, number, expected)).await
            }
        }
    }
}

#[async_trait]
impl Parts for Copies {
    fn root(&self) -> &Root {
        &self.root
    }

    async fn part(&self, number: u64) -> Result<Vec<u8>, HolderError> {
        self.checked(number).await.ok_or(HolderError::NotHeld)
    }
}

/// Writes the content to `out`, opened with `key` when it is sealed. Every chunk is checked before it is written, and on an error `out` has a beginning of the content and nothing else.
///
/// # Errors
///
/// [`FetchError`].
pub async fn fetch(
    copies: &Copies,
    key: Option<&ContentKey>,
    out: &mut (dyn AsyncWrite + Unpin + Send),
) -> Result<(), FetchError> {
    let root = copies.root();
    let cipher = match (root.salt(), key) {
        (None, _) => None,
        (Some(_), None) => return Err(FetchError::NeedsKey),
        (Some(salt), Some(key)) => Some(Cipher::new(key, salt)),
    };
    let mut chunks = stream::iter(0..root.chunks())
        .map(|index| async move { (index, copies.part(root.chunk_part(index)).await) })
        .buffered(CHUNKS_AT_ONCE);
    while let Some((index, chunk)) = chunks.next().await {
        let chunk = chunk.map_err(|_| FetchError::Unavailable(copies.faults()))?;
        let plain = match &cipher {
            Some(cipher) => cipher.open(index, index + 1 == root.chunks(), &chunk)?,
            None => chunk,
        };
        out.write_all(&plain).await?;
    }
    out.flush().await?;
    Ok(())
}
