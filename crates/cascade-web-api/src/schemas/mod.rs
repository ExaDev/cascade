//! Response schemas for the routes this crate serves itself: the health probes and the version bundle.
//!
//! Every struct serialises `snake_case` (`#[serde(rename_all = "snake_case")]`) so the JSON field names match the contract 1:1. Management, file and terminal shapes belong to the capability registry, not here.

pub mod health;
