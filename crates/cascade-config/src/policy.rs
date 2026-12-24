//! Scope policy: the `.cascade` keys that decide how writes to a subtree are
//! committed.
//!
//! Every key is optional. A key a nearer `.cascade` file sets overrides the
//! same key from a file further up the tree, and a key it leaves unset is
//! inherited, so a child that only changes `block_size` keeps its parent's
//! `writers = "lease"`. This is field-wise nearest-wins, the same concern as
//! cache settings, applied per key rather than per table because the keys are
//! independent decisions about one scope.

use std::fmt;
use std::num::NonZeroU32;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The `[policy]` table of a `.cascade` file.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyConfig {
    /// Who may write the scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub writers: Option<Writers>,
    /// The targets (backend ids) that must acknowledge a commit before it
    /// returns. An empty list means the backend serving the path alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub durability: Option<Vec<String>>,
    /// What a commit whose expected version no longer holds does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflicts: Option<Conflicts>,
    /// Where a read is served from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<Reads>,
    /// The block size content in the scope is split into, overriding the
    /// block store's size-adaptive default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_size: Option<BlockSize>,
    /// The workload class the scope serves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<ScopeClass>,
    /// The fewest store targets that must each hold a complete copy of every
    /// file in the scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_copies: Option<NonZeroU32>,
    /// The fewest distinct zones the complete copies of every file in the
    /// scope must span.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_zones: Option<NonZeroU32>,
    /// The most store targets placement puts a copy on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_copies: Option<NonZeroU32>,
    /// Targets (by name) that must each hold a complete copy, whatever else
    /// placement chooses. A nearer layer's list replaces the whole list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub must_hold: Option<Vec<String>>,
}

impl PolicyConfig {
    /// Lay `nearer` over `self`: every key `nearer` sets replaces the one
    /// here, and every key it leaves unset keeps the value here.
    pub fn overlay(&mut self, nearer: Self) {
        let Self {
            writers,
            durability,
            conflicts,
            reads,
            block_size,
            class,
            min_copies,
            min_zones,
            max_copies,
            must_hold,
        } = nearer;
        if writers.is_some() {
            self.writers = writers;
        }
        if durability.is_some() {
            self.durability = durability;
        }
        if conflicts.is_some() {
            self.conflicts = conflicts;
        }
        if reads.is_some() {
            self.reads = reads;
        }
        if block_size.is_some() {
            self.block_size = block_size;
        }
        if class.is_some() {
            self.class = class;
        }
        if min_copies.is_some() {
            self.min_copies = min_copies;
        }
        if min_zones.is_some() {
            self.min_zones = min_zones;
        }
        if max_copies.is_some() {
            self.max_copies = max_copies;
        }
        if must_hold.is_some() {
            self.must_hold = must_hold;
        }
    }

    /// Parse the body of a gitignore-style `:policy` directive: whitespace
    /// separated `key=value` pairs, with `durability` and `must_hold` taking a
    /// comma separated list (`durability=` alone is the empty list) and
    /// `min_copies` and `max_copies` a number. Values are checked by the same
    /// deserialiser the TOML, YAML and JSON formats use, so every format
    /// accepts and rejects the same values.
    ///
    /// # Errors
    ///
    /// A pair without `=`, a key given twice, an unknown key or a value its
    /// key does not accept.
    pub fn parse_directive(body: &str) -> anyhow::Result<Self> {
        Ok(serde_json::from_value(directive_table(
            "policy",
            body,
            &["durability", "must_hold"],
            &["min_copies", "min_zones", "max_copies"],
        )?)?)
    }
}

/// Turn the `key=value` pairs of a gitignore-style directive into the JSON
/// object the other formats would deserialise from: each key in `lists` takes
/// a comma separated list (empty items dropped), each key in `numbers` a
/// decimal number (anything else is left a string, so the deserialiser
/// rejects it with the key's expected type), and every other key a string.
///
/// # Errors
///
/// A pair without `=` or a key given twice.
pub(crate) fn directive_table(
    directive: &str,
    body: &str,
    lists: &[&str],
    numbers: &[&str],
) -> anyhow::Result<serde_json::Value> {
    let mut table = serde_json::Map::new();
    for pair in body.split_whitespace() {
        let (key, value) = pair
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!("{directive} entry `{pair}` is not key=value"))?;
        let value = if lists.contains(&key) {
            serde_json::Value::Array(
                value
                    .split(',')
                    .filter(|item| !item.is_empty())
                    .map(|item| serde_json::Value::String(item.to_owned()))
                    .collect(),
            )
        } else if numbers.contains(&key) {
            value.parse::<u64>().map_or_else(
                |_| serde_json::Value::String(value.to_owned()),
                serde_json::Value::from,
            )
        } else {
            serde_json::Value::String(value.to_owned())
        };
        if table.insert(key.to_owned(), value).is_some() {
            anyhow::bail!("{directive} key `{key}` is given more than once");
        }
    }
    Ok(serde_json::Value::Object(table))
}

/// Who may write a scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Writers {
    /// Any device may commit.
    Any,
    /// Only the holder of the scope's lease may commit, and each commit
    /// carries the lease's fencing token.
    Lease,
}

/// What a commit whose expected version no longer holds does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Conflicts {
    /// Keep the commit as a conflict copy beside the current version.
    Fork,
    /// Refuse the commit with a conflict error.
    Reject,
}

/// Where a read is served from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reads {
    /// The nearest copy, which may be behind the newest commit.
    Local,
    /// The newest committed version.
    Latest,
}

/// The workload class a scope serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScopeClass {
    /// Whole-file commits of ordinary files.
    Sync,
    /// Positional block writes of a block device or database file.
    Volume,
}

/// A block size in bytes, at least one byte and at most `u32::MAX`.
///
/// Deserialises from a human-readable string such as `64KiB` or `1MiB`, the
/// same form [`crate::MaxSize`] takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockSize(u32);

impl BlockSize {
    /// Wrap a byte count.
    ///
    /// # Errors
    ///
    /// Zero, or a count over `u32::MAX`.
    pub fn new(bytes: u64) -> anyhow::Result<Self> {
        match u32::try_from(bytes) {
            Ok(0) => anyhow::bail!("block size must be at least one byte"),
            Ok(size) => Ok(Self(size)),
            Err(_) => anyhow::bail!("block size {bytes} is over {} bytes", u32::MAX),
        }
    }

    /// The size in bytes.
    #[must_use]
    pub const fn as_bytes(self) -> u32 {
        self.0
    }
}

impl fmt::Display for BlockSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", bytesize::ByteSize::b(u64::from(self.0)))
    }
}

impl<'de> Deserialize<'de> for BlockSize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BlockSizeVisitor;

        impl Visitor<'_> for BlockSizeVisitor {
            type Value = BlockSize;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a block size such as \"64KiB\" or \"1MiB\"")
            }

            fn visit_str<E>(self, value: &str) -> Result<BlockSize, E>
            where
                E: de::Error,
            {
                let size = value
                    .parse::<bytesize::ByteSize>()
                    .map_err(de::Error::custom)?;
                BlockSize::new(size.as_u64()).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(BlockSizeVisitor)
    }
}

impl Serialize for BlockSize {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("{}B", self.0))
    }
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
