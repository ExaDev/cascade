//! The node's own device identity: that of its first peer-to-peer backend, or else of its `[p2p]` layer.
//!
//! The capabilities crate does not depend on the configuration, so the node composes this lookup in as its owner identity: the principal that stamps what its owner confers and the key that signs the tokens it issues.

use anyhow::{Context as _, Result};
use std::path::Path;

use cascade_node_config::CascadeConfig;

/// The local node owner's full device identity, certificate and private key, for the node whose files are in `config_dir`: read from the first configured P2P backend, or, on a node with no P2P backend whose `[p2p]` layer is enabled, the identity the daemon runs that layer as, so that a token issued at the command line is one the daemon's HTTP API accepts. A node with neither has no identity, so this fails rather than inventing one.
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

    let p2p_backend = main_config.backends.iter().find_map(|(name, value)| {
        value
            .get("type")
            .and_then(toml::Value::as_str)
            .filter(|t| *t == "p2p")
            .map(|_| name.clone())
    });
    let Some(p2p_name) = p2p_backend else {
        anyhow::ensure!(
            main_config.p2p.enabled,
            "no P2P backend configured and `[p2p]` is not enabled: the node has no device identity to act as. Add one with `cascade backend-add p2p`."
        );
        // Where the engine keeps the layer's state when the daemon starts it: beside the state database.
        let engine =
            cascade_engine::p2p::P2pEngine::new(&config_dir.join(cascade_engine::p2p::P2P_DIR))
                .context("resolving the P2P layer's device identity")?;
        return Ok(engine.identity().clone());
    };

    let backend_config_path = config_dir.join(format!("{p2p_name}.toml"));
    let raw = std::fs::read_to_string(&backend_config_path)
        .with_context(|| format!("reading {}", backend_config_path.display()))?;
    let backend_config: toml::Value = toml::from_str(&raw)
        .with_context(|| format!("parsing {}", backend_config_path.display()))?;
    cascade_backend_p2p::identity_from_config(&backend_config)
        .context("resolving local device identity")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::resolve_owner_identity;
    use cascade_engine::{EngineConfig, NativeEngine, backend::MountedBackend};
    use std::{path::PathBuf, sync::Arc};

    /// A node that serves its HTTP API with no P2P backend verifies tokens against the identity its `[p2p]` layer runs as, so the command line must sign with that one.
    #[tokio::test]
    async fn the_owner_of_a_node_without_a_p2p_backend_is_the_device_the_daemon_runs_as() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.toml"), "[p2p]\nenabled = true\n").unwrap();
        // The engine starts only with something mounted.
        let files = toml::from_str(&format!("root_path = '{}'", dir.path().display())).unwrap();
        let mounted = MountedBackend::new(
            Some("files".into()),
            "local",
            Arc::from(cascade_backend_local::create_backend(&files).unwrap()),
        );
        let engine = NativeEngine::new(EngineConfig {
            db_path: dir.path().join("state.db"),
            mount_point: PathBuf::from("/"),
            backends: vec![mounted],
            cache_dir: None,
            enable_p2p: true,
            p2p_data_dir: None,
            p2p_posture: None,
            p2p_relay_endpoints: Vec::new(),
            p2p_relay_shared_secret: None,
            backend_factory: None,
        })
        .unwrap();

        let owner = resolve_owner_identity(dir.path()).unwrap();

        assert_eq!(
            Some(&owner.device_id),
            engine.device_identity().map(|identity| &identity.device_id)
        );
    }
}
