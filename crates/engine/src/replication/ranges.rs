//! Placement of one file by ranges of its blocks, for a file too few targets
//! have room for whole.
//!
//! A file's blocks are cut into at most [`MAX_RANGES_PER_FILE`] equal ranges,
//! and each range is placed as [`place`] places a small file, so
//! ranges are shared by weight and spread over zones. Where a target so named
//! has no room left the range goes to the one with the most, and where none
//! has any it moves another range out of the way if that makes room: every copy
//! the targets can hold between them is placed. Room decides only what does
//! not fit, so nodes that measured a target's room at different moments differ
//! about a few ranges at most.
//!
//! [`place_ranges`] is a pure function, as [`place`] is, so every
//! node names the same holders. It places the file from nothing first, then
//! keeps the ranges already verified and fills the rest from that placement,
//! so the answer does not change while the holders fetch their share, and a
//! lost holder's ranges are the only ones placed again.

use std::cmp::Reverse;
use std::collections::VecDeque;
use std::ops::Range;

use super::{Placement, ReplicationPolicy, Target, TargetState, place, rendezvous};
use crate::holdings::{HolderBlocks, IndexSet};

/// The most ranges a file is cut into.
///
/// It bounds what placing one file costs, and what a target's room is rounded
/// down by: less than one range, a 1024th of the file.
pub const MAX_RANGES_PER_FILE: u64 = 1024;

/// How a file's blocks are cut into ranges. It follows from the file's row
/// alone, so every node cuts a version the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockRanges {
    size: u64,
    block_size: u64,
    total_blocks: u64,
    blocks_per_range: u64,
}

impl BlockRanges {
    /// The ranges of a file of `size` bytes in blocks of `block_size`.
    #[must_use]
    pub fn new(size: u64, block_size: u32) -> Self {
        let block_size = u64::from(block_size.max(1));
        let total_blocks = size.div_ceil(block_size);
        Self {
            size,
            block_size,
            total_blocks,
            blocks_per_range: total_blocks.div_ceil(MAX_RANGES_PER_FILE).max(1),
        }
    }

    /// How many ranges there are.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.total_blocks.div_ceil(self.blocks_per_range)
    }

    /// The blocks of range `range`.
    #[must_use]
    pub fn blocks(&self, range: u64) -> Range<u64> {
        let start = range.saturating_mul(self.blocks_per_range);
        start.min(self.total_blocks)
            ..start
                .saturating_add(self.blocks_per_range)
                .min(self.total_blocks)
    }

    /// The bytes of range `range`.
    #[must_use]
    pub fn bytes(&self, range: u64) -> u64 {
        let blocks = self.blocks(range);
        let end = blocks.end.saturating_mul(self.block_size).min(self.size);
        end.saturating_sub(blocks.start.saturating_mul(self.block_size))
    }

    /// The bytes of every range in `ranges`.
    #[must_use]
    pub fn bytes_of(&self, ranges: &IndexSet) -> u64 {
        (0..self.count())
            .filter(|range| ranges.contains(*range))
            .map(|range| self.bytes(range))
            .sum()
    }

    /// The ranges `has_block` has every block of.
    #[must_use]
    pub fn covered(&self, has_block: impl Fn(u64) -> bool) -> IndexSet {
        let mut covered = IndexSet::new(self.count());
        for range in 0..self.count() {
            if self.blocks(range).all(&has_block) {
                covered.insert(range);
            }
        }
        covered
    }

    /// The ranges `held` has every block of, by the blocks it says it lacks.
    #[must_use]
    pub fn covered_by(&self, held: &HolderBlocks) -> IndexSet {
        let mut lacks = IndexSet::new(self.count());
        for block in &held.missing_blocks {
            lacks.insert(block / self.blocks_per_range);
        }
        let mut covered = IndexSet::new(self.count());
        for range in lacks.missing() {
            covered.insert(range);
        }
        covered
    }
}

/// The verified copies of one file on store targets.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileCopies {
    /// The targets that hold every block.
    pub whole: Vec<String>,
    /// The targets that hold some ranges, with those ranges.
    pub parts: Vec<(String, IndexSet)>,
}

impl FileCopies {
    /// The targets that hold range `range`, those with the whole file first.
    #[must_use]
    pub fn holders(&self, range: u64) -> Vec<String> {
        let parts = self
            .parts
            .iter()
            .filter(|(_, ranges)| ranges.contains(range))
            .map(|(name, _)| name);
        self.whole.iter().chain(parts).cloned().collect()
    }

    /// Whether `target` holds range `range`.
    #[must_use]
    pub fn holds(&self, target: &str, range: u64) -> bool {
        self.whole.iter().any(|name| name == target)
            || self
                .parts
                .iter()
                .any(|(name, ranges)| name == target && ranges.contains(range))
    }

    /// The fewest copies any of `count` ranges has.
    #[must_use]
    pub fn fewest(&self, count: u64) -> usize {
        if self.parts.is_empty() {
            return self.whole.len();
        }
        (0..count)
            .map(|range| self.holders(range).len())
            .min()
            .unwrap_or(self.whole.len())
    }

    /// The most zones any of `count` ranges falls short of `min_zones` by.
    #[must_use]
    pub fn zones_short(&self, count: u64, policy: &ReplicationPolicy, targets: &[Target]) -> usize {
        let whole = policy.zones_short(&self.whole, targets);
        if whole == 0 || self.parts.is_empty() {
            return whole;
        }
        (0..count)
            .map(|range| policy.zones_short(&self.holders(range), targets))
            .max()
            .unwrap_or(whole)
    }
}

/// A target ranges may go to.
#[derive(Debug, Clone, Copy)]
pub struct RangeCandidate<'a> {
    /// The target.
    pub target: &'a Target,
    /// The bytes it can take for this file, those it already stores of it
    /// included.
    pub room: u64,
    /// Its weight in placement; see [`TargetState::budget_bytes`].
    pub weight: Option<u64>,
}

/// What [`place_ranges`] places.
#[derive(Debug, Clone, Copy)]
pub struct RangeRequest<'a> {
    /// The file's path.
    pub path: &'a str,
    /// Its ranges.
    pub ranges: BlockRanges,
    /// Its policy, `must_hold` naming none of `owed`.
    pub policy: &'a ReplicationPolicy,
    /// Every declared target.
    pub targets: &'a [Target],
    /// The targets that take the whole file, each a copy of every range: those
    /// with room for it that [`place`] names.
    pub whole: &'a [String],
    /// The targets that must hold the whole file and cannot now (down, or
    /// without room for it). Each is named for every range and is a shortfall
    /// of each, and the other copies are placed without it.
    pub owed: &'a [String],
    /// The verified copies.
    pub copies: &'a FileCopies,
    /// The targets a range may go to.
    pub candidates: &'a [RangeCandidate<'a>],
}

/// Name the holders of each range of a file, in range order.
///
/// A range keeps the holders verified to have it. Below `wanted_copies` or
/// `min_zones` it is given more; the shortfall of a range is what no candidate
/// can take.
#[must_use]
pub fn place_ranges(request: &RangeRequest<'_>) -> Vec<Placement> {
    let count = request.ranges.count();
    let nothing: Vec<Vec<String>> = (0..count).map(|_| request.whole.to_vec()).collect();
    let mut fresh = Filler::new(request, nothing, &FileCopies::default());
    fresh.fill(&preferred(request));
    let planned = fresh.taken;

    let kept = (0..count)
        .map(|range| {
            let mut holders = request.copies.holders(range);
            for name in request.whole {
                if !holders.contains(name) {
                    holders.push(name.clone());
                }
            }
            holders.retain(|name| !request.owed.contains(name));
            holders
        })
        .collect();
    let mut filler = Filler::new(request, kept, request.copies);
    filler.fill(&planned);
    (0..count)
        .map(|range| {
            let added = filler.names(range);
            let shortfall =
                request.owed.len() + filler.copies_short(&added).max(filler.zones_short(&added));
            Placement {
                holders: request.owed.iter().cloned().chain(added).collect(),
                shortfall,
            }
        })
        .collect()
}

/// Per range, the candidates [`place`] would name for a file of its own beside
/// the holders of the whole file, were there room everywhere.
fn preferred(request: &RangeRequest<'_>) -> Vec<Vec<usize>> {
    let policy = ReplicationPolicy {
        must_hold: request.whole.to_vec(),
        ..request.policy.clone()
    };
    let eligible: Vec<Target> = request
        .targets
        .iter()
        .filter(|t| {
            request.whole.contains(&t.name)
                || request.candidates.iter().any(|c| c.target.name == t.name)
        })
        .cloned()
        .collect();
    let state = |target: &Target| TargetState {
        live: true,
        room_bytes: None,
        budget_bytes: request
            .candidates
            .iter()
            .find(|c| c.target.name == target.name)
            .and_then(|c| c.weight),
    };
    (0..request.ranges.count())
        .map(|range| {
            let key = range_key(request.path, range);
            let named = place(&key, request.ranges.bytes(range), &policy, &eligible, state);
            named
                .holders
                .iter()
                .filter_map(|name| {
                    request
                        .candidates
                        .iter()
                        .position(|c| c.target.name == *name)
                })
                .collect()
        })
        .collect()
}

/// What a range is ranked by in place of a path.
fn range_key(path: &str, range: u64) -> String {
    format!("{path}\0{range}")
}

/// Ranges being given to candidates.
struct Filler<'a> {
    request: &'a RangeRequest<'a>,
    /// The bytes each candidate can still take.
    room: Vec<u64>,
    /// Per range, the holders it keeps whatever is decided here.
    kept: Vec<Vec<String>>,
    /// Per range, the candidates (by index) given it here.
    taken: Vec<Vec<usize>>,
    /// Per candidate, the ranges it has of either kind.
    has: Vec<IndexSet>,
    wanted: usize,
}

impl<'a> Filler<'a> {
    fn new(request: &'a RangeRequest<'a>, kept: Vec<Vec<String>>, held: &FileCopies) -> Self {
        let count = request.ranges.count();
        let mut room = Vec::with_capacity(request.candidates.len());
        let mut has = Vec::with_capacity(request.candidates.len());
        for candidate in request.candidates {
            let target = candidate.target;
            let mut ranges = IndexSet::new(count);
            for (range, holders) in (0..count).zip(&kept) {
                if holders.contains(&target.name) {
                    ranges.insert(range);
                }
            }
            // What it already stores of the file is part of its room.
            let stored = held
                .parts
                .iter()
                .find(|(name, _)| *name == target.name)
                .map_or(0, |(_, parts)| request.ranges.bytes_of(parts));
            room.push(candidate.room.saturating_sub(stored));
            has.push(ranges);
        }
        let wanted = request.policy.wanted_copies();
        let taken = kept.iter().map(|_| Vec::new()).collect();
        Self {
            request,
            room,
            kept,
            taken,
            has,
            wanted,
        }
    }

    /// The names of range `range`'s holders, those kept first.
    fn names(&self, range: u64) -> Vec<String> {
        let at = index(range);
        let mut names = self.kept.get(at).cloned().unwrap_or_default();
        names.extend(
            self.taken
                .get(at)
                .into_iter()
                .flatten()
                .filter_map(|c| self.name(*c))
                .map(ToOwned::to_owned),
        );
        names
    }

    fn name(&self, candidate: usize) -> Option<&'a str> {
        self.request
            .candidates
            .get(candidate)
            .map(|c| c.target.name.as_str())
    }

    fn copies(&self, range: u64) -> usize {
        let at = index(range);
        self.kept.get(at).map_or(0, Vec::len) + self.taken.get(at).map_or(0, Vec::len)
    }

    const fn copies_short(&self, holders: &[String]) -> usize {
        self.wanted.saturating_sub(holders.len())
    }

    fn zones_short(&self, holders: &[String]) -> usize {
        self.request
            .policy
            .zones_short(holders, self.request.targets)
    }

    fn has(&self, candidate: usize, range: u64) -> bool {
        self.has.get(candidate).is_some_and(|h| h.contains(range))
    }

    fn room(&self, candidate: usize) -> u64 {
        self.room.get(candidate).copied().unwrap_or(0)
    }

    fn give(&mut self, candidate: usize, range: u64) {
        let bytes = self.request.ranges.bytes(range);
        if let (Some(room), Some(has), Some(taken)) = (
            self.room.get_mut(candidate),
            self.has.get_mut(candidate),
            self.taken.get_mut(index(range)),
        ) {
            *room = room.saturating_sub(bytes);
            has.insert(range);
            taken.push(candidate);
        }
    }

    fn take_back(&mut self, candidate: usize, range: u64) {
        let bytes = self.request.ranges.bytes(range);
        if let (Some(room), Some(has), Some(taken)) = (
            self.room.get_mut(candidate),
            self.has.get_mut(candidate),
            self.taken.get_mut(index(range)),
        ) {
            *room = room.saturating_add(bytes);
            has.remove(range);
            taken.retain(|c| *c != candidate);
        }
    }

    /// Give every range one copy, then every range a second, and so on, so
    /// that where room runs out it is the last copies that are missing and
    /// not whole ranges; then add the copies `min_zones` asks for beyond
    /// those. A range goes to the first candidate `planned` names for it that
    /// can take it, and failing those to the best of the rest.
    fn fill(&mut self, planned: &[Vec<usize>]) {
        let count = self.request.ranges.count();
        for copies in 1..=self.wanted {
            for range in 0..count {
                if self.copies(range) < copies {
                    match self.pick(planned, range, false) {
                        Some(candidate) => self.give(candidate, range),
                        None => self.make_way(range),
                    }
                }
            }
        }
        let most = self
            .request
            .policy
            .max_copies
            .map_or(usize::MAX, |max| usize::try_from(max).unwrap_or(usize::MAX));
        if self.request.policy.min_zones > 1 {
            for range in 0..count {
                while self.copies(range) + self.request.owed.len() < most
                    && self.zones_short(&self.names(range)) > 0
                {
                    let Some(candidate) = self.pick(planned, range, true) else {
                        break;
                    };
                    self.give(candidate, range);
                }
            }
        }
    }

    /// The candidate to give `range` to: the first that `planned` names for it
    /// and that can take it, else [`Self::best`].
    fn pick(&self, planned: &[Vec<usize>], range: u64, new_zone: bool) -> Option<usize> {
        let zones_before = self.zones_short(&self.names(range));
        planned
            .get(index(range))
            .into_iter()
            .flatten()
            .copied()
            .find(|c| {
                !self.has(*c, range)
                    && self.room(*c) >= self.request.ranges.bytes(range)
                    && (!new_zone || self.zones_short_with(range, *c) < zones_before)
            })
            .or_else(|| self.best(range, new_zone))
    }

    /// How many zones `range` is short of once `candidate` has it as well.
    fn zones_short_with(&self, range: u64, candidate: usize) -> usize {
        let mut names = self.names(range);
        names.extend(self.name(candidate).map(ToOwned::to_owned));
        self.zones_short(&names)
    }

    /// The best candidate for `range` that no plan names: one in a zone it has no copy in
    /// before one in a zone it has (`new_zone`: only such a one, and only one
    /// with a zone), then the one with the most room left, then by rendezvous
    /// hash.
    fn best(&self, range: u64, new_zone: bool) -> Option<usize> {
        let bytes = self.request.ranges.bytes(range);
        let names = self.names(range);
        let zones = super::zones_of(&names, self.request.targets);
        self.request
            .candidates
            .iter()
            .enumerate()
            .filter(|(c, _)| !self.has(*c, range) && self.room(*c) >= bytes)
            .map(|(c, candidate)| {
                let target = candidate.target;
                let repeats = target
                    .zone
                    .as_deref()
                    .map_or(new_zone, |zone| zones.contains(zone));
                (c, target, repeats)
            })
            .filter(|(_, _, repeats)| !new_zone || !repeats)
            .min_by_key(|(c, target, repeats)| {
                (
                    *repeats,
                    Reverse(self.room(*c)),
                    Reverse(rendezvous(
                        &range_key(self.request.path, range),
                        &target.name,
                    )),
                )
            })
            .map(|(c, _, _)| c)
    }

    /// Give `range`, which no candidate without it has room for, to one of
    /// them all the same by moving a range given here off it, onto a candidate
    /// with room or one from which another range can move on in turn. The
    /// shortest such chain is taken; without one nothing changes, and no
    /// arrangement of the ranges given here has room for this copy.
    fn make_way(&mut self, range: u64) {
        let ranges = self.request.ranges;
        let candidates = self.request.candidates.len();
        let last = ranges.count().saturating_sub(1);
        // Room no range can use anywhere ends the search before it starts.
        let usable = (0..candidates).any(|c| {
            self.room(c) >= ranges.bytes(last)
                && self
                    .has
                    .get(c)
                    .is_some_and(|h| h.missing().next().is_some())
        });
        if !usable {
            return;
        }
        // Per candidate reached: the range that would come to it, and the
        // candidate that range would leave.
        let mut reached: Vec<Option<(u64, Option<usize>)>> = vec![None; candidates];
        let mut queue = VecDeque::new();
        for (c, slot) in reached.iter_mut().enumerate() {
            if !self.has(c, range) {
                *slot = Some((range, None));
                queue.push_back(c);
            }
        }
        while let Some(from) = queue.pop_front() {
            let Some(Some((incoming, _))) = reached.get(from).copied() else {
                continue;
            };
            if self.room(from) >= ranges.bytes(incoming) {
                self.unwind(from, &reached);
                return;
            }
            for (moving, takers) in (0u64..).zip(&self.taken) {
                if !takers.contains(&from)
                    || self.room(from).saturating_add(ranges.bytes(moving)) < ranges.bytes(incoming)
                {
                    continue;
                }
                for (to, slot) in reached.iter_mut().enumerate() {
                    if slot.is_none() && !self.has(to, moving) && self.keeps_zones(moving, from, to)
                    {
                        *slot = Some((moving, Some(from)));
                        queue.push_back(to);
                    }
                }
            }
        }
    }

    /// Carry out the chain of moves that ends with a range coming to `end`.
    fn unwind(&mut self, end: usize, reached: &[Option<(u64, Option<usize>)>]) {
        let mut at = end;
        while let Some(Some((incoming, from))) = reached.get(at).copied() {
            if let Some(from) = from {
                self.take_back(from, incoming);
            }
            self.give(at, incoming);
            match from {
                Some(from) => at = from,
                None => return,
            }
        }
    }

    /// Whether moving range `range` off `from` onto `to` leaves it in as many
    /// of the zones `min_zones` asks for.
    fn keeps_zones(&self, range: u64, from: usize, to: usize) -> bool {
        if self.request.policy.min_zones <= 1 {
            return true;
        }
        let before = self.names(range);
        let (Some(from), Some(to)) = (self.name(from), self.name(to)) else {
            return false;
        };
        let after: Vec<String> = before
            .iter()
            .map(|name| {
                if name == from {
                    to.to_owned()
                } else {
                    name.clone()
                }
            })
            .collect();
        self.zones_short(&after) <= self.zones_short(&before)
    }
}

/// `range` as an index into a list with an entry per range, of which there are
/// at most [`MAX_RANGES_PER_FILE`].
fn index(range: u64) -> usize {
    usize::try_from(range).unwrap_or(usize::MAX)
}

#[cfg(test)]
#[path = "ranges_tests.rs"]
mod tests;
