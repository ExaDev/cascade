//! The `1 + m` journal, its compaction, and the repair of the stripes, over stores on the disk that reach each other through [`WalStore::serve`].
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use async_trait::async_trait;
use cascade_leasefs::wal::{
    Compaction, FaultDomains, Look, PARITY, RS_STRIPE_THRESHOLD, Repair, STRIPE_BYTES, WalAnswer,
    WalPeers, WalPolicy, WalRequest, WalStore,
};
use fabric_schema::clock::BootTime;
use fabric_schema::identity::HostId;
use fabric_schema::lease::Digest32;
use fabric_traits::{FabricError, FabricResult};
use tempfile::TempDir;
use tokio::sync::Notify;

const POLICY: WalPolicy = WalPolicy {
    compact_after_ms: 60_000,
    take_over_after_ms: 600_000,
    repair_after_ms: 900_000,
};
/// The parts of the store that a test can compare after a crash.
const PARTS: [&str; 4] = ["journal", "shards", "index", "unfinished"];

/// What happens to one request, and to the host that sends it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// The receiver refuses it.
    Refused,
    /// The receiver does it, and the answer is lost.
    AnswerLost,
    /// The sender stops before the request leaves.
    CrashBefore,
    /// The sender stops when the receiver has done it.
    CrashAfter,
}

#[derive(Debug, Default)]
struct Network {
    down: BTreeSet<usize>,
    /// Whether `hosts` names those that are down as well, as it does before anyone has noticed.
    lists_all: bool,
    /// The hosts that a copy was sent to, whether they took it or not.
    copied: Vec<usize>,
    /// Refuses every shard.
    full: Option<usize>,
    /// The hosts that a shard was sent to, whether they took it or not.
    sent: Vec<usize>,
    metered: BTreeSet<usize>,
    /// The names of the fault domains of each host. Empty unless the test sets them.
    domains: Vec<Vec<Option<String>>>,
    /// The hosts that a shard was read from over the network.
    read: Vec<usize>,
    /// Which of the requests that change something fails, counted from now.
    fault: Option<(usize, Fault)>,
}

struct Cluster {
    dirs: Vec<TempDir>,
    stores: Vec<WalStore>,
    network: Mutex<Network>,
    crashed: Notify,
}

/// The cluster as the node with this number reaches it.
struct Seat<'a>(&'a Cluster, usize);

fn host(node: usize) -> HostId {
    HostId([u8::try_from(node).unwrap() + 1; 32])
}

fn digest(record: &[u8]) -> Digest32 {
    Digest32(*blake3::hash(record).as_bytes())
}

/// `len` bytes that no other `seed` gives, and that do not repeat.
fn record(seed: usize, len: usize) -> Vec<u8> {
    let mut bytes = vec![0; len];
    let mut hasher = blake3::Hasher::new();
    hasher.update(&seed.to_le_bytes());
    hasher.finalize_xof().fill(&mut bytes);
    bytes
}

/// A time at which everything stored so far has the age `ms` or a little more.
fn after(ms: u64) -> BootTime {
    BootTime::now().saturating_add_ms(ms)
}

fn aged() -> BootTime {
    after(POLICY.compact_after_ms)
}

#[async_trait]
impl WalPeers for Seat<'_> {
    async fn hosts(&self) -> Vec<HostId> {
        let network = self.0.network.lock().unwrap();
        let others = (0..self.0.stores.len()).filter(|node| *node != self.1);
        others
            .filter(|node| network.lists_all || !network.down.contains(node))
            .map(host)
            .collect()
    }

    async fn is_metered(&self, other: HostId) -> bool {
        let network = self.0.network.lock().unwrap();
        network.metered.iter().any(|node| host(*node) == other)
    }

    async fn fault_domains(&self) -> FaultDomains {
        let network = self.0.network.lock().unwrap();
        let named = network.domains.iter().enumerate();
        named
            .map(|(node, names)| (host(node), names.clone()))
            .collect()
    }

    async fn call(&self, to: HostId, request: WalRequest) -> FabricResult<WalAnswer> {
        let Self(cluster, from) = self;
        let node = (0..cluster.stores.len()).find(|node| host(*node) == to);
        let node = node.expect("only hosts of the cluster are called");
        let changes = !matches!(
            request,
            WalRequest::ReadShard { .. }
                | WalRequest::Compacted(_)
                | WalRequest::Replaced(_)
                | WalRequest::WholeShards { .. }
        );
        let fault = {
            let mut network = cluster.network.lock().unwrap();
            if matches!(request, WalRequest::Land(_)) {
                network.copied.push(node);
            }
            if matches!(request, WalRequest::PutShard { .. }) {
                network.sent.push(node);
            }
            if network.down.contains(&node) || network.down.contains(from) {
                return Err(FabricError::Transport("down".into()));
            }
            if network.metered.contains(&node) && matches!(request, WalRequest::Compacted(_)) {
                return Err(FabricError::Denied("metered".into()));
            }
            if matches!(request, WalRequest::ReadShard { .. }) {
                network.read.push(node);
            }
            if matches!(request, WalRequest::PutShard { .. }) && network.full == Some(node) {
                return Err(FabricError::Transport("no space".into()));
            }
            match network.fault {
                Some((0, fault)) if changes => {
                    network.fault = None;
                    Some(fault)
                }
                Some((left, fault)) if changes => {
                    network.fault = Some((left - 1, fault));
                    None
                }
                _ => None,
            }
        };
        if fault == Some(Fault::Refused) {
            return Err(FabricError::Denied("refused".into()));
        }
        if fault != Some(Fault::CrashBefore) {
            let answer = cluster.stores[node].serve(host(*from), request);
            match fault {
                None => return answer,
                Some(Fault::AnswerLost) => {
                    return Err(FabricError::Transport("the answer is lost".into()));
                }
                Some(_) => {}
            }
        }
        cluster.crashed.notify_one();
        std::future::pending().await
    }
}

impl Cluster {
    fn new(nodes: usize) -> Self {
        let dirs: Vec<_> = (0..nodes).map(|_| TempDir::new().unwrap()).collect();
        let stores = dirs.iter().enumerate();
        let stores = stores.map(|(node, dir)| WalStore::open(dir, host(node), POLICY).unwrap());
        Self {
            stores: stores.collect(),
            dirs,
            network: Mutex::default(),
            crashed: Notify::new(),
        }
    }

    fn reopen(&mut self, node: usize) {
        self.stores[node] = WalStore::open(&self.dirs[node], host(node), POLICY).unwrap();
    }

    /// The hosts that a shard was sent to since the last call.
    fn take_sent(&self) -> Vec<usize> {
        std::mem::take(&mut self.network.lock().unwrap().sent)
    }

    fn set_down(&self, nodes: &[usize]) {
        self.network.lock().unwrap().down = nodes.iter().copied().collect();
    }

    /// Give each host its domains, one name for each level. An empty name is one that the host does not say.
    fn set_domains<const LEVELS: usize>(&self, names_of: impl Fn(usize) -> [String; LEVELS]) {
        let names = (0..self.stores.len()).map(|node| {
            let names = names_of(node).into_iter();
            names
                .map(|name| Some(name).filter(|n| !n.is_empty()))
                .collect()
        });
        self.network.lock().unwrap().domains = names.collect();
    }

    /// The hosts of each domain, of every level.
    fn domains(&self) -> Vec<Vec<usize>> {
        let mut domains: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
        let network = self.network.lock().unwrap();
        for (node, names) in network.domains.iter().enumerate() {
            for (level, name) in names.iter().enumerate() {
                if let Some(name) = name {
                    let hosts = domains.entry((level, name.clone())).or_default();
                    hosts.push(node);
                }
            }
        }
        domains.into_values().collect()
    }

    /// The hosts that have each file of `part`.
    fn holders(&self, part: &str) -> Vec<BTreeSet<usize>> {
        let mut holders: BTreeMap<_, BTreeSet<usize>> = BTreeMap::new();
        for node in 0..self.stores.len() {
            for file in self.files(node, part) {
                let name = file.file_name().unwrap().to_owned();
                holders.entry(name).or_default().insert(node);
            }
        }
        holders.into_values().collect()
    }

    /// Fails if a stripe has more than `PARITY` shards in one domain.
    fn assert_stripes_are_spread(&self, when: &str) {
        for hosts in self.holders("shards") {
            for domain in self.domains() {
                let shards = domain.iter().filter(|node| hosts.contains(node)).count();
                assert!(shards <= PARITY, "{hosts:?} with {domain:?} {when}");
            }
        }
    }

    /// Reads every record with each domain down as a whole.
    async fn assert_survives_each_domain(&self, records: &[Vec<u8>], when: &str) {
        for domain in self.domains() {
            self.set_down(&domain);
            let when = format!("{when} without the domain {domain:?}");
            self.assert_readable(records, &when).await;
        }
        self.set_down(&[]);
    }

    async fn store(&self, node: usize, records: &[Vec<u8>]) -> usize {
        let records: Vec<_> = records.iter().map(Vec::as_slice).collect();
        let seat = Seat(self, node);
        self.stores[node].store(&seat, &records).await.unwrap()
    }

    async fn compact(&self, node: usize, now: BootTime) -> Compaction {
        let seat = Seat(self, node);
        self.stores[node].compact(&seat, now).await.unwrap()
    }

    /// A pass on every host, twice, because a host can only release what another has coded.
    async fn compact_all(&self, now: BootTime) {
        for _ in 0..2 {
            for node in 0..self.stores.len() {
                self.compact(node, now).await;
            }
        }
    }

    async fn repair(&self, node: usize, look: Look, now: BootTime) -> Repair {
        let seat = Seat(self, node);
        self.stores[node].repair(&seat, look, now).await.unwrap()
    }

    /// A pass on every host that is up, twice, because a host can only drop what another has replaced. Returns the sum of the first.
    async fn repair_all(&self, look: Look) -> Repair {
        let mut sum = Repair::default();
        for round in 0..2 {
            for node in 0..self.stores.len() {
                if self.network.lock().unwrap().down.contains(&node) {
                    continue;
                }
                let done = self.repair(node, look, BootTime::now()).await;
                if round == 0 {
                    sum.restored += done.restored;
                    sum.replaced += done.replaced;
                    sum.waiting += done.waiting;
                    sum.unreadable += done.unreadable;
                }
            }
        }
        sum
    }

    /// Spread stripes from every host that is up. Returns how many.
    async fn spread_all(&self) -> usize {
        let mut sum = 0;
        for node in 0..self.stores.len() {
            if !self.network.lock().unwrap().down.contains(&node) {
                sum += self.stores[node]
                    .spread_stripes(&Seat(self, node), MANY)
                    .await
                    .unwrap();
            }
        }
        sum
    }

    /// The record as the hosts that are up can give it, whichever of them has the index.
    async fn read(&self, wanted: Digest32) -> Option<Vec<u8>> {
        for node in 0..self.stores.len() {
            if self.network.lock().unwrap().down.contains(&node) {
                continue;
            }
            if let Ok(record) = self.stores[node].read(&Seat(self, node), wanted).await {
                return Some(record);
            }
        }
        None
    }

    async fn assert_readable(&self, records: &[Vec<u8>], when: &str) {
        for record in records {
            let read = self.read(digest(record)).await;
            assert!(read.as_ref() == Some(record), "a record is lost {when}");
        }
    }

    /// Reads every record with each set of `PARITY` hosts down.
    async fn assert_survives_any_loss(&self, records: &[Vec<u8>], when: &str) {
        for first in 0..self.stores.len() {
            for second in first + 1..self.stores.len() {
                self.set_down(&[first, second]);
                let when = format!("{when} without hosts {first} and {second}");
                self.assert_readable(records, &when).await;
            }
        }
        self.set_down(&[]);
    }

    fn files(&self, node: usize, part: &str) -> Vec<PathBuf> {
        let dir = self.dirs[node].path().join("wal").join(part);
        let files = fs::read_dir(dir).unwrap();
        files.map(|file| file.unwrap().path()).collect()
    }

    /// How many files of `part` there are on all hosts.
    fn count(&self, part: &str) -> usize {
        (0..self.stores.len())
            .map(|node| self.files(node, part).len())
            .sum()
    }

    fn counts(&self) -> [usize; 4] {
        PARTS.map(|part| self.count(part))
    }

    fn stored_bytes(&self) -> u64 {
        let stores = self.stores.iter();
        stores
            .map(|store| store.stored_bytes().unwrap().total())
            .sum()
    }
}

fn small_records(count: usize) -> Vec<Vec<u8>> {
    (0..count).map(|seed| record(seed, 4096 - seed)).collect()
}

#[tokio::test]
async fn a_small_write_lands_as_whole_copies_on_1_plus_m_hosts() {
    let cluster = Cluster::new(5);
    let records = small_records(3);
    assert_eq!(cluster.store(0, &records).await, PARITY);
    assert_eq!(cluster.counts(), [1 + PARITY, 0, 0, 0]);
    cluster
        .assert_survives_any_loss(&records, "before the compaction")
        .await;
}

#[tokio::test]
async fn a_write_from_the_threshold_up_becomes_a_stripe_at_once() {
    let cluster = Cluster::new(5);
    let below = vec![record(0, RS_STRIPE_THRESHOLD - 1)];
    cluster.store(0, &below).await;
    assert_eq!(cluster.counts(), [1 + PARITY, 0, 0, 0]);

    let cluster = Cluster::new(5);
    let from = vec![record(0, RS_STRIPE_THRESHOLD - 7), record(1, 7)];
    assert_eq!(cluster.store(0, &from).await, 4);
    assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);
    cluster.assert_survives_any_loss(&from, "as a stripe").await;
}

#[tokio::test]
async fn a_write_longer_than_a_stripe_is_split_and_reads_back() {
    let cluster = Cluster::new(5);
    let records: Vec<_> = (0..5)
        .map(|seed| record(seed, STRIPE_BYTES / 2 - seed))
        .collect();
    cluster.store(0, &records).await;
    assert_eq!(cluster.count("journal"), 0);
    cluster
        .assert_survives_any_loss(&records, "as stripes")
        .await;
}

#[tokio::test]
async fn aged_entries_are_compacted_into_a_stripe_and_their_copies_go() {
    let cluster = Cluster::new(5);
    let mut records = Vec::new();
    for seed in 0..6 {
        let one = vec![record(seed, 5000 + seed)];
        cluster.store(0, &one).await;
        records.extend(one);
    }
    // Nothing is due yet.
    let early = cluster.compact(0, BootTime::now()).await;
    assert_eq!(early, Compaction::default());
    assert_eq!(cluster.counts(), [6 * (1 + PARITY), 0, 0, 0]);

    cluster.compact_all(aged()).await;
    assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);
    cluster
        .assert_survives_any_loss(&records, "after the compaction")
        .await;
}

#[tokio::test]
async fn entries_that_fill_a_stripe_are_compacted_before_they_are_old() {
    let cluster = Cluster::new(5);
    let len = RS_STRIPE_THRESHOLD - 1;
    let in_a_stripe = STRIPE_BYTES / len;
    let records: Vec<_> = (0..=in_a_stripe).map(|seed| record(seed, len)).collect();
    for one in &records {
        cluster.store(0, std::slice::from_ref(one)).await;
    }
    let pass = cluster.compact(0, BootTime::now()).await;
    assert_eq!((pass.stripes, pass.released), (1, in_a_stripe));
    // The one entry that does not fill a stripe waits for others.
    assert_eq!(cluster.files(0, "journal").len(), 1);
    cluster
        .assert_readable(&records, "after the compaction")
        .await;
}

#[tokio::test]
async fn compaction_over_ten_hosts_stores_about_five_quarters_of_the_data() {
    let cluster = Cluster::new(10);
    let len = 64 * 1024;
    let records: Vec<_> = (0..STRIPE_BYTES / len)
        .map(|seed| record(seed, len))
        .collect();
    for one in &records {
        cluster.store(0, std::slice::from_ref(one)).await;
    }
    let data = u64::try_from(STRIPE_BYTES).unwrap();
    assert!(cluster.stored_bytes() >= 3 * data);
    cluster.compact_all(aged()).await;
    let stored = cluster.stored_bytes();
    // (8, 2) is 1.25. The rest, below 1/100, is the index and the headers of the files.
    assert!(
        stored * 100 >= data * 125 && stored * 100 < data * 126,
        "{stored} bytes for {data} bytes of data"
    );
}

/// Every request of a pass that changes another host fails in every way, one in each run.
#[tokio::test]
async fn no_step_of_a_pass_that_fails_loses_a_record() {
    let faults = [
        Fault::Refused,
        Fault::AnswerLost,
        Fault::CrashBefore,
        Fault::CrashAfter,
    ];
    for nodes in [4, 5] {
        for fault in faults {
            for step in 0.. {
                let mut cluster = Cluster::new(nodes);
                let records = small_records(2);
                for one in &records {
                    cluster.store(0, std::slice::from_ref(one)).await;
                }
                cluster.network.lock().unwrap().fault = Some((step, fault));
                let crashed = tokio::select! {
                    biased;
                    pass = cluster.compact(0, aged()) => { let _ = pass; false }
                    () = cluster.crashed.notified() => true,
                };
                let all_steps_done = cluster.network.lock().unwrap().fault.take().is_some();
                if crashed {
                    cluster.reopen(0);
                }
                let when = format!("after {fault:?} of step {step} with {nodes} hosts");
                cluster.assert_survives_any_loss(&records, &when).await;

                // The others release only what is durable, whatever they see now.
                for node in 1..nodes {
                    cluster.compact(node, aged()).await;
                }
                let when = format!("{when} and a pass on the other hosts");
                cluster.assert_survives_any_loss(&records, &when).await;

                cluster.compact_all(aged()).await;
                let [journal, shards, index, unfinished] = cluster.counts();
                assert_eq!((journal, unfinished), (0, 0), "{when}");
                // One stripe, of as many hosts as took a part, and nothing of the one that failed.
                assert_eq!(index, 1 + PARITY, "{when}");
                assert!(shards == nodes || shards == nodes - 1, "{shards} {when}");
                cluster.assert_survives_any_loss(&records, &when).await;
                if all_steps_done {
                    assert!(
                        step > nodes,
                        "a pass has a request for each shard and index"
                    );
                    break;
                }
            }
        }
    }
}

#[tokio::test]
async fn a_host_without_space_does_not_stop_the_compaction() {
    let cluster = Cluster::new(6);
    let records = small_records(1);
    cluster.store(0, &records).await;
    cluster.network.lock().unwrap().full = Some(3);
    cluster.compact_all(aged()).await;
    assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);
    assert!(cluster.files(3, "shards").is_empty());
}

#[tokio::test]
async fn a_pass_with_too_few_hosts_offers_a_shard_only_to_the_one_that_refused_before() {
    let cluster = Cluster::new(4);
    let records = small_records(1);
    cluster.store(0, &records).await;
    cluster.network.lock().unwrap().full = Some(3);
    cluster.compact(0, aged()).await;
    cluster.take_sent();
    // Each pass ranks the hosts in another order.
    for _ in 0..8 {
        let pass = cluster.compact(0, aged()).await;
        assert_eq!((pass.stripes, pass.waiting), (0, 1));
        assert_eq!(cluster.take_sent(), [3]);
    }

    cluster.network.lock().unwrap().full = None;
    assert_eq!(cluster.compact(0, aged()).await.stripes, 1);
    cluster
        .assert_survives_any_loss(&records, "once it takes shards again")
        .await;
}

#[tokio::test]
async fn copies_stay_while_there_are_too_few_hosts_for_a_stripe() {
    let cluster = Cluster::new(4);
    let records = small_records(1);
    cluster.store(0, &records).await;
    cluster.set_down(&[1]);
    let pass = cluster.compact(0, aged()).await;
    assert_eq!((pass.stripes, pass.released, pass.waiting), (0, 0, 1));
    cluster.assert_readable(&records, "with three hosts").await;
    assert_eq!(cluster.count("shards"), 0);

    cluster.set_down(&[]);
    cluster.compact_all(aged()).await;
    assert_eq!(cluster.counts(), [0, 4, 1 + PARITY, 0]);
}

#[tokio::test]
async fn copies_that_were_too_few_are_made_up_for() {
    let cluster = Cluster::new(4);
    let records = small_records(1);
    cluster.set_down(&[1, 2, 3]);
    assert_eq!(cluster.store(0, &records).await, 0);
    cluster.set_down(&[]);
    assert_eq!(cluster.compact(0, BootTime::now()).await.copied, PARITY);
    assert_eq!(cluster.store(0, &records).await, PARITY);
    assert_eq!(cluster.count("journal"), 1 + PARITY);
    cluster
        .assert_survives_any_loss(&records, "after the copies")
        .await;
}

#[tokio::test]
async fn a_holder_compacts_for_a_writer_that_is_gone_and_that_releases_when_it_returns() {
    let cluster = Cluster::new(6);
    let records = small_records(2);
    cluster.store(0, &records).await;
    cluster.set_down(&[0]);
    cluster.compact_all(aged()).await;
    assert_eq!(cluster.count("shards"), 0, "the writer can still return");

    cluster.compact_all(after(POLICY.take_over_after_ms)).await;
    assert_eq!(cluster.counts(), [1, 5, 1 + PARITY, 0]);
    assert_eq!(cluster.files(0, "journal").len(), 1);

    cluster.set_down(&[]);
    cluster.compact_all(after(POLICY.take_over_after_ms)).await;
    assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);
    cluster
        .assert_survives_any_loss(&records, "after the takeover")
        .await;
}

#[tokio::test]
async fn a_store_that_opens_again_has_its_entries_and_stripes() {
    let mut cluster = Cluster::new(5);
    let striped = vec![record(0, RS_STRIPE_THRESHOLD)];
    let small = small_records(1);
    cluster.store(0, &striped).await;
    cluster.store(0, &small).await;
    let before = cluster.counts();
    for node in 0..5 {
        cluster.reopen(node);
    }
    cluster
        .assert_survives_any_loss(&striped, "after a restart")
        .await;
    cluster
        .assert_survives_any_loss(&small, "after a restart")
        .await;
    // Both are known, so neither is stored again.
    assert_eq!(cluster.store(0, &striped).await, 4);
    assert_eq!(cluster.store(0, &small).await, PARITY);
    assert_eq!(cluster.counts(), before);
}

#[tokio::test]
async fn a_damaged_shard_is_made_up_for_from_the_others() {
    let cluster = Cluster::new(5);
    let records = vec![record(0, RS_STRIPE_THRESHOLD)];
    cluster.store(0, &records).await;
    for node in [0, 1] {
        let file = &cluster.files(node, "shards")[0];
        let mut bytes = fs::read(file).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(file, bytes).unwrap();
    }
    cluster
        .assert_readable(&records, "with two damaged shards")
        .await;
}

#[tokio::test]
async fn a_damaged_entry_does_not_stop_the_compaction_of_the_others() {
    let cluster = Cluster::new(5);
    let records = small_records(2);
    cluster.store(0, &records[..1]).await;
    let damaged = cluster.files(0, "journal").remove(0);
    cluster.store(0, &records[1..]).await;
    let mut bytes = fs::read(&damaged).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    fs::write(&damaged, bytes).unwrap();

    let pass = cluster.compact(0, aged()).await;
    assert_eq!((pass.stripes, pass.released, pass.damaged), (1, 1, 1));
    cluster.compact_all(aged()).await;
    assert_eq!(cluster.count("journal"), 1 + PARITY);
    cluster
        .assert_readable(&records, "with a damaged entry")
        .await;
}

#[tokio::test]
async fn a_host_takes_only_what_the_sender_can_say() {
    let cluster = Cluster::new(5);
    let records = vec![record(0, RS_STRIPE_THRESHOLD)];
    cluster.store(0, &records).await;
    let file = &cluster.files(1, "shards")[0];
    let name = file.file_stem().unwrap().to_str().unwrap();
    let stripe = Digest32(*blake3::Hash::from_hex(name).unwrap().as_bytes());
    let data = vec![7; 8];
    let put = |digest| WalRequest::PutShard {
        stripe,
        digest,
        data: data.clone(),
        writer: host(0),
    };
    let served = |from, request| cluster.stores[1].serve(host(from), request);
    // Nobody replaces a shard, and only the writer deletes one.
    assert!(served(0, put(digest(&data))).is_err());
    assert!(served(2, WalRequest::Abandon(stripe)).is_err());
    // The data is not what the digest says.
    assert!(served(0, put(digest(b"other"))).is_err());
    cluster
        .assert_survives_any_loss(&records, "after refused requests")
        .await;
}

#[tokio::test]
async fn an_empty_record_and_one_longer_than_a_stripe_are_refused() {
    let cluster = Cluster::new(3);
    for len in [0, STRIPE_BYTES + 1] {
        let record = vec![1; len];
        let stored = cluster.stores[0]
            .store(&Seat(&cluster, 0), &[&record])
            .await;
        assert!(matches!(stored, Err(FabricError::InvalidState(_))), "{len}");
    }
    assert_eq!(cluster.counts(), [0; 4]);
}

/// Changes the last byte of a file, which is in the data for a shard.
fn damage(file: &PathBuf) {
    let mut bytes = fs::read(file).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    fs::write(file, bytes).unwrap();
}

#[tokio::test]
async fn stripes_without_a_fault_are_left_alone() {
    let cluster = Cluster::new(5);
    let records = vec![record(0, RS_STRIPE_THRESHOLD)];
    cluster.store(0, &records).await;
    for look in [Look::Presence, Look::Contents] {
        assert_eq!(cluster.repair_all(look).await, Repair::default());
    }
    assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);
}

/// A stripe over five hosts has three data shards, so with one lost there are three good ones besides that of any one host.
#[tokio::test]
async fn a_repair_reads_nothing_from_a_metered_host_that_it_can_do_without() {
    for lost in 0..5 {
        for metered in (0..5).filter(|node| *node != lost) {
            let cluster = Cluster::new(5);
            cluster.store(0, &[record(0, RS_STRIPE_THRESHOLD)]).await;
            fs::remove_file(&cluster.files(lost, "shards")[0]).unwrap();
            cluster.network.lock().unwrap().metered = BTreeSet::from([metered]);

            assert_eq!(cluster.repair_all(Look::Presence).await.restored, 1);
            let read = cluster.network.lock().unwrap().read.clone();
            assert!(!read.is_empty() && !read.contains(&metered), "{read:?}");
        }
    }
}

#[tokio::test]
async fn a_repair_reads_from_metered_hosts_what_no_other_host_has() {
    let cluster = Cluster::new(5);
    let records = vec![record(0, RS_STRIPE_THRESHOLD)];
    cluster.store(0, &records).await;
    fs::remove_file(&cluster.files(0, "shards")[0]).unwrap();
    cluster.network.lock().unwrap().metered = (1..5).collect();

    assert_eq!(cluster.repair_all(Look::Presence).await.restored, 1);
    cluster
        .assert_survives_any_loss(&records, "after the repair")
        .await;
}

/// A host with a metered link runs no pass, and it answers all the same.
#[tokio::test]
async fn a_stripe_is_repaired_while_the_link_of_its_writer_is_metered() {
    let cluster = Cluster::new(5);
    cluster.store(0, &[record(0, RS_STRIPE_THRESHOLD)]).await;
    fs::remove_file(&cluster.files(4, "shards")[0]).unwrap();
    cluster.network.lock().unwrap().metered = BTreeSet::from([0]);
    let mut restored = 0;
    for node in 1..5 {
        let done = cluster.repair(node, Look::Presence, BootTime::now()).await;
        restored += done.restored;
    }
    assert_eq!(restored, 1);
}

/// Every two shards, those of the hosts with the index among them.
#[tokio::test]
async fn deleted_and_damaged_shards_are_put_back() {
    for deleted in 0..5 {
        for damaged in 0..5 {
            if deleted == damaged {
                continue;
            }
            let cluster = Cluster::new(5);
            let records = vec![record(0, RS_STRIPE_THRESHOLD)];
            cluster.store(0, &records).await;
            fs::remove_file(&cluster.files(deleted, "shards")[0]).unwrap();
            damage(&cluster.files(damaged, "shards")[0]);

            // Without a read of the shards only the deleted one is seen.
            assert_eq!(cluster.repair_all(Look::Presence).await.restored, 1);
            assert_eq!(cluster.repair_all(Look::Contents).await.restored, 1);
            assert_eq!(cluster.repair_all(Look::Contents).await, Repair::default());
            assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);
            let when = format!("after the repair of {deleted} and {damaged}");
            cluster.assert_survives_any_loss(&records, &when).await;
        }
    }
}

#[tokio::test]
async fn a_stripe_is_written_again_without_the_host_that_is_gone() {
    for gone in 0..5 {
        let cluster = Cluster::new(5);
        let records = vec![record(0, RS_STRIPE_THRESHOLD), record(1, 100)];
        cluster.store(0, &records).await;
        cluster.set_down(&[gone]);
        let done = cluster.repair_all(Look::Presence).await;
        assert_eq!((done.replaced, done.waiting), (1, 0), "without {gone}");

        // Any two of the hosts that are left can go now.
        let left: Vec<_> = (0..5).filter(|node| *node != gone).collect();
        for first in &left {
            for second in left.iter().filter(|second| *second > first) {
                cluster.set_down(&[gone, *first, *second]);
                let when = format!("without {gone}, {first} and {second}");
                cluster.assert_readable(&records, &when).await;
            }
        }

        // The host that returns drops its parts, and nothing is repaired twice.
        cluster.set_down(&[]);
        let done = cluster.repair_all(Look::Contents).await;
        assert_eq!((done.replaced, done.restored), (0, 0), "{gone} returns");
        assert_eq!(cluster.counts(), [0, 4, 1 + PARITY, 0], "{gone} returns");
        cluster
            .assert_survives_any_loss(&records, "after the return")
            .await;
    }
}

#[tokio::test]
async fn a_repaired_stripe_still_stands_for_the_entries_of_an_absent_holder() {
    let cluster = Cluster::new(5);
    let records = small_records(2);
    cluster.store(0, &records).await;
    let holder = (1..5).find(|node| !cluster.files(*node, "journal").is_empty());
    let holder = holder.unwrap();
    cluster.set_down(&[holder]);
    cluster.compact(0, aged()).await;
    cluster.set_down(&[0, holder]);
    // Three hosts are too few for a stripe, so the shards stay as they are.
    let done = cluster.repair_all(Look::Presence).await;
    assert_eq!((done.replaced, done.waiting), (0, 1));

    let gone_again = (1..5).find(|node| *node != holder).unwrap();
    cluster.set_down(&[gone_again]);
    assert_eq!(cluster.repair_all(Look::Presence).await.replaced, 1);
    cluster.set_down(&[]);
    cluster.repair_all(Look::Presence).await;
    cluster.compact_all(aged()).await;
    assert_eq!(cluster.counts(), [0, 4, 1 + PARITY, 0]);
    cluster
        .assert_survives_any_loss(&records, "after the repair")
        .await;
}

#[tokio::test]
async fn a_shard_that_its_host_does_not_take_back_goes_to_other_hosts() {
    let cluster = Cluster::new(5);
    let records = vec![record(0, RS_STRIPE_THRESHOLD)];
    cluster.store(0, &records).await;
    fs::remove_file(&cluster.files(3, "shards")[0]).unwrap();
    cluster.network.lock().unwrap().full = Some(3);
    assert_eq!(cluster.repair_all(Look::Presence).await.replaced, 1);
    assert_eq!(cluster.counts(), [0, 4, 1 + PARITY, 0]);
    assert!(cluster.files(3, "shards").is_empty());
    cluster
        .assert_survives_any_loss(&records, "after the repair")
        .await;
}

#[tokio::test]
async fn a_repair_offers_a_host_that_refuses_one_shard_for_each_pass() {
    let cluster = Cluster::new(4);
    let records: Vec<_> = (0..3)
        .map(|seed| record(seed, RS_STRIPE_THRESHOLD))
        .collect();
    for record in &records {
        cluster.store(0, std::slice::from_ref(record)).await;
    }
    for shard in cluster.files(3, "shards") {
        fs::remove_file(shard).unwrap();
    }
    cluster.network.lock().unwrap().full = Some(3);
    cluster.take_sent();
    for _ in 0..2 {
        let pass = cluster.repair(0, Look::Presence, BootTime::now()).await;
        assert_eq!((pass.restored, pass.waiting), (0, 3));
        assert_eq!(cluster.take_sent(), [3]);
    }
    cluster
        .assert_readable(&records, "while a host refuses")
        .await;

    cluster.network.lock().unwrap().full = None;
    let pass = cluster.repair(0, Look::Presence, BootTime::now()).await;
    assert_eq!((pass.restored, pass.waiting), (3, 0));
}

#[tokio::test]
async fn a_stripe_with_too_few_shards_is_kept_until_its_hosts_return() {
    let cluster = Cluster::new(5);
    let records = vec![record(0, RS_STRIPE_THRESHOLD)];
    cluster.store(0, &records).await;
    let before = cluster.counts();
    cluster.set_down(&[2, 3, 4]);
    let done = cluster.repair_all(Look::Contents).await;
    assert_eq!(done.replaced + done.restored, 0);
    assert_eq!(cluster.counts(), before);
    cluster.set_down(&[]);
    assert_eq!(cluster.repair_all(Look::Contents).await, Repair::default());
    cluster
        .assert_survives_any_loss(&records, "after the return")
        .await;
}

/// The requests of a repair that change another host fail in every way, one in each run.
#[tokio::test]
async fn no_step_of_a_repair_that_fails_loses_a_record() {
    let faults = [
        Fault::Refused,
        Fault::AnswerLost,
        Fault::CrashBefore,
        Fault::CrashAfter,
    ];
    for fault in faults {
        for step in 0.. {
            // Six hosts, so that five are left, and one of them can refuse.
            let mut cluster = Cluster::new(6);
            let records = vec![record(0, RS_STRIPE_THRESHOLD)];
            cluster.store(0, &records).await;
            cluster.set_down(&[5]);
            cluster.network.lock().unwrap().fault = Some((step, fault));
            let crashed = tokio::select! {
                biased;
                _ = cluster.repair(0, Look::Presence, BootTime::now()) => false,
                () = cluster.crashed.notified() => true,
            };
            let all_steps_done = cluster.network.lock().unwrap().fault.take().is_some();
            if crashed {
                cluster.reopen(0);
            }
            let when = format!("after {fault:?} of step {step}");
            cluster.assert_readable(&records, &when).await;
            for node in 1..5 {
                cluster.repair(node, Look::Presence, BootTime::now()).await;
            }
            cluster.assert_readable(&records, &when).await;

            cluster.set_down(&[]);
            // The pass of the compaction deletes what an unfinished stripe left.
            cluster.compact_all(aged()).await;
            cluster.repair_all(Look::Contents).await;
            let [_, shards, index, unfinished] = cluster.counts();
            assert_eq!((index, unfinished), (1 + PARITY, 0), "{when}");
            assert!((4..=6).contains(&shards), "{shards} {when}");
            cluster.assert_survives_any_loss(&records, &when).await;
            if all_steps_done {
                assert!(step > 5, "a repair has a request for each shard and index");
                break;
            }
        }
    }
}

/// Enough records, each a stripe or an entry of its own, that an order by hash alone would break any rule on their hosts.
const MANY: usize = 16;

/// Store `MANY` small records, each as an entry of its own.
async fn store_many(cluster: &Cluster) -> Vec<Vec<u8>> {
    let records = small_records(MANY);
    for one in &records {
        cluster.store(0, std::slice::from_ref(one)).await;
    }
    records
}

/// Store `MANY` records that are each a stripe at once.
async fn store_many_stripes(cluster: &Cluster) -> Vec<Vec<u8>> {
    let records: Vec<_> = (0..MANY)
        .map(|seed| record(seed, RS_STRIPE_THRESHOLD))
        .collect();
    for one in &records {
        cluster.store(0, std::slice::from_ref(one)).await;
    }
    records
}

/// Twelve hosts, of which 10 and 11 are in the sites of 0 and 1.
fn ten_sites(node: usize) -> [String; 1] {
    [format!("site {}", node % 10)]
}

/// `count` hosts in the first site, and the others in the second.
fn two_sites(count: usize) -> impl Fn(usize) -> [String; 1] {
    move |node| [if node < count { "first" } else { "second" }.into()]
}

#[tokio::test]
async fn no_two_shards_share_a_domain_while_another_one_is_free() {
    let cluster = Cluster::new(12);
    cluster.set_domains(ten_sites);
    store_many_stripes(&cluster).await;
    let stripes = cluster.holders("shards");
    assert_eq!(stripes.len(), MANY);
    for hosts in stripes {
        let sites: BTreeSet<_> = hosts.iter().map(|node| ten_sites(*node)).collect();
        assert_eq!((hosts.len(), sites.len()), (10, 10), "{hosts:?}");
    }
}

#[tokio::test]
async fn the_copies_of_an_entry_go_to_as_many_domains() {
    let cluster = Cluster::new(6);
    let site_of = |node: usize| [format!("site {}", node / 2)];
    cluster.set_domains(site_of);
    let records = store_many(&cluster).await;
    let entries = cluster.holders("journal");
    assert_eq!(entries.len(), MANY);
    for hosts in entries {
        let sites: BTreeSet<_> = hosts.iter().map(|node| site_of(*node)).collect();
        assert_eq!((hosts.len(), sites.len()), (3, 3), "{hosts:?}");
    }
    cluster
        .assert_survives_each_domain(&records, "as copies")
        .await;
}

/// The power feeds here go across the sites, so neither level follows from the other.
#[tokio::test]
async fn data_survives_the_loss_of_any_one_domain_before_and_after_the_compaction() {
    let cluster = Cluster::new(9);
    cluster.set_domains(|node| [format!("site {}", node / 3), format!("feed {}", node % 3)]);
    let mut records = store_many(&cluster).await;
    cluster
        .assert_survives_each_domain(&records, "before the compaction")
        .await;

    cluster.compact_all(aged()).await;
    records.extend(store_many_stripes(&cluster).await);
    assert_eq!(cluster.count("journal"), 0);
    cluster.assert_stripes_are_spread("after the compaction");
    cluster
        .assert_survives_each_domain(&records, "after the compaction")
        .await;
    cluster
        .assert_survives_any_loss(&records, "after the compaction")
        .await;
}

/// Two shards in a site with five hosts and two in one with two are a `(2, 2)` stripe. With one host in the second site there is none, and the copies stay.
#[tokio::test]
async fn too_few_domains_make_a_stripe_smaller_and_then_keep_the_copies() {
    let cluster = Cluster::new(7);
    cluster.set_domains(two_sites(5));
    let mut records = store_many(&cluster).await;
    cluster.compact_all(aged()).await;
    records.extend(store_many_stripes(&cluster).await);
    assert_eq!(cluster.count("journal"), 0);
    for hosts in cluster.holders("shards") {
        assert_eq!(hosts.len(), 4, "{hosts:?}");
    }
    cluster
        .assert_survives_each_domain(&records, "as small stripes")
        .await;

    let cluster = Cluster::new(6);
    cluster.set_domains(two_sites(5));
    let mut records = store_many(&cluster).await;
    let pass = cluster.compact(0, aged()).await;
    assert_eq!((pass.stripes, pass.waiting), (0, MANY));
    let large = vec![record(MANY, RS_STRIPE_THRESHOLD)];
    assert_eq!(cluster.store(0, &large).await, PARITY);
    records.extend(large);
    assert_eq!(cluster.counts(), [(MANY + 1) * (1 + PARITY), 0, 0, 0]);
    cluster
        .assert_survives_each_domain(&records, "as copies")
        .await;
}

#[tokio::test]
async fn a_domain_of_every_host_and_one_without_a_name_restrict_nothing() {
    let cluster = Cluster::new(5);
    cluster.set_domains(two_sites(5));
    cluster.store(0, &[record(0, RS_STRIPE_THRESHOLD)]).await;
    assert_eq!(cluster.counts(), [0, 5, 1 + PARITY, 0]);

    // Three hosts say the same name, and four say none.
    let cluster = Cluster::new(7);
    cluster.set_domains(|node| [if node < 3 { "first" } else { "" }.into()]);
    store_many_stripes(&cluster).await;
    for hosts in cluster.holders("shards") {
        assert_eq!(hosts.len(), 6, "{hosts:?}");
    }
    cluster.assert_stripes_are_spread("with hosts that say no name");
}

#[tokio::test]
async fn the_compaction_waits_for_a_domain_that_is_down_but_not_for_a_metered_one() {
    let cluster = Cluster::new(6);
    cluster.set_domains(two_sites(5));
    let records = store_many(&cluster).await;
    cluster.set_down(&[5]);
    let pass = cluster.compact(0, aged()).await;
    assert_eq!((pass.stripes, pass.waiting), (0, MANY));

    cluster.set_down(&[]);
    cluster.network.lock().unwrap().metered = BTreeSet::from([5]);
    assert!(cluster.compact(0, aged()).await.stripes > 0);
    for hosts in cluster.holders("shards") {
        assert_eq!(hosts, (0..5).collect(), "{hosts:?}");
    }
    cluster
        .assert_readable(&records, "after the compaction")
        .await;
}

#[tokio::test]
async fn copies_that_are_all_in_one_domain_get_one_more_when_another_domain_returns() {
    let cluster = Cluster::new(5);
    cluster.set_domains(two_sites(3));
    let records = small_records(1);
    cluster.set_down(&[3, 4]);
    assert_eq!(cluster.store(0, &records).await, PARITY);
    assert_eq!(cluster.compact(0, BootTime::now()).await.copied, 0);

    cluster.set_down(&[]);
    assert_eq!(cluster.compact(0, BootTime::now()).await.copied, 1);
    assert_eq!(cluster.compact(0, BootTime::now()).await.copied, 0);
    cluster
        .assert_survives_each_domain(&records, "after the other site returned")
        .await;
}

#[tokio::test]
async fn a_host_in_the_same_domain_stands_in_for_one_that_refuses() {
    let cluster = Cluster::new(12);
    cluster.set_domains(ten_sites);
    cluster.network.lock().unwrap().full = Some(1);
    for seed in 0..MANY {
        cluster.store(0, &[record(seed, RS_STRIPE_THRESHOLD)]).await;
        let sent = cluster.take_sent();
        // No shard is sent twice, besides the one that was refused.
        assert_eq!(sent.len(), 9 + usize::from(sent.contains(&1)), "{sent:?}");
    }
    for hosts in cluster.holders("shards") {
        let sites: BTreeSet<_> = hosts.iter().map(|node| ten_sites(*node)).collect();
        assert_eq!((hosts.len(), sites.len()), (10, 10), "{hosts:?}");
    }
}

#[tokio::test]
async fn a_repair_chooses_hosts_by_the_same_rule() {
    // Four sites of three hosts, so that a stripe has eight of the twelve.
    let cluster = Cluster::new(12);
    cluster.set_domains(|node| [format!("site {}", node % 4)]);
    let records = store_many_stripes(&cluster).await;
    cluster.set_down(&[1, 2]);
    let done = cluster.repair_all(Look::Presence).await;
    assert!(done.replaced > 0);
    assert_eq!((done.waiting, done.unreadable), (0, 0));
    cluster.set_down(&[]);
    cluster.repair_all(Look::Presence).await;
    cluster.assert_stripes_are_spread("after the repair");
    cluster
        .assert_survives_each_domain(&records, "after the repair")
        .await;
}

/// The stripe has two shards in each site. When the second site is gone for good, any more loss would lose the data, so the shards go to the first site alone.
#[tokio::test]
async fn a_repair_with_too_few_domains_uses_the_hosts_that_are_left() {
    let cluster = Cluster::new(7);
    cluster.set_domains(two_sites(5));
    let records = store_many_stripes(&cluster).await;
    cluster.set_down(&[5, 6]);
    let done = cluster.repair_all(Look::Presence).await;
    assert_eq!((done.replaced, done.waiting), (MANY, 0));
    for first in 0..5 {
        for second in first + 1..5 {
            cluster.set_down(&[5, 6, first, second]);
            let when = format!("without {first}, {second} and the second site");
            cluster.assert_readable(&records, &when).await;
        }
    }
}

/// How often a copy or a shard was sent to `nodes` since the last call.
fn take_asked(cluster: &Cluster, nodes: &[usize]) -> usize {
    let mut network = cluster.network.lock().unwrap();
    let mut asked = std::mem::take(&mut network.copied);
    asked.append(&mut network.sent);
    asked.iter().filter(|node| nodes.contains(node)).count()
}

#[tokio::test]
async fn a_write_does_not_wait_for_a_site_that_was_silent_before() {
    let cluster = Cluster::new(7);
    cluster.set_domains(two_sites(5));
    cluster.network.lock().unwrap().lists_all = true;
    cluster.set_down(&[5, 6]);
    let records = small_records(MANY);
    for (seed, one) in records.iter().enumerate() {
        assert_eq!(cluster.store(0, std::slice::from_ref(one)).await, PARITY);
        let asked = take_asked(&cluster, &[5, 6]);
        assert_eq!(asked, if seed == 0 { 2 } else { 0 }, "write {seed}");
    }
    let large = record(MANY, RS_STRIPE_THRESHOLD);
    assert_eq!(cluster.store(0, &[large]).await, PARITY);
    assert_eq!(take_asked(&cluster, &[5, 6]), 0);

    // The first pass that they answer gives them what they missed, and later writes ask them again.
    cluster.set_down(&[]);
    let pass = cluster.compact(0, BootTime::now()).await;
    assert_eq!(pass.copied, MANY + 1);
    cluster
        .assert_survives_each_domain(&records, "after the site returned")
        .await;
    take_asked(&cluster, &[5, 6]);
    cluster.store(0, &[record(MANY + 1, 100)]).await;
    assert_ne!(take_asked(&cluster, &[5, 6]), 0);

    // A pass that gets no answer spares the next write the wait.
    cluster.set_down(&[5, 6]);
    cluster.compact(0, BootTime::now()).await;
    cluster.store(0, &[record(MANY + 2, 100)]).await;
    assert_eq!(take_asked(&cluster, &[5, 6]), 0);
}

#[tokio::test]
async fn a_silent_host_is_asked_again_for_a_copy_that_no_other_one_takes() {
    let cluster = Cluster::new(3);
    cluster.network.lock().unwrap().lists_all = true;
    cluster.set_down(&[2]);
    assert_eq!(cluster.store(0, &[record(0, 100)]).await, 1);
    cluster.set_down(&[]);
    assert_eq!(cluster.store(0, &[record(1, 100)]).await, PARITY);

    // One of two silent hosts is enough.
    let cluster = Cluster::new(4);
    cluster.set_domains(two_sites(2));
    cluster.network.lock().unwrap().lists_all = true;
    cluster.set_down(&[2, 3]);
    assert_eq!(cluster.store(0, &[record(0, 100)]).await, 1);
    cluster.set_down(&[]);
    take_asked(&cluster, &[2, 3]);
    assert_eq!(cluster.store(0, &[record(1, 100)]).await, PARITY);
    assert_eq!(take_asked(&cluster, &[2, 3]), 1);
}

/// A host whose own link is metered runs no compaction, and nothing else would tell it that the others are back.
#[tokio::test]
async fn a_silent_host_is_asked_again_in_time_without_a_compaction() {
    let mut cluster = Cluster::new(7);
    // With this age, a host counts as silent for no time at all.
    let policy = WalPolicy {
        compact_after_ms: 0,
        ..POLICY
    };
    cluster.stores[0] = WalStore::open(&cluster.dirs[0], host(0), policy).unwrap();
    cluster.set_domains(two_sites(5));
    cluster.network.lock().unwrap().lists_all = true;
    cluster.set_down(&[5, 6]);
    assert_eq!(cluster.store(0, &[record(0, 100)]).await, PARITY);
    cluster.set_down(&[]);
    take_asked(&cluster, &[5, 6]);
    let records = vec![record(1, 100)];
    cluster.store(0, &records).await;
    assert_ne!(take_asked(&cluster, &[5, 6]), 0);
    cluster
        .assert_survives_each_domain(&records, "after the site returned")
        .await;
}

/// The second site is away for so long that its shards are made up for at the first, and then it returns.
#[tokio::test]
async fn stripes_that_a_repair_put_at_one_site_are_spread_when_the_other_returns() {
    let cluster = Cluster::new(7);
    cluster.set_domains(two_sites(5));
    let records = store_many_stripes(&cluster).await;
    cluster.set_down(&[5, 6]);
    assert_eq!(cluster.repair_all(Look::Presence).await.replaced, MANY);
    let moved = || {
        let mut network = cluster.network.lock().unwrap();
        (
            std::mem::take(&mut network.read),
            std::mem::take(&mut network.sent),
        )
    };
    moved();
    // No pass can do better while the site is away or takes no data, and none moves a shard to find that out.
    assert_eq!(cluster.spread_all().await, 0);
    assert_eq!(moved(), (vec![], vec![]));
    cluster.set_down(&[]);
    cluster.network.lock().unwrap().metered = BTreeSet::from([5, 6]);
    assert_eq!(cluster.spread_all().await, 0);
    assert_eq!(moved(), (vec![], vec![]));
    // One host of the site is not enough, and a new stripe that breaks the rule too is no better.
    cluster.network.lock().unwrap().metered.clear();
    cluster.network.lock().unwrap().full = Some(6);
    assert_eq!(cluster.spread_all().await, 0);

    cluster.network.lock().unwrap().full = None;
    assert_eq!(cluster.spread_all().await, MANY);
    cluster.assert_stripes_are_spread("after the site returned");
    cluster
        .assert_survives_each_domain(&records, "after the site returned")
        .await;
    cluster
        .assert_survives_any_loss(&records, "after the site returned")
        .await;
    // Nothing of the old stripes is left after one more pass, and there is nothing more to do.
    assert_eq!(cluster.spread_all().await, 0);
    assert_eq!(cluster.counts(), [0, 4 * MANY, (1 + PARITY) * MANY, 0]);
    assert_eq!(cluster.repair_all(Look::Contents).await, Repair::default());
}

#[tokio::test]
async fn stripes_from_before_the_names_are_spread_a_few_at_a_time() {
    let cluster = Cluster::new(7);
    let records = store_many_stripes(&cluster).await;
    fs::remove_file(cluster.files(1, "shards").remove(0)).unwrap();
    cluster.set_domains(two_sites(5));
    let seat = Seat(&cluster, 0);
    let spread = |most| cluster.stores[0].spread_stripes(&seat, most);
    // The stripe that lacks a shard is one for the repair.
    let mut left = MANY - 1;
    while left > 0 {
        let done = spread(5).await.unwrap();
        assert_eq!(done, left.min(5));
        left -= done;
        cluster
            .assert_readable(&records, "between two passes")
            .await;
    }
    assert_eq!(spread(5).await.unwrap(), 0);
    let repaired = cluster.repair(0, Look::Presence, BootTime::now()).await;
    assert_eq!(repaired.restored, 1);
    assert_eq!(spread(5).await.unwrap(), 1);
    cluster.spread_all().await;
    cluster.assert_stripes_are_spread("in the end");
}
