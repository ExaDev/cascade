//! Which hosts hold the copies of an entry and the shards of a stripe.
//!
//! Hosts can fail together, because they share a site, a power feed or a storage array. A stripe has at most [`PARITY`] shards in each such domain, so that the loss of one leaves `k`. The copies of an entry go to as many domains as there are, and no rule keeps an entry from being written.

use std::collections::{BTreeMap, BTreeSet};

use fabric_schema::identity::HostId;
use fabric_schema::lease::Digest32;

use super::{MAX_DATA_SHARDS, PARITY};

/// The names of the fault domains of each host, one for each level, and the widest level first for all of them. Two hosts share the domain of a level if both have the same name there. A host shares a level without a name with no other.
pub type FaultDomains = BTreeMap<HostId, Vec<Option<String>>>;

/// The fewest hosts of a stripe. With one less, `k` is 1, and the shards are whole copies.
const FEWEST_HOSTS: usize = PARITY + 2;
const MOST_HOSTS: usize = PARITY + MAX_DATA_SHARDS;

/// What to do with a stripe when there are too few domains for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TooFewDomains {
    /// Do not write it. Its records have whole copies.
    Wait,
    /// Write it with more than [`PARITY`] shards in a domain. For a stripe that has lost shards already, this is better than to leave it so.
    Share,
}

/// The hosts of a new stripe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Plan {
    /// This host, and then the others.
    pub(super) hosts: Vec<HostId>,
    /// How many of them can be in one domain.
    most: usize,
    seed: Digest32,
}

/// The hosts that this one can ask to hold data, and what is known of their domains.
#[derive(Debug, Clone)]
pub(super) struct Candidates {
    this: HostId,
    /// A host that refuses goes from here.
    pub(super) hosts: Vec<HostId>,
    domains: FaultDomains,
    /// The levels at which the known hosts are not all in one domain. At any other level a loss takes every host, wherever the data is.
    levels: Vec<usize>,
}

impl Candidates {
    /// `domains` can have hosts that are not among `hosts`. A domain whose hosts cannot be reached is one all the same.
    pub(super) fn new(this: HostId, hosts: Vec<HostId>, mut domains: FaultDomains) -> Self {
        for host in hosts.iter().chain([&this]) {
            domains.entry(*host).or_default();
        }
        let count = domains.values().map(Vec::len).max().unwrap_or(0);
        let is_split = |level: &usize| {
            let names = domains.values().map(|names| name_at(names, *level));
            let names: BTreeSet<_> = names.collect();
            names.len() > 1 || names.contains(&None)
        };
        let levels = (0..count).filter(is_split).collect();
        Self {
            this,
            hosts,
            domains,
            levels,
        }
    }

    pub(super) fn remove(&mut self, host: HostId) {
        self.hosts.retain(|other| *other != host);
    }

    /// The hosts of a stripe on this host and as many others as it can use. Another `seed` gives others, so that the load spreads. `None` if there are too few.
    pub(super) fn plan(&self, seed: Digest32, too_few: TooFewDomains) -> Option<Plan> {
        let limits: &[usize] = match too_few {
            TooFewDomains::Wait => &[PARITY],
            TooFewDomains::Share => &[PARITY, usize::MAX],
        };
        limits.iter().find_map(|most| {
            let mut hosts = vec![self.this];
            while hosts.len() < MOST_HOSTS {
                let Some(host) = self.next(&self.hosts, &hosts, seed, *most) else {
                    break;
                };
                hosts.push(host);
            }
            (hosts.len() >= FEWEST_HOSTS).then_some(Plan {
                hosts,
                most: *most,
                seed,
            })
        })
    }

    /// A host for a shard of `plan` that another one refused, while `held` hold the other shards or are still to get them.
    pub(super) fn substitute(&self, plan: &Plan, held: &[HostId]) -> Option<HostId> {
        self.next(&self.hosts, held, plan.seed, plan.most)
    }

    /// Whether a stripe on `hosts` has more shards in one domain than it can lose, while there are hosts for one that has not.
    pub(super) fn can_spread(&self, hosts: &[HostId], seed: Digest32) -> bool {
        // Each host is counted with its own domain.
        let is_over = |host: &HostId| self.shared(*host, hosts).iter().any(|n| *n > PARITY);
        hosts.iter().any(is_over) && self.plan(seed, TooFewDomains::Wait).is_some()
    }

    /// Which of `free` gets the next copy of the entry `id`, which `holders` have. `None` if they are enough: `1 + m`, and in more than one domain if there is a host in another one.
    pub(super) fn next_copy(
        &self,
        free: &[HostId],
        holders: &[HostId],
        id: Digest32,
    ) -> Option<HostId> {
        let host = self.next(free, holders, id, usize::MAX)?;
        let with_it: Vec<_> = holders.iter().copied().chain([host]).collect();
        let is_wanted = holders.len() <= PARITY
            || self.levels_in_one_domain(&with_it) < self.levels_in_one_domain(holders);
        is_wanted.then_some(host)
    }

    /// That one of `free` which shares the least with `held`, the widest level first, and among equals the one that `seed` ranks first. No domain gets more than `most` hosts by it.
    fn next(
        &self,
        free: &[HostId],
        held: &[HostId],
        seed: Digest32,
        most: usize,
    ) -> Option<HostId> {
        let free = free.iter().filter(|host| !held.contains(host));
        let ranked = free.map(|host| (self.shared(*host, held), rank(seed, *host), *host));
        ranked
            .filter(|(shared, ..)| shared.iter().all(|hosts| *hosts < most))
            .min()
            .map(|(.., host)| host)
    }

    /// How many of `held` are in the domain of `host`, for each level.
    fn shared(&self, host: HostId, held: &[HostId]) -> Vec<usize> {
        let levels = self.levels.iter();
        levels
            .map(|level| {
                let name = self.name(host, *level);
                let same = held
                    .iter()
                    .filter(|other| name.is_some() && self.name(**other, *level) == name);
                same.count()
            })
            .collect()
    }

    /// The levels at which the loss of one domain takes all of `holders`.
    fn levels_in_one_domain(&self, holders: &[HostId]) -> usize {
        let is_one = |level: &&usize| {
            let names = holders.iter().map(|host| self.name(*host, **level));
            let names: BTreeSet<_> = names.collect();
            names.len() == 1 && !names.contains(&None)
        };
        self.levels.iter().filter(is_one).count()
    }

    fn name(&self, host: HostId, level: usize) -> Option<&str> {
        self.domains
            .get(&host)
            .and_then(|names| name_at(names, level))
    }
}

fn name_at(names: &[Option<String>], level: usize) -> Option<&str> {
    names.get(level)?.as_deref()
}

/// The place of `host` among those that can hold `id`: another one for each id, and the same on every call.
fn rank(id: Digest32, host: HostId) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&id.0);
    hasher.update(&host.0);
    *hasher.finalize().as_bytes()
}
