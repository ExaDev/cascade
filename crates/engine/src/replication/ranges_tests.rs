use std::collections::BTreeMap;

use cascade_config::parse::gitignore;

use super::*;
use crate::replication::resolve_targets;

const BLOCK: u32 = 1000;

fn policy(directive: &str) -> ReplicationPolicy {
    let config = gitignore::parse(&format!(":policy {directive}\n")).unwrap();
    ReplicationPolicy::resolve(config.policy.as_ref()).unwrap()
}

fn targets(directives: &str) -> Vec<Target> {
    resolve_targets(&gitignore::parse(directives).unwrap().target).unwrap()
}

const STORES: &str = ":target name=a\n:target name=b\n:target name=c\n";

/// One file being placed over targets with room for so many of its blocks.
struct Case {
    policy: ReplicationPolicy,
    targets: Vec<Target>,
    room: BTreeMap<&'static str, u64>,
    weights: BTreeMap<&'static str, u64>,
    blocks: u64,
    whole: Vec<String>,
    owed: Vec<String>,
}

impl Case {
    fn new(directive: &str, stores: &str, room: &[(&'static str, u64)], blocks: u64) -> Self {
        Self {
            policy: policy(directive),
            targets: targets(stores),
            room: room.iter().copied().collect(),
            weights: BTreeMap::new(),
            blocks,
            whole: Vec::new(),
            owed: Vec::new(),
        }
    }

    fn ranges(&self) -> BlockRanges {
        BlockRanges::new(self.blocks * u64::from(BLOCK), BLOCK)
    }

    fn place(&self, copies: &FileCopies) -> Vec<Placement> {
        let candidates: Vec<RangeCandidate<'_>> = self
            .targets
            .iter()
            .filter_map(|target| {
                let blocks = self.room.get(target.name.as_str())?;
                Some(RangeCandidate {
                    target,
                    room: blocks * u64::from(BLOCK),
                    weight: self.weights.get(target.name.as_str()).copied(),
                })
            })
            .collect();
        let placed = place_ranges(&RangeRequest {
            path: "big.bin",
            ranges: self.ranges(),
            policy: &self.policy,
            targets: &self.targets,
            whole: &self.whole,
            owed: &self.owed,
            copies,
            candidates: &candidates,
        });
        assert_eq!(placed.len() as u64, self.ranges().count());
        for (range, placement) in placed.iter().enumerate() {
            let mut distinct = placement.holders.clone();
            distinct.sort();
            distinct.dedup();
            assert_eq!(
                distinct.len(),
                placement.holders.len(),
                "range {range} names a holder twice: {placement:?}"
            );
        }
        for (name, blocks) in &self.room {
            let given = share(&placed, name).len() as u64;
            assert!(
                self.whole.iter().any(|w| w == name) || given <= *blocks,
                "{name} is given {given} blocks and has room for {blocks}"
            );
        }
        placed
    }
}

/// The ranges `placed` names `target` for.
fn share(placed: &[Placement], target: &str) -> Vec<u64> {
    (0u64..)
        .zip(placed)
        .filter(|(_, p)| p.holders.iter().any(|h| h == target))
        .map(|(range, _)| range)
        .collect()
}

/// What the copies are once each target holds the ranges `held` gives it.
fn copies(count: u64, held: &[(&str, &[u64])]) -> FileCopies {
    FileCopies {
        whole: Vec::new(),
        parts: held
            .iter()
            .map(|(name, ranges)| {
                let mut set = IndexSet::new(count);
                for range in *ranges {
                    set.insert(*range);
                }
                ((*name).to_owned(), set)
            })
            .collect(),
    }
}

fn shortfall(placed: &[Placement]) -> usize {
    placed.iter().map(|p| p.shortfall).sum()
}

#[test]
fn ranges_cover_every_block_once() {
    for (size, block_size) in [
        (0, 1000),
        (1, 1000),
        (1000, 1000),
        (1001, 1000),
        (5_000_123, 1000),
        (1024 * 1000, 1000),
        (1025 * 1000, 1000),
    ] {
        let ranges = BlockRanges::new(size, block_size);
        assert!(ranges.count() <= MAX_RANGES_PER_FILE);
        let mut next = 0;
        let mut bytes = 0;
        for range in 0..ranges.count() {
            let blocks = ranges.blocks(range);
            assert_eq!(blocks.start, next);
            assert!(!blocks.is_empty());
            next = blocks.end;
            bytes += ranges.bytes(range);
        }
        assert_eq!(next, size.div_ceil(u64::from(block_size)));
        assert_eq!(bytes, size, "{size} bytes in blocks of {block_size}");
    }
}

#[test]
fn a_range_is_covered_only_with_every_block_of_it() {
    // 2500 blocks make ranges of three.
    let ranges = BlockRanges::new(2500 * 1000, 1000);
    assert_eq!(ranges.blocks(0), 0..3);
    assert_eq!(ranges.blocks(833), 2499..2500);
    let held = ranges.covered(|block| block != 4);
    assert_eq!(held.missing().collect::<Vec<_>>(), [1]);
    let same = ranges.covered_by(&HolderBlocks {
        total_blocks: 2500,
        held_blocks: 2499,
        missing_blocks: vec![4],
        ..HolderBlocks::whole_object("a", None)
    });
    assert_eq!(same, held);
}

/// Three targets that each have room for two thirds of a file hold two copies
/// of every range between them, with not a block of room to spare.
#[test]
fn targets_with_exactly_the_room_between_them_take_every_copy() {
    let case = Case::new("min_copies=2", STORES, &[("a", 8), ("b", 8), ("c", 8)], 12);
    let placed = case.place(&FileCopies::default());
    assert_eq!(shortfall(&placed), 0, "{placed:?}");
    assert!(placed.iter().all(|p| p.holders.len() == 2));
    for name in ["a", "b", "c"] {
        assert_eq!(share(&placed, name).len(), 8);
    }
}

/// Whatever the targets' room, a file they can hold is placed with no
/// shortfall: `k` copies of `n` ranges fit exactly when the targets' room,
/// each counted for at most `n` ranges, adds up to `k * n`.
#[test]
fn a_file_the_targets_can_hold_is_never_short() {
    let stores = ":target name=a\n:target name=b\n:target name=c\n:target name=d\n:target name=e\n";
    let names = ["a", "b", "c", "d", "e"];
    let mut state = 7u64;
    let mut placeable = 0;
    for _ in 0..400 {
        let blocks = 1 + next(&mut state) % 24;
        let copies = 1 + next(&mut state) % 3;
        let room: Vec<(&'static str, u64)> = names
            .iter()
            .map(|name| (*name, next(&mut state) % (blocks + 3)))
            .collect();
        let case = Case::new(&format!("min_copies={copies}"), stores, &room, blocks);
        let placed = case.place(&FileCopies::default());
        let fits = room.iter().map(|(_, r)| r.min(&blocks)).sum::<u64>() >= copies * blocks;
        assert_eq!(
            shortfall(&placed) == 0,
            fits,
            "{copies} copies of {blocks} ranges over {room:?}: {placed:?}"
        );
        placeable += u32::from(fits);
    }
    assert!((50..350).contains(&placeable), "{placeable} cases fit");
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state >> 8
}

/// Where nothing is short of room, targets take ranges by weight, and a node
/// that measured one target's room a little lower names the same holders.
#[test]
fn ranges_follow_the_targets_weights_and_not_their_measured_room() {
    let mut case = Case::new(
        "min_copies=1",
        STORES,
        &[("a", 900), ("b", 900), ("c", 900)],
        1000,
    );
    case.weights = [("a", 60), ("b", 30), ("c", 10)].into();
    let placed = case.place(&FileCopies::default());
    // Three standard deviations of a binomial count over 1000 ranges, at most.
    for (name, expected) in [("a", 600), ("b", 300), ("c", 100)] {
        let got = share(&placed, name).len();
        assert!(
            got.abs_diff(expected) <= 48,
            "{name} takes {got} of 1000 ranges, expected about {expected}"
        );
    }
    case.room.insert("a", 880);
    assert_eq!(case.place(&FileCopies::default()), placed);
}

/// Where room runs out every range has its first copy before any has a
/// second, so the file stays readable.
#[test]
fn too_little_room_leaves_second_copies_out_and_not_ranges() {
    let case = Case::new("min_copies=2", STORES, &[("a", 5), ("b", 5), ("c", 5)], 12);
    let placed = case.place(&FileCopies::default());
    assert!(placed.iter().all(|p| !p.holders.is_empty()), "{placed:?}");
    assert_eq!(shortfall(&placed), 24 - 15);
}

/// Every node names the same holders whatever part of its share each has
/// fetched so far.
#[test]
fn the_placement_does_not_change_while_the_holders_fetch_it() {
    let case = Case::new("min_copies=2", STORES, &[("a", 9), ("b", 11), ("c", 8)], 12);
    let planned = case.place(&FileCopies::default());
    let mut state = 11u64;
    for _ in 0..50 {
        let held: Vec<(&str, Vec<u64>)> = ["a", "b", "c"]
            .into_iter()
            .map(|name| {
                let mut ranges = share(&planned, name);
                ranges.retain(|_| next(&mut state).is_multiple_of(2));
                (name, ranges)
            })
            .collect();
        let held: Vec<(&str, &[u64])> = held.iter().map(|(n, r)| (*n, r.as_slice())).collect();
        let now = case.place(&copies(12, &held));
        for name in ["a", "b", "c"] {
            assert_eq!(share(&now, name), share(&planned, name), "{held:?}");
        }
    }
}

/// When a holder goes, its ranges alone get a new holder, and the ranges the
/// others hold stay where they are.
#[test]
fn a_lost_holders_ranges_are_the_only_ones_placed_again() {
    let stores = ":target name=a\n:target name=b\n:target name=c\n:target name=d\n";
    let room = [("a", 9), ("b", 9), ("c", 9), ("d", 9)];
    let mut case = Case::new("min_copies=2", stores, &room, 12);
    let before = case.place(&FileCopies::default());
    case.room.remove("b");
    let kept: Vec<(&str, Vec<u64>)> = ["a", "c", "d"]
        .into_iter()
        .map(|name| (name, share(&before, name)))
        .collect();
    let kept_ref: Vec<(&str, &[u64])> = kept.iter().map(|(n, r)| (*n, r.as_slice())).collect();
    let after = case.place(&copies(12, &kept_ref));
    assert_eq!(shortfall(&after), 0, "{after:?}");
    let mut added = 0;
    for (name, ranges) in &kept {
        let now = share(&after, name);
        assert!(
            ranges.iter().all(|r| now.contains(r)),
            "{name} lost a range"
        );
        added += now.len() - ranges.len();
    }
    assert_eq!(added, share(&before, "b").len());
}

/// A range already held by as many as the policy wants gets no other holder,
/// though a fresh placement would name others.
#[test]
fn ranges_that_have_their_copies_stay_where_they_are() {
    let case = Case::new(
        "min_copies=2",
        STORES,
        &[("a", 12), ("b", 12), ("c", 12)],
        12,
    );
    let all: Vec<u64> = (0..12).collect();
    let (first, second) = all.split_at(6);
    let placed = case.place(&copies(12, &[("a", &all), ("b", first), ("c", second)]));
    assert_eq!(share(&placed, "a"), all);
    assert_eq!(share(&placed, "b"), first);
    assert_eq!(share(&placed, "c"), second);
}

/// A target with room for the whole file holds one copy of every range and
/// the others share the second.
#[test]
fn a_whole_copy_counts_for_every_range() {
    let mut case = Case::new("min_copies=2", STORES, &[("b", 6), ("c", 6)], 12);
    case.whole = vec!["a".into()];
    let placed = case.place(&FileCopies::default());
    assert_eq!(shortfall(&placed), 0);
    assert_eq!(share(&placed, "a").len(), 12);
    assert_eq!(share(&placed, "b").len(), 6);
    assert_eq!(share(&placed, "c").len(), 6);
}

/// A required target that cannot take the file stays named for all of it, is
/// a shortfall, and is no reason to leave out a copy elsewhere.
#[test]
fn an_owed_target_is_named_and_not_counted() {
    let mut case = Case::new("min_copies=2", STORES, &[("a", 8), ("b", 8), ("c", 8)], 12);
    case.targets.extend(targets(":target name=must\n"));
    case.owed = vec!["must".into()];
    let placed = case.place(&FileCopies::default());
    for placement in &placed {
        assert_eq!(placement.holders.first().map(String::as_str), Some("must"));
        assert_eq!((placement.holders.len(), placement.shortfall), (3, 1));
    }
}

/// The copies of a range are in two zones while the zones have room, and
/// `min_zones` calls a range short when they do not.
#[test]
fn copies_of_a_range_are_spread_over_zones() {
    let sites = ":target name=a zone=home\n:target name=b zone=home\n:target name=c zone=away\n";
    let room = [("a", 8), ("b", 8), ("c", 11)];
    let case = Case::new("min_copies=2", sites, &room, 11);
    let placed = case.place(&FileCopies::default());
    assert_eq!(share(&placed, "c").len(), 11, "{placed:?}");
    let small = [("a", 12), ("b", 12), ("c", 5)];
    let lax = Case::new("min_copies=2", sites, &small, 12);
    assert_eq!(shortfall(&lax.place(&FileCopies::default())), 0);
    let strict = Case::new("min_copies=2 min_zones=2", sites, &small, 12);
    assert_eq!(shortfall(&strict.place(&FileCopies::default())), 7);
}

/// One copy asked for in two zones is two copies.
#[test]
fn min_zones_adds_a_copy_beyond_min_copies() {
    let sites = ":target name=a zone=home\n:target name=b zone=away\n";
    let case = Case::new("min_zones=2", sites, &[("a", 9), ("b", 12)], 9);
    let placed = case.place(&FileCopies::default());
    assert_eq!(shortfall(&placed), 0);
    assert!(placed.iter().all(|p| p.holders.len() == 2), "{placed:?}");
}

#[test]
fn copies_are_counted_by_the_range_with_the_fewest() {
    let mut held = copies(3, &[("a", &[0, 1]), ("b", &[1, 2])]);
    assert_eq!(held.fewest(3), 1);
    held.whole.push("c".into());
    assert_eq!(held.fewest(3), 2);
    assert!(held.holds("c", 0) && held.holds("a", 0) && !held.holds("b", 0));
    let sites = targets(":target name=a zone=x\n:target name=b zone=y\n:target name=c zone=x\n");
    let two = policy("min_zones=2");
    assert_eq!(
        held.zones_short(3, &two, &sites),
        1,
        "range 0 is in x alone"
    );
    let full = copies(3, &[("a", &[0, 1, 2]), ("b", &[0, 1, 2])]);
    assert_eq!(full.zones_short(3, &two, &sites), 0);
}
