//! Replication targets: the stores and caches a `.cascade` root names, with
//! the class, role, zone and capacity placement weighs.
//!
//! Targets are root-only, like device config: they describe the fleet, not a
//! subtree, so only the mount root's `.cascade` declares them and a nested
//! file's `[[target]]` entries are never merged in. Which targets hold a
//! subtree's files is the per-scope `[policy]` keys `min_copies`,
//! `max_copies` and `must_hold`.

use serde::{Deserialize, Serialize};

use crate::types::MaxSize;

/// One `[[target]]` entry of the root `.cascade`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetConfig {
    /// The name policy keys (`must_hold`, `durability`) refer to it by. A
    /// target whose name is a composite backend's child is that child.
    pub name: String,
    /// How fast the target serves reads. Default `fast`.
    #[serde(default)]
    pub class: TargetClass,
    /// Whether the target counts towards `min_copies` (`store`) or only keeps
    /// what is read through it (`cache`). Default `store`.
    #[serde(default)]
    pub role: TargetRole,
    /// A failure domain: placement spreads copies over distinct zones before
    /// it puts two in one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// The most bytes placement stores on the target (`None`: unbounded). A
    /// cache evicts down to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<MaxSize>,
    /// The P2P device id of a machine target, reached through the composite's
    /// P2P child rather than being a child itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
}

impl TargetConfig {
    /// Parse the body of a gitignore-style `:target` directive, whitespace
    /// separated `key=value` pairs, through the same deserialiser the other
    /// formats use.
    ///
    /// # Errors
    ///
    /// A malformed pair, a key given twice, an unknown key or a bad value.
    pub fn parse_directive(body: &str) -> anyhow::Result<Self> {
        Ok(serde_json::from_value(crate::policy::directive_table(
            "target",
            body,
            &[],
            &[],
        )?)?)
    }
}

/// How fast a target serves reads; reads go to the fastest holder.
#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum TargetClass {
    /// A nearby machine's disk.
    #[default]
    Fast,
    /// A distant or rate-limited store.
    Slow,
    /// A store read only when nothing else holds the file.
    Archive,
}

/// What a target is for.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetRole {
    /// Holds the copies `min_copies` counts.
    #[default]
    Store,
    /// Keeps only the blocks read through it, evicting by its capacity, and
    /// never counts towards `min_copies`.
    Cache,
}
