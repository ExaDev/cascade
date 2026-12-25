#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! `.cascade` config parser — four formats, merge, directory walk.
//!
//! Supports gitignore-style, TOML, YAML, and JSON formats.
//! All deserialise to [`CascadeConfig`]. Directory walk produces
//! [`ResolvedConfig`] with child-overrides-parent precedence.

pub mod error;
pub mod merge;
pub mod parse;
pub mod policy;
pub mod targets;
pub mod types;

pub use error::ConfigError;
pub use policy::{BlockSize, Conflicts, PolicyConfig, Reads, ScopeClass, Writers};
pub use targets::{TargetClass, TargetConfig, TargetRole};
pub use types::{
    CacheConfig, CacheStatePosture, CascadeConfig, DeviceConfig, GrantConfig, IgnoreRule, MaxAge,
    MaxSize, ResolvedConfig, ScopeConfig,
};
