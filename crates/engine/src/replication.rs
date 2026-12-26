//! Replication policy and placement: which targets hold a complete copy of a
//! file, decided the same way on every node.
//!
//! A scope's `min_copies`, `min_zones`, `max_copies` and `must_hold` keys resolve to a
//! [`ReplicationPolicy`]; the root `.cascade`'s `[[target]]` entries resolve
//! to [`Target`]s. [`place`] then names the targets that should hold a file.
//! It is a pure function of the path, the policy, the targets and which of
//! them are reachable, so every node computes the same answer with no
//! coordinator: a node that finds itself named fetches the file, and when a
//! target goes away the ranking moves its share to the next target, which
//! fetches it in turn (repair).
//!
//! Targets are ranked per path by rendezvous hashing (highest SHA-256 of the
//! path and target name first), so adding or removing one target moves only
//! the files that target held or now wins.
//!
//! A file goes whole to each of its holders wherever enough targets have room
//! for it. [`place_ranges`] places one that does not fit by ranges of its
//! blocks, so that the targets together hold what none could alone.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use cascade_config::{PolicyConfig, TargetClass, TargetConfig, TargetRole};
use sha2::{Digest, Sha256};

mod ranges;

pub use ranges::{
    BlockRanges, FileCopies, MAX_RANGES_PER_FILE, RangeCandidate, RangeRequest, place_ranges,
};

/// A scope's replication keys with defaults applied and checked against each
/// other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationPolicy {
    /// Store targets that must each hold a complete copy. Default 1.
    pub min_copies: u32,
    /// Distinct zones the complete copies must span. Default 1, which any copy meets; a target with no zone adds none towards a higher figure.
    pub min_zones: u32,
    /// The most store targets placement uses. Default unbounded.
    pub max_copies: Option<u32>,
    /// Targets that must hold a complete copy whatever the ranking says.
    pub must_hold: Vec<String>,
}

impl Default for ReplicationPolicy {
    fn default() -> Self {
        Self {
            min_copies: 1,
            min_zones: 1,
            max_copies: None,
            must_hold: Vec::new(),
        }
    }
}

/// Why a scope's replication keys or targets cannot be honoured.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReplicationError {
    /// `min_copies` is above `max_copies`.
    #[error("min_copies {min} is above max_copies {max}")]
    MinAboveMax {
        /// The resolved `min_copies`.
        min: u32,
        /// The resolved `max_copies`.
        max: u32,
    },
    /// `min_zones` is above `max_copies`.
    #[error("min_zones {zones} is above max_copies {max}")]
    ZonesAboveMax {
        /// The resolved `min_zones`.
        zones: u32,
        /// The resolved `max_copies`.
        max: u32,
    },
    /// `must_hold` names more targets than `max_copies` allows.
    #[error("must_hold names {named} targets but max_copies is {max}")]
    MustHoldAboveMax {
        /// How many targets `must_hold` names.
        named: usize,
        /// The resolved `max_copies`.
        max: u32,
    },
    /// A policy names a target the root `.cascade` does not declare.
    #[error("{key} names target {name}, which no [[target]] declares")]
    UnknownTarget {
        /// The policy key that names it.
        key: &'static str,
        /// The undeclared name.
        name: String,
    },
    /// `must_hold` names a cache, which never counts as a held copy.
    #[error("must_hold names {0}, a cache target; only a store holds a required copy")]
    MustHoldCache(String),
    /// Two `[[target]]` entries share a name.
    #[error("target {0} is declared twice")]
    DuplicateTarget(String),
}

impl ReplicationPolicy {
    /// Resolve the replication keys of a `.cascade` walk.
    ///
    /// # Errors
    ///
    /// [`ReplicationError::MinAboveMax`] or
    /// [`ReplicationError::MustHoldAboveMax`]. These are checked here rather
    /// than when each file is parsed because a child may set one key and
    /// inherit the other.
    pub fn resolve(config: Option<&PolicyConfig>) -> Result<Self, ReplicationError> {
        let min_copies = config.and_then(|c| c.min_copies).map_or(1, NonZeroU32::get);
        let min_zones = config.and_then(|c| c.min_zones).map_or(1, NonZeroU32::get);
        let max_copies = config.and_then(|c| c.max_copies).map(NonZeroU32::get);
        let must_hold = config.and_then(|c| c.must_hold.clone()).unwrap_or_default();
        if let Some(max) = max_copies {
            if min_copies > max {
                return Err(ReplicationError::MinAboveMax {
                    min: min_copies,
                    max,
                });
            }
            if min_zones > max {
                return Err(ReplicationError::ZonesAboveMax {
                    zones: min_zones,
                    max,
                });
            }
            if must_hold.len() > usize::try_from(max).unwrap_or(usize::MAX) {
                return Err(ReplicationError::MustHoldAboveMax {
                    named: must_hold.len(),
                    max,
                });
            }
        }
        Ok(Self {
            min_copies,
            min_zones,
            max_copies,
            must_hold,
        })
    }

    /// Check every target the policy names is declared and `must_hold` names
    /// no cache.
    ///
    /// # Errors
    ///
    /// [`ReplicationError::UnknownTarget`] or [`ReplicationError::MustHoldCache`].
    pub fn check_against(&self, targets: &[Target]) -> Result<(), ReplicationError> {
        for name in &self.must_hold {
            let target = targets.iter().find(|t| &t.name == name).ok_or_else(|| {
                ReplicationError::UnknownTarget {
                    key: "must_hold",
                    name: name.clone(),
                }
            })?;
            if target.role == TargetRole::Cache {
                return Err(ReplicationError::MustHoldCache(name.clone()));
            }
        }
        Ok(())
    }

    /// How many more zones copies on `holders` must reach to meet `min_zones`.
    #[must_use]
    pub fn zones_short(&self, holders: &[String], targets: &[Target]) -> usize {
        // Any copy is in one place, so the default asks nothing of zones.
        if self.min_zones <= 1 {
            return 0;
        }
        usize::try_from(self.min_zones)
            .unwrap_or(usize::MAX)
            .saturating_sub(zones_of(holders, targets).len())
    }

    /// `holders` and then those of `candidates` that each add a zone, until `min_zones` is met or `max_copies` is reached.
    #[must_use]
    pub fn spread(
        &self,
        holders: &[String],
        candidates: &[String],
        targets: &[Target],
    ) -> Vec<String> {
        let mut spread = holders.to_vec();
        let max = self
            .max_copies
            .map_or(usize::MAX, |max| usize::try_from(max).unwrap_or(usize::MAX));
        for name in candidates {
            if spread.len() >= max || self.zones_short(&spread, targets) == 0 {
                break;
            }
            let before = zones_of(&spread, targets).len();
            spread.push(name.clone());
            if zones_of(&spread, targets).len() == before {
                spread.pop();
            }
        }
        spread
    }

    /// How many store targets placement names: `min_copies` or the size of
    /// `must_hold`, whichever is more, but never above `max_copies`.
    #[must_use]
    pub fn wanted_copies(&self) -> usize {
        let wanted = usize::try_from(self.min_copies)
            .unwrap_or(usize::MAX)
            .max(self.must_hold.len());
        self.max_copies.map_or(wanted, |max| {
            wanted.min(usize::try_from(max).unwrap_or(usize::MAX))
        })
    }
}

/// The distinct zones of the targets `names` names.
fn zones_of<'t>(names: &[String], targets: &'t [Target]) -> BTreeSet<&'t str> {
    targets
        .iter()
        .filter(|t| names.contains(&t.name))
        .filter_map(|t| t.zone.as_deref())
        .collect()
}

/// A replication target with its settings resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The name policies refer to it by.
    pub name: String,
    /// How fast it serves reads.
    pub class: TargetClass,
    /// Store or cache.
    pub role: TargetRole,
    /// Failure domain, if declared.
    pub zone: Option<String>,
    /// Most bytes placement stores on it (`None`: unbounded but for its disk).
    pub capacity: Option<u64>,
    /// The P2P device id of a machine target.
    pub device: Option<String>,
}

impl From<&TargetConfig> for Target {
    fn from(config: &TargetConfig) -> Self {
        Self {
            name: config.name.clone(),
            class: config.class,
            role: config.role,
            zone: config.zone.clone(),
            capacity: config.capacity.map(cascade_config::MaxSize::as_bytes),
            device: config.device.clone(),
        }
    }
}

/// Resolve the root `.cascade`'s `[[target]]` entries.
///
/// # Errors
///
/// [`ReplicationError::DuplicateTarget`].
pub fn resolve_targets(configs: &[TargetConfig]) -> Result<Vec<Target>, ReplicationError> {
    let mut targets: Vec<Target> = Vec::with_capacity(configs.len());
    for config in configs {
        if targets.iter().any(|t| t.name == config.name) {
            return Err(ReplicationError::DuplicateTarget(config.name.clone()));
        }
        targets.push(Target::from(config));
    }
    Ok(targets)
}

/// Give every machine target without a declared `zone` the zone its local
/// link implies.
///
/// `heard` maps a device id to the devices it hears; machines
/// joined by hearing, either way round, are one site. A site takes the least
/// declared zone among its targets, else a name from its least device id.
///
/// A target stays without a zone when nothing is known of its device, and
/// every target does when nothing is declared and all would share one site,
/// which spreads copies exactly as no zones do.
#[must_use]
pub fn infer_zones(targets: &[Target], heard: &BTreeMap<String, Vec<String>>) -> Vec<Target> {
    // Each device's site, named by the least device id in it.
    let mut site: BTreeMap<&str, &str> = BTreeMap::new();
    for (device, others) in heard {
        for name in std::iter::once(device).chain(others) {
            site.insert(name, name);
        }
    }
    for (device, others) in heard {
        for other in others {
            let (Some(&a), Some(&b)) = (site.get(device.as_str()), site.get(other.as_str())) else {
                continue;
            };
            let (keep, merged) = (a.min(b), a.max(b));
            for name in site.values_mut().filter(|name| **name == merged) {
                *name = keep;
            }
        }
    }
    let site_of = |target: &Target| target.device.as_deref().and_then(|d| site.get(d).copied());
    let mut declared: BTreeMap<&str, &str> = BTreeMap::new();
    for target in targets {
        if let (Some(site), Some(zone)) = (site_of(target), target.zone.as_deref()) {
            let least = declared.entry(site).or_insert(zone);
            *least = (*least).min(zone);
        }
    }
    let sites: BTreeSet<&str> = targets.iter().filter_map(site_of).collect();
    if targets.iter().all(|t| t.zone.is_none()) && sites.len() < 2 {
        return targets.to_vec();
    }
    targets
        .iter()
        .map(|target| {
            let mut zoned = target.clone();
            if zoned.zone.is_none() {
                zoned.zone = site_of(target).map(|site| {
                    declared
                        .get(site)
                        .map_or_else(|| format!("lan:{site}"), |zone| (*zone).to_owned())
                });
            }
            zoned
        })
        .collect()
}

/// What placement knows about a target right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetState {
    /// Whether the target can be reached (a connected peer, a configured
    /// cloud child, this node).
    pub live: bool,
    /// The bytes the target can take for this file, those it already stores of
    /// it included. `None` when nothing is known of it, which passes over no
    /// target.
    pub room_bytes: Option<u64>,
    /// The bytes the target can hold for placement: what it stores plus what
    /// its disk has free, as the target itself measured and reported. It is
    /// the target's weight, so a file's copies land on targets in proportion
    /// to it. `None` when the target reports nothing (a cloud store, or a
    /// machine whose figure has not arrived).
    pub budget_bytes: Option<u64>,
}

/// The targets that should hold a file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Placement {
    /// The store targets that should each hold a complete copy, `must_hold`
    /// first, then the rendezvous ranking.
    pub holders: Vec<String>,
    /// How many copies the policy asks for that no live target with room can
    /// take: the file is under-replicated until a target returns or joins.
    pub shortfall: usize,
}

/// Name the store targets that should hold a complete copy of `path`, of
/// `size` bytes.
///
/// `must_hold` targets come first, live or not (a required target that is
/// down still owes a copy, and counts as a shortfall until it is back). The
/// rest are live store targets with room for the file, in rendezvous order,
/// taking one per zone before a second in any zone. Where `min_zones` asks for
/// more zones than that reaches, targets that add one are named too, up to
/// `max_copies`; a zone no live target can give is a shortfall, never met by a
/// further copy in a zone already held. Caches are never named.
#[must_use]
pub fn place(
    path: &str,
    size: u64,
    policy: &ReplicationPolicy,
    targets: &[Target],
    state: impl Fn(&Target) -> TargetState,
) -> Placement {
    let wanted = policy.wanted_copies();
    let mut holders: Vec<String> = Vec::with_capacity(wanted);
    let mut shortfall = 0;
    for name in &policy.must_hold {
        if holders.len() == wanted {
            break;
        }
        holders.push(name.clone());
        let up = targets
            .iter()
            .find(|t| &t.name == name)
            .is_some_and(|t| state(t).live);
        if !up {
            shortfall += 1;
        }
    }
    let mut ranked: Vec<&Target> = targets
        .iter()
        .filter(|t| t.role == TargetRole::Store && !holders.contains(&t.name))
        .filter(|t| {
            let s = state(t);
            s.live && s.room_bytes.is_none_or(|room| size <= room)
        })
        .collect();
    ranked.sort_by_key(|t| std::cmp::Reverse(rendezvous(path, &t.name)));
    let need = wanted
        .max(usize::try_from(policy.min_zones).unwrap_or(usize::MAX))
        .saturating_sub(holders.len());
    let mut zones: Vec<&str> = targets
        .iter()
        .filter(|t| holders.contains(&t.name))
        .filter_map(|t| t.zone.as_deref())
        .collect();
    let weights: Vec<Option<u64>> = ranked.iter().map(|t| state(t).budget_bytes).collect();
    if let Some(chosen) = weighted_choice(path, need, &ranked, &weights, &zones) {
        // The sampled targets lead the ranking, each group in rendezvous
        // order, so the zone pass below takes them first.
        ranked.sort_by_key(|t| !chosen.contains(&t.name));
    }
    // First pass: one target per zone not yet holding a copy (a target with no
    // zone is its own zone). Second pass: fill from what is left, in order.
    let ranking: Vec<String> = ranked.iter().map(|t| t.name.clone()).collect();
    let spread = policy.spread(&holders, &ranking, targets);
    let mut chosen: Vec<&str> = Vec::new();
    for target in &ranked {
        if spread.contains(&target.name) {
            chosen.push(&target.name);
            zones.extend(target.zone.as_deref());
        }
    }
    for target in &ranked {
        if holders.len() + chosen.len() >= wanted {
            break;
        }
        if chosen.contains(&target.name.as_str()) {
            continue;
        }
        match target.zone.as_deref() {
            Some(zone) if zones.contains(&zone) => {}
            Some(zone) => {
                zones.push(zone);
                chosen.push(&target.name);
            }
            None => chosen.push(&target.name),
        }
    }
    for target in &ranked {
        if holders.len() + chosen.len() >= wanted {
            break;
        }
        if !chosen.contains(&target.name.as_str()) {
            chosen.push(&target.name);
        }
    }
    // Keep the rendezvous order among the chosen.
    holders.extend(
        ranked
            .iter()
            .filter(|t| chosen.contains(&t.name.as_str()))
            .map(|t| t.name.clone()),
    );
    shortfall += wanted
        .saturating_sub(holders.len())
        .max(policy.zones_short(&holders, targets));
    Placement { holders, shortfall }
}

/// One whole probability, in the fixed-point scale `weighted_choice` works in.
const ONE: u128 = 1 << 32;

/// Which `need` of the `candidates` hold a copy of `path` when each target's
/// share of the copies follows its budget, or `None` when the budgets say
/// nothing (a candidate reports none, they are all equal, or they are all
/// zero), in which case the unweighted rendezvous ranking stands.
///
/// Zones are kept apart first: the candidates not in a zone in `held_zones`
/// form one unit per zone (a target with no zone is a unit of its own) whose
/// budget is the sum of its members', `need` units are chosen by those
/// budgets, and one member of each chosen unit by theirs. So no two copies
/// share a zone while there are zones left, and a zone's chance of a copy
/// follows its budget. When `need` is more than the units, every unit is
/// taken and the rest are chosen over the remaining candidates by budget.
///
/// All of it is integer arithmetic over sorted names, so every node on every
/// build chooses the same targets from the same figures.
fn weighted_choice(
    path: &str,
    need: usize,
    candidates: &[&Target],
    budgets: &[Option<u64>],
    held_zones: &[&str],
) -> Option<Vec<String>> {
    let known: Vec<u64> = budgets.iter().copied().collect::<Option<_>>()?;
    let first = *known.first()?;
    if need == 0 || need >= candidates.len() || known.iter().all(|b| *b == first) {
        return None;
    }
    let mut units: BTreeMap<String, Vec<(&str, u128)>> = BTreeMap::new();
    for (target, budget) in candidates.iter().zip(&known) {
        let key = match target.zone.as_deref() {
            Some(zone) if held_zones.contains(&zone) => continue,
            Some(zone) => format!("z{zone}"),
            None => format!("t{}", target.name),
        };
        units
            .entry(key)
            .or_default()
            .push((target.name.as_str(), u128::from(*budget)));
    }
    let totals: Vec<(&str, u128)> = units
        .iter()
        .map(|(key, members)| (key.as_str(), members.iter().map(|(_, b)| *b).sum()))
        .collect();
    let mut chosen: Vec<String> = Vec::with_capacity(need);
    for key in pick(path, "\0weighted", need, &totals) {
        if let Some(members) = units.get(&key) {
            chosen.extend(pick(path, &format!("\0member\0{key}"), 1, members));
        }
    }
    if chosen.len() < need {
        let rest: Vec<(&str, u128)> = candidates
            .iter()
            .zip(&known)
            .filter(|(t, _)| !chosen.contains(&t.name))
            .map(|(t, b)| (t.name.as_str(), u128::from(*b)))
            .collect();
        chosen.extend(pick(path, "\0rest", need - chosen.len(), &rest));
    }
    Some(chosen)
}

/// The `need` of `items` that hold a copy of `path`, each with the chance its
/// budget gives it, found by laying the capped chances end to end on a line of
/// length `need`: the file's hash under `salt` picks a point in `[0, 1)`, and
/// the items whose stretch holds that point, or that point plus a whole
/// number, are chosen. Each is chosen with exactly its chance and none twice,
/// because no stretch is longer than one. Items whose budgets are all equal
/// (or all zero) are ranked by rendezvous hash under `salt` instead; `need`
/// of `items.len()` or more takes them all.
fn pick(path: &str, salt: &str, need: usize, items: &[(&str, u128)]) -> Vec<String> {
    let mut by_name = items.to_vec();
    by_name.sort_by_key(|(name, _)| *name);
    if need >= by_name.len() {
        return by_name.iter().map(|(name, _)| (*name).to_owned()).collect();
    }
    let total: u128 = by_name.iter().map(|(_, b)| *b).sum();
    let first = by_name.first().map_or(0, |(_, b)| *b);
    if total == 0 || by_name.iter().all(|(_, b)| *b == first) {
        by_name.sort_by_key(|(name, _)| {
            std::cmp::Reverse(rendezvous(path, &format!("{salt}\0{name}")))
        });
        return by_name
            .iter()
            .take(need)
            .map(|(name, _)| (*name).to_owned())
            .collect();
    }
    let chances = capped_chances(need, &by_name.iter().map(|(_, b)| *b).collect::<Vec<_>>());
    let point = u128::from(rendezvous(path, salt) >> 32);
    let mut chosen = Vec::with_capacity(need);
    let mut start = 0u128;
    for ((name, _), chance) in by_name.iter().zip(&chances) {
        let end = start + chance;
        // The chosen points are `point + k * ONE`; the first one at or past
        // `start` is `k = 0` when `point` is, else the next whole step.
        let k = if start <= point {
            0
        } else {
            (start - point).div_ceil(ONE)
        };
        if point + k * ONE < end {
            chosen.push((*name).to_owned());
        }
        start = end;
    }
    chosen
}

/// Each budget's chance of a copy, in units of `ONE`, summing to exactly
/// `need * ONE`, none above `ONE`. Budgets over their share are capped at
/// `ONE` one pass at a time and the rest spread over the others by budget;
/// the rounding left over goes, a unit each, to the uncapped targets below
/// `ONE`, largest budget first.
fn capped_chances(need: usize, budgets: &[u128]) -> Vec<u128> {
    let need = u128::try_from(need).unwrap_or(0);
    let mut capped = vec![false; budgets.len()];
    loop {
        let open_total: u128 = budgets
            .iter()
            .zip(&capped)
            .filter(|(_, c)| !**c)
            .map(|(b, _)| *b)
            .sum();
        let fixed = u128::try_from(capped.iter().filter(|c| **c).count()).unwrap_or(0);
        let left = need.saturating_sub(fixed) * ONE;
        let over: Vec<usize> = budgets
            .iter()
            .zip(&capped)
            .enumerate()
            .filter(|(_, (b, c))| !**c && left * **b > ONE * open_total)
            .map(|(i, _)| i)
            .collect();
        if over.is_empty() {
            let mut chances: Vec<u128> = budgets
                .iter()
                .zip(&capped)
                .map(|(b, c)| {
                    if *c {
                        ONE
                    } else {
                        (left * b).checked_div(open_total).unwrap_or(0)
                    }
                })
                .collect();
            let mut order: Vec<usize> = (0..budgets.len()).collect();
            order.sort_by_key(|i| std::cmp::Reverse(budgets.get(*i).copied().unwrap_or(0)));
            let mut short = (need * ONE).saturating_sub(chances.iter().sum());
            for i in order {
                if short == 0 {
                    break;
                }
                if let Some(slot) = chances.get_mut(i).filter(|c| **c < ONE) {
                    *slot += 1;
                    short -= 1;
                }
            }
            return chances;
        }
        for i in over {
            if let Some(c) = capped.get_mut(i) {
                *c = true;
            }
        }
    }
}

/// Order `holders` for a read: fastest class first, then name.
#[must_use]
pub fn read_order<'a>(holders: &[&'a Target]) -> Vec<&'a Target> {
    let mut ordered = holders.to_vec();
    ordered.sort_by(|a, b| a.class.cmp(&b.class).then_with(|| a.name.cmp(&b.name)));
    ordered
}

/// The rendezvous weight of `target` for `path`: the first eight bytes of
/// SHA-256 over the path, a zero byte and the target name. SHA-256 rather
/// than the standard library's hasher because every node, on every build,
/// must compute the same ranking.
fn rendezvous(path: &str, target: &str) -> u64 {
    let mut hasher = Sha256::new();
    hasher.update(path.as_bytes());
    hasher.update([0]);
    hasher.update(target.as_bytes());
    let digest = hasher.finalize();
    let mut weight = [0u8; 8];
    for (slot, byte) in weight.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }
    u64::from_be_bytes(weight)
}

#[cfg(test)]
#[path = "replication_tests.rs"]
mod tests;
