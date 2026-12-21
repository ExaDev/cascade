//! Replica mode: an ordinary directory kept in sync both ways with a folder of a Cascade shared tree.
//!
//! The directory is a real one that an editor opens (an Obsidian vault, a notes folder), not a mount: only the daemon talks to the network. This crate holds the parts that read the directory: the rule mapping on-disk names to tree paths ([`name`]), a stat-only walk and a read that refuses a file still being written ([`scan`]), and a bounded, debounced change source over the platform's filesystem watcher with a polling fallback ([`watch`]).
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]

pub mod name;
pub mod scan;
pub mod watch;
