//! Replica mode: an ordinary directory kept in sync both ways with a folder of a Cascade shared tree.
//!
//! The directory is a real one that an editor opens (an Obsidian vault, a notes folder), not a mount: only the daemon talks to the network. The parts:
//!
//! - [`name`]: how an on-disk name maps to a tree path (NFC, `/`-joined) and which names collide on a case- or normalisation-insensitive filesystem;
//! - [`scan`]: a stat-only walk by the exclusion presets and a read that refuses a file still being written;
//! - [`watch`]: a bounded, debounced change source over the platform's filesystem watcher, with a polling fallback;
//! - [`tree`]: the folder of the shared tree, over a backend;
//! - [`state`]: the base each path was last synced at, in `SQLite` outside the directory;
//! - [`disk`]: atomic writes into the directory that never pass through a symbolic link or replace an unseen edit;
//! - [`engine`]: one sync pass, carrying changes, deletes and conflicts between the two sides;
//! - [`runner`], [`config`] and [`status`]: running a configured replica and reporting on it.
//!
//! `docs/design.md` ("Replicas") describes the behaviour these implement.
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

pub mod config;
pub mod disk;
pub mod engine;
pub mod name;
pub mod runner;
pub mod scan;
pub mod state;
pub mod status;
pub mod tree;
pub mod watch;

#[cfg(test)]
mod memory_tree;
