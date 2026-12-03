use super::*;
use crate::merge::resolve_from_configs;
use crate::parse::{gitignore, json, toml, yaml};
use crate::types::CascadeConfig;

/// The policy every format below spells: one value for every key.
fn full_policy() -> PolicyConfig {
    PolicyConfig {
        writers: Some(Writers::Lease),
        durability: Some(vec!["m1".into(), "m3".into()]),
        conflicts: Some(Conflicts::Reject),
        reads: Some(Reads::Latest),
        block_size: Some(BlockSize::new(64 * 1024).unwrap()),
        class: Some(ScopeClass::Sync),
    }
}

#[test]
fn gitignore_policy_directive_parses_every_key() {
    let config = gitignore::parse(
        "*.log\n:policy writers=lease durability=m1,m3 conflicts=reject reads=latest block_size=64KiB class=sync\n",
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
durability = ["m1", "m3"]
conflicts = "reject"
reads = "latest"
block_size = "64KiB"
class = "sync"
"#,
    )
    .unwrap();
    assert_eq!(config.policy, Some(full_policy()));
}

#[test]
fn yaml_policy_table_parses_every_key() {
    let config = yaml::parse(
        "policy:\n  writers: lease\n  durability: [m1, m3]\n  conflicts: reject\n  reads: latest\n  block_size: 64KiB\n  class: sync\n",
    )
    .unwrap();
    assert_eq!(config.policy, Some(full_policy()));
}

#[test]
fn json_policy_table_parses_every_key() {
    let config = json::parse(
        r#"{"policy": {"writers": "lease", "durability": ["m1", "m3"], "conflicts": "reject",
            "reads": "latest", "block_size": "64KiB", "class": "sync"}}"#,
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
        ("durability=m1", "durability=m3"),
        ("conflicts=reject", "conflicts=fork"),
        ("reads=latest", "reads=local"),
        ("block_size=64KiB", "block_size=1MiB"),
        ("class=volume", "class=sync"),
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
