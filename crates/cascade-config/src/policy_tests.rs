use super::*;
use crate::merge::resolve_from_configs;
use crate::parse::{gitignore, json, toml, yaml};
use crate::targets::{TargetClass, TargetConfig, TargetRole};
use crate::types::CascadeConfig;
use crate::types::MaxSize;

/// The policy every format below spells: one value for every key.
fn full_policy() -> PolicyConfig {
    PolicyConfig {
        writers: Some(Writers::Lease),
        durability: Some(vec!["node-a".into(), "node-b".into()]),
        conflicts: Some(Conflicts::Reject),
        reads: Some(Reads::Latest),
        block_size: Some(BlockSize::new(64 * 1024).unwrap()),
        class: Some(ScopeClass::Sync),
        min_copies: NonZeroU32::new(2),
        min_zones: NonZeroU32::new(2),
        max_copies: NonZeroU32::new(3),
        must_hold: Some(vec!["archive".into()]),
    }
}

#[test]
fn gitignore_policy_directive_parses_every_key() {
    let config = gitignore::parse(
        "*.log\n:policy writers=lease durability=node-a,node-b conflicts=reject reads=latest block_size=64KiB class=sync min_copies=2 min_zones=2 max_copies=3 must_hold=archive\n",
    )
    .unwrap();
    assert_eq!(config.policy, Some(full_policy()));
    assert_eq!(config.ignore.len(), 1);
}

#[test]
fn toml_policy_table_parses_every_key() {
    let config = toml::parse(
        r#"
[policy]
writers = "lease"
durability = ["node-a", "node-b"]
conflicts = "reject"
reads = "latest"
block_size = "64KiB"
class = "sync"
min_copies = 2
min_zones = 2
max_copies = 3
must_hold = ["archive"]
"#,
    )
    .unwrap();
    assert_eq!(config.policy, Some(full_policy()));
}

#[test]
fn yaml_policy_table_parses_every_key() {
    let config = yaml::parse(
        "policy:\n  writers: lease\n  durability: [node-a, node-b]\n  conflicts: reject\n  reads: latest\n  block_size: 64KiB\n  class: sync\n  min_copies: 2\n  min_zones: 2\n  max_copies: 3\n  must_hold: [archive]\n",
    )
    .unwrap();
    assert_eq!(config.policy, Some(full_policy()));
}

#[test]
fn json_policy_table_parses_every_key() {
    let config = json::parse(
        r#"{"policy": {"writers": "lease", "durability": ["node-a", "node-b"], "conflicts": "reject",
            "reads": "latest", "block_size": "64KiB", "class": "sync",
            "min_copies": 2, "min_zones": 2, "max_copies": 3, "must_hold": ["archive"]}}"#,
    )
    .unwrap();
    assert_eq!(config.policy, Some(full_policy()));
}

#[test]
fn volume_class_parses() {
    let config = gitignore::parse(":policy class=volume\n").unwrap();
    assert_eq!(
        config.policy.and_then(|p| p.class),
        Some(ScopeClass::Volume)
    );
}

#[test]
fn empty_durability_is_the_empty_list() {
    let policy = PolicyConfig::parse_directive("durability=").unwrap();
    assert_eq!(policy.durability, Some(Vec::new()));
}

#[test]
fn every_format_rejects_a_bad_value_for_every_enum_key() {
    for key in ["writers", "conflicts", "reads", "class"] {
        assert!(
            gitignore::parse(&format!(":policy {key}=sometimes\n")).is_err(),
            "gitignore accepted {key}=sometimes"
        );
        assert!(
            toml::parse(&format!("[policy]\n{key} = \"sometimes\"\n")).is_err(),
            "toml accepted {key}=sometimes"
        );
        assert!(
            yaml::parse(&format!("policy:\n  {key}: sometimes\n")).is_err(),
            "yaml accepted {key}=sometimes"
        );
        assert!(
            json::parse(&format!("{{\"policy\": {{\"{key}\": \"sometimes\"}}}}")).is_err(),
            "json accepted {key}=sometimes"
        );
    }
}

#[test]
fn block_size_zero_and_garbage_are_rejected() {
    assert!(gitignore::parse(":policy block_size=0B\n").is_err());
    assert!(gitignore::parse(":policy block_size=big\n").is_err());
    assert!(toml::parse("[policy]\nblock_size = \"8GiB\"\n").is_err());
}

#[test]
fn unknown_policy_key_and_malformed_pair_are_rejected() {
    assert!(gitignore::parse(":policy quorum=3\n").is_err());
    assert!(gitignore::parse(":policy writers\n").is_err());
    assert!(gitignore::parse(":policy writers=any writers=lease\n").is_err());
    assert!(toml::parse("[policy]\nquorum = 3\n").is_err());
}

fn layer(directive: &str) -> CascadeConfig {
    gitignore::parse(directive).unwrap()
}

/// Each key follows field-wise nearest-wins: a nearer layer that sets the key
/// overrides it, and one that leaves it unset inherits it. Checked per key
/// against both merge paths (the directory walk and the per-directory merge of
/// several formats).
#[test]
fn every_key_is_nearest_wins_field_by_field() {
    let cases = [
        ("writers=lease", "writers=any"),
        ("durability=node-a", "durability=node-b"),
        ("conflicts=reject", "conflicts=fork"),
        ("reads=latest", "reads=local"),
        ("block_size=64KiB", "block_size=1MiB"),
        ("class=volume", "class=sync"),
        ("min_copies=3", "min_copies=1"),
        ("max_copies=5", "max_copies=2"),
        ("must_hold=archive,r2", "must_hold=node-b"),
    ];
    for (parent, child) in cases {
        let parent_policy = PolicyConfig::parse_directive(parent).unwrap();
        let child_policy = PolicyConfig::parse_directive(child).unwrap();
        let unrelated = "writers=any";
        let unrelated_key = parent.split_once('=').unwrap().0 != "writers";

        // A nearer layer setting the key wins.
        let walked = resolve_from_configs(vec![
            layer(&format!(":policy {parent}\n")),
            layer(&format!(":policy {child}\n")),
        ]);
        assert_eq!(walked.policy, Some(child_policy.clone()), "walk {child}");
        let mut merged = layer(&format!(":policy {parent}\n"));
        merged.merge(layer(&format!(":policy {child}\n")));
        assert_eq!(merged.policy, Some(child_policy), "merge {child}");

        // A nearer layer setting only some other key inherits this one.
        if unrelated_key {
            let mut expected = parent_policy.clone();
            expected.writers = Some(Writers::Any);
            let walked = resolve_from_configs(vec![
                layer(&format!(":policy {parent}\n")),
                layer(&format!(":policy {unrelated}\n")),
            ]);
            assert_eq!(
                walked.policy,
                Some(expected.clone()),
                "walk inherits {parent}"
            );
            let mut merged = layer(&format!(":policy {parent}\n"));
            merged.merge(layer(&format!(":policy {unrelated}\n")));
            assert_eq!(merged.policy, Some(expected), "merge inherits {parent}");
        }
    }
}

/// A child that changes only the block size keeps its parent's lease.
#[test]
fn child_block_size_keeps_parent_lease() {
    let walked = resolve_from_configs(vec![
        layer(":policy writers=lease conflicts=reject\n"),
        layer(":policy block_size=64KiB\n"),
    ]);
    let policy = walked.policy.unwrap();
    assert_eq!(policy.writers, Some(Writers::Lease));
    assert_eq!(policy.conflicts, Some(Conflicts::Reject));
    assert_eq!(policy.block_size, BlockSize::new(64 * 1024).ok());
}

#[test]
fn a_layer_without_policy_leaves_it_unchanged() {
    let walked = resolve_from_configs(vec![layer(":policy writers=lease\n"), layer("*.tmp\n")]);
    assert_eq!(walked.policy.and_then(|p| p.writers), Some(Writers::Lease));
}

#[test]
fn policy_round_trips_through_toml() {
    let mut config = CascadeConfig::empty();
    config.policy = Some(full_policy());
    let text = ::toml::to_string(&config).unwrap();
    assert_eq!(toml::parse(&text).unwrap().policy, Some(full_policy()));
}

#[test]
fn every_format_rejects_zero_and_non_numeric_copy_counts() {
    for key in ["min_copies", "min_zones", "max_copies"] {
        for bad in ["0", "two", "-1"] {
            assert!(
                gitignore::parse(&format!(":policy {key}={bad}\n")).is_err(),
                "gitignore accepted {key}={bad}"
            );
            let quoted = bad
                .parse::<i64>()
                .map_or_else(|_| format!("\"{bad}\""), |n| n.to_string());
            assert!(
                toml::parse(&format!("[policy]\n{key} = {quoted}\n")).is_err(),
                "toml accepted {key}={bad}"
            );
            assert!(
                yaml::parse(&format!("policy:\n  {key}: {quoted}\n")).is_err(),
                "yaml accepted {key}={bad}"
            );
            assert!(
                json::parse(&format!("{{\"policy\": {{\"{key}\": {quoted}}}}}")).is_err(),
                "json accepted {key}={bad}"
            );
        }
    }
}

/// A nearer `must_hold` replaces the inherited list rather than adding to it,
/// so a child scope can drop a parent's slow target.
#[test]
fn nearer_must_hold_replaces_the_whole_list() {
    let walked = resolve_from_configs(vec![
        layer(":policy must_hold=archive,r2 min_copies=2\n"),
        layer(":policy must_hold=\n"),
    ]);
    let policy = walked.policy.unwrap();
    assert_eq!(policy.must_hold, Some(Vec::new()));
    assert_eq!(policy.min_copies, NonZeroU32::new(2));
}

fn full_targets() -> Vec<TargetConfig> {
    vec![
        TargetConfig {
            name: "node-b".into(),
            class: TargetClass::Fast,
            role: TargetRole::Store,
            zone: Some("home".into()),
            capacity: Some(MaxSize::from_bytes(2_000_000_000_000)),
            device: Some("DEVICE-B".into()),
        },
        TargetConfig {
            name: "archive".into(),
            class: TargetClass::Archive,
            role: TargetRole::Store,
            zone: None,
            capacity: None,
            device: None,
        },
        TargetConfig {
            name: "node-c".into(),
            class: TargetClass::Slow,
            role: TargetRole::Cache,
            zone: None,
            capacity: None,
            device: None,
        },
    ]
}

#[test]
fn every_format_parses_targets_the_same_way() {
    let gitignore = gitignore::parse(
        ":target name=node-b class=fast role=store zone=home capacity=2TB device=DEVICE-B\n:target name=archive class=archive\n:target name=node-c class=slow role=cache\n",
    )
    .unwrap();
    let toml = toml::parse(
        r#"
[[target]]
name = "node-b"
class = "fast"
role = "store"
zone = "home"
capacity = "2TB"
device = "DEVICE-B"

[[target]]
name = "archive"
class = "archive"

[[target]]
name = "node-c"
class = "slow"
role = "cache"
"#,
    )
    .unwrap();
    let yaml = yaml::parse(
        "target:\n  - {name: node-b, class: fast, role: store, zone: home, capacity: 2TB, device: DEVICE-B}\n  - {name: archive, class: archive}\n  - {name: node-c, class: slow, role: cache}\n",
    )
    .unwrap();
    let json = json::parse(
        r#"{"target": [{"name": "node-b", "class": "fast", "role": "store", "zone": "home", "capacity": "2TB", "device": "DEVICE-B"},
            {"name": "archive", "class": "archive"}, {"name": "node-c", "class": "slow", "role": "cache"}]}"#,
    )
    .unwrap();
    for (format, config) in [
        ("gitignore", gitignore),
        ("toml", toml),
        ("yaml", yaml),
        ("json", json),
    ] {
        assert_eq!(config.target, full_targets(), "{format}");
    }
}

#[test]
fn every_format_rejects_a_bad_target_class_role_or_key() {
    for body in [
        "name=a class=quick",
        "name=a role=mirror",
        "name=a speed=fast",
        "class=fast",
    ] {
        assert!(
            gitignore::parse(&format!(":target {body}\n")).is_err(),
            "gitignore accepted {body}"
        );
    }
    assert!(toml::parse("[[target]]\nname = \"a\"\nclass = \"quick\"\n").is_err());
    assert!(yaml::parse("target:\n  - {name: a, role: mirror}\n").is_err());
    assert!(json::parse(r#"{"target": [{"name": "a", "speed": "fast"}]}"#).is_err());
}

/// Targets describe the fleet, so a nested `.cascade` never adds to them.
#[test]
fn targets_are_root_only() {
    let mut root = layer(":target name=node-b\n");
    root.merge(layer(":target name=rogue\n"));
    assert_eq!(root.target.len(), 1);
    assert_eq!(root.target.first().map(|t| t.name.as_str()), Some("node-b"));
}
