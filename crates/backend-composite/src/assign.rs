//! Which targets one file goes to in a placement pass: whole to each of its
//! holders where enough targets have room for it, by block range where they do
//! not, and nowhere new where the copies already verified are enough.

use std::collections::HashMap;

use cascade_config::TargetRole;
use cascade_engine::holdings::IndexSet;
use cascade_engine::replication::{
    BlockRanges, FileCopies, Placement, RangeCandidate, RangeRequest, ReplicationPolicy, Target,
    TargetState, place, place_ranges,
};

/// What a store target reported it can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figure {
    /// Its share of copies follows this; see [`TargetState::budget_bytes`].
    pub weight: u64,
    /// How many more bytes it can take.
    pub room: u64,
}

/// What every target can still take in a pass: what it reported, less what the
/// files placed before owe it. Files are placed in path order on every node,
/// so every node counts the same.
#[derive(Debug, Clone, Default)]
pub struct Rooms(HashMap<String, u64>);

impl Rooms {
    /// The room of every target that reported one.
    pub fn new(figures: &HashMap<String, Figure>) -> Self {
        Self(
            figures
                .iter()
                .map(|(target, figure)| (target.clone(), figure.room))
                .collect(),
        )
    }

    /// Count `bytes` more as taken on `target`.
    pub fn take(&mut self, target: &str, bytes: u64) {
        if let Some(room) = self.0.get_mut(target) {
            *room = room.saturating_sub(bytes);
        }
    }

    /// The bytes `target` can take of a file it already stores `held` bytes
    /// of: its declared capacity when it reported nothing, and `None` when
    /// that is unbounded.
    fn of(&self, target: &Target, held: u64) -> Option<u64> {
        self.0
            .get(&target.name)
            .map(|room| room.saturating_add(held))
            .or(target.capacity)
    }

    /// Whether some target of `targets` that takes a file by ranges has no
    /// room for `bytes`.
    pub fn tight(&self, targets: &[Target], bytes: u64) -> bool {
        targets
            .iter()
            .filter(|t| t.role == TargetRole::Store && t.device.is_some())
            .any(|t| self.of(t, 0).is_some_and(|room| room < bytes))
    }
}

/// One file to place.
#[derive(Debug)]
pub struct Subject<'a> {
    /// Its path.
    pub path: &'a str,
    /// Its size.
    pub size: u64,
    /// Its policy.
    pub policy: &'a ReplicationPolicy,
    /// Its verified copies.
    pub copies: FileCopies,
    /// Its ranges, when it may have to be placed by them or is held by them.
    pub ranges: Option<BlockRanges>,
}

impl Subject<'_> {
    /// The bytes of the file `target` stores.
    fn held_bytes(&self, target: &str) -> u64 {
        if self.copies.whole.iter().any(|name| name == target) {
            return self.size;
        }
        self.ranges.map_or(0, |ranges| {
            self.copies
                .parts
                .iter()
                .find(|(name, _)| name == target)
                .map_or(0, |(_, held)| ranges.bytes_of(held))
        })
    }

    /// The fewest verified copies any block has.
    pub fn fewest(&self) -> usize {
        self.copies.fewest(self.range_count())
    }

    /// How many zones the block in the fewest falls short by.
    pub fn zones_short(&self, targets: &[Target]) -> usize {
        self.copies
            .zones_short(self.range_count(), self.policy, targets)
    }

    /// Whether a target `must_hold` names has not confirmed the whole file.
    pub fn lacks_required(&self) -> bool {
        self.policy
            .must_hold
            .iter()
            .any(|name| !self.copies.whole.contains(name))
    }

    /// Whether the copies verified are all its policy wants.
    pub fn settled(&self, targets: &[Target]) -> bool {
        !self.lacks_required()
            && self.fewest() >= self.policy.wanted_copies()
            && self.zones_short(targets) == 0
    }

    fn range_count(&self) -> u64 {
        self.ranges.map_or(0, |ranges| ranges.count())
    }
}

/// Where a file goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Assignment {
    /// To each holder whole.
    Whole(Placement),
    /// By block range.
    Split(Split),
}

/// The ranges of a file each holder keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    /// How the file is cut.
    pub ranges: BlockRanges,
    /// Each holder's ranges, by name.
    pub shares: Vec<(String, IndexSet)>,
}

impl Split {
    fn new(ranges: BlockRanges, placements: Vec<Vec<String>>) -> Self {
        let mut shares: Vec<(String, IndexSet)> = Vec::new();
        for (range, holders) in (0u64..).zip(placements) {
            for holder in holders {
                if let Some((_, share)) = shares.iter_mut().find(|(name, _)| *name == holder) {
                    share.insert(range);
                } else {
                    let mut share = IndexSet::new(ranges.count());
                    share.insert(range);
                    shares.push((holder, share));
                }
            }
        }
        shares.sort_by(|(a, _), (b, _)| a.cmp(b));
        Self { ranges, shares }
    }

    /// The ranges `target` keeps and does not hold yet, by `copies`.
    pub fn missing(&self, target: &str, copies: &FileCopies) -> IndexSet {
        let mut missing = IndexSet::new(self.ranges.count());
        if let Some((_, share)) = self.shares.iter().find(|(name, _)| name == target) {
            for range in (0..self.ranges.count()).filter(|r| share.contains(*r)) {
                if !copies.holds(target, range) {
                    missing.insert(range);
                }
            }
        }
        missing
    }
}

impl Assignment {
    /// The targets named, in order.
    pub fn holders(&self) -> Vec<&str> {
        match self {
            Self::Whole(placement) => placement.holders.iter().map(String::as_str).collect(),
            Self::Split(split) => split.shares.iter().map(|(name, _)| name.as_str()).collect(),
        }
    }

    /// Whether `target` is named for the file, whole or in part.
    pub fn names(&self, target: &str) -> bool {
        self.holders().contains(&target)
    }

    /// Whether `target` is named for blocks it is not verified to hold.
    pub fn owes(&self, target: &str, copies: &FileCopies) -> bool {
        match self {
            Self::Whole(_) => self.names(target) && !copies.whole.iter().any(|n| n == target),
            Self::Split(split) => !split.missing(target, copies).is_empty(),
        }
    }
}

/// One file's placement before and after what is already verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// What placement names from the ranking, which changes when a target is
    /// passed over.
    pub named: Assignment,
    /// What the pass acts on: the verified copies as they are when they are
    /// enough, else `named`.
    pub assignment: Assignment,
}

/// The targets as one pass sees them.
pub struct Assigner<'a> {
    /// Every declared target.
    pub targets: &'a [Target],
    /// What each store target reported.
    pub figures: &'a HashMap<String, Figure>,
    /// Whether a target can be reached.
    pub live: &'a (dyn Fn(&Target) -> bool + Sync),
    /// Whether what a target holds of a file it has part of can be verified.
    pub verifies_parts: &'a (dyn Fn(&Target) -> bool + Sync),
}

impl std::fmt::Debug for Assigner<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Assigner")
            .field("targets", &self.targets)
            .field("figures", &self.figures)
            .finish_non_exhaustive()
    }
}

impl Assigner<'_> {
    /// Decide where `file` goes, given the `rooms` left and which targets are
    /// passed over for it, and take from `rooms` what its holders are to fetch.
    pub fn assign(
        &self,
        file: &Subject<'_>,
        rooms: &mut Rooms,
        stalled: &impl Fn(&str) -> bool,
    ) -> Decision {
        let decision = self.decide(file, rooms, stalled);
        for name in decision.assignment.holders() {
            let missing = match &decision.assignment {
                Assignment::Whole(_) => file.size.saturating_sub(file.held_bytes(name)),
                Assignment::Split(split) => {
                    split.ranges.bytes_of(&split.missing(name, &file.copies))
                }
            };
            // A machine without room for its share fetches none of it, so its
            // room is still there for the files after this one.
            let refuses = self.targets.iter().any(|t| {
                t.name == name && t.device.is_some() && rooms.of(t, 0).is_some_and(|r| r < missing)
            });
            if !refuses {
                rooms.take(name, missing);
            }
        }
        decision
    }

    /// [`Self::assign`] without taking anything from `rooms`.
    pub fn decide(
        &self,
        file: &Subject<'_>,
        rooms: &Rooms,
        stalled: &impl Fn(&str) -> bool,
    ) -> Decision {
        let (whole, owed) = self.place_whole(file, Some(rooms), stalled);
        if file.copies.whole.len() >= file.policy.wanted_copies() && !file.lacks_required() {
            // A file that already holds the copies its policy wants stays
            // where it is: figures drifting across a band edge, or two nodes
            // reading them at different moments, never name a further target
            // for it. Copies short only of zones are all kept, and one is
            // added for each missing zone placement can name.
            let held = file
                .policy
                .spread(&file.copies.whole, &whole.holders, self.targets);
            let shortfall = file.policy.zones_short(&held, self.targets);
            return Decision {
                named: Assignment::Whole(whole),
                assignment: Assignment::Whole(Placement {
                    holders: held,
                    shortfall,
                }),
            };
        }
        let named = match file.ranges {
            Some(ranges) if file.settled(self.targets) => Assignment::Split(Split::new(
                ranges,
                (0..ranges.count())
                    .map(|r| file.copies.holders(r))
                    .collect(),
            )),
            Some(ranges) if self.lacks_room(file, &whole, stalled) => {
                self.split(file, ranges, rooms, &whole, &owed, stalled)
            }
            _ => Assignment::Whole(whole),
        };
        Decision {
            assignment: named.clone(),
            named,
        }
    }

    /// Whether `whole` falls short because targets have no room for the file,
    /// and not only because too few are live.
    fn lacks_room(
        &self,
        file: &Subject<'_>,
        whole: &Placement,
        stalled: &impl Fn(&str) -> bool,
    ) -> bool {
        whole.shortfall > 0 && self.place_whole(file, None, stalled).0.shortfall < whole.shortfall
    }

    /// [`place`] with every target `stalled` names for the file treated as
    /// down, so the next-ranked live target is named in its place; without
    /// `rooms` every target is taken to have room. A `must_hold` machine that is
    /// stalled or has no room for the file stays named (it still owes its
    /// copy) and counts towards the shortfall, and the copies the policy wants
    /// are filled from the ranking without it. Those are named second.
    pub fn place_whole(
        &self,
        file: &Subject<'_>,
        rooms: Option<&Rooms>,
        stalled: &impl Fn(&str) -> bool,
    ) -> (Placement, Vec<String>) {
        let room = |target: &Target| {
            rooms.and_then(|rooms| rooms.of(target, file.held_bytes(&target.name)))
        };
        let state = |target: &Target| TargetState {
            live: (self.live)(target) && !stalled(&target.name),
            room_bytes: room(target),
            budget_bytes: self.figures.get(&target.name).map(|figure| figure.weight),
        };
        let full = |name: &str| {
            self.targets.iter().any(|t| {
                t.name == name && t.device.is_some() && room(t).is_some_and(|r| r < file.size)
            })
        };
        let owed: Vec<String> = file
            .policy
            .must_hold
            .iter()
            .filter(|name| stalled(name) || full(name))
            .cloned()
            .collect();
        if owed.is_empty() {
            let placement = place(file.path, file.size, file.policy, self.targets, state);
            return (placement, owed);
        }
        let relaxed = without(file.policy, &owed);
        let mut placement = place(file.path, file.size, &relaxed, self.targets, state);
        placement.shortfall += owed.len();
        placement.holders.splice(0..0, owed.iter().cloned());
        (placement, owed)
    }

    /// Place `file` by block range. The targets with room for all of it that
    /// `whole` names keep whole copies, as many as the policy wants with those
    /// verified already.
    fn split(
        &self,
        file: &Subject<'_>,
        ranges: BlockRanges,
        rooms: &Rooms,
        whole: &Placement,
        owed: &[String],
        stalled: &impl Fn(&str) -> bool,
    ) -> Assignment {
        let down = |name: &String| {
            stalled(name)
                || !self
                    .targets
                    .iter()
                    .any(|t| t.name == *name && (self.live)(t))
        };
        let owed: Vec<String> = file
            .policy
            .must_hold
            .iter()
            .filter(|name| owed.contains(name) || down(name))
            .cloned()
            .collect();
        let policy = without(file.policy, &owed);
        let mut entire: Vec<String> = file.copies.whole.clone();
        entire.retain(|name| !owed.contains(name));
        for name in whole.holders.iter().filter(|name| !owed.contains(name)) {
            let required = policy.must_hold.contains(name);
            if !entire.contains(name) && (required || entire.len() < policy.wanted_copies()) {
                entire.push(name.clone());
            }
        }
        let candidates: Vec<RangeCandidate<'_>> = self
            .targets
            .iter()
            .filter(|t| {
                t.role == TargetRole::Store
                    && t.device.is_some()
                    && (self.live)(t)
                    && (self.verifies_parts)(t)
                    && !stalled(&t.name)
                    && !owed.contains(&t.name)
                    && !entire.contains(&t.name)
            })
            .map(|target| RangeCandidate {
                target,
                room: rooms
                    .of(target, file.held_bytes(&target.name))
                    .unwrap_or(u64::MAX),
                weight: self.figures.get(&target.name).map(|figure| figure.weight),
            })
            .collect();
        let placements = place_ranges(&RangeRequest {
            path: file.path,
            ranges,
            policy: &policy,
            targets: self.targets,
            whole: &entire,
            owed: &owed,
            copies: &file.copies,
            candidates: &candidates,
        });
        Assignment::Split(Split::new(
            ranges,
            placements.into_iter().map(|p| p.holders).collect(),
        ))
    }
}

/// `policy` with `must_hold` naming none of `owed`.
fn without(policy: &ReplicationPolicy, owed: &[String]) -> ReplicationPolicy {
    let mut relaxed = policy.clone();
    relaxed.must_hold.retain(|name| !owed.contains(name));
    relaxed
}

#[cfg(test)]
#[path = "assign_tests.rs"]
mod tests;
