#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::missing_panics_doc
)]
//! Machines that keep content for each other, each with its own store, joined by calls that say which peer is calling, as a transport that proved it would.

use async_trait::async_trait;
use cascade_peer_store::{
    Admission, ContentKey, Copies, FetchError, Hash, Holder, HolderError, Packed, Parts as _,
    PlaceError, Refusal, Root, Service, StoreError,
    content::{BLOB_BYTES, Part},
    fetch, place, withdraw,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tempfile::TempDir;

const OWNER: &str = "OWNER";
const FRIEND: &str = "FRIEND";
const STRANGER: &str = "STRANGER";
const PLENTY: u64 = 1 << 30;

/// A group whose removals a test makes.
#[derive(Debug, Default)]
struct Group(Mutex<HashSet<String>>);

impl Group {
    fn remove(&self, peer: &str) {
        self.0.lock().unwrap().insert(peer.to_owned());
    }

    fn admit(&self, peer: &str) {
        self.0.lock().unwrap().remove(peer);
    }
}

#[async_trait]
impl Admission for Group {
    async fn admits(&self, peer: &str) -> bool {
        !self.0.lock().unwrap().contains(peer)
    }

    async fn stands(&self, owner: &str) -> bool {
        self.admits(owner).await
    }
}

struct Machine {
    name: &'static str,
    dir: TempDir,
    service: Service,
    group: Arc<Group>,
}

impl Machine {
    fn new(name: &'static str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let group = Arc::new(Group::default());
        Self {
            name,
            service: Service::new(&dir.path().join("store"), group.clone()),
            dir,
            group,
        }
    }

    async fn offering(name: &'static str, cap: u64) -> Self {
        let machine = Self::new(name);
        machine.service.offer(OWNER.to_owned(), cap).await.unwrap();
        machine
    }

    /// This machine as `caller` reaches it.
    fn to(&self, caller: &'static str) -> Arc<Link> {
        Arc::new(Link {
            service: self.service.clone(),
            holder: self.name,
            caller,
            lies: AtomicBool::new(false),
            down: AtomicBool::new(false),
            fails_at: None,
        })
    }

    /// This machine as `caller` reaches it until it is sent part `part`.
    fn failing_at(&self, caller: &'static str, part: u64) -> Arc<Link> {
        let mut link = self.to(caller);
        Arc::get_mut(&mut link).unwrap().fails_at = Some(part);
        link
    }

    fn blobs(&self) -> Vec<PathBuf> {
        files(self.dir.path())
            .into_iter()
            .filter(|path| !path.to_string_lossy().contains("ledger"))
            .collect()
    }
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push(path);
        }
    }
    found
}

struct Link {
    service: Service,
    holder: &'static str,
    caller: &'static str,
    lies: AtomicBool,
    down: AtomicBool,
    /// Goes down when it is sent this part.
    fails_at: Option<u64>,
}

fn refused(refusal: Refusal) -> HolderError {
    match refusal {
        Refusal::Store(StoreError::NotHeld) => HolderError::NotHeld,
        other => HolderError::Refused(other.to_string()),
    }
}

impl Link {
    fn up(&self) -> Result<&Service, HolderError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(HolderError::Unreachable("it is switched off".to_owned()));
        }
        Ok(&self.service)
    }
}

#[async_trait]
impl Holder for Link {
    fn id(&self) -> &str {
        self.holder
    }

    async fn reach(&self) -> Result<(), HolderError> {
        self.up().map(drop)
    }

    async fn begin(&self, root: &[u8]) -> Result<Vec<u64>, HolderError> {
        self.up()?
            .begin(self.caller, root.to_vec())
            .await
            .map_err(refused)
    }

    async fn put(&self, content: Hash, part: u64, bytes: &[u8]) -> Result<(), HolderError> {
        if self.fails_at == Some(part) {
            self.down.store(true, Ordering::SeqCst);
        }
        self.up()?
            .put(self.caller, content, part, bytes.to_vec())
            .await
            .map_err(refused)
    }

    async fn read(&self, content: Hash, part: u64) -> Result<Vec<u8>, HolderError> {
        let mut bytes = self
            .up()?
            .read(self.caller, content, part)
            .await
            .map_err(refused)?;
        if self.lies.load(Ordering::SeqCst) {
            bytes[0] ^= 1;
        }
        Ok(bytes)
    }

    async fn share(&self, content: Hash, reader: &str) -> Result<(), HolderError> {
        self.up()?
            .share(self.caller, content, reader.to_owned())
            .await
            .map(drop)
            .map_err(refused)
    }

    async fn unshare(&self, content: Hash, reader: &str) -> Result<bool, HolderError> {
        self.up()?
            .unshare(self.caller, content, reader.to_owned())
            .await
            .map_err(refused)
    }

    async fn remove(&self, content: Hash) -> Result<bool, HolderError> {
        self.up()?
            .remove(self.caller, content)
            .await
            .map_err(refused)
    }
}

/// Bytes that hold a sentence nobody else writes, of more than one chunk.
fn secret() -> Vec<u8> {
    let line = b"the quick brown fox keeps this to itself\n";
    line.iter()
        .copied()
        .cycle()
        .take(BLOB_BYTES + 5000)
        .collect()
}

struct Source {
    file: tempfile::NamedTempFile,
    bytes: Vec<u8>,
    key: ContentKey,
    packed: Packed,
}

impl Source {
    fn of(bytes: Vec<u8>) -> Self {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), &bytes).unwrap();
        let key = ContentKey::generate().unwrap();
        let packed = Packed::sealed(file.path(), &key).unwrap();
        Self {
            file,
            bytes,
            key,
            packed,
        }
    }

    fn name(&self) -> Hash {
        self.packed.name()
    }
}

async fn read(
    content: Hash,
    key: Option<&ContentKey>,
    holders: &[Arc<Link>],
) -> Result<Vec<u8>, FetchError> {
    let copies = Copies::open(content, links(holders)).await?;
    let mut out = Vec::new();
    fetch(&copies, key, &mut out).await?;
    Ok(out)
}

fn links(holders: &[Arc<Link>]) -> Vec<Arc<dyn Holder>> {
    let mut links = Vec::with_capacity(holders.len());
    for link in holders {
        let holder: Arc<dyn Holder> = link.clone();
        links.push(holder);
    }
    links
}

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|bytes| bytes == needle)
}

#[tokio::test]
async fn a_storing_peer_has_the_ciphertext_and_neither_the_content_nor_its_key() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let source = Source::of(secret());
    let link = holder.to(OWNER);
    let placed = place(&source.packed, &links(std::slice::from_ref(&link)), 1)
        .await
        .unwrap();
    assert_eq!(placed.on, ["HOLDER"]);

    let mut ciphertext = 0;
    for path in files(holder.dir.path()) {
        let bytes = std::fs::read(&path).unwrap();
        ciphertext += bytes.len();
        assert!(!holds(&bytes, &source.bytes[..32]), "{path:?} has content");
        assert!(!holds(&bytes, source.key.reveal()), "{path:?} has the key");
    }
    assert!(ciphertext > source.bytes.len(), "the content is there");
    assert_eq!(
        read(
            source.name(),
            Some(&source.key),
            std::slice::from_ref(&link)
        )
        .await
        .unwrap(),
        source.bytes
    );
    // What the holder has does not open without the key, or with another.
    assert!(matches!(
        read(source.name(), None, std::slice::from_ref(&link)).await,
        Err(FetchError::NeedsKey)
    ));
    assert!(matches!(
        read(
            source.name(),
            Some(&ContentKey::generate().unwrap()),
            &[link]
        )
        .await,
        Err(FetchError::WrongKey(_))
    ));
}

#[tokio::test]
async fn nothing_that_is_not_sealed_is_stored_with_a_peer() {
    let publisher = Machine::new("PUBLISHER");
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let source = Source::of(b"open".to_vec());
    let content = publisher
        .service
        .publish(source.file.path().to_owned())
        .await
        .unwrap();
    let open = Copies::open(content, links(&[publisher.to(OWNER)]))
        .await
        .unwrap();
    assert_eq!(
        place(&open, &links(&[holder.to(OWNER)]), 1).await,
        Err(PlaceError::Open)
    );
    // Nor by an owner that does not check.
    assert!(matches!(
        holder.service.begin(OWNER, open.root().encode()).await,
        Err(Refusal::Store(StoreError::Open))
    ));
    assert_eq!(holder.blobs(), Vec::<PathBuf>::new());
}

#[tokio::test]
async fn a_machine_that_offers_nothing_stores_nothing_and_creates_nothing() {
    let holder = Machine::new("HOLDER");
    let source = Source::of(secret());
    let placed = place(&source.packed, &links(&[holder.to(OWNER)]), 1)
        .await
        .unwrap();
    assert_eq!(placed.on, Vec::<String>::new());
    assert_eq!(placed.faults.len(), 1);
    assert!(!holder.service.is_open_to(OWNER).await.unwrap());
    assert!(matches!(
        holder.service.read(OWNER, source.name(), 0).await,
        Err(Refusal::Store(StoreError::NotHeld))
    ));
    assert_eq!(files(holder.dir.path()), Vec::<PathBuf>::new());

    // An offer to one peer is none to another.
    holder
        .service
        .offer(OWNER.to_owned(), PLENTY)
        .await
        .unwrap();
    assert!(holder.service.is_open_to(OWNER).await.unwrap());
    assert!(!holder.service.is_open_to(STRANGER).await.unwrap());
    assert!(matches!(
        holder
            .service
            .begin(STRANGER, source.packed.root().encode())
            .await,
        Err(Refusal::Store(StoreError::NoOffer))
    ));
}

#[tokio::test]
async fn published_content_is_read_from_any_peer_and_a_wrong_hash_is_rejected() {
    let (first, second) = (Machine::new("FIRST"), Machine::new("SECOND"));
    let bytes = secret();
    let source = Source::of(bytes.clone());
    let mut names = Vec::new();
    for machine in [&first, &second] {
        let path = source.file.path().to_owned();
        names.push(machine.service.publish(path).await.unwrap());
    }
    // The name is that of the content, so it is one wherever it is published.
    assert_eq!(names[0], names[1]);
    let content = names[0];
    let (liar, honest) = (first.to(STRANGER), second.to(STRANGER));
    liar.lies.store(true, Ordering::SeqCst);

    let refused = read(content, None, std::slice::from_ref(&liar)).await;
    let Err(FetchError::Unavailable(faults)) = refused else {
        panic!("{refused:?}");
    };
    assert!(faults[0].reason.contains("do not have the hash"));
    // Another peer has the right bytes, and the liar is asked once.
    let copies = Copies::open(content, links(&[liar.clone(), honest]))
        .await
        .unwrap();
    let mut out = Vec::new();
    fetch(&copies, None, &mut out).await.unwrap();
    assert_eq!(out, bytes);
    assert_eq!(copies.faults().len(), 1);

    // A name nobody published is nowhere, and a peer that turns to lying halfway writes nothing wrong.
    assert!(matches!(
        read(Hash::of(b"another"), None, &[second.to(STRANGER)]).await,
        Err(FetchError::Unavailable(_))
    ));
    liar.lies.store(false, Ordering::SeqCst);
    let copies = Copies::open(content, links(std::slice::from_ref(&liar)))
        .await
        .unwrap();
    liar.lies.store(true, Ordering::SeqCst);
    let mut out = Vec::new();
    assert!(fetch(&copies, None, &mut out).await.is_err());
    assert_eq!(out, b"");

    assert!(first.service.unpublish(content).await.unwrap());
    assert_eq!(first.blobs(), Vec::<PathBuf>::new());
}

#[tokio::test]
async fn a_holder_rejects_bytes_that_are_not_the_part() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let source = Source::of(secret());
    let (root, name) = (source.packed.root().clone(), source.name());
    let service = &holder.service;
    // Nothing is taken for a content that was not begun.
    let page = source.packed.part(1).await.unwrap();
    assert!(matches!(
        service.put(OWNER, name, 1, page.clone()).await,
        Err(Refusal::Store(StoreError::NotHeld))
    ));
    assert_eq!(
        service.begin(OWNER, root.encode()).await.unwrap(),
        [1, 2, 3]
    );
    let chunk = source.packed.part(2).await.unwrap();
    // The page that names the chunk is not here yet.
    assert!(matches!(
        service.put(OWNER, name, 2, chunk.clone()).await,
        Err(Refusal::Store(StoreError::NotHeld))
    ));
    service.put(OWNER, name, 1, page).await.unwrap();
    let mut altered = chunk.clone();
    altered[7] ^= 1;
    let mut longer = chunk.clone();
    longer.push(0);
    for (part, bytes) in [
        (2, altered),
        (2, longer),
        (2, chunk[1..].to_vec()),
        (2, vec![]),
        (3, chunk.clone()),
        (4, chunk.clone()),
        (0, chunk.clone()),
        (u64::MAX, chunk.clone()),
    ] {
        assert!(
            matches!(
                service.put(OWNER, name, part, bytes).await,
                Err(Refusal::Store(StoreError::WrongPart))
            ),
            "part {part}"
        );
    }
    service.put(OWNER, name, 2, chunk).await.unwrap();
    assert_eq!(service.begin(OWNER, root.encode()).await.unwrap(), [3]);
    // What is incomplete is not a copy.
    let (_, held) = service.held(OWNER).await.unwrap();
    assert!(!held[0].complete);
}

/// The length of a chunk follows from the root, so an owner cannot be charged for less than its page then names.
#[tokio::test]
async fn a_root_that_understates_its_chunks_gets_no_more_than_it_was_charged_for() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let chunk = vec![9; BLOB_BYTES];
    let page = Hash::of(&chunk).as_bytes().to_vec();
    let root = Root::new(Some([1; 32]), 16, vec![Hash::of(&page)]).unwrap();
    let name = Hash::of(&root.encode());
    holder.service.begin(OWNER, root.encode()).await.unwrap();
    holder.service.put(OWNER, name, 1, page).await.unwrap();
    assert!(matches!(
        holder.service.put(OWNER, name, 2, chunk).await,
        Err(Refusal::Store(StoreError::WrongPart))
    ));
}

/// Content whose chunks one page cannot name, of which only the last chunk is stored: it is over 8 GiB.
#[tokio::test]
async fn a_chunk_that_the_second_page_names_is_stored_and_read() {
    let per_page = BLOB_BYTES / 32;
    let holder = Machine::offering("HOLDER", 1 << 40).await;
    let last = b"the last chunk of a very long content".to_vec();
    let pages = [
        Hash::of(b"absent").as_bytes().repeat(per_page),
        Hash::of(&last).as_bytes().to_vec(),
    ];
    let length = (BLOB_BYTES * per_page + last.len()) as u64;
    let names = pages.iter().map(|page| Hash::of(page)).collect();
    let root = Root::new(Some([1; 32]), length, names).unwrap();
    let name = Hash::of(&root.encode());
    let service = &holder.service;
    // The parts are asked for some at a time, and the pages are the first of them.
    let missing = service.begin(OWNER, root.encode()).await.unwrap();
    assert!(missing.len() < per_page && missing.starts_with(&[1, 2, 3]));
    let link = holder.to(OWNER);
    for (part, page) in (1..).zip(&pages) {
        link.put(name, part, page).await.unwrap();
    }
    let part = root.parts() - 1;
    link.put(name, part, &last).await.unwrap();
    let copies = Copies::open(name, links(std::slice::from_ref(&link)))
        .await
        .unwrap();
    assert_eq!(copies.part(part).await.unwrap(), last);
    assert_eq!(copies.part(part - 1).await, Err(HolderError::NotHeld));
    let (usage, _) = service.held(OWNER).await.unwrap();
    assert!(usage.used > length, "all of it is set aside");
}

#[tokio::test]
async fn a_cap_holds_against_one_content_many_and_several_at_once() {
    let source = Source::of(secret());
    let charge = source.packed.root().charge();
    let short = Machine::offering("SHORT", charge - 1).await;
    let placed = place(&source.packed, &links(&[short.to(OWNER)]), 1)
        .await
        .unwrap();
    assert!(placed.faults[0].reason.contains("offered are used"));
    // It was refused before a byte of it was stored.
    assert_eq!(short.blobs(), Vec::<PathBuf>::new());

    let exact = Machine::offering("EXACT", charge).await;
    let placed = place(&source.packed, &links(&[exact.to(OWNER)]), 1)
        .await
        .unwrap();
    assert_eq!(placed.on, ["EXACT"]);
    let on_disk: u64 = exact
        .blobs()
        .iter()
        .map(|path| path.metadata().unwrap().len().div_ceil(4096) * 4096)
        .sum();
    assert_eq!(on_disk, charge, "the charge is what the disk gave");
    // Not one more, and no reader either.
    let another = Source::of(vec![]);
    assert!(matches!(
        exact
            .service
            .begin(OWNER, another.packed.root().encode())
            .await,
        Err(Refusal::Store(StoreError::OverCap { .. }))
    ));
    assert!(matches!(
        exact
            .service
            .share(OWNER, source.name(), FRIEND.to_owned())
            .await,
        Err(Refusal::Store(StoreError::OverCap { .. }))
    ));
    let (usage, held) = exact.service.held(OWNER).await.unwrap();
    assert_eq!((usage.used, held[0].readers.len()), (charge, 0));

    // Several that begin at once share one cap, and space is set aside before anything is sent.
    let sources: Vec<Source> = (0..8).map(|_| Source::of(vec![1; 100])).collect();
    let each = sources[0].packed.root().charge();
    let crowded = Machine::offering("CROWDED", each * 3).await;
    let mut begun = tokio::task::JoinSet::new();
    for source in &sources {
        let (service, root) = (crowded.service.clone(), source.packed.root().encode());
        begun.spawn(async move { service.begin(OWNER, root).await.is_ok() });
    }
    let admitted = begun.join_all().await.into_iter().filter(|ok| *ok).count();
    assert_eq!(admitted, 3);

    // Removing one makes room for one.
    let (_, held) = crowded.service.held(OWNER).await.unwrap();
    assert!(
        crowded
            .service
            .remove(OWNER, held[0].content)
            .await
            .unwrap()
    );
    let more = Source::of(vec![2; 100]);
    crowded
        .service
        .begin(OWNER, more.packed.root().encode())
        .await
        .unwrap();
}

#[tokio::test]
async fn an_offer_lowered_or_withdrawn_stops_what_is_arriving_and_removes_nothing() {
    let source = Source::of(secret());
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let kept = Source::of(b"kept".to_vec());
    place(&kept.packed, &links(&[holder.to(OWNER)]), 1)
        .await
        .unwrap();
    let service = &holder.service;
    service
        .begin(OWNER, source.packed.root().encode())
        .await
        .unwrap();
    let page = source.packed.part(1).await.unwrap();
    service.offer(OWNER.to_owned(), 4096).await.unwrap();
    assert!(matches!(
        service.put(OWNER, source.name(), 1, page.clone()).await,
        Err(Refusal::Store(StoreError::OverCap { .. }))
    ));
    assert!(service.withdraw(OWNER.to_owned()).await.unwrap());
    assert!(matches!(
        service.put(OWNER, source.name(), 1, page).await,
        Err(Refusal::Store(StoreError::NoOffer))
    ));
    assert_eq!(
        read(kept.name(), Some(&kept.key), &[holder.to(OWNER)])
            .await
            .unwrap(),
        kept.bytes
    );
}

#[tokio::test]
async fn content_survives_a_holder_and_the_lost_copy_is_made_again_without_the_owners_file() {
    let machines = [
        Machine::offering("FIRST", PLENTY).await,
        Machine::offering("SECOND", PLENTY).await,
        Machine::offering("THIRD", PLENTY).await,
    ];
    let [first, second, third] = [0, 1, 2].map(|n: usize| machines[n].to(OWNER));
    let all = [first.clone(), second.clone(), third.clone()];
    let source = Source::of(secret());
    let placed = place(&source.packed, &links(&all), 2).await.unwrap();
    assert_eq!(placed.on, ["FIRST", "SECOND"], "as many as were asked for");
    assert_eq!(machines[2].blobs(), Vec::<PathBuf>::new());

    let (name, key, bytes) = (source.name(), source.key.clone(), source.bytes.clone());
    drop(source);
    first.down.store(true, Ordering::SeqCst);
    assert_eq!(read(name, Some(&key), &all).await.unwrap(), bytes);

    let left = Copies::open(name, links(&all)).await.unwrap();
    let placed = place(&left, &links(&all), 2).await.unwrap();
    assert_eq!(placed.on, ["SECOND", "THIRD"]);
    second.down.store(true, Ordering::SeqCst);
    assert_eq!(
        read(name, Some(&key), std::slice::from_ref(&third))
            .await
            .unwrap(),
        bytes
    );
    // Too few holders is told, not hidden.
    let left = Copies::open(name, links(&all)).await.unwrap();
    let placed = place(&left, &links(&all), 2).await.unwrap();
    assert_eq!(placed.on, ["THIRD"]);
    assert_eq!(placed.faults.len(), 2);
}

#[tokio::test]
async fn a_placement_names_the_holders_that_may_have_a_part_and_not_those_that_refused() {
    let source = Source::of(secret());
    let (broken, closed) = (
        Machine::offering("BROKEN", PLENTY).await,
        Machine::new("CLOSED"),
    );
    let (whole, never) = (
        Machine::offering("WHOLE", PLENTY).await,
        Machine::offering("NEVER", PLENTY).await,
    );
    let failing = broken.failing_at(OWNER, 3);
    let all = [
        failing.clone(),
        closed.to(OWNER),
        whole.to(OWNER),
        never.to(OWNER),
    ];
    let placed = place(&source.packed, &links(&all), 1).await.unwrap();
    assert_eq!(placed.on, ["WHOLE"]);
    assert_eq!(placed.partly, ["BROKEN"]);
    // It goes on holding the space, so the owner has to know that it is there.
    let used = async || broken.service.held(OWNER).await.unwrap().0.used;
    assert_eq!(used().await, source.packed.root().charge());
    let to = links(std::slice::from_ref(&failing));
    let left = withdraw(source.name(), &to).await;
    assert_eq!(left[0].holder, "BROKEN");
    failing.down.store(false, Ordering::SeqCst);
    assert_eq!(withdraw(source.name(), &to).await, []);
    assert_eq!(used().await, 0);
    assert_eq!(broken.blobs(), Vec::<PathBuf>::new());
}

#[tokio::test]
async fn one_holder_named_twice_is_one_copy() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let source = Source::of(b"once".to_vec());
    let twice = [holder.to(OWNER), holder.to(OWNER)];
    let placed = place(&source.packed, &links(&twice), 2).await.unwrap();
    assert_eq!(placed.on, ["HOLDER"]);
}

#[tokio::test]
async fn a_damaged_part_is_not_served_and_is_sent_again() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let source = Source::of(secret());
    let link = holder.to(OWNER);
    let to = links(std::slice::from_ref(&link));
    place(&source.packed, &to, 1).await.unwrap();
    let parts = source.packed.root().parts();
    for path in holder.blobs() {
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[0] ^= 1;
        std::fs::write(&path, bytes).unwrap();
        // The owner finds out by reading, and what it reads is right or nothing.
        for part in 0..parts {
            if let Ok(bytes) = link.read(source.name(), part).await {
                assert_eq!(bytes, source.packed.part(part).await.unwrap());
            }
        }
        let placed = place(&source.packed, &to, 1).await.unwrap();
        assert_eq!(placed.on, ["HOLDER"], "{path:?}");
        assert_eq!(
            read(
                source.name(),
                Some(&source.key),
                std::slice::from_ref(&link)
            )
            .await
            .unwrap(),
            source.bytes
        );
    }
}

#[tokio::test]
async fn a_share_is_of_one_name_and_needs_the_key_too() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let (shared, private) = (Source::of(secret()), Source::of(b"private".to_vec()));
    let owner = holder.to(OWNER);
    for source in [&shared, &private] {
        place(&source.packed, &links(std::slice::from_ref(&owner)), 1)
            .await
            .unwrap();
    }
    let friend = holder.to(FRIEND);
    let unknown = friend.read(Hash::of(b"no such content"), 0).await;
    // What is here for someone else looks like what is not here.
    assert_eq!(friend.read(shared.name(), 0).await, unknown);
    // Nobody but the owner shares, and a reader does not pass it on.
    for caller in [FRIEND, STRANGER] {
        assert_eq!(
            holder.to(caller).share(shared.name(), caller).await,
            Err(HolderError::NotHeld)
        );
    }

    owner.share(shared.name(), FRIEND).await.unwrap();
    assert_eq!(
        read(
            shared.name(),
            Some(&shared.key),
            std::slice::from_ref(&friend)
        )
        .await
        .unwrap(),
        shared.bytes
    );
    assert!(matches!(
        read(shared.name(), None, std::slice::from_ref(&friend)).await,
        Err(FetchError::NeedsKey)
    ));
    assert_eq!(friend.read(private.name(), 0).await, unknown);
    assert_eq!(holder.to(STRANGER).read(shared.name(), 0).await, unknown);
    assert_eq!(
        friend.share(shared.name(), STRANGER).await,
        Err(HolderError::NotHeld)
    );
    assert_eq!(friend.remove(shared.name()).await, Ok(false));

    assert!(owner.unshare(shared.name(), FRIEND).await.unwrap());
    assert_eq!(friend.read(shared.name(), 0).await, unknown);
    // A reader that would be every peer, or this machine, is no device.
    for reader in ["", "*", "A B", &"A".repeat(1000)] {
        assert!(matches!(
            owner.share(shared.name(), reader).await,
            Err(HolderError::Refused(_))
        ));
    }
}

#[tokio::test]
async fn two_owners_of_one_ciphertext_each_have_their_own() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    holder
        .service
        .offer(FRIEND.to_owned(), PLENTY)
        .await
        .unwrap();
    let source = Source::of(secret());
    let (owner, friend) = (holder.to(OWNER), holder.to(FRIEND));
    place(&source.packed, &links(std::slice::from_ref(&owner)), 1)
        .await
        .unwrap();
    // The second is asked for every part, so it does not learn that they are here.
    let missing = friend.begin(&source.packed.root().encode()).await.unwrap();
    assert_eq!(missing.len() as u64, source.packed.root().parts() - 1);
    place(&source.packed, &links(std::slice::from_ref(&friend)), 1)
        .await
        .unwrap();
    for caller in [OWNER, FRIEND] {
        let (usage, _) = holder.service.held(caller).await.unwrap();
        assert_eq!(usage.used, source.packed.root().charge());
    }
    assert!(owner.remove(source.name()).await.unwrap());
    assert_eq!(
        read(
            source.name(),
            Some(&source.key),
            std::slice::from_ref(&friend)
        )
        .await
        .unwrap(),
        source.bytes
    );
    assert_eq!(
        owner.read(source.name(), 0).await,
        Err(HolderError::NotHeld)
    );
    assert!(friend.remove(source.name()).await.unwrap());
    assert_eq!(holder.blobs(), Vec::<PathBuf>::new());
}

#[tokio::test]
async fn what_a_removed_member_stored_is_frozen_until_it_is_admitted_again() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    let source = Source::of(secret());
    let (owner, friend) = (holder.to(OWNER), holder.to(FRIEND));
    place(&source.packed, &links(std::slice::from_ref(&owner)), 1)
        .await
        .unwrap();
    owner.share(source.name(), FRIEND).await.unwrap();
    let everything = || {
        let mut files: Vec<_> = holder
            .blobs()
            .into_iter()
            .map(|path| (std::fs::read(&path).unwrap(), path))
            .collect();
        files.sort();
        files
    };
    let before = everything();

    holder.group.remove(OWNER);
    let name = source.name();
    let refused = |result: Result<(), Refusal>| {
        assert!(matches!(result, Err(Refusal::NotAdmitted)), "{result:?}");
    };
    let service = &holder.service;
    refused(service.read(OWNER, name, 0).await.map(drop));
    refused(
        service
            .begin(OWNER, Source::of(vec![1]).packed.root().encode())
            .await
            .map(drop),
    );
    refused(service.put(OWNER, name, 1, vec![]).await);
    refused(
        service
            .share(OWNER, name, STRANGER.to_owned())
            .await
            .map(drop),
    );
    refused(
        service
            .unshare(OWNER, name, FRIEND.to_owned())
            .await
            .map(drop),
    );
    refused(service.remove(OWNER, name).await.map(drop));
    refused(service.held(OWNER).await.map(drop));
    assert!(!service.is_open_to(OWNER).await.unwrap());
    // Those it shared with read no more either, and are told what they would be of anything that is not here.
    assert_eq!(friend.read(name, 0).await, Err(HolderError::NotHeld));
    // This machine's owner is told, and does not remove it by mistake.
    let status = service.status().await.unwrap();
    assert!(status.contents[0].1);
    assert!(matches!(
        service.evict(OWNER.to_owned(), name, false).await,
        Err(Refusal::Frozen)
    ));
    assert_eq!(everything(), before, "every byte is still there");

    holder.group.admit(OWNER);
    for link in [&owner, &friend] {
        assert_eq!(
            read(name, Some(&source.key), std::slice::from_ref(link))
                .await
                .unwrap(),
            source.bytes
        );
    }
    holder.group.remove(OWNER);
    assert!(service.evict(OWNER.to_owned(), name, true).await.unwrap());
    assert_eq!(holder.blobs(), Vec::<PathBuf>::new());
}

#[tokio::test]
async fn a_removed_member_reads_nothing_that_is_published_either() {
    let publisher = Machine::new("PUBLISHER");
    let source = Source::of(b"weights".to_vec());
    let content = publisher
        .service
        .publish(source.file.path().to_owned())
        .await
        .unwrap();
    assert!(publisher.service.read(FRIEND, content, 0).await.is_ok());
    publisher.group.remove(FRIEND);
    assert!(matches!(
        publisher.service.read(FRIEND, content, 0).await,
        Err(Refusal::NotAdmitted)
    ));
}

/// A holder that says it lacks whatever it was sent.
struct Forgetful;

#[async_trait]
impl Holder for Forgetful {
    fn id(&self) -> &'static str {
        "FORGETFUL"
    }
    async fn reach(&self) -> Result<(), HolderError> {
        Ok(())
    }
    async fn begin(&self, _: &[u8]) -> Result<Vec<u64>, HolderError> {
        Ok(vec![1])
    }
    async fn put(&self, _: Hash, _: u64, _: &[u8]) -> Result<(), HolderError> {
        Ok(())
    }
    async fn read(&self, _: Hash, _: u64) -> Result<Vec<u8>, HolderError> {
        Err(HolderError::NotHeld)
    }
    async fn share(&self, _: Hash, _: &str) -> Result<(), HolderError> {
        Ok(())
    }
    async fn unshare(&self, _: Hash, _: &str) -> Result<bool, HolderError> {
        Ok(false)
    }
    async fn remove(&self, _: Hash) -> Result<bool, HolderError> {
        Ok(false)
    }
}

#[tokio::test]
async fn a_holder_that_goes_on_asking_is_given_up_on() {
    let source = Source::of(b"short".to_vec());
    let holders: Vec<Arc<dyn Holder>> = vec![Arc::new(Forgetful)];
    let placed = place(&source.packed, &holders, 1).await.unwrap();
    assert_eq!(placed.on, Vec::<String>::new());
    assert!(placed.faults[0].reason.contains("asks for parts"));
}

/// The parts of a stored content are what its root says, whatever its length.
#[tokio::test]
async fn content_of_every_length_near_a_chunk_comes_back() {
    let holder = Machine::offering("HOLDER", PLENTY).await;
    for length in [
        0,
        1,
        BLOB_BYTES - 16,
        BLOB_BYTES - 15,
        BLOB_BYTES,
        2 * BLOB_BYTES,
    ] {
        let source = Source::of(vec![3; length]);
        let link = holder.to(OWNER);
        place(&source.packed, &links(std::slice::from_ref(&link)), 1)
            .await
            .unwrap();
        assert_eq!(
            read(source.name(), Some(&source.key), &[link])
                .await
                .unwrap(),
            source.bytes,
            "{length} bytes"
        );
        assert!(matches!(
            source.packed.root().part(1),
            Some(Part::Page { .. })
        ));
    }
}
