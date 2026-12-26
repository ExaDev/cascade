use std::collections::HashMap;

use cascade_config::parse::gitignore;

use super::*;

fn policy(directive: &str) -> Result<ReplicationPolicy, ReplicationError> {
    let config = gitignore::parse(&format!(":policy {directive}\n")).unwrap();
    ReplicationPolicy::resolve(config.policy.as_ref())
}

fn targets(directives: &str) -> Vec<Target> {
    resolve_targets(&gitignore::parse(directives).unwrap().target).unwrap()
}

fn all_live(_: &Target) -> TargetState {
    TargetState {
        live: true,
        room_bytes: None,
        budget_bytes: None,
    }
}

fn live_except(down: &'static [&'static str]) -> impl Fn(&Target) -> TargetState {
    move |t| TargetState {
        live: !down.contains(&t.name.as_str()),
        room_bytes: None,
        budget_bytes: None,
    }
}

const STORES: &str = ":target name=a\n:target name=b\n:target name=c\n";

/// The policy table: each row is the keys a scope sets and the policy, or
/// the error, they resolve to.
#[test]
fn policy_table() {
    let rows: [(&str, Result<ReplicationPolicy, ReplicationError>); 6] = [
        ("writers=any", Ok(ReplicationPolicy::default())),
        (
            "min_copies=2",
            Ok(ReplicationPolicy {
                min_copies: 2,
                ..ReplicationPolicy::default()
            }),
        ),
        (
            "min_copies=2 max_copies=3 must_hold=x",
            Ok(ReplicationPolicy {
                min_copies: 2,
                min_zones: 1,
                max_copies: Some(3),
                must_hold: vec!["x".into()],
            }),
        ),
        (
            "min_copies=3 max_copies=2",
            Err(ReplicationError::MinAboveMax { min: 3, max: 2 }),
        ),
        (
            "max_copies=1 must_hold=x,y",
            Err(ReplicationError::MustHoldAboveMax { named: 2, max: 1 }),
        ),
        (
            "min_copies=1 max_copies=1",
            Ok(ReplicationPolicy {
                min_copies: 1,
                min_zones: 1,
                max_copies: Some(1),
                must_hold: Vec::new(),
            }),
        ),
    ];
    for (directive, expected) in rows {
        assert_eq!(policy(directive), expected, "{directive}");
    }
}

/// A child setting only `max_copies` is checked against the parent's
/// `min_copies`: the check runs on the resolved walk, not per file.
#[test]
fn bounds_are_checked_across_layers() {
    let walked = cascade_config::merge::resolve_from_configs(vec![
        gitignore::parse(":policy min_copies=3\n").unwrap(),
        gitignore::parse(":policy max_copies=2\n").unwrap(),
    ]);
    assert_eq!(
        ReplicationPolicy::resolve(walked.policy.as_ref()),
        Err(ReplicationError::MinAboveMax { min: 3, max: 2 })
    );
}

#[test]
fn must_hold_must_name_a_declared_store() {
    let declared = targets(":target name=a\n:target name=c role=cache\n");
    assert_eq!(
        policy("must_hold=z").unwrap().check_against(&declared),
        Err(ReplicationError::UnknownTarget {
            key: "must_hold",
            name: "z".into()
        })
    );
    assert_eq!(
        policy("must_hold=c").unwrap().check_against(&declared),
        Err(ReplicationError::MustHoldCache("c".into()))
    );
    assert_eq!(
        policy("must_hold=a").unwrap().check_against(&declared),
        Ok(())
    );
}

#[test]
fn duplicate_target_names_are_refused() {
    let configs = gitignore::parse(":target name=a\n:target name=a class=slow\n")
        .unwrap()
        .target;
    assert_eq!(
        resolve_targets(&configs),
        Err(ReplicationError::DuplicateTarget("a".into()))
    );
}

/// With `min_copies = 2` over three stores every path gets exactly two
/// distinct holders, and the load spreads over all three.
#[test]
fn two_copies_over_three_stores_spread_evenly() {
    let stores = targets(STORES);
    let two = policy("min_copies=2").unwrap();
    let mut per_target: HashMap<String, usize> = HashMap::new();
    for i in 0..300 {
        let placement = place(&format!("f{i}"), 1, &two, &stores, all_live);
        assert_eq!(placement.holders.len(), 2);
        assert_ne!(placement.holders[0], placement.holders[1]);
        assert_eq!(placement.shortfall, 0);
        for holder in placement.holders {
            *per_target.entry(holder).or_default() += 1;
        }
    }
    // 600 copies over three targets: each holds about 200. A target holding
    // under a quarter of the copies would mean the ranking is not spreading.
    for name in ["a", "b", "c"] {
        let held = per_target.get(name).copied().unwrap_or(0);
        assert!(held > 150, "{name} holds {held} of 600 copies");
    }
}

/// Removing a target moves only its share: every path keeps its surviving
/// holder and gains one new holder.
#[test]
fn removing_a_target_moves_only_its_share() {
    let stores = targets(STORES);
    let two = policy("min_copies=2").unwrap();
    for i in 0..100 {
        let path = format!("f{i}");
        let before = place(&path, 1, &two, &stores, all_live);
        let after = place(&path, 1, &two, &stores, live_except(&["b"]));
        assert_eq!(after.holders.len(), 2, "{path} repaired to two copies");
        assert!(!after.holders.contains(&"b".to_owned()));
        for kept in before.holders.iter().filter(|h| *h != "b") {
            assert!(after.holders.contains(kept), "{path} moved {kept}");
        }
    }
}

#[test]
fn a_shortfall_is_reported_when_too_few_stores_are_live() {
    let stores = targets(STORES);
    let three = policy("min_copies=3").unwrap();
    let placement = place("f", 1, &three, &stores, live_except(&["a", "b"]));
    assert_eq!(placement.holders, vec!["c".to_owned()]);
    assert_eq!(placement.shortfall, 2);
}

/// `must_hold` is always named, first, and a down required target is a
/// shortfall rather than replaced.
#[test]
fn must_hold_is_named_first_and_never_replaced() {
    let stores = targets(":target name=a\n:target name=b\n:target name=slow class=slow\n");
    let rule = policy("min_copies=2 must_hold=slow").unwrap();
    for i in 0..50 {
        let placement = place(&format!("f{i}"), 1, &rule, &stores, all_live);
        assert_eq!(placement.holders.first().map(String::as_str), Some("slow"));
        assert_eq!(placement.holders.len(), 2);
    }
    let down = place("f", 1, &rule, &stores, live_except(&["slow"]));
    assert_eq!(down.holders.first().map(String::as_str), Some("slow"));
    assert_eq!(down.shortfall, 1);
}

#[test]
fn caches_are_never_named() {
    let mixed = targets(":target name=a\n:target name=c1 role=cache\n:target name=c2 role=cache\n");
    let three = policy("min_copies=3").unwrap();
    let placement = place("f", 1, &three, &mixed, all_live);
    assert_eq!(placement.holders, vec!["a".to_owned()]);
    assert_eq!(placement.shortfall, 2);
}

#[test]
fn max_copies_caps_the_holders() {
    let stores = targets(STORES);
    let capped = policy("min_copies=1 max_copies=1 must_hold=a").unwrap();
    assert_eq!(
        place("f", 1, &capped, &stores, all_live).holders,
        vec!["a".to_owned()]
    );
}

/// Copies spread across zones before a second lands in any one zone.
#[test]
fn copies_spread_across_zones_first() {
    let zoned = targets(
        ":target name=h1 zone=home\n:target name=h2 zone=home\n:target name=h3 zone=home\n:target name=far zone=office\n",
    );
    let two = policy("min_copies=2").unwrap();
    for i in 0..50 {
        let placement = place(&format!("f{i}"), 1, &two, &zoned, all_live);
        assert!(
            placement.holders.contains(&"far".to_owned()),
            "f{i}: {placement:?}"
        );
    }
}

/// A target without room for the file is passed over.
#[test]
fn a_full_target_is_passed_over() {
    let sized = targets(":target name=small capacity=10B\n:target name=big\n");
    let one = policy("min_copies=1 must_hold=").unwrap();
    for i in 0..30 {
        let placement = place(&format!("f{i}"), 11, &one, &sized, |t| TargetState {
            room_bytes: t.capacity,
            ..all_live(t)
        });
        assert_eq!(placement.holders, vec!["big".to_owned()]);
    }
}

#[test]
fn reads_go_to_the_fastest_class_first() {
    let mixed = targets(
        ":target name=z class=fast\n:target name=a class=archive\n:target name=s class=slow\n",
    );
    let refs: Vec<&Target> = mixed.iter().collect();
    let order: Vec<&str> = read_order(&refs).iter().map(|t| t.name.as_str()).collect();
    assert_eq!(order, ["z", "s", "a"]);
}

/// The ranking is a pinned function of the path and names, so nodes built
/// from different releases agree.
#[test]
fn rendezvous_weights_are_stable() {
    assert_eq!(rendezvous("f", "a"), rendezvous("f", "a"));
    assert_ne!(rendezvous("f", "a"), rendezvous("f", "b"));
    assert_ne!(rendezvous("f", "a"), rendezvous("fa", ""));
}

/// Budgets keyed by target name, as each target reported them.
fn budgets(figures: &'static [(&'static str, u64)]) -> impl Fn(&Target) -> TargetState {
    move |t| TargetState {
        live: true,
        room_bytes: None,
        budget_bytes: figures
            .iter()
            .find(|(name, _)| *name == t.name)
            .map(|(_, bytes)| *bytes),
    }
}

/// How many of `files` paths each target holds a copy of.
fn copies_held(
    stores: &[Target],
    copies: &str,
    files: usize,
    state: impl Fn(&Target) -> TargetState,
) -> HashMap<String, usize> {
    let wanted = policy(copies).unwrap();
    let mut held: HashMap<String, usize> = HashMap::new();
    for i in 0..files {
        for holder in place(&format!("f{i}"), 1, &wanted, stores, &state).holders {
            *held.entry(holder).or_default() += 1;
        }
    }
    held
}

/// Files placed in the share tests.
const FILES: usize = 3000;

/// Three standard deviations of a binomial count over [`FILES`] files, at
/// worst `3 * sqrt(FILES / 4)`, rounded up.
const TOLERANCE: usize = 83;

/// Files over targets of unequal budget: a target holds a copy of a file with
/// probability `min_copies * budget / total`, so its share of copies tracks
/// its share of budget. With budgets 40, 35 and 25 and two copies the
/// probabilities are 0.80, 0.70 and 0.50, so the targets hold about 2400,
/// 2100 and 1500 of the files.
#[test]
fn copies_follow_each_targets_budget() {
    let stores = targets(STORES);
    let held = copies_held(
        &stores,
        "min_copies=2",
        FILES,
        budgets(&[("a", 40), ("b", 35), ("c", 25)]),
    );
    for (name, expected) in [("a", 2400), ("b", 2100), ("c", 1500)] {
        let got = held.get(name).copied().unwrap_or(0);
        assert!(
            got.abs_diff(expected) <= TOLERANCE,
            "{name} holds {got} of {FILES} files, expected {expected} within {TOLERANCE}"
        );
    }
}

/// A target whose budget is over its share of the copies cannot hold more
/// than every file: it holds all of them, and the rest of the copies follow
/// the other budgets. Budgets 800, 150 and 50 with two copies give `a` every
/// file, then `b` and `c` the second copy in the ratio 150 to 50, so 2250 and
/// 750 of the files. Without the cap `a` would claim 1.6 copies of every file
/// and the others would be left with 0.4 between them, holding about 1800 and
/// 600.
#[test]
fn a_target_over_its_share_holds_every_file_and_the_rest_follow() {
    let stores = targets(STORES);
    let held = copies_held(
        &stores,
        "min_copies=2",
        FILES,
        budgets(&[("a", 800), ("b", 150), ("c", 50)]),
    );
    assert_eq!(held.get("a").copied(), Some(FILES));
    for (name, expected) in [("b", 2250), ("c", 750)] {
        let got = held.get(name).copied().unwrap_or(0);
        assert!(
            got.abs_diff(expected) <= TOLERANCE,
            "{name} holds {got} of {FILES} files, expected {expected} within {TOLERANCE}"
        );
    }
}

/// Equal budgets, or none reported, rank exactly as the unweighted
/// rendezvous does, so a deployment that reports nothing keeps every path
/// where it is.
#[test]
fn equal_or_missing_budgets_keep_the_unweighted_ranking() {
    let stores = targets(STORES);
    let two = policy("min_copies=2").unwrap();
    for i in 0..200 {
        let path = format!("f{i}");
        let plain = place(&path, 1, &two, &stores, all_live);
        let equal = place(
            &path,
            1,
            &two,
            &stores,
            budgets(&[("a", 7), ("b", 7), ("c", 7)]),
        );
        assert_eq!(plain, equal);
    }
}

/// Weights and zones together: `a` and `b` share a zone holding 60 of the 100
/// in budgets, so by budget that zone is over its share and takes one copy of
/// every file, split between its members in the ratio 30 to 30; the other
/// copy goes to `c` or `d` in the ratio 30 to 10. No file ever has both of
/// the shared zone's members, which sampling targets one by one would give
/// to a third of the files, and `d` is held by a quarter of the files, not
/// the half an unweighted choice between the other zones would give it.
#[test]
fn weighted_copies_still_take_one_per_zone() {
    let stores = targets(
        ":target name=a zone=west\n:target name=b zone=west\n:target name=c zone=east\n:target name=d zone=north\n",
    );
    let wanted = policy("min_copies=2").unwrap();
    let state = budgets(&[("a", 30), ("b", 30), ("c", 30), ("d", 10)]);
    let mut held: HashMap<String, usize> = HashMap::new();
    for i in 0..FILES {
        let holders = place(&format!("f{i}"), 1, &wanted, &stores, &state).holders;
        assert_eq!(holders.len(), 2);
        assert!(
            !(holders.contains(&"a".to_owned()) && holders.contains(&"b".to_owned())),
            "f{i} holds both targets of one zone: {holders:?}"
        );
        for holder in holders {
            *held.entry(holder).or_default() += 1;
        }
    }
    for (name, expected) in [("a", 1500), ("b", 1500), ("c", 2250), ("d", 750)] {
        let got = held.get(name).copied().unwrap_or(0);
        assert!(
            got.abs_diff(expected) <= TOLERANCE,
            "{name} holds {got} of {FILES} files, expected {expected} within {TOLERANCE}"
        );
    }
}

const SITES: &str = ":target name=a zone=home\n:target name=b zone=home\n:target name=c zone=away\n:target name=d\n";

/// `min_zones` names a copy in a second zone whatever the ranking prefers, and a target with no zone does not stand in for one.
#[test]
fn min_zones_names_a_holder_in_each_zone_asked_for() {
    let policy = policy("min_copies=2 min_zones=2").unwrap();
    for i in 0..64 {
        let placed = place(&format!("f{i}"), 1, &policy, &targets(SITES), all_live);
        assert_eq!(placed.holders.len(), 2, "{placed:?}");
        assert!(placed.holders.contains(&"c".to_owned()), "{placed:?}");
        assert!(!placed.holders.contains(&"d".to_owned()), "{placed:?}");
        assert_eq!(placed.shortfall, 0);
    }
}

/// Required targets all in one zone still get a copy in another.
#[test]
fn min_zones_adds_to_a_must_hold_in_one_zone() {
    let policy = policy("min_zones=2 must_hold=a,b").unwrap();
    let placed = place("f", 1, &policy, &targets(SITES), all_live);
    assert_eq!(placed.holders, ["a", "b", "c"]);
    assert_eq!(placed.shortfall, 0);
}

/// A zone nothing live can give is a shortfall, not a further copy at home.
#[test]
fn a_zone_that_is_down_is_a_shortfall() {
    let policy = policy("min_zones=2").unwrap();
    let placed = place("f", 1, &policy, &targets(SITES), live_except(&["c"]));
    assert_eq!(placed.holders.len(), 1, "{placed:?}");
    assert_eq!(placed.shortfall, 1);
}

/// Copies already in one zone are kept and one holder is added for the missing zone.
#[test]
fn spreading_keeps_verified_copies_and_adds_one_per_missing_zone() {
    let policy = policy("min_copies=2 min_zones=2").unwrap();
    let held = ["a".to_owned(), "b".to_owned()];
    let named = ["b".to_owned(), "d".to_owned(), "c".to_owned()];
    assert_eq!(policy.zones_short(&held, &targets(SITES)), 1);
    assert_eq!(
        policy.spread(&held, &named, &targets(SITES)),
        ["a", "b", "c"]
    );
}

#[test]
fn min_zones_above_max_copies_is_refused() {
    assert_eq!(
        policy("min_zones=2 max_copies=1"),
        Err(ReplicationError::ZonesAboveMax { zones: 2, max: 1 })
    );
}

const MACHINES: &str =
    ":target name=a device=A\n:target name=b device=B\n:target name=c device=C\n";

fn heard(rows: &[(&str, &[&str])]) -> std::collections::BTreeMap<String, Vec<String>> {
    rows.iter()
        .map(|(d, others)| {
            (
                (*d).to_owned(),
                others.iter().map(|o| (*o).to_owned()).collect(),
            )
        })
        .collect()
}

fn zones(targets: &[Target]) -> Vec<Option<&str>> {
    targets.iter().map(|t| t.zone.as_deref()).collect()
}

/// Machines that hear each other, one way or both, are one site; a machine apart is another.
#[test]
fn machines_on_one_link_are_one_inferred_zone() {
    let inferred = infer_zones(&targets(MACHINES), &heard(&[("B", &["A"]), ("C", &[])]));
    assert_eq!(
        zones(&inferred),
        [Some("lan:A"), Some("lan:A"), Some("lan:C")]
    );
}

/// An undeclared machine heard by a declared one takes its zone, so one link never counts twice.
#[test]
fn an_undeclared_machine_takes_the_zone_declared_on_its_link() {
    let declared =
        ":target name=a device=A zone=home\n:target name=b device=B\n:target name=c device=C\n";
    let inferred = infer_zones(&targets(declared), &heard(&[("A", &["B"])]));
    assert_eq!(zones(&inferred), [Some("home"), Some("home"), None]);
}

/// Nothing is known of a machine that never reported and was never heard.
#[test]
fn an_unknown_machine_has_no_zone() {
    let inferred = infer_zones(&targets(MACHINES), &heard(&[("A", &[]), ("B", &[])]));
    assert_eq!(zones(&inferred), [Some("lan:A"), Some("lan:B"), None]);
}

/// A fleet on one link with nothing declared places exactly as one with no zones.
#[test]
fn a_single_site_with_nothing_declared_is_left_unzoned() {
    let inferred = infer_zones(&targets(MACHINES), &heard(&[("A", &["B", "C"])]));
    assert_eq!(inferred, targets(MACHINES));
}

/// Two copies on one inferred site are still short of a second zone, so neither may be evicted for the other.
#[test]
fn one_inferred_site_does_not_meet_min_zones() {
    let inferred = infer_zones(&targets(MACHINES), &heard(&[("A", &["B"]), ("C", &[])]));
    let policy = policy("min_zones=2").unwrap();
    let held = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(policy.zones_short(&held(&["a", "b"]), &inferred), 1);
    assert_eq!(policy.zones_short(&held(&["a", "c"]), &inferred), 0);
}
