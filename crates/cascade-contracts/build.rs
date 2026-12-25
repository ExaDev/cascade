//! Writes the registry's contracts, and the names the network may reach, to `OUT_DIR/contracts.json`.
//!
//! The registry in `cascade-capabilities` is the one place a capability is declared. Building it here, on the host, and embedding its contracts means the browser and the worker validate against exactly what the daemon registers, with no second declaration to keep in step.

#![forbid(unsafe_code)]

use cascade_capabilities::{Node, Ports, Reach, exposure, registry};
use herald::exposure::Surface;
use serde::Serialize;
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Serialize)]
struct Published<'a> {
    contracts: Vec<&'a herald::Contract>,
    /// The names a network caller is offered: the HTTP API and the browser reach these and no others.
    network: Vec<String>,
}

const fn never_alive(_: &Path, _: u32) -> bool {
    false
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("cargo did not set OUT_DIR")?);
    // Building a registry reads nothing from the directory, so a path inside the build's own output is enough.
    let node = Arc::new(Node::new(out.join("node"), never_alive));
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = registry(&node, &ports)?;
    let reach = exposure(&dispatcher, Reach::Network);
    let mut contracts: Vec<&herald::Contract> = dispatcher.contracts().collect();
    contracts.sort_by(|a, b| a.id.name.cmp(&b.id.name));
    let network = contracts
        .iter()
        .filter(|contract| reach.exposes(Surface::Api, &contract.id))
        .map(|contract| contract.id.name.clone())
        .collect();
    let published = Published { contracts, network };
    fs::write(out.join("contracts.json"), serde_json::to_vec(&published)?)?;
    Ok(())
}
