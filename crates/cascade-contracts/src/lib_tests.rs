//! Tests for the embedded contracts, declared from `lib.rs` so they stay a child module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use super::*;
use cascade_capabilities::{Node, Ports, Reach, exposure, registry};
use herald::exposure::Surface;
use std::path::Path;
use std::sync::Arc;

const fn never_alive(_: &Path, _: u32) -> bool {
    false
}

#[test]
fn the_embedded_contracts_are_the_registrys_with_the_same_schemas() {
    let dir = tempfile::tempdir().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), never_alive));
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = registry(&node, &ports).unwrap();
    let embedded = Contracts::embedded();

    let mut live: Vec<(String, String)> = dispatcher
        .contracts()
        .map(|c| (c.id.name.clone(), serde_json::to_string(c).unwrap()))
        .collect();
    live.sort();
    let mut baked: Vec<(String, String)> = embedded
        .all()
        .map(|c| (c.id.name.clone(), serde_json::to_string(c).unwrap()))
        .collect();
    baked.sort();
    assert_eq!(baked, live);
}

#[test]
fn the_network_names_are_the_ones_the_registry_exposes_to_the_api() {
    let dir = tempfile::tempdir().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), never_alive));
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = registry(&node, &ports).unwrap();
    let reach = exposure(&dispatcher, Reach::Network);
    let mut expected: Vec<String> = dispatcher
        .contracts()
        .filter(|c| reach.exposes(Surface::Api, &c.id))
        .map(|c| c.id.name.clone())
        .collect();
    expected.sort();
    let mut offered: Vec<String> = Contracts::embedded()
        .network()
        .map(|c| c.id.name.clone())
        .collect();
    offered.sort();
    assert_eq!(offered, expected);
    assert!(!offered.contains(&"adopt.run".to_owned()));
    assert!(offered.contains(&"pin.add".to_owned()));
}
