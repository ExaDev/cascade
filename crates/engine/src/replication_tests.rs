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
        used_bytes: 0,
    }
}

fn live_except(down: &'static [&'static str]) -> impl Fn(&Target) -> TargetState {
    move |t| TargetState {
        live: !down.contains(&t.name.as_str()),
        used_bytes: 0,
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
        let placement = place(&format!("f{i}"), 11, &one, &sized, all_live);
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
