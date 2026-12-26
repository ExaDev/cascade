use std::collections::HashSet;

use cascade_config::{TargetClass, TargetRole};

use super::*;

const BLOCK: u64 = 1000;

fn names(held: &[&str]) -> Vec<String> {
    held.iter().map(|n| (*n).to_owned()).collect()
}

fn machine(name: &str) -> Target {
    Target {
        name: name.into(),
        class: TargetClass::Fast,
        role: TargetRole::Store,
        zone: None,
        capacity: None,
        device: Some(format!("dev-{name}")),
    }
}

fn cloud(name: &str, capacity: Option<u64>) -> Target {
    Target {
        device: None,
        capacity,
        ..machine(name)
    }
}

fn wants(min_copies: u32, must_hold: &[&str]) -> ReplicationPolicy {
    ReplicationPolicy {
        min_copies,
        must_hold: names(must_hold),
        ..ReplicationPolicy::default()
    }
}

/// Targets with the room given, in blocks; one left out reported nothing.
struct World {
    targets: Vec<Target>,
    figures: HashMap<String, Figure>,
    down: HashSet<&'static str>,
    counts_only: HashSet<&'static str>,
}

impl World {
    fn new(targets: Vec<Target>, room: &[(&str, u64)]) -> Self {
        Self {
            targets,
            figures: room
                .iter()
                .map(|(name, blocks)| {
                    let figure = Figure {
                        weight: 1,
                        room: blocks * BLOCK,
                    };
                    ((*name).to_owned(), figure)
                })
                .collect(),
            down: HashSet::new(),
            counts_only: HashSet::new(),
        }
    }

    fn assign(&self, file: &Subject<'_>, rooms: &mut Rooms, stalled: &[&str]) -> Decision {
        let live = |t: &Target| !self.down.contains(t.name.as_str());
        let verifies_parts = |t: &Target| !self.counts_only.contains(t.name.as_str());
        Assigner {
            targets: &self.targets,
            figures: &self.figures,
            live: &live,
            verifies_parts: &verifies_parts,
        }
        .assign(file, rooms, &|name| stalled.contains(&name))
    }

    fn decide(&self, file: &Subject<'_>) -> Assignment {
        self.assign(file, &mut Rooms::new(&self.figures), &[])
            .assignment
    }
}

fn file<'a>(path: &'a str, blocks: u64, policy: &'a ReplicationPolicy) -> Subject<'a> {
    Subject {
        path,
        size: blocks * BLOCK,
        policy,
        copies: FileCopies::default(),
        ranges: Some(BlockRanges::new(blocks * BLOCK, 1000)),
    }
}

fn split(assignment: Assignment) -> Split {
    match assignment {
        Assignment::Split(split) => split,
        Assignment::Whole(placement) => panic!("placed whole: {placement:?}"),
    }
}

/// How many holders range `range` has.
fn holders_of(split: &Split, range: u64) -> usize {
    split
        .shares
        .iter()
        .filter(|(_, share)| share.contains(range))
        .count()
}

/// A file with the copies its policy wants keeps exactly those: a placement
/// that now names others, from figures that moved, adds nothing.
#[test]
fn a_file_with_its_wanted_copies_keeps_them_when_figures_move() {
    let world = World::new(vec![machine("a"), machine("b"), machine("c")], &[("b", 99)]);
    let two = wants(2, &[]);
    for held in [names(&["a", "c"]), names(&["a", "b", "c"])] {
        for i in 0..20 {
            let path = format!("f{i}");
            let mut file = file(&path, 4, &two);
            file.copies.whole.clone_from(&held);
            let Assignment::Whole(placed) = world.decide(&file) else {
                panic!("split");
            };
            assert_eq!((placed.holders, placed.shortfall), (held.clone(), 0));
        }
    }
}

#[test]
fn a_file_short_of_copies_or_of_a_required_one_is_still_placed() {
    let world = World::new(vec![machine("a"), machine("b"), machine("c")], &[]);
    let two = wants(2, &[]);
    let mut short = file("f", 4, &two);
    short.copies.whole = names(&["a"]);
    assert_eq!(world.decide(&short).holders().len(), 2);
    let required = wants(1, &["c"]);
    let mut lacking = file("f", 4, &required);
    lacking.copies.whole = names(&["a"]);
    assert!(world.decide(&lacking).names("c"));
}

/// Files go whole while enough targets have room for them whole, whatever
/// room the rest have, and by range once they do not.
#[test]
fn a_file_is_split_only_when_too_few_targets_have_room_for_it() {
    let stores = || vec![machine("a"), machine("b"), machine("c")];
    let two = wants(2, &[]);
    let roomy = World::new(stores(), &[("a", 12), ("b", 12), ("c", 3)]);
    let Assignment::Whole(placed) = roomy.decide(&file("f", 12, &two)) else {
        panic!("split");
    };
    let mut holders = placed.holders;
    holders.sort();
    assert_eq!(holders, ["a", "b"]);
    let tight = World::new(stores(), &[("a", 9), ("b", 9), ("c", 9)]);
    let placed = split(tight.decide(&file("f", 12, &two)));
    assert!((0..12).all(|range| holders_of(&placed, range) == 2));
    // Too few targets is no reason to split.
    let two_left = World {
        down: HashSet::from(["b", "c"]),
        ..World::new(stores(), &[("a", 12), ("b", 12), ("c", 12)])
    };
    assert_eq!(two_left.decide(&file("f", 12, &two)).holders(), ["a"]);
}

/// A cloud store holds a file whole or not at all, and the machines share the
/// copies it does not make.
#[test]
fn a_cloud_store_takes_a_whole_copy_beside_the_split_ones() {
    let targets = vec![machine("a"), machine("b"), cloud("s3", None)];
    let world = World::new(targets, &[("a", 7), ("b", 7)]);
    let policy = wants(2, &["s3"]);
    let placed = split(world.decide(&file("f", 12, &policy)));
    assert!(
        placed
            .shares
            .iter()
            .any(|(n, s)| n == "s3" && s.count() == 12)
    );
    assert!((0..12).all(|range| holders_of(&placed, range) == 2));
}

/// A machine that must hold a file it has no room for stays named for all of
/// it, and the policy's copies are made without it.
#[test]
fn a_required_machine_without_room_still_owes_the_whole_file() {
    let targets = vec![machine("a"), machine("b"), machine("c"), machine("m")];
    let world = World::new(targets, &[("a", 9), ("b", 9), ("c", 9), ("m", 2)]);
    let policy = wants(2, &["m"]);
    let subject = file("f", 12, &policy);
    let placed = split(world.decide(&subject));
    assert_eq!(placed.missing("m", &subject.copies).count(), 12);
    assert!((0..12).all(|range| holders_of(&placed, range) == 3));
}

/// A peer that cannot say which blocks it has is given files whole only.
#[test]
fn a_target_whose_parts_cannot_be_verified_is_given_none() {
    let targets = vec![machine("a"), machine("b"), machine("old")];
    let world = World {
        counts_only: HashSet::from(["old"]),
        ..World::new(targets, &[("a", 9), ("b", 9), ("old", 9)])
    };
    let two = wants(2, &[]);
    let placed = split(world.decide(&file("f", 12, &two)));
    assert!(!Assignment::Split(placed).names("old"));
}

/// Two files that each fit a target do not both go to it when only one does.
#[test]
fn room_promised_to_one_file_is_not_promised_to_the_next() {
    let world = World::new(vec![machine("a"), machine("b")], &[("a", 10), ("b", 10)]);
    let one = wants(1, &[]);
    let mut rooms = Rooms::new(&world.figures);
    let mut given: Vec<String> = Vec::new();
    for path in ["f1", "f2"] {
        let decision = world.assign(&file(path, 8, &one), &mut rooms, &[]);
        given.extend(decision.assignment.holders().into_iter().map(Into::into));
    }
    given.sort();
    assert_eq!(given, ["a", "b"]);
}

/// A target stalled for a split file keeps the ranges it holds and owes no
/// others; they go to the rest.
#[test]
fn a_stalled_holder_keeps_what_it_has_and_is_given_nothing_more() {
    let targets = vec![machine("a"), machine("b"), machine("c")];
    let world = World::new(targets, &[("a", 12), ("b", 12), ("c", 11)]);
    let one = wants(1, &[]);
    let mut subject = file("f", 14, &one);
    let mut held = IndexSet::new(14);
    held.insert(0);
    held.insert(5);
    subject.copies.parts.push(("c".into(), held.clone()));
    let mut rooms = Rooms::new(&world.figures);
    let decision = world.assign(&subject, &mut rooms, &["c"]);
    let placed = split(decision.assignment);
    let share = placed.shares.iter().find(|(n, _)| n == "c").map(|(_, s)| s);
    assert_eq!(share, Some(&held));
    assert!((0..14).all(|range| holders_of(&placed, range) == 1));
}

/// A required machine without room for a file fetches none of it, so a small
/// file placed after it still has the machine's room.
#[test]
fn a_file_a_machine_cannot_take_uses_none_of_its_room() {
    let world = World::new(vec![machine("m"), machine("a")], &[("m", 2), ("a", 0)]);
    let required = wants(1, &["m"]);
    let one = wants(1, &[]);
    let mut rooms = Rooms::new(&world.figures);
    world.assign(&file("a-big", 12, &required), &mut rooms, &[]);
    let after = world.assign(&file("b-small", 1, &one), &mut rooms, &[]);
    let Assignment::Whole(placed) = after.assignment else {
        panic!("split");
    };
    assert_eq!((placed.holders, placed.shortfall), (names(&["m"]), 0));
}
