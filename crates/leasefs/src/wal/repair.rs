//! Finding lost and damaged shards of the stripes, and making up for them.
//!
//! A host that answers without its shard, or with a damaged one, gets the shard again. A host that does not answer can stay away, and there can be no other host without a shard, so its stripe is written again over the hosts that are there, in too few fault domains if there are no others. The new stripe names those that it replaces, and each host then deletes its own parts of them, also one that was away for long.
//!
//! [`WalStore::spread_stripes`] writes a whole stripe again in the same way when it has too many shards in one fault domain. That is a pass of its own, because a stripe that has lost nothing can wait for all other traffic.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use fabric_schema::clock::BootTime;
use fabric_schema::identity::HostId;
use fabric_schema::lease::Digest32;
use fabric_traits::{FabricError, FabricResult};
use minicbor::bytes::ByteVec;

use super::{
    Candidates, Index, PARITY, SHARDS, TooFewDomains, WalAnswer, WalPeers, WalRequest, WalStore,
    file_name, hash, ids_in, to_usize,
};
use crate::distributed::encode_cauchy_rs;

/// How a [`WalStore::repair`] looks for lost shards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Whether each shard is there, which reads none.
    Presence,
    /// Whether the bytes of each shard are still the same, which reads them all from the disks.
    Contents,
}

/// What one call of [`WalStore::repair`] did on this host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Repair {
    /// Shards put back on the host that had lost them.
    pub restored: usize,
    /// Stripes written again, because a host with a shard does not answer.
    pub replaced: usize,
    /// Parts of replaced stripes deleted here.
    pub dropped: usize,
    /// Stripes that lack a shard still, because its host can come back in time or too few hosts took a part of a new stripe.
    pub waiting: usize,
    /// Stripes with fewer than `k` good shards among the hosts that answer. Nothing of them is deleted, since a host can come back.
    pub unreadable: usize,
}

/// Those of `hosts` that take data in the background now.
async fn without_metered(peers: &dyn WalPeers, hosts: &[HostId]) -> Vec<HostId> {
    let mut free = Vec::new();
    for host in hosts {
        if !peers.is_metered(*host).await {
            free.push(*host);
        }
    }
    free
}

/// What is known of the shards of one stripe, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Good,
    /// Its host answers and does not have it whole.
    Lost,
    /// Its host does not answer.
    Away,
}

impl WalStore {
    /// Look at the shards of the stripes that this host knows, and make up for those that are lost.
    ///
    /// Run it on every host whose link is not metered. The first of those among the `m + 1` hosts with the index of a stripe repairs it.
    ///
    /// # Errors
    ///
    /// Only for the files of this host. A host that cannot be reached leaves work for the next call.
    pub async fn repair(
        &self,
        peers: &dyn WalPeers,
        look: Look,
        now: BootTime,
    ) -> FabricResult<Repair> {
        // The compaction writes stripes too, and one that is half written has shards that nobody lost.
        let _one_at_a_time = self.compacting.lock().await;
        let mut done = Repair::default();
        let (answering, dropped) = self.drop_replaced(peers).await?;
        done.dropped = dropped;
        let working = without_metered(peers, &answering).await;
        let mine: Vec<_> = {
            let contents = self.contents()?;
            let stripes = contents.stripes.iter();
            stripes
                .filter(|(_, index)| self.is_to_repair(index, &working))
                .map(|(id, index)| (*id, index.clone()))
                .collect()
        };
        let states = self.look_at(peers, &answering, &mine, look).await?;
        let absent_ms = self.absent_ms(&mine, &states, now)?;
        let mut candidates = Candidates::new(self.host, answering, peers.fault_domains().await);
        for ((stripe, index), states) in mine.iter().zip(states) {
            if states.iter().all(|state| *state == State::Good) {
                continue;
            }
            let good = states.iter().filter(|state| **state == State::Good).count();
            let hosts = index.placement.hosts.iter();
            let absences = hosts.filter_map(|host| absent_ms.get(host).copied());
            let Some(parity_left) = good.checked_sub(to_usize(index.placement.k)?) else {
                done.unreadable = done.unreadable.saturating_add(1);
                continue;
            };
            let is_away = states.contains(&State::Away);
            if is_away && !is_due(parity_left, absences.max(), self.policy.repair_after_ms) {
                done.waiting = done.waiting.saturating_add(1);
                continue;
            }
            let to_read = self.order_to_read(peers, index, &states).await;
            let Ok(data) = self.read_stripe(peers, index, to_read).await else {
                done.unreadable = done.unreadable.saturating_add(1);
                continue;
            };
            if !is_away {
                let restored = self
                    .restore(peers, &mut candidates.hosts, *stripe, index, &data, &states)
                    .await?;
                done.restored = done.restored.saturating_add(restored);
                if good.saturating_add(restored) == states.len() {
                    continue;
                }
                // A host that does not take its shard back is as good as away.
            }
            let or = TooFewDomains::Share;
            let written = self.write_again(peers, &mut candidates, or, *stripe, index, &data);
            if written.await? {
                done.replaced = done.replaced.saturating_add(1);
            } else {
                done.waiting = done.waiting.saturating_add(1);
            }
        }
        Ok(done)
    }

    /// Write the whole stripes again that have more than [`PARITY`] shards in one fault domain, if the hosts that take data now can hold one that has not. Such a stripe is older than the names of the domains, or a repair had too few of them. Returns how many are spread.
    ///
    /// Run it on the same hosts after [`WalStore::repair`], which has the stripes that lack a shard. It reads `most` stripes at most, since every stripe can need it when hosts get names.
    ///
    /// # Errors
    ///
    /// Only for the files of this host. A host that cannot be reached leaves work for the next call.
    pub async fn spread_stripes(&self, peers: &dyn WalPeers, most: usize) -> FabricResult<usize> {
        let _one_at_a_time = self.compacting.lock().await;
        let (answering, _) = self.drop_replaced(peers).await?;
        let free = without_metered(peers, &answering).await;
        let mut candidates = Candidates::new(self.host, free.clone(), peers.fault_domains().await);
        let mut mine = Vec::new();
        for (id, index) in &self.contents()?.stripes {
            let hosts = &index.placement.hosts;
            if self.is_to_repair(index, &free) && candidates.can_spread(hosts, self.seed()?) {
                mine.push((*id, index.clone()));
            }
        }
        let states = self.look_at(peers, &answering, &mine, Look::Presence);
        let (mut tried, mut spread) = (0_usize, 0_usize);
        for ((stripe, index), states) in mine.iter().zip(states.await?) {
            if tried >= most {
                break;
            }
            // A host that refused a shard is no candidate any more.
            if states.iter().any(|state| *state != State::Good)
                || !candidates.can_spread(&index.placement.hosts, self.seed()?)
            {
                continue;
            }
            tried = tried.saturating_add(1);
            let to_read = self.order_to_read(peers, index, &states).await;
            let Ok(data) = self.read_stripe(peers, index, to_read).await else {
                continue;
            };
            let or = TooFewDomains::Wait;
            let written = self.write_again(peers, &mut candidates, or, *stripe, index, &data);
            spread = spread.saturating_add(usize::from(written.await?));
        }
        Ok(spread)
    }

    /// Delete the parts here of stripes that others replace. Returns the hosts that answer, and how many stripes had parts here.
    async fn drop_replaced(&self, peers: &dyn WalPeers) -> FabricResult<(Vec<HostId>, usize)> {
        let parts = self.parts_here()?;
        let mut answering = Vec::new();
        let mut replaced = self.contents()?.replaced_by(self.host);
        for host in peers.hosts().await {
            let request = WalRequest::Replaced(parts.iter().copied().collect());
            if let Ok(WalAnswer::Ids(ids)) = peers.call(host, request).await {
                replaced.extend(ids);
                answering.push(host);
            }
        }
        let mut dropped = 0_usize;
        for stripe in parts.intersection(&replaced) {
            self.drop_parts(*stripe)?;
            dropped = dropped.saturating_add(1);
        }
        Ok((answering, dropped))
    }

    /// Write a stripe of `data` in place of the stripe `old`, and delete the parts of that here. Returns whether the new one is durable. If it is not, the old one stays as it is.
    async fn write_again(
        &self,
        peers: &dyn WalPeers,
        candidates: &mut Candidates,
        too_few: TooFewDomains,
        old: Digest32,
        index: &Index,
        data: &[u8],
    ) -> FabricResult<bool> {
        let records = split(index, data)?;
        let mut older = index.replaces.clone();
        older.push(old);
        let entries = &index.entries;
        let written = self.write_stripe(peers, candidates, too_few, &records, entries, &older);
        let is_durable = written.await?.is_some();
        if is_durable {
            self.drop_parts(old)?;
        }
        Ok(is_durable)
    }

    /// The good shards of a stripe, those on metered hosts last.
    async fn order_to_read(
        &self,
        peers: &dyn WalPeers,
        index: &Index,
        states: &[State],
    ) -> Vec<usize> {
        let (mut free, mut metered) = (Vec::new(), Vec::new());
        for (shard, (host, state)) in index.placement.hosts.iter().zip(states).enumerate() {
            if *state != State::Good {
                continue;
            }
            if *host != self.host && peers.is_metered(*host).await {
                metered.push(shard);
            } else {
                free.push(shard);
            }
        }
        free.append(&mut metered);
        free
    }

    /// Whether it is for this host to repair a stripe: it has the index, and no host with it before this one is among `working`. The writer comes first unless it has no index, and then the stripe can be one that it did not finish.
    fn is_to_repair(&self, index: &Index, working: &[HostId]) -> bool {
        let with_index = index.placement.hosts.iter().take(PARITY.saturating_add(1));
        let mut before = with_index.take_while(|host| **host != self.host);
        !before.any(|host| working.contains(host))
    }

    /// The state of each shard of each of `stripes`.
    async fn look_at(
        &self,
        peers: &dyn WalPeers,
        answering: &[HostId],
        stripes: &[(Digest32, Arc<Index>)],
        look: Look,
    ) -> FabricResult<Vec<Vec<State>>> {
        let mut wanted: BTreeMap<HostId, Vec<Digest32>> = BTreeMap::new();
        for (stripe, index) in stripes {
            for host in &index.placement.hosts {
                wanted.entry(*host).or_default().push(*stripe);
            }
        }
        let mut whole: BTreeMap<HostId, BTreeSet<Digest32>> = BTreeMap::new();
        for (host, stripes) in wanted {
            if host == self.host {
                whole.insert(host, self.whole_shards(stripes, look));
            } else if answering.contains(&host) {
                let request = WalRequest::WholeShards {
                    stripes,
                    read: look == Look::Contents,
                };
                if let Ok(WalAnswer::Ids(ids)) = peers.call(host, request).await {
                    whole.insert(host, ids.into_iter().collect());
                }
            }
        }
        let state_of = |stripe: &Digest32, host: &HostId| match whole.get(host) {
            Some(shards) if shards.contains(stripe) => State::Good,
            Some(_) => State::Lost,
            None => State::Away,
        };
        let states = stripes.iter().map(|(stripe, index)| {
            let hosts = index.placement.hosts.iter();
            hosts.map(|host| state_of(stripe, host)).collect()
        });
        Ok(states.collect())
    }

    /// For each host that does not answer about a shard, how long that has been so.
    fn absent_ms(
        &self,
        stripes: &[(Digest32, Arc<Index>)],
        states: &[Vec<State>],
        now: BootTime,
    ) -> FabricResult<BTreeMap<HostId, u64>> {
        let pairs = stripes
            .iter()
            .zip(states)
            .flat_map(|((_, index), states)| index.placement.hosts.iter().copied().zip(states));
        let away: BTreeSet<_> = pairs
            .filter(|(_, state)| **state == State::Away)
            .map(|(host, _)| host)
            .collect();
        let mut since = self
            .away_since
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        since.retain(|host, _| away.contains(host));
        let absences = away.into_iter().map(|host| {
            let first = *since.entry(host).or_insert(now);
            (host, now.saturating_sub_ms(first))
        });
        Ok(absences.collect())
    }

    /// Those of `stripes` whose shard is here whole.
    pub(super) fn whole_shards(&self, stripes: Vec<Digest32>, look: Look) -> BTreeSet<Digest32> {
        let is_whole = |stripe: &Digest32| match look {
            Look::Presence => self.dir.join(SHARDS).join(file_name(*stripe)).exists(),
            Look::Contents => matches!(self.load_shard(*stripe), Ok(Some(_))),
        };
        stripes.into_iter().filter(is_whole).collect()
    }

    /// Put the lost shards of a stripe of `data` back on their hosts, if they are among `answering`. Returns how many hosts took theirs, and removes those that did not from `answering`.
    async fn restore(
        &self,
        peers: &dyn WalPeers,
        answering: &mut Vec<HostId>,
        stripe: Digest32,
        index: &Index,
        data: &[u8],
        states: &[State],
    ) -> FabricResult<usize> {
        let of = &index.placement;
        let shards = encode_cauchy_rs(data, to_usize(of.k)?, to_usize(of.m)?)?;
        let mut restored = 0_usize;
        for ((shard, host), state) in shards.into_iter().zip(&of.hosts).zip(states) {
            if *state != State::Lost {
                continue;
            }
            let digest = hash(&shard);
            let took = if *host == self.host {
                self.keep_shard(of.writer, stripe, digest, shard)?;
                true
            } else if !answering.contains(host) {
                false
            } else {
                let request = WalRequest::PutShard {
                    stripe,
                    digest,
                    data: shard,
                    writer: of.writer,
                };
                let took = matches!(peers.call(*host, request).await, Ok(WalAnswer::Done));
                if !took {
                    answering.retain(|other| other != host);
                }
                took
            };
            restored = restored.saturating_add(usize::from(took));
        }
        Ok(restored)
    }

    /// The stripes that this host has a shard or the index of.
    fn parts_here(&self) -> FabricResult<BTreeSet<Digest32>> {
        let mut parts: BTreeSet<_> = ids_in(&self.dir.join(SHARDS))?.into_iter().collect();
        parts.extend(self.contents()?.stripes.keys());
        Ok(parts)
    }
}

/// Whether to repair a stripe with `parity_left` good shards above `k` now, although a host that has been absent for `absent_ms` can come back with its shard.
fn is_due(parity_left: usize, absent_ms: Option<u64>, grace_ms: u64) -> bool {
    parity_left <= 1 || absent_ms.is_none_or(|absent_ms| absent_ms >= grace_ms)
}

/// The records of a stripe with `data`.
fn split(index: &Index, data: &[u8]) -> FabricResult<Vec<ByteVec>> {
    let mut rest = data;
    let mut records = Vec::with_capacity(index.records.len());
    for record in &index.records {
        let (this, after) = rest
            .split_at_checked(to_usize(record.len)?)
            .ok_or_else(|| {
                FabricError::InvalidState("a stripe is shorter than its records".into())
            })?;
        if hash(this) != record.digest {
            return Err(FabricError::Denied(
                "a stripe does not have the record that its index names".into(),
            ));
        }
        records.push(ByteVec::from(this.to_vec()));
        rest = after;
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::is_due;

    #[test]
    fn an_absent_host_is_waited_for_only_while_more_than_one_parity_shard_is_left() {
        for absent_ms in [0, 99, 100] {
            assert!(is_due(0, Some(absent_ms), 100));
            assert!(is_due(1, Some(absent_ms), 100));
            assert_eq!(is_due(2, Some(absent_ms), 100), absent_ms == 100);
        }
    }
}
