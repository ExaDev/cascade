//! The node's own device identity, read from the configuration of its first peer-to-peer backend.
//!
//! The capabilities crate does not depend on the configuration, so the node composes this lookup in as its owner identity: the principal that stamps what its owner confers and the key that signs the tokens it issues.

use anyhow::{Context as _, Result};
use std::path::Path;

use cascade_node_config::CascadeConfig;

/// The local node owner's full device identity, certificate and private key, read from the first configured P2P backend (the device-wide identity the data plane also uses) for the node whose files are in `config_dir`. A node without a P2P backend has no identity, so this fails rather than inventing one.
pub(super) fn resolve_owner_identity(
    config_dir: &Path,
) -> Result<cascade_engine::p2p::identity::DeviceIdentity> {
    let main_config_path = config_dir.join("config.toml");
    let main_config: CascadeConfig = if main_config_path.exists() {
        let raw = std::fs::read_to_string(&main_config_path)
            .with_context(|| format!("reading {}", main_config_path.display()))?;
        toml::from_str(&raw).with_context(|| format!("parsing {}", main_config_path.display()))?
    } else {
        anyhow::bail!(
            "no config.toml at {}: run `cascade init` before using the node's identity",
            main_config_path.display()
        );
    };

    let p2p_name = main_config
        .backends
        .iter()
        .find_map(|(name, value)| {
            value
                .get("type")
                .and_then(toml::Value::as_str)
                .filter(|t| *t == "p2p")
                .map(|_| name.clone())
        })
        .context(
            "no P2P backend configured: the node has no device identity to act as. Add one with `cascade backend-add p2p`.",
        )?;

    let backend_config_path = config_dir.join(format!("{p2p_name}.toml"));
    let raw = std::fs::read_to_string(&backend_config_path)
        .with_context(|| format!("reading {}", backend_config_path.display()))?;
    let backend_config: toml::Value = toml::from_str(&raw)
        .with_context(|| format!("parsing {}", backend_config_path.display()))?;
    cascade_backend_p2p::identity_from_config(&backend_config)
        .context("resolving local device identity")
}
