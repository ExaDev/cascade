//! What one machine keeps for its peers, and what it publishes itself.
//!
//! The blobs are files, each once however many contents have it. Whose they are is in a ledger beside them, by owner, content and part. Two owners of the same blob each upload it and are each charged for it, and neither is told of the other's copy.
//!
//! Every change is one transaction that no other process of this machine interleaves with, and a blob's file is written or removed inside it.

use crate::{
    content::{FormatError, Hash, Part, Root, name_in},
    ledger::Ledger,
    pack::{PackError, Packed},
};
use rusqlite::{OptionalExtension as _, Transaction, params};
use std::{
    fs,
    io::{self, Write as _},
    path::{Path, PathBuf},
};

/// The owner of what this machine publishes itself. A device id is never empty.
const THIS_MACHINE: &str = "";

/// The reader that stands for every peer. A device id is never this.
const EVERY_PEER: &str = "*";

/// What letting one peer read one content is charged, so that a list of readers counts against the cap like anything else kept for the owner.
const READER_CHARGE: u64 = 512;

/// The longest device id taken from a peer.
const MAX_DEVICE_ID_BYTES: usize = 128;

/// How many missing parts are named at once. The owner sends those and asks again.
const MISSING_AT_ONCE: usize = 4096;

const SCHEMA: &str = "
CREATE TABLE offers (
    peer TEXT PRIMARY KEY,
    cap INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
CREATE TABLE contents (
    owner TEXT NOT NULL,
    content BLOB NOT NULL,
    parts INTEGER NOT NULL,
    charge INTEGER NOT NULL,
    PRIMARY KEY (owner, content)
) STRICT, WITHOUT ROWID;
CREATE INDEX contents_by_name ON contents (content);
CREATE TABLE parts (
    owner TEXT NOT NULL,
    content BLOB NOT NULL,
    part INTEGER NOT NULL,
    blob BLOB NOT NULL,
    PRIMARY KEY (owner, content, part)
) STRICT, WITHOUT ROWID;
CREATE INDEX parts_by_blob ON parts (blob);
CREATE TABLE readers (
    owner TEXT NOT NULL,
    content BLOB NOT NULL,
    reader TEXT NOT NULL,
    PRIMARY KEY (owner, content, reader)
) STRICT, WITHOUT ROWID;
";

/// Why the store did not do what it was asked.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// This machine's owner offered the peer no space, or withdrew the offer.
    #[error("this machine offers you no space")]
    NoOffer,
    /// It would take more than the peer's cap.
    #[error("this needs {needed} bytes, and {used} of the {cap} offered are used")]
    OverCap {
        /// What was offered.
        cap: u64,
        /// What the peer's contents take already, those still arriving included.
        used: u64,
        /// What this would add.
        needed: u64,
    },
    /// There is nothing by that name here for whoever asked, whether or not it is here for someone else.
    #[error("there is no such content here")]
    NotHeld,
    /// The bytes are not the ones the content's name fixes for that part.
    #[error("the bytes are not that part of the content")]
    WrongPart,
    /// A peer stores ciphertext only, so that this machine's owner is never asked to keep what it could read.
    #[error("only sealed content is stored for a peer")]
    Open,
    #[error(transparent)]
    Format(#[from] FormatError),
    #[error("{0:?} is not a device id")]
    Device(String),
    #[error(transparent)]
    Pack(#[from] PackError),
    #[error("the store failed: {0:#}")]
    Storage(anyhow::Error),
}

impl From<anyhow::Error> for StoreError {
    /// A refusal that passed through a transaction, or the storage's own failure.
    fn from(error: anyhow::Error) -> Self {
        error.downcast().unwrap_or_else(Self::Storage)
    }
}

/// How much of its cap a peer uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    /// What it was offered, or `None` when it has no offer.
    pub cap: Option<u64>,
    /// What its contents take, those still arriving included.
    pub used: u64,
}

/// What this machine's owner offers one peer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The peer's device id.
    pub peer: String,
    /// The most bytes its contents may take.
    pub cap: u64,
    /// How many they take.
    pub used: u64,
}

/// One content in the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldContent {
    /// Its name.
    pub content: Hash,
    /// What it takes of the owner's cap.
    pub charge: u64,
    /// Whether every part is here.
    pub complete: bool,
    /// The peers besides the owner that may read it.
    pub readers: Vec<String>,
}

/// Every content of one owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contents {
    /// The device id of the peer it is kept for, or `None` for what this machine publishes.
    pub owner: Option<String>,
    /// By name.
    pub contents: Vec<HeldContent>,
}

/// The blobs and the ledger in one directory. Making one creates nothing.
#[derive(Debug)]
pub struct Store {
    blobs: PathBuf,
    ledger: Ledger,
}

/// A count as `SQLite` stores it.
fn stored(value: u64) -> anyhow::Result<i64> {
    Ok(i64::try_from(value)?)
}

/// Checks a device id that will be recorded.
fn device(id: &str) -> Result<&str, StoreError> {
    let good = !id.is_empty()
        && id.len() <= MAX_DEVICE_ID_BYTES
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if good {
        Ok(id)
    } else {
        Err(StoreError::Device(
            id.chars().take(MAX_DEVICE_ID_BYTES).collect(),
        ))
    }
}

fn cap(tx: &Transaction<'_>, peer: &str) -> anyhow::Result<Option<u64>> {
    let cap: Option<i64> = tx
        .query_row("SELECT cap FROM offers WHERE peer = ?1", [peer], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(cap.map(u64::try_from).transpose()?)
}

fn used(tx: &Transaction<'_>, owner: &str) -> anyhow::Result<u64> {
    let (contents, readers): (i64, i64) = tx.query_row(
        "SELECT (SELECT COALESCE(SUM(charge), 0) FROM contents WHERE owner = ?1),
                (SELECT COUNT(*) FROM readers WHERE owner = ?1)",
        [owner],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(u64::try_from(contents)? + u64::try_from(readers)? * READER_CHARGE)
}

/// Refuses when `needed` more bytes would take `owner` over its cap.
fn afford(tx: &Transaction<'_>, owner: &str, needed: u64) -> anyhow::Result<()> {
    if owner == THIS_MACHINE {
        return Ok(());
    }
    let cap = cap(tx, owner)?.ok_or(StoreError::NoOffer)?;
    let used = used(tx, owner)?;
    if used.checked_add(needed).is_none_or(|total| total > cap) {
        return Err(StoreError::OverCap { cap, used, needed }.into());
    }
    Ok(())
}

fn is_kept(tx: &Transaction<'_>, owner: &str, content: Hash) -> anyhow::Result<bool> {
    Ok(tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM contents WHERE owner = ?1 AND content = ?2)",
        params![owner, content.as_bytes()],
        |row| row.get(0),
    )?)
}

/// The parts of a content that are not here, in order, up to [`MISSING_AT_ONCE`].
fn missing(
    tx: &Transaction<'_>,
    owner: &str,
    content: Hash,
    parts: u64,
) -> anyhow::Result<Vec<u64>> {
    let mut statement = tx
        .prepare_cached("SELECT part FROM parts WHERE owner = ?1 AND content = ?2 ORDER BY part")?;
    let mut held = statement.query_map(params![owner, content.as_bytes()], |row| {
        row.get::<_, i64>(0)
    })?;
    let mut missing = Vec::new();
    let mut next_held = held.next().transpose()?;
    for part in 0..parts {
        if next_held == Some(stored(part)?) {
            next_held = held.next().transpose()?;
        } else {
            missing.push(part);
            if missing.len() == MISSING_AT_ONCE {
                break;
            }
        }
    }
    Ok(missing)
}

fn contents_of(tx: &Transaction<'_>, owner: &str) -> anyhow::Result<Vec<HeldContent>> {
    let mut readers =
        tx.prepare("SELECT reader FROM readers WHERE owner = ?1 AND content = ?2 ORDER BY reader")?;
    let mut contents = tx.prepare(
        "SELECT content, charge,
                parts = (SELECT COUNT(*) FROM parts
                         WHERE parts.owner = contents.owner AND parts.content = contents.content)
         FROM contents WHERE owner = ?1 ORDER BY content",
    )?;
    let rows = contents.query_map([owner], |row| {
        Ok((
            row.get::<_, [u8; 32]>(0)?,
            row.get::<_, i64>(1)?,
            row.get(2)?,
        ))
    })?;
    rows.map(|row| {
        let (content, charge, complete) = row?;
        Ok(HeldContent {
            content: Hash::from_bytes(content),
            charge: u64::try_from(charge)?,
            complete,
            readers: readers
                .query_map(params![owner, content], |row| row.get(0))?
                .collect::<Result<_, _>>()?,
        })
    })
    .collect()
}

/// Takes a removal that found nothing for one that removed it.
fn or_absent(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

impl Store {
    /// The store in `directory`, which need not exist.
    #[must_use]
    pub fn new(directory: &Path) -> Self {
        Self {
            blobs: directory.join("blobs"),
            ledger: Ledger::new(directory.join("ledger.db"), SCHEMA),
        }
    }

    fn blob_path(&self, blob: Hash) -> PathBuf {
        let name = blob.to_string();
        // A directory for each first two digits, so that none has every blob.
        let prefix: String = name.chars().take(2).collect();
        self.blobs.join(prefix).join(name)
    }

    /// Writes a blob so that its name never holds other bytes, whenever the machine stops. Only one transaction runs at a time, so the temporary file has one writer, and one that a crash left is written over.
    fn write_blob(&self, blob: Hash, bytes: &[u8]) -> io::Result<()> {
        let path = self.blob_path(blob);
        if let Some(shelf) = path.parent() {
            cascade_private_fs::create_private_dir_all(shelf)?;
        }
        let arriving = path.with_extension("arriving");
        cascade_private_fs::ensure_private_file(&arriving)?;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&arriving)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&arriving, &path)?;
        #[cfg(unix)]
        if let Some(shelf) = path.parent() {
            fs::File::open(shelf)?.sync_all()?;
        }
        Ok(())
    }

    /// The bytes of a blob, or `None` when its file is gone or no longer holds them.
    fn read_blob(&self, blob: Hash) -> io::Result<Option<Vec<u8>>> {
        match fs::read(self.blob_path(blob)) {
            Ok(bytes) if Hash::of(&bytes) == blob => Ok(Some(bytes)),
            Ok(_) => Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Writes a part and records that it is here.
    fn keep(
        &self,
        tx: &Transaction<'_>,
        (owner, content, part): (&str, Hash, u64),
        bytes: &[u8],
    ) -> anyhow::Result<()> {
        let blob = Hash::of(bytes);
        self.write_blob(blob, bytes)?;
        tx.execute(
            "INSERT OR REPLACE INTO parts (owner, content, part, blob) VALUES (?1, ?2, ?3, ?4)",
            params![owner, content.as_bytes(), stored(part)?, blob.as_bytes()],
        )?;
        Ok(())
    }

    /// A part that is here. One whose file is damaged is forgotten if the transaction is committed, so that the owner sees it missing and sends it again.
    fn part(
        &self,
        tx: &Transaction<'_>,
        owner: &str,
        content: Hash,
        part: u64,
    ) -> anyhow::Result<Option<Vec<u8>>> {
        let blob: Option<[u8; 32]> = tx
            .query_row(
                "SELECT blob FROM parts WHERE owner = ?1 AND content = ?2 AND part = ?3",
                params![owner, content.as_bytes(), stored(part)?],
                |row| row.get(0),
            )
            .optional()?;
        let Some(blob) = blob.map(Hash::from_bytes) else {
            return Ok(None);
        };
        let bytes = self.read_blob(blob)?;
        if bytes.is_none() {
            tracing::warn!(target: "cascade::peer_store", %content, part, "a stored part is damaged or gone");
            tx.execute(
                "DELETE FROM parts WHERE owner = ?1 AND content = ?2 AND part = ?3",
                params![owner, content.as_bytes(), stored(part)?],
            )?;
        }
        Ok(bytes)
    }

    fn root(
        &self,
        tx: &Transaction<'_>,
        owner: &str,
        content: Hash,
    ) -> anyhow::Result<Option<Root>> {
        self.part(tx, owner, content, 0)?
            .map(|bytes| Ok(Root::decode(&bytes)?))
            .transpose()
    }

    /// Offers `peer` up to `cap` bytes, replacing what it was offered before. A smaller cap than it uses removes nothing: it may add nothing until it is under it.
    ///
    /// # Errors
    ///
    /// [`StoreError`].
    pub fn offer(&self, peer: &str, cap: u64) -> Result<(), StoreError> {
        let peer = device(peer)?;
        self.ledger.write(|tx| {
            tx.execute(
                "INSERT OR REPLACE INTO offers (peer, cap) VALUES (?1, ?2)",
                params![peer, stored(cap)?],
            )?;
            Ok(())
        })?;
        Ok(())
    }

    /// Withdraws what `peer` was offered: it stores nothing more. What it stored stays until it or this machine's owner removes it. Returns `false` when it had no offer.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn withdraw(&self, peer: &str) -> Result<bool, StoreError> {
        let removed = self
            .ledger
            .existing(|tx| Ok(tx.execute("DELETE FROM offers WHERE peer = ?1", [peer])?))?;
        Ok(removed.is_some_and(|rows| rows > 0))
    }

    /// Every offer, by peer.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn offers(&self) -> Result<Vec<Offer>, StoreError> {
        let offers = self.ledger.existing(|tx| {
            let peers: Vec<(String, i64)> = tx
                .prepare("SELECT peer, cap FROM offers ORDER BY peer")?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()?;
            peers
                .into_iter()
                .map(|(peer, cap)| {
                    Ok(Offer {
                        cap: u64::try_from(cap)?,
                        used: used(tx, &peer)?,
                        peer,
                    })
                })
                .collect()
        })?;
        Ok(offers.unwrap_or_default())
    }

    /// How much of its cap `peer` uses.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn usage(&self, peer: &str) -> Result<Usage, StoreError> {
        let usage = self.ledger.existing(|tx| {
            Ok(Usage {
                cap: cap(tx, peer)?,
                used: used(tx, peer)?,
            })
        })?;
        Ok(usage.unwrap_or_default())
    }

    /// Whether `peer` has any business with this store: an offer, contents of its own, or something it may read.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn concerns(&self, peer: &str) -> Result<bool, StoreError> {
        let concerns = self.ledger.existing(|tx| {
            Ok(tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM offers WHERE peer = ?1)
                     OR EXISTS (SELECT 1 FROM contents WHERE owner = ?1)
                     OR EXISTS (SELECT 1 FROM readers WHERE reader IN (?1, ?2))",
                [peer, EVERY_PEER],
                |row| row.get(0),
            )?)
        })?;
        Ok(concerns.unwrap_or(false))
    }

    /// Sets aside the space for the content with this root, unless it is kept for `owner` already, and names the parts that are missing.
    fn admit(
        &self,
        tx: &Transaction<'_>,
        owner: &str,
        root: &Root,
        root_bytes: &[u8],
    ) -> anyhow::Result<Vec<u64>> {
        let content = Hash::of(root_bytes);
        if !is_kept(tx, owner, content)? {
            afford(tx, owner, root.charge())?;
            tx.execute(
                "INSERT INTO contents (owner, content, parts, charge) VALUES (?1, ?2, ?3, ?4)",
                params![
                    owner,
                    content.as_bytes(),
                    stored(root.parts())?,
                    stored(root.charge())?
                ],
            )?;
        }
        // It is not here when the content is new, and when its file was damaged.
        if self.part(tx, owner, content, 0)?.is_none() {
            self.keep(tx, (owner, content, 0), root_bytes)?;
        }
        missing(tx, owner, content, root.parts())
    }

    /// Begins or resumes storing the content with this root for `owner`, setting aside all the space it will take. Returns the numbers of parts that are missing, the first few thousand of them: the owner sends those and calls this again until none is.
    ///
    /// # Errors
    ///
    /// [`StoreError`]: the root cannot be read or says the content is open, the peer has no offer, or its cap is too small.
    pub fn begin(&self, owner: &str, root_bytes: &[u8]) -> Result<Vec<u64>, StoreError> {
        let owner = device(owner)?;
        let root = Root::decode(root_bytes)?;
        if !root.is_sealed() {
            return Err(StoreError::Open);
        }
        // Without a ledger nobody has an offer, and a peer that asks does not make one.
        self.ledger
            .existing(|tx| self.admit(tx, owner, &root, root_bytes))?
            .ok_or(StoreError::NoOffer)
    }

    /// Keeps one part of a content that was begun. The page that names a chunk has to be here before the chunk.
    ///
    /// # Errors
    ///
    /// [`StoreError`]: the content was not begun or its page is not here, the bytes are not that part, or the owner's offer was withdrawn or lowered below what it uses.
    pub fn put(
        &self,
        owner: &str,
        content: Hash,
        part: u64,
        bytes: &[u8],
    ) -> Result<(), StoreError> {
        let kept = self.ledger.existing(|tx| {
            // `false` commits, so that a root or page found damaged is missing the next time the owner asks.
            let Some(root) = self.root(tx, owner, content)? else {
                return Ok(false);
            };
            afford(tx, owner, 0)?;
            let (expected, length) = match root.part(part) {
                None => return Err(StoreError::WrongPart.into()),
                Some(Part::Root) => (Some(content), bytes.len()),
                Some(Part::Page { index, bytes }) => (root.page(index), bytes),
                Some(Part::Chunk {
                    page, slot, bytes, ..
                }) => {
                    let Some(page) = self.part(tx, owner, content, page)? else {
                        return Ok(false);
                    };
                    (name_in(&page, slot), bytes)
                }
            };
            // The length is what the owner is charged by, so a longer blob is refused although its page names it.
            if bytes.len() != length || expected != Some(Hash::of(bytes)) {
                return Err(StoreError::WrongPart.into());
            }
            self.keep(tx, (owner, content, part), bytes)?;
            Ok(true)
        })?;
        if kept == Some(true) {
            Ok(())
        } else {
            Err(StoreError::NotHeld)
        }
    }

    /// The owners whose copy of `content` `peer` may read. This machine is `None`.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn owners_open_to(
        &self,
        peer: &str,
        content: Hash,
    ) -> Result<Vec<Option<String>>, StoreError> {
        let owners = self.ledger.existing(|tx| {
            let mut statement = tx.prepare_cached(
                "SELECT owner FROM contents WHERE content = ?1 AND (owner = ?2 OR EXISTS (
                     SELECT 1 FROM readers
                     WHERE readers.owner = contents.owner AND readers.content = ?1
                       AND reader IN (?2, ?3)))",
            )?;
            let owners = statement
                .query_map(params![content.as_bytes(), peer, EVERY_PEER], |row| {
                    row.get::<_, String>(0)
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(owners
                .into_iter()
                .map(|owner| (owner != THIS_MACHINE).then_some(owner))
                .collect())
        })?;
        Ok(owners.unwrap_or_default())
    }

    /// One part of `owner`'s copy of `content`, this machine's own for `None`. Whether the caller may have it is for [`owners_open_to`](Self::owners_open_to) to say.
    ///
    /// # Errors
    ///
    /// [`StoreError::NotHeld`] when it is not here, or [`StoreError::Storage`].
    pub fn read(
        &self,
        owner: Option<&str>,
        content: Hash,
        part: u64,
    ) -> Result<Vec<u8>, StoreError> {
        self.ledger
            .existing(|tx| self.part(tx, owner.unwrap_or(THIS_MACHINE), content, part))?
            .flatten()
            .ok_or(StoreError::NotHeld)
    }

    /// Lets `reader` read `owner`'s copy of `content`. Returns `false` when it already could.
    ///
    /// # Errors
    ///
    /// [`StoreError`]: the owner has no such content here, or no room for another reader.
    pub fn share(&self, owner: &str, content: Hash, reader: &str) -> Result<bool, StoreError> {
        let reader = device(reader)?;
        self.ledger
            .existing(|tx| {
                if !is_kept(tx, owner, content)? {
                    return Err(StoreError::NotHeld.into());
                }
                let added = tx.execute(
                    "INSERT OR IGNORE INTO readers (owner, content, reader) VALUES (?1, ?2, ?3)",
                    params![owner, content.as_bytes(), reader],
                )?;
                if added > 0 {
                    // It is counted already, and an error takes it back.
                    afford(tx, owner, 0)?;
                }
                Ok(added > 0)
            })?
            .ok_or(StoreError::NotHeld)
    }

    /// Stops `reader` reading `owner`'s copy of `content`. It keeps what it read, and the key. Returns `false` when it could not read it.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn unshare(&self, owner: &str, content: Hash, reader: &str) -> Result<bool, StoreError> {
        let removed = self.ledger.existing(|tx| {
            Ok(tx.execute(
                "DELETE FROM readers WHERE owner = ?1 AND content = ?2 AND reader = ?3",
                params![owner, content.as_bytes(), reader],
            )?)
        })?;
        Ok(removed.is_some_and(|rows| rows > 0))
    }

    /// Removes `owner`'s copy of `content`, this machine's own for `None`, and the blobs that no other content has. Returns `false` when there was none.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn remove(&self, owner: Option<&str>, content: Hash) -> Result<bool, StoreError> {
        let owner = owner.unwrap_or(THIS_MACHINE);
        let removed = self.ledger.existing(|tx| {
            if !is_kept(tx, owner, content)? {
                return Ok(false);
            }
            let blobs = self.blobs_of(tx, owner, content)?;
            for table in ["parts", "readers", "contents"] {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE owner = ?1 AND content = ?2"),
                    params![owner, content.as_bytes()],
                )?;
            }
            let mut wanted = tx.prepare("SELECT EXISTS (SELECT 1 FROM parts WHERE blob = ?1)")?;
            for blob in blobs {
                if wanted.query_row([blob.as_bytes()], |row| row.get(0))? {
                    continue;
                }
                let path = self.blob_path(blob);
                or_absent(fs::remove_file(path.with_extension("arriving")))?;
                or_absent(fs::remove_file(path))?;
            }
            Ok(true)
        })?;
        Ok(removed.unwrap_or(false))
    }

    /// Every blob of a content: those recorded, and those its root and pages name, so that a file written just before a crash, whose part was not recorded, is found too.
    fn blobs_of(
        &self,
        tx: &Transaction<'_>,
        owner: &str,
        content: Hash,
    ) -> anyhow::Result<Vec<Hash>> {
        let recorded: Vec<[u8; 32]> = tx
            .prepare("SELECT DISTINCT blob FROM parts WHERE owner = ?1 AND content = ?2")?
            .query_map(params![owner, content.as_bytes()], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        let mut blobs: Vec<Hash> = recorded.into_iter().map(Hash::from_bytes).collect();
        blobs.push(content);
        if let Some(root) = self.root(tx, owner, content)? {
            for number in 1..root.parts() {
                let Some(Part::Page { index, .. }) = root.part(number) else {
                    break;
                };
                blobs.extend(root.page(index));
                if let Some(page) = self.part(tx, owner, content, number)? {
                    blobs.extend((0..).map_while(|slot| name_in(&page, slot)));
                }
            }
        }
        blobs.sort_unstable();
        blobs.dedup();
        Ok(blobs)
    }

    /// Every content here, by owner.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn contents(&self) -> Result<Vec<Contents>, StoreError> {
        let owners = self.ledger.existing(|tx| {
            let owners: Vec<String> = tx
                .prepare("SELECT DISTINCT owner FROM contents ORDER BY owner")?
                .query_map([], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            owners
                .into_iter()
                .map(|owner| {
                    Ok(Contents {
                        contents: contents_of(tx, &owner)?,
                        owner: (owner != THIS_MACHINE).then_some(owner),
                    })
                })
                .collect()
        })?;
        Ok(owners.unwrap_or_default())
    }

    /// The contents of the peer `owner`.
    ///
    /// # Errors
    ///
    /// [`StoreError::Storage`].
    pub fn contents_of(&self, owner: &str) -> Result<Vec<HeldContent>, StoreError> {
        Ok(self
            .ledger
            .existing(|tx| contents_of(tx, owner))?
            .unwrap_or_default())
    }

    /// Publishes the file at `path` as open content, which every peer this machine trusts may then read, and returns its name. The store keeps a copy, so the file may change or go.
    ///
    /// # Errors
    ///
    /// [`StoreError`].
    pub fn publish(&self, path: &Path) -> Result<Hash, StoreError> {
        let packed = Packed::open(path)?;
        let content = packed.name();
        let root_bytes = packed.root().encode();
        loop {
            let missing = self
                .ledger
                .write(|tx| self.admit(tx, THIS_MACHINE, packed.root(), &root_bytes))?;
            if missing.is_empty() {
                break;
            }
            for part in missing {
                let bytes = packed.part(part)?.ok_or(StoreError::WrongPart)?;
                self.put(THIS_MACHINE, content, part, &bytes)?;
            }
        }
        // Only now, so nobody reads half of it.
        self.ledger.write(|tx| {
            tx.execute(
                "INSERT OR IGNORE INTO readers (owner, content, reader) VALUES (?1, ?2, ?3)",
                params![THIS_MACHINE, content.as_bytes(), EVERY_PEER],
            )?;
            Ok(())
        })?;
        Ok(content)
    }
}
