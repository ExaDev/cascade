//! The `1 + m` journal of small writes, and its compaction into full `(k, m)` stripes.
//!
//! A write shorter than [`RS_STRIPE_THRESHOLD`] lands as an [`Entry`]: a whole copy on the host that writes and on [`PARITY`] others. [`WalStore::compact`] later codes the entries that are old, or that fill a stripe, into `k + m` shards on as many hosts, and the copies go. Both forms survive the loss of any `m` hosts, and that of any one fault domain that the hosts name, as far as there are hosts in others.
//!
//! A stripe is written in this order: the shards on all `k + m` hosts, its [`Index`] on `m` other hosts, and last the index on the host that writes the stripe, its *writer*. An index at the writer thus says that the whole stripe is durable, and nothing else lets a copy go. Whatever step fails, the copies are still there and the next pass begins again, as another stripe. What the failed one left is deleted, also after a crash: the writer notes a stripe in `unfinished/` before it sends the first shard.
//!
//! The files are in `wal/` below the directory of the store: `journal/`, `shards/`, `index/` and `unfinished/`. They are apart from `chunks/`, whose content anything can refer to.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::io::ErrorKind;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use fabric_schema::clock::BootTime;
use fabric_schema::identity::HostId;
use fabric_schema::lease::Digest32;
use fabric_traits::{FabricError, FabricResult};
use minicbor::bytes::ByteVec;
use minicbor::{Decode, Encode};
use tokio::sync::Mutex as AsyncMutex;

use crate::distributed::{encode_cauchy_rs, reconstruct_cauchy_rs};
use crate::durability::sync_dir_durable;
use crate::{encode_hex, write_file_durable};

/// A write of at least this many bytes becomes a stripe at once, if there are hosts for one.
pub const RS_STRIPE_THRESHOLD: usize = 256 * 1024;

/// The most bytes of data in one stripe, and in one entry. More of them in the journal are a reason to compact, whatever their age.
pub const STRIPE_BYTES: usize = 1024 * 1024;

/// `m`: how many hosts can be lost, for an entry as for a stripe.
pub const PARITY: usize = 2;

/// The largest `k`. `(8, 2)` stores 1.25 bytes for each byte of data.
pub const MAX_DATA_SHARDS: usize = 8;

mod placement;
mod repair;

pub use placement::FaultDomains;
use placement::{Candidates, Plan, TooFewDomains};
pub use repair::{Look, Repair};

const JOURNAL: &str = "journal";
const SHARDS: &str = "shards";
const INDEX: &str = "index";
const UNFINISHED: &str = "unfinished";
const EXTENSION: &str = "cbor";

/// When [`WalStore::compact`] acts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalPolicy {
    /// The age from which an entry is compacted even if there is less than a stripe of them.
    pub compact_after_ms: u64,
    /// The age from which a holder compacts an entry whose writer, and every holder before it, cannot be reached.
    pub take_over_after_ms: u64,
    /// How long [`WalStore::repair`] waits for a host that does not answer while a stripe has more than one good shard above `k`.
    pub repair_after_ms: u64,
}

/// Records that one host wrote, as each holder keeps them.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct Entry {
    #[n(0)]
    origin: HostId,
    /// The origin, and then the others up to the one that has this copy, in the order in which they got theirs. The copy of the origin names them all.
    #[n(1)]
    holders: Vec<HostId>,
    #[n(2)]
    records: Vec<ByteVec>,
}

impl Entry {
    /// The same for the same records of the same host, whoever holds them.
    fn id(&self) -> FabricResult<Digest32> {
        Ok(hash(&encode(&(&self.origin, &self.records))?))
    }

    fn len(&self) -> usize {
        self.records.iter().map(|record| record.len()).sum()
    }
}

/// Where the shards of a stripe are.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct Placement {
    #[n(0)]
    k: u32,
    #[n(1)]
    m: u32,
    /// Bytes of data in the stripe.
    #[n(2)]
    len: u32,
    /// The host of each shard. The first `m + 1` have the index.
    #[n(3)]
    hosts: Vec<HostId>,
    #[n(4)]
    shard_digests: Vec<Digest32>,
    /// When the writer began, in nanoseconds since 1970. It sets this stripe apart from every other one of the same data, so that a late request about one cannot harm another.
    #[n(5)]
    begun: u64,
    /// The host that wrote the stripe. The stripe is durable once this one has the index.
    #[n(6)]
    writer: HostId,
}

/// One shard as its host keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct Shard {
    /// The only host that can take the stripe back.
    #[n(0)]
    writer: HostId,
    #[cbor(n(1), with = "minicbor::bytes")]
    data: Vec<u8>,
    /// Of `data`.
    #[n(2)]
    digest: Digest32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
struct Record {
    #[n(0)]
    digest: Digest32,
    #[n(1)]
    len: u32,
}

/// What a stripe contains.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct Index {
    #[n(0)]
    placement: Placement,
    /// In the order in which they are in the stripe, without a gap.
    #[n(1)]
    records: Vec<Record>,
    /// The entries that the stripe stands for.
    #[n(2)]
    entries: Vec<Digest32>,
    /// The stripes that this one was written in place of, with those that they had replaced.
    #[n(3)]
    replaces: Vec<Digest32>,
}

impl Index {
    /// Known before the hosts of the shards are, so it says nothing about them.
    fn id(&self) -> FabricResult<Digest32> {
        let of = &self.placement;
        Ok(hash(&encode(&(of.writer, of.begun, &of.shard_digests))?))
    }

    /// Fails unless the parts of the index fit each other, so that what reads a stripe can rely on it.
    fn check(&self) -> FabricResult<()> {
        let of = &self.placement;
        let (k, m, len) = (to_usize(of.k)?, to_usize(of.m)?, to_usize(of.len)?);
        let hosts: BTreeSet<_> = of.hosts.iter().collect();
        let recorded = self.records.iter().map(|record| u64::from(record.len));
        if k == 0
            || k > MAX_DATA_SHARDS
            || m != PARITY
            || len == 0
            || len > STRIPE_BYTES
            || hosts.len() != k.saturating_add(m)
            || of.hosts.len() != hosts.len()
            || of.shard_digests.len() != hosts.len()
            || recorded.sum::<u64>() != u64::from(of.len)
        {
            return Err(FabricError::InvalidState(
                "the index of a stripe contradicts itself".into(),
            ));
        }
        Ok(())
    }

    fn shard_len(&self) -> FabricResult<usize> {
        Ok(to_usize(self.placement.len)?.div_ceil(to_usize(self.placement.k)?))
    }

    /// Where the record `digest` is in the data of the stripe.
    fn range_of(&self, digest: Digest32) -> FabricResult<Option<Range<usize>>> {
        let mut start = 0_usize;
        for record in &self.records {
            let end = start.saturating_add(to_usize(record.len)?);
            if record.digest == digest {
                return Ok(Some(start..end));
            }
            start = end;
        }
        Ok(None)
    }
}

/// A request to another [`WalStore`].
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
pub enum WalRequest {
    /// Keep a copy of an entry of the sender. Answered with [`WalAnswer::Done`].
    #[n(0)]
    Land(#[n(0)] Entry),
    /// Keep the shard of a stripe. One that is here whole does not change. Answered with [`WalAnswer::Done`].
    #[n(1)]
    PutShard {
        #[n(0)]
        stripe: Digest32,
        #[n(1)]
        digest: Digest32,
        #[cbor(n(2), with = "minicbor::bytes")]
        data: Vec<u8>,
        /// The host that wrote the stripe. The sender is another one if it repairs the stripe.
        #[n(3)]
        writer: HostId,
    },
    /// Keep the index of a stripe of the sender. Answered with [`WalAnswer::Done`].
    #[n(2)]
    PutIndex(#[n(0)] Index),
    /// Answered with [`WalAnswer::Bytes`].
    #[n(3)]
    ReadShard {
        #[n(0)]
        stripe: Digest32,
        #[n(1)]
        offset: u32,
        #[n(2)]
        len: u32,
    },
    /// Ask which of these entries are in a durable stripe that the receiver wrote. Answered with [`WalAnswer::Ids`].
    #[n(4)]
    Compacted(#[n(0)] Vec<Digest32>),
    /// Delete the parts of a stripe of the sender. Answered with [`WalAnswer::Done`].
    #[n(5)]
    Abandon(#[n(0)] Digest32),
    /// Ask which of these stripes a durable one that the receiver wrote stands for. Answered with [`WalAnswer::Ids`].
    #[n(6)]
    Replaced(#[n(0)] Vec<Digest32>),
    /// Ask of which of these stripes the receiver has its shard, and has it whole if it is to `read` them. Answered with [`WalAnswer::Ids`].
    #[n(7)]
    WholeShards {
        #[n(0)]
        stripes: Vec<Digest32>,
        #[n(1)]
        read: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
pub enum WalAnswer {
    #[n(0)]
    Done,
    #[n(1)]
    Bytes(#[cbor(n(0), with = "minicbor::bytes")] Vec<u8>),
    #[n(2)]
    Ids(#[n(0)] Vec<Digest32>),
}

/// The other hosts that have a [`WalStore`], as this host reaches them.
#[async_trait]
pub trait WalPeers: Send + Sync {
    /// The hosts that can be asked to hold data, without this one.
    async fn hosts(&self) -> Vec<HostId>;
    /// Whether it costs money to read from `host` in the background. A repair reads from such a host only what no other one has.
    async fn is_metered(&self, host: HostId) -> bool;
    /// The fault domains of every known host, this one and those that cannot be reached included. A stripe has at most [`PARITY`] shards in one domain, so a domain that goes missing here while its hosts are down lets all shards go to another.
    async fn fault_domains(&self) -> FaultDomains;
    /// Have [`WalStore::serve`] of `host` answer `request`, and name this host to it as the sender.
    async fn call(&self, host: HostId, request: WalRequest) -> FabricResult<WalAnswer>;
}

/// Bytes of the files of a [`WalStore`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WalBytes {
    pub journal: u64,
    pub shards: u64,
    pub index: u64,
}

impl WalBytes {
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.journal
            .saturating_add(self.shards)
            .saturating_add(self.index)
    }
}

/// What one call of [`WalStore::compact`] did on this host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Compaction {
    /// Stripes written.
    pub stripes: usize,
    /// Copies of entries deleted here, because a stripe has them.
    pub released: usize,
    /// Copies of entries that other hosts got here for the first time, because there were too few.
    pub copied: usize,
    /// Entries that are due and have no stripe, because too few hosts took a part of one. Their copies stay, and the next pass tries again.
    pub waiting: usize,
    /// Entries here whose files are damaged. They stay, and so do the copies on other hosts.
    pub damaged: usize,
}

/// What is known of an entry without reading its file.
#[derive(Debug, Clone)]
struct Held {
    origin: HostId,
    holders: Vec<HostId>,
    len: usize,
    records: Vec<Digest32>,
    /// When it came here, or when this process opened the store if that is later.
    since: BootTime,
}

/// What the files contain. A record can be in several entries and stripes.
#[derive(Debug, Default)]
struct Contents {
    entries: BTreeMap<Digest32, Held>,
    stripes: BTreeMap<Digest32, Arc<Index>>,
    /// Pairs of a record and an entry with it.
    in_entries: BTreeSet<(Digest32, Digest32)>,
    /// Pairs of a record and a stripe with it.
    in_stripes: BTreeSet<(Digest32, Digest32)>,
    /// By stripe, the hosts that can have a part of it that they should not have.
    unfinished: BTreeMap<Digest32, Vec<HostId>>,
}

impl Contents {
    fn add_entry(&mut self, id: Digest32, entry: &Entry, since: BootTime) {
        let records: Vec<_> = entry.records.iter().map(|record| hash(record)).collect();
        self.in_entries
            .extend(records.iter().map(|record| (*record, id)));
        let since = self.entries.get(&id).map_or(since, |held| held.since);
        let held = Held {
            origin: entry.origin,
            holders: entry.holders.clone(),
            len: entry.len(),
            records,
            since,
        };
        self.entries.insert(id, held);
    }

    fn remove_entry(&mut self, id: Digest32) {
        for record in self
            .entries
            .remove(&id)
            .into_iter()
            .flat_map(|of| of.records)
        {
            self.in_entries.remove(&(record, id));
        }
    }

    fn add_stripe(&mut self, id: Digest32, index: Index) {
        let records = index.records.iter().map(|record| (record.digest, id));
        self.in_stripes.extend(records);
        self.stripes.insert(id, Arc::new(index));
    }

    fn remove_stripe(&mut self, id: Digest32) {
        if let Some(index) = self.stripes.remove(&id) {
            for record in &index.records {
                self.in_stripes.remove(&(record.digest, id));
            }
        }
    }

    fn entries_with(&self, record: Digest32) -> Vec<Digest32> {
        with(&self.in_entries, record)
    }

    fn stripes_with(&self, record: Digest32) -> Vec<Arc<Index>> {
        let ids = with(&self.in_stripes, record);
        ids.iter()
            .filter_map(|id| self.stripes.get(id).cloned())
            .collect()
    }

    /// The entries in the stripes that `host` wrote, which are durable if it is this one.
    fn compacted_by(&self, host: HostId) -> BTreeSet<Digest32> {
        let written = self
            .stripes
            .values()
            .filter(|index| index.placement.writer == host);
        written
            .flat_map(|index| index.entries.iter().copied())
            .collect()
    }

    /// The stripes that those of `host` were written in place of.
    fn replaced_by(&self, host: HostId) -> BTreeSet<Digest32> {
        let written = self
            .stripes
            .values()
            .filter(|index| index.placement.writer == host);
        written
            .flat_map(|index| index.replaces.iter().copied())
            .collect()
    }

    /// How many other hosts have a part of `record`, as far as `host` put it there itself.
    fn others_with(&self, host: HostId, record: Digest32) -> Option<usize> {
        let entries = self.entries_with(record);
        let entries = entries.iter().filter_map(|id| self.entries.get(id));
        let copies = entries
            .filter(|held| held.origin == host)
            .map(|held| held.holders.len());
        let stripes = self.stripes_with(record);
        let shards = stripes
            .iter()
            .filter(|index| index.placement.writer == host)
            .map(|index| index.placement.hosts.len());
        copies.chain(shards).max().map(|all| all.saturating_sub(1))
    }
}

/// The part of the `1 + m` journal and of the stripes that one host has. One process at a time may have it open.
#[derive(Debug)]
pub struct WalStore {
    dir: PathBuf,
    host: HostId,
    policy: WalPolicy,
    contents: Mutex<Contents>,
    /// Held during a pass, so that no two code the same entries or repair the same stripe.
    compacting: AsyncMutex<()>,
    /// The hosts that did not take what they were last asked to. They are asked first, so that nothing goes to the others if a stripe fails for want of them.
    refusing: Mutex<BTreeSet<HostId>>,
    /// The hosts that did not take what they were last asked to, or did not answer the last compaction. A host that is off can take long to not answer, so a write asks these only for a copy that it lacks otherwise. A compaction that gets an answer ends it, and so does [`WalPolicy::compact_after_ms`] without another failure, since the owner of the store can leave out the compactions.
    silent: Mutex<BTreeMap<HostId, BootTime>>,
    /// The hosts that did not answer the last repair, with when that was first so.
    away_since: Mutex<BTreeMap<HostId, BootTime>>,
}

impl WalStore {
    /// Open the journal and the stripes of `host` in `store_dir`, the directory of its [`LocalCasLeaseStore`](crate::LocalCasLeaseStore).
    pub fn open(
        store_dir: impl AsRef<Path>,
        host: HostId,
        policy: WalPolicy,
    ) -> FabricResult<Self> {
        let dir = store_dir.as_ref().join("wal");
        for kind in [JOURNAL, SHARDS, INDEX, UNFINISHED] {
            fs::create_dir_all(dir.join(kind))
                .map_err(|e| FabricError::Transport(format!("create wal/{kind}: {e}")))?;
        }
        let mut contents = Contents::default();
        for (id, bytes) in read_all(&dir.join(JOURNAL))? {
            contents.add_entry(id, &decode(&bytes)?, BootTime::now());
        }
        for (id, bytes) in read_all(&dir.join(INDEX))? {
            contents.add_stripe(id, decode(&bytes)?);
        }
        for (id, bytes) in read_all(&dir.join(UNFINISHED))? {
            let mut hosts: Vec<HostId> = decode(&bytes)?;
            if let Some(index) = contents.stripes.get(&id) {
                hosts.retain(|host| !index.placement.hosts.contains(host));
            }
            contents.unfinished.insert(id, hosts);
        }
        Ok(Self {
            dir,
            host,
            policy,
            contents: Mutex::new(contents),
            compacting: AsyncMutex::default(),
            refusing: Mutex::default(),
            silent: Mutex::default(),
            away_since: Mutex::default(),
        })
    }

    /// Store `records` durably and return how many other hosts have a copy or a shard of each, which is less than [`PARITY`] if there are not enough hosts. [`Self::compact`] makes up for that when there are.
    ///
    /// A record that this host stored before is not stored again.
    pub async fn store(&self, peers: &dyn WalPeers, records: &[&[u8]]) -> FabricResult<usize> {
        let mut others = usize::MAX;
        let mut new = Vec::new();
        {
            let contents = self.contents()?;
            let mut seen = BTreeSet::new();
            for record in records {
                if record.is_empty() || record.len() > STRIPE_BYTES {
                    return Err(FabricError::InvalidState(format!(
                        "a record of {} bytes is not between 1 and {STRIPE_BYTES}",
                        record.len()
                    )));
                }
                let digest = hash(record);
                if !seen.insert(digest) {
                    continue;
                }
                match contents.others_with(self.host, digest) {
                    Some(have_it) => others = others.min(have_it),
                    None => new.push(ByteVec::from(record.to_vec())),
                }
            }
        }
        let len: usize = new.iter().map(|record| record.len()).sum();
        let hosts = peers.hosts().await;
        let candidates = Candidates::new(self.host, hosts, peers.fault_domains().await);
        for records in batches(new, |record| record.len()) {
            if len >= RS_STRIPE_THRESHOLD {
                let or = TooFewDomains::Wait;
                let mut answering = candidates.clone();
                let silent = self.silent()?;
                answering.hosts.retain(|host| !silent.contains(host));
                let stripe = self.write_stripe(peers, &mut answering, or, &records, &[], &[]);
                if let Some(hosts) = stripe.await? {
                    others = others.min(hosts.saturating_sub(1));
                    continue;
                }
            }
            let mut entry = Entry {
                origin: self.host,
                holders: vec![self.host],
                records,
            };
            self.spread(peers, &candidates, &mut entry).await?;
            others = others.min(entry.holders.len().saturating_sub(1));
            self.keep_entry(&entry)?;
        }
        Ok(if others == usize::MAX { 0 } else { others })
    }

    /// Give copies of `entry` to those of `candidates` without one until there are enough. Returns how many got one.
    async fn spread(
        &self,
        peers: &dyn WalPeers,
        candidates: &Candidates,
        entry: &mut Entry,
    ) -> FabricResult<usize> {
        let before = entry.holders.len();
        let id = entry.id()?;
        let silent = self.silent()?;
        let hosts = candidates.hosts.iter().copied();
        let (last, first): (Vec<_>, Vec<_>) = hosts.partition(|host| silent.contains(host));
        for (mut free, are_silent) in [(first, false), (last, true)] {
            while let Some(host) = candidates.next_copy(&free, &entry.holders, id) {
                if are_silent && entry.holders.len() > PARITY {
                    break;
                }
                free.retain(|other| *other != host);
                let mut copy = entry.clone();
                copy.holders.push(host);
                let answer = peers.call(host, WalRequest::Land(copy)).await;
                let took = matches!(answer, Ok(WalAnswer::Done));
                self.note_silent(host, !took)?;
                if took {
                    entry.holders.push(host);
                }
            }
        }
        Ok(entry.holders.len().saturating_sub(before))
    }

    /// Return the record `digest` if a journal entry here has it, or a stripe whose index is here.
    ///
    /// # Errors
    ///
    /// `NotFound` if this host does not know the record, though another one can.
    pub async fn read(&self, peers: &dyn WalPeers, digest: Digest32) -> FabricResult<Vec<u8>> {
        let mut failed = FabricError::NotFound(format!("record {}", encode_hex(&digest.0)));
        let entries = self.contents()?.entries_with(digest);
        for id in entries {
            match self.load_entry(id) {
                Ok(Some(entry)) => {
                    if let Some(record) = entry.records.into_iter().find(|r| hash(r) == digest) {
                        return Ok(record.into());
                    }
                }
                // A pass has deleted the file since, once a stripe had its records.
                Ok(None) => {}
                Err(e) => failed = e,
            }
        }
        // Looked up after the entries, because an entry only goes once the index is there.
        let stripes = self.contents()?.stripes_with(digest);
        for index in stripes {
            match self.read_record(peers, &index, digest).await {
                Ok(record) => return Ok(record),
                Err(e) => failed = e,
            }
        }
        Err(failed)
    }

    /// Whether [`Self::read`] finds `digest` without asking a peer which stripe has it.
    pub fn knows(&self, digest: Digest32) -> FabricResult<bool> {
        let contents = self.contents()?;
        Ok(!contents.entries_with(digest).is_empty() || !contents.stripes_with(digest).is_empty())
    }

    async fn read_record(
        &self,
        peers: &dyn WalPeers,
        index: &Index,
        digest: Digest32,
    ) -> FabricResult<Vec<u8>> {
        let range = index
            .range_of(digest)?
            .ok_or_else(|| FabricError::NotFound("the record is not in the stripe".into()))?;
        // The data shards are the data itself, so a record is read from the one or two that have it.
        let shard_len = index.shard_len()?;
        let mut direct = Vec::with_capacity(range.len());
        let (first, last) = (range.start / shard_len, range.end.div_ceil(shard_len));
        for shard in first..last {
            let base = shard.saturating_mul(shard_len);
            let from = range.start.max(base).saturating_sub(base);
            let to = range.end.saturating_sub(base).min(shard_len);
            match self.read_shard(peers, index, shard, from..to).await {
                Ok(part) => direct.extend_from_slice(&part),
                Err(_) => break,
            }
        }
        if hash(&direct) == digest {
            return Ok(direct);
        }
        let data = self
            .read_stripe(peers, index, 0..index.placement.hosts.len())
            .await?;
        let record = data.get(range).unwrap_or_default();
        if hash(record) != digest {
            return Err(FabricError::Denied(
                "a stripe does not have the record that its index names".into(),
            ));
        }
        Ok(record.to_vec())
    }

    /// The data of a stripe, from the first `k` of its shards in `order` that can be read whole.
    async fn read_stripe(
        &self,
        peers: &dyn WalPeers,
        index: &Index,
        order: impl IntoIterator<Item = usize, IntoIter: Send> + Send,
    ) -> FabricResult<Vec<u8>> {
        let of = &index.placement;
        let (k, m) = (to_usize(of.k)?, to_usize(of.m)?);
        let whole = 0..index.shard_len()?;
        let mut shards = vec![None; of.hosts.len()];
        let mut good = 0_usize;
        for shard in order {
            if good == k {
                break;
            }
            let read = self.read_shard(peers, index, shard, whole.clone()).await;
            let (Ok(bytes), Some(slot)) = (read, shards.get_mut(shard)) else {
                continue;
            };
            if of.shard_digests.get(shard) == Some(&hash(&bytes)) {
                *slot = Some(bytes);
                good = good.saturating_add(1);
            }
        }
        reconstruct_cauchy_rs(&shards, k, m, to_usize(of.len)?)
    }

    async fn read_shard(
        &self,
        peers: &dyn WalPeers,
        index: &Index,
        shard: usize,
        range: Range<usize>,
    ) -> FabricResult<Vec<u8>> {
        let host = index.placement.hosts.get(shard);
        let host = *host.ok_or_else(|| FabricError::NotFound(format!("shard {shard}")))?;
        let stripe = index.id()?;
        if host == self.host {
            return self.read_own_shard(stripe, range);
        }
        let request = WalRequest::ReadShard {
            stripe,
            offset: to_u32(range.start)?,
            len: to_u32(range.len())?,
        };
        match peers.call(host, request).await? {
            WalAnswer::Bytes(bytes) => Ok(bytes),
            other => Err(unexpected(&other)),
        }
    }

    /// One pass of the compaction, at `now`: code the entries that are due into stripes, delete the copies here that a durable stripe stands for, and give copies to more hosts where there are too few.
    ///
    /// Run it on every host. Each codes what it wrote itself, or what nobody before it can code, and each deletes only its own copies.
    ///
    /// # Errors
    ///
    /// Only for the files of this host. A host that cannot be reached leaves work for the next pass.
    pub async fn compact(&self, peers: &dyn WalPeers, now: BootTime) -> FabricResult<Compaction> {
        let _one_at_a_time = self.compacting.lock().await;
        let mut answering = Vec::new();
        let mut done = Compaction::default();

        // First, because what another host has coded, or this one before a crash, is not to be coded again.
        let old = |held: &Held| now.saturating_sub_ms(held.since) >= self.policy.compact_after_ms;
        let (mut compacted, asked) = {
            let contents = self.contents()?;
            let held = contents.entries.iter().filter(|(_, held)| old(held));
            let asked: Vec<_> = held.map(|(id, _)| *id).collect();
            (contents.compacted_by(self.host), asked)
        };
        // Asked even about nothing, because the pass relies on the hosts that answer.
        for host in peers.hosts().await {
            let request = WalRequest::Compacted(asked.clone());
            let answer = peers.call(host, request).await;
            // A host that refuses background data still takes a copy that a caller waits for.
            let has_answered = matches!(answer, Ok(_) | Err(FabricError::Denied(_)));
            self.note_silent(host, !has_answered)?;
            if let Ok(WalAnswer::Ids(entries)) = answer {
                compacted.extend(entries);
                answering.push(host);
            }
        }
        done.released = self.release(&compacted)?;
        self.clean_up(peers, &answering).await?;

        let mut domains = peers.fault_domains().await;
        let absent = domains.keys().copied();
        let absent = absent.filter(|host| *host != self.host && !answering.contains(host));
        // A metered host never takes a shard, so its domain is not one to wait for.
        for host in absent.collect::<Vec<_>>() {
            if peers.is_metered(host).await {
                domains.remove(&host);
            }
        }
        let mut candidates = Candidates::new(self.host, answering, domains);

        let mut mine: Vec<(Digest32, Held)> = {
            let contents = self.contents()?;
            let entries = contents.entries.iter();
            entries
                .filter(|(_, held)| self.is_to_code(held, &candidates.hosts, now))
                .map(|(id, held)| (*id, held.clone()))
                .collect()
        };
        mine.sort_by_key(|(id, held)| (held.since, *id));
        let mut batches = batches(mine, |(_, held)| held.len).into_iter().peekable();
        while let Some(batch) = batches.next() {
            // A batch with another after it has no room for the next entry, so it is closed.
            if batches.peek().is_none() && !batch.iter().any(|(_, held)| old(held)) {
                break;
            }
            if candidates.plan(self.seed()?, TooFewDomains::Wait).is_none() {
                done.waiting = done.waiting.saturating_add(batch.len());
                continue;
            }
            let mut ids = Vec::new();
            let mut records = Vec::new();
            for (id, _) in batch {
                // The stripe must not stand for an entry whose records it lacks.
                match self.load_entry(id) {
                    Ok(Some(entry)) => {
                        ids.push(id);
                        records.extend(entry.records);
                    }
                    Ok(None) => {}
                    Err(FabricError::Denied(_)) => {
                        done.damaged = done.damaged.saturating_add(1);
                    }
                    Err(e) => return Err(e),
                }
            }
            if ids.is_empty() {
                continue;
            }
            let or = TooFewDomains::Wait;
            let stripe = self.write_stripe(peers, &mut candidates, or, &records, &ids, &[]);
            if stripe.await?.is_some() {
                done.stripes = done.stripes.saturating_add(1);
                let released = self.release(&ids.into_iter().collect())?;
                done.released = done.released.saturating_add(released);
            } else {
                done.waiting = done.waiting.saturating_add(ids.len());
            }
        }
        done.copied = self.make_up_copies(peers, &candidates).await?;
        Ok(done)
    }

    /// Whether it is for this host to code an entry: it wrote the entry, or nobody before it can be reached for so long that they are not expected back.
    fn is_to_code(&self, held: &Held, reachable: &[HostId], now: BootTime) -> bool {
        if held.origin == self.host {
            return true;
        }
        let mut before = held.holders.iter().take_while(|host| **host != self.host);
        now.saturating_sub_ms(held.since) >= self.policy.take_over_after_ms
            && !before.any(|host| reachable.contains(host))
    }

    async fn make_up_copies(
        &self,
        peers: &dyn WalPeers,
        candidates: &Candidates,
    ) -> FabricResult<usize> {
        let short: Vec<_> = {
            let contents = self.contents()?;
            let entries = contents.entries.iter();
            let next = |id, held: &Held| candidates.next_copy(&candidates.hosts, &held.holders, id);
            entries
                .filter(|(id, held)| held.origin == self.host && next(**id, held).is_some())
                .map(|(id, _)| *id)
                .collect()
        };
        let mut copied = 0_usize;
        for id in short {
            // A damaged one must not spread, and the pass has counted it if it was due.
            let Ok(Some(mut entry)) = self.load_entry(id) else {
                continue;
            };
            let new = self.spread(peers, candidates, &mut entry).await?;
            if new > 0 {
                self.keep_entry(&entry)?;
                copied = copied.saturating_add(new);
            }
        }
        Ok(copied)
    }

    /// Code `records` into a stripe on this host and on as many of `candidates` as it can use, and return on how many hosts it is. `None` means that there are too few hosts, or too few domains if it is to wait for those, and that no stripe is durable. A host that does not take its part is removed from `candidates`.
    async fn write_stripe(
        &self,
        peers: &dyn WalPeers,
        candidates: &mut Candidates,
        too_few: TooFewDomains,
        records: &[ByteVec],
        entries: &[Digest32],
        replaces: &[Digest32],
    ) -> FabricResult<Option<usize>> {
        loop {
            let Some(plan) = candidates.plan(self.seed()?, too_few) else {
                return Ok(None);
            };
            let before = candidates.hosts.len();
            let hosts = self.try_stripe(peers, candidates, &plan, records, entries, replaces);
            if let Some(hosts) = hosts.await? {
                return Ok(Some(hosts));
            }
            if candidates.hosts.len() == before {
                return Ok(None);
            }
        }
    }

    /// Another one on each call, for the choice of the hosts of a stripe. The id of the stripe cannot be it, because that depends on how many hosts there are.
    fn seed(&self) -> FabricResult<Digest32> {
        Ok(hash(&encode(&(&self.host, nanos_since_1970()?))?))
    }

    async fn try_stripe(
        &self,
        peers: &dyn WalPeers,
        candidates: &mut Candidates,
        plan: &Plan,
        records: &[ByteVec],
        entries: &[Digest32],
        replaces: &[Digest32],
    ) -> FabricResult<Option<usize>> {
        let data: Vec<u8> = records.iter().flat_map(|r| r.iter().copied()).collect();
        let k = plan.hosts.len().saturating_sub(PARITY);
        let shards = encode_cauchy_rs(&data, k, PARITY)?;
        let recorded = records.iter().map(|record| {
            Ok(Record {
                digest: hash(record),
                len: to_u32(record.len())?,
            })
        });
        let mut index = Index {
            placement: Placement {
                k: to_u32(k)?,
                m: to_u32(PARITY)?,
                len: to_u32(data.len())?,
                hosts: vec![self.host],
                shard_digests: shards.iter().map(|shard| hash(shard)).collect(),
                begun: nanos_since_1970()?,
                writer: self.host,
            },
            records: recorded.collect::<FabricResult<_>>()?,
            entries: entries.to_vec(),
            replaces: replaces.to_vec(),
        };
        let stripe = index.id()?;
        // Every host that can get a part, also in place of another.
        self.keep(UNFINISHED, stripe, &encode(&candidates.hosts)?)?;
        let mut asked = Vec::new();
        let placed = self
            .place_stripe(peers, candidates, plan, &mut index, shards, &mut asked)
            .await;
        let durable = matches!(placed, Ok(true));
        let hosts = &index.placement.hosts;
        // Those that did not answer can have a part all the same.
        let strays = asked
            .iter()
            .filter(|(host, took)| !(durable && *took && hosts.contains(host)));
        let strays: Vec<_> = strays.map(|(host, _)| *host).collect();
        self.contents()?.unfinished.insert(stripe, strays.clone());
        self.clean_up_one(peers, &strays, stripe).await?;
        // In the order of the answers, since a host can take its shard and then refuse the index.
        for (host, took) in &asked {
            self.note_silent(*host, !took)?;
            let mut refusing = self.refusing()?;
            if *took {
                refusing.remove(host);
            } else {
                refusing.insert(*host);
            }
        }
        Ok(placed?.then_some(hosts.len()))
    }

    /// Put `shards` on the hosts of `plan`, and then `index`. Another host stands in for one that does not take its shard. Returns whether all shards and indexes are where they have to be. `asked` gets each host that was asked, and whether it took what it was asked to. One that did not is removed from `candidates`.
    async fn place_stripe(
        &self,
        peers: &dyn WalPeers,
        candidates: &mut Candidates,
        plan: &Plan,
        index: &mut Index,
        shards: Vec<Vec<u8>>,
        asked: &mut Vec<(HostId, bool)>,
    ) -> FabricResult<bool> {
        let stripe = index.id()?;
        let mut shards = shards.into_iter();
        if let Some(data) = shards.next() {
            let digest = hash(&data);
            self.keep_shard(self.host, stripe, digest, data)?;
        }
        let mut next: VecDeque<_> = plan.hosts.iter().copied().skip(1).collect();
        {
            // If one of these refuses again and nobody stands in for it, no other host has taken a shard for nothing.
            let refusing = self.refusing()?;
            next.make_contiguous()
                .sort_by_key(|host| !refusing.contains(host));
        }
        for data in shards {
            let request = WalRequest::PutShard {
                stripe,
                digest: hash(&data),
                data,
                writer: self.host,
            };
            while let Some(host) = next.pop_front() {
                let answer = peers.call(host, request.clone()).await;
                let took = matches!(answer, Ok(WalAnswer::Done));
                asked.push((host, took));
                if took {
                    index.placement.hosts.push(host);
                    break;
                }
                candidates.remove(host);
                let held = index.placement.hosts.iter().chain(&next);
                let held: Vec<_> = held.copied().collect();
                let Some(other) = candidates.substitute(plan, &held) else {
                    return Ok(false);
                };
                next.push_front(other);
            }
        }
        index.check()?;
        for host in index.placement.hosts.iter().skip(1).take(PARITY) {
            let answer = peers.call(*host, WalRequest::PutIndex(index.clone())).await;
            if !matches!(answer, Ok(WalAnswer::Done)) {
                asked.push((*host, false));
                candidates.remove(*host);
                return Ok(false);
            }
        }
        self.keep_index(index.clone())?;
        Ok(true)
    }

    /// Delete what the stripes that did not become durable left, on this host and on those of `reachable`.
    async fn clean_up(&self, peers: &dyn WalPeers, reachable: &[HostId]) -> FabricResult<()> {
        let unfinished: Vec<_> = self.contents()?.unfinished.keys().copied().collect();
        for stripe in unfinished {
            self.clean_up_one(peers, reachable, stripe).await?;
        }
        Ok(())
    }

    async fn clean_up_one(
        &self,
        peers: &dyn WalPeers,
        reachable: &[HostId],
        stripe: Digest32,
    ) -> FabricResult<()> {
        let (hosts, durable) = {
            let contents = self.contents()?;
            let Some(hosts) = contents.unfinished.get(&stripe) else {
                return Ok(());
            };
            (hosts.clone(), contents.stripes.contains_key(&stripe))
        };
        if !durable {
            self.abandon(self.host, stripe)?;
        }
        let mut left = Vec::new();
        for host in hosts {
            let gone = reachable.contains(&host)
                && matches!(
                    peers.call(host, WalRequest::Abandon(stripe)).await,
                    Ok(WalAnswer::Done)
                );
            if !gone {
                left.push(host);
            }
        }
        if left.is_empty() {
            self.contents()?.unfinished.remove(&stripe);
            return fs::remove_file(self.dir.join(UNFINISHED).join(file_name(stripe)))
                .map_err(|e| FabricError::Transport(format!("delete a note of a stripe: {e}")));
        }
        self.keep(UNFINISHED, stripe, &encode(&left)?)?;
        self.contents()?.unfinished.insert(stripe, left);
        Ok(())
    }

    /// Answer `request` of the host `sender`, which the caller has authenticated.
    pub fn serve(&self, sender: HostId, request: WalRequest) -> FabricResult<WalAnswer> {
        match request {
            WalRequest::Land(entry) => {
                if entry.origin != sender || entry.holders.last() != Some(&self.host) {
                    return Err(FabricError::Denied(
                        "a journal entry is of another host or for another one".into(),
                    ));
                }
                if entry.records.is_empty() || entry.len() > STRIPE_BYTES {
                    return Err(FabricError::InvalidState(format!(
                        "a journal entry cannot have {} bytes",
                        entry.len()
                    )));
                }
                self.keep_entry(&entry)?;
                Ok(WalAnswer::Done)
            }
            WalRequest::PutShard {
                stripe,
                digest,
                data,
                writer,
            } => {
                self.keep_shard(writer, stripe, digest, data)?;
                Ok(WalAnswer::Done)
            }
            WalRequest::Abandon(stripe) => {
                self.abandon(sender, stripe)?;
                Ok(WalAnswer::Done)
            }
            WalRequest::Replaced(asked) => {
                let replaced = self.contents()?.replaced_by(self.host);
                let known = asked.into_iter().filter(|id| replaced.contains(id));
                Ok(WalAnswer::Ids(known.collect()))
            }
            WalRequest::WholeShards { stripes, read } => {
                let look = if read { Look::Contents } else { Look::Presence };
                let whole = self.whole_shards(stripes, look);
                Ok(WalAnswer::Ids(whole.into_iter().collect()))
            }
            WalRequest::PutIndex(index) => {
                if index.placement.writer != sender {
                    return Err(FabricError::Denied(
                        "the index of a stripe comes from the host that wrote it".into(),
                    ));
                }
                index.check()?;
                self.keep_index(index)?;
                Ok(WalAnswer::Done)
            }
            WalRequest::ReadShard {
                stripe,
                offset,
                len,
            } => {
                let start = to_usize(offset)?;
                let end = start.saturating_add(to_usize(len)?);
                Ok(WalAnswer::Bytes(self.read_own_shard(stripe, start..end)?))
            }
            WalRequest::Compacted(asked) => {
                let compacted = self.contents()?.compacted_by(self.host);
                let known = asked.into_iter().filter(|id| compacted.contains(id));
                Ok(WalAnswer::Ids(known.collect()))
            }
        }
    }

    /// The bytes that the journal and the stripes take on the disk of this host.
    pub fn stored_bytes(&self) -> FabricResult<WalBytes> {
        let bytes_in = |kind: &str| -> FabricResult<u64> {
            let failed = |e| FabricError::Transport(format!("measure wal/{kind}: {e}"));
            let mut bytes = 0_u64;
            for file in fs::read_dir(self.dir.join(kind)).map_err(failed)? {
                bytes = match file.and_then(|file| file.metadata()) {
                    Ok(of) => bytes.saturating_add(of.len()),
                    // Deleted by a pass since the directory was read.
                    Err(e) if e.kind() == ErrorKind::NotFound => bytes,
                    Err(e) => return Err(failed(e)),
                };
            }
            Ok(bytes)
        };
        Ok(WalBytes {
            journal: bytes_in(JOURNAL)?,
            shards: bytes_in(SHARDS)?,
            index: bytes_in(INDEX)?,
        })
    }

    fn refusing(&self) -> FabricResult<MutexGuard<'_, BTreeSet<HostId>>> {
        self.refusing
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))
    }

    /// The hosts that a write does not wait for now.
    fn silent(&self) -> FabricResult<BTreeSet<HostId>> {
        let now = BootTime::now();
        let mut silent = self.silent_since()?;
        silent.retain(|_, since| now.saturating_sub_ms(*since) < self.policy.compact_after_ms);
        Ok(silent.keys().copied().collect())
    }

    /// When each silent host last failed.
    fn silent_since(&self) -> FabricResult<MutexGuard<'_, BTreeMap<HostId, BootTime>>> {
        self.silent
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))
    }

    fn note_silent(&self, host: HostId, is_silent: bool) -> FabricResult<()> {
        let mut silent = self.silent_since()?;
        if is_silent {
            silent.insert(host, BootTime::now());
        } else {
            silent.remove(&host);
        }
        Ok(())
    }

    fn contents(&self) -> FabricResult<MutexGuard<'_, Contents>> {
        self.contents
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))
    }

    fn keep(&self, kind: &str, id: Digest32, bytes: &[u8]) -> FabricResult<()> {
        write_file_durable(&self.dir.join(kind), &file_name(id), bytes)
    }

    fn keep_entry(&self, entry: &Entry) -> FabricResult<()> {
        let id = entry.id()?;
        self.keep(JOURNAL, id, &encode(entry)?)?;
        self.contents()?.add_entry(id, entry, BootTime::now());
        Ok(())
    }

    fn keep_index(&self, index: Index) -> FabricResult<()> {
        let id = index.id()?;
        self.keep(INDEX, id, &encode(&index)?)?;
        self.contents()?.add_stripe(id, index);
        Ok(())
    }

    fn keep_shard(
        &self,
        writer: HostId,
        stripe: Digest32,
        digest: Digest32,
        data: Vec<u8>,
    ) -> FabricResult<()> {
        if data.len() > STRIPE_BYTES || hash(&data) != digest {
            return Err(FabricError::Denied(
                "a shard is too long or not what its digest says".into(),
            ));
        }
        match self.load_shard(stripe) {
            Ok(Some(here)) if here.digest == digest => return Ok(()),
            Ok(Some(_)) => {
                return Err(FabricError::Denied(
                    "the stripe has another shard here".into(),
                ));
            }
            // A damaged one is replaced.
            Ok(None) | Err(FabricError::Denied(_)) => {}
            Err(e) => return Err(e),
        }
        let shard = Shard {
            writer,
            data,
            digest,
        };
        self.keep(SHARDS, stripe, &encode(&shard)?)
    }

    /// Delete the parts here of a stripe of `writer`.
    fn abandon(&self, writer: HostId, stripe: Digest32) -> FabricResult<()> {
        match self.load_shard(stripe) {
            Ok(Some(shard)) if shard.writer != writer => {
                return Err(FabricError::Denied(
                    "only the host that wrote a stripe can take it back".into(),
                ));
            }
            // A damaged one is of no use to its writer either.
            Ok(_) | Err(FabricError::Denied(_)) => {}
            Err(e) => return Err(e),
        }
        self.drop_parts(stripe)
    }

    /// Delete what is here of a stripe. The index goes first, and durably, because one at its writer says that the whole stripe is there. A write of it that failed can have left the file.
    fn drop_parts(&self, stripe: Digest32) -> FabricResult<()> {
        self.contents()?.remove_stripe(stripe);
        for kind in [INDEX, SHARDS] {
            let dir = self.dir.join(kind);
            let deleted = match fs::remove_file(dir.join(file_name(stripe))) {
                Ok(()) => sync_dir_durable(&dir),
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e),
            };
            deleted.map_err(|e| FabricError::Transport(format!("delete from wal/{kind}: {e}")))?;
        }
        Ok(())
    }

    /// The entry `id`, or `None` if it is not here any more.
    fn load_entry(&self, id: Digest32) -> FabricResult<Option<Entry>> {
        match fs::read(self.dir.join(JOURNAL).join(file_name(id))) {
            Ok(bytes) => {
                let entry: Entry = decode(&bytes)?;
                if entry.id()? != id {
                    return Err(FabricError::Denied(
                        "a journal entry is damaged on the disk".into(),
                    ));
                }
                Ok(Some(entry))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(FabricError::Transport(format!("read a journal entry: {e}"))),
        }
    }

    /// The shard here of a stripe, if there is one. Fails with `Denied` if it is damaged.
    fn load_shard(&self, stripe: Digest32) -> FabricResult<Option<Shard>> {
        let bytes = match fs::read(self.dir.join(SHARDS).join(file_name(stripe))) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(FabricError::Transport(format!("read a shard: {e}"))),
        };
        let shard = decode::<Shard>(&bytes).ok();
        let whole = shard.filter(|shard| hash(&shard.data) == shard.digest);
        let whole =
            whole.ok_or_else(|| FabricError::Denied("a shard is damaged on the disk".into()))?;
        Ok(Some(whole))
    }

    fn read_own_shard(&self, stripe: Digest32, range: Range<usize>) -> FabricResult<Vec<u8>> {
        let shard = self
            .load_shard(stripe)?
            .ok_or_else(|| FabricError::NotFound("the shard is not here".into()))?;
        let part = shard.data.get(range);
        let part =
            part.ok_or_else(|| FabricError::InvalidState("not a range of a shard".into()))?;
        Ok(part.to_vec())
    }

    /// Delete the copies here of those entries that are `compacted`. Returns how many there were.
    fn release(&self, compacted: &BTreeSet<Digest32>) -> FabricResult<usize> {
        let here: Vec<_> = {
            let contents = self.contents()?;
            let ids = compacted.iter();
            ids.filter(|id| contents.entries.contains_key(id))
                .copied()
                .collect()
        };
        for id in &here {
            fs::remove_file(self.dir.join(JOURNAL).join(file_name(*id)))
                .map_err(|e| FabricError::Transport(format!("delete a journal entry: {e}")))?;
            self.contents()?.remove_entry(*id);
        }
        Ok(here.len())
    }
}

/// Split `items`, in this order, into groups of at most [`STRIPE_BYTES`].
fn batches<T>(items: Vec<T>, len_of: impl Fn(&T) -> usize) -> Vec<Vec<T>> {
    let mut batches: Vec<Vec<T>> = Vec::new();
    let mut room = 0_usize;
    for item in items {
        let len = len_of(&item);
        match batches.last_mut() {
            Some(batch) if len <= room => {
                room = room.saturating_sub(len);
                batch.push(item);
            }
            _ => {
                room = STRIPE_BYTES.saturating_sub(len);
                batches.push(vec![item]);
            }
        }
    }
    batches
}

fn with(pairs: &BTreeSet<(Digest32, Digest32)>, record: Digest32) -> Vec<Digest32> {
    let all = (record, Digest32([0; 32]))..=(record, Digest32([0xff; 32]));
    pairs.range(all).map(|(_, id)| *id).collect()
}

/// The ids in the names of the files of `dir`. A file of another name is what a crash left of a write.
fn ids_in(dir: &Path) -> FabricResult<Vec<Digest32>> {
    let failed = |e| FabricError::Transport(format!("list {}: {e}", dir.display()));
    let mut found = Vec::new();
    for file in fs::read_dir(dir).map_err(failed)? {
        let path = file.map_err(failed)?.path();
        if path.extension().is_none_or(|of| of != EXTENSION) {
            continue;
        }
        let name = path.file_stem().and_then(|name| name.to_str());
        let id = name.and_then(|name| blake3::Hash::from_hex(name).ok());
        let id = id.ok_or_else(|| {
            FabricError::InvalidState(format!("{} has no id for a name", path.display()))
        })?;
        found.push(Digest32(*id.as_bytes()));
    }
    Ok(found)
}

/// The files of `dir` by the ids in their names.
fn read_all(dir: &Path) -> FabricResult<Vec<(Digest32, Vec<u8>)>> {
    let read = |id: Digest32| {
        let bytes = fs::read(dir.join(file_name(id)))
            .map_err(|e| FabricError::Transport(format!("read {}: {e}", dir.display())))?;
        Ok((id, bytes))
    };
    ids_in(dir)?.into_iter().map(read).collect()
}

fn file_name(id: Digest32) -> String {
    format!("{}.{EXTENSION}", encode_hex(&id.0))
}

fn hash(bytes: &[u8]) -> Digest32 {
    Digest32(*blake3::hash(bytes).as_bytes())
}

fn nanos_since_1970() -> FabricResult<u64> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since
        .ok()
        .and_then(|since| u64::try_from(since.as_nanos()).ok())
        .ok_or_else(|| FabricError::InvalidState("the clock is not set".into()))
}

fn encode<T: Encode<()>>(value: &T) -> FabricResult<Vec<u8>> {
    minicbor::to_vec(value).map_err(|e| FabricError::InvalidState(format!("encode for wal: {e}")))
}

fn decode<'b, T: Decode<'b, ()>>(bytes: &'b [u8]) -> FabricResult<T> {
    minicbor::decode(bytes).map_err(|e| FabricError::InvalidState(format!("decode of wal: {e}")))
}

fn to_usize(value: u32) -> FabricResult<usize> {
    usize::try_from(value).map_err(|_| FabricError::InvalidState(format!("{value} is too large")))
}

fn to_u32(value: usize) -> FabricResult<u32> {
    u32::try_from(value).map_err(|_| FabricError::InvalidState(format!("{value} is too large")))
}

fn unexpected(answer: &WalAnswer) -> FabricError {
    let kind = match answer {
        WalAnswer::Done => "an acknowledgement",
        WalAnswer::Bytes(_) => "bytes",
        WalAnswer::Ids(_) => "ids",
    };
    FabricError::Transport(format!(
        "a host answered with {kind}, which was not asked for"
    ))
}
