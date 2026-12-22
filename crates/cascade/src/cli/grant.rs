//! What the grant and share commands need from this node's own files: its device identity, and the folder id a P2P backend's name stands for.
//!
//! `grant add`, `grant revoke` and the reads are capabilities (`grant.add`, `grant.revoke`, `grant.list`, `audit.list`) that the registry derives commands from, so this module holds only the lookups that read the node's configuration, which the capabilities crate does not depend on: the node composes them in as its owner device.

use anyhow::{Context as _, Result};
use cascade_engine::db::StateDb;
use cascade_engine::manage::{DeviceId, Scope};
use std::path::Path;

use super::CliContext;
use super::init::CascadeConfig;

/// Resolve a P2P backend's user-facing name to its canonical BEP folder id.
///
/// The BEP folder id the runtime data-plane gate consults is always
/// `p2p-<name>`, where `<name>` is the user-facing name the operator passed
/// to `cascade backend add p2p --name <name>`. The data-plane gate and the
/// `Scope::folder(...)` value a grant stores must live in the same namespace —
/// otherwise `Scope::covers` returns `false` and the grant is a silent no-op.
/// This function is the single path that authors a data-verb grant: it maps
/// the operator-facing name to the canonical id at write time, so the stored
/// scope matches the value the runtime gate checks.
///
/// Unknown names are refused loudly with a list of every registered P2P
/// backend, so the operator can correct a typo without running
/// `cascade backend list` first. A registered backend of a different type
/// (for example `gdrive` or `s3`) is not eligible for directional sharing:
/// directional sharing applies to P2P folders only, so its name does not
/// appear in the registered-P2P list and the same loud error is returned.
pub(super) fn resolve_p2p_folder_id(ctx: &CliContext, name: &str) -> Result<String> {
    if name.trim().is_empty() {
        anyhow::bail!("a P2P backend name is required");
    }
    let db = StateDb::open(&ctx.db_path).context("opening the state database")?;
    // A P2P backend is registered under its folder id (`p2p-<name>`), so the operator-facing name is that id with the prefix stripped once.
    let known: Vec<String> = db
        .list_backends()?
        .into_iter()
        .filter(|record| record.backend_type == "p2p")
        .map(|record| record.id)
        .collect();
    known
        .iter()
        .find(|id| cascade_p2p::folder_id::name_of_folder_id(id) == Some(name))
        .cloned()
        .ok_or_else(|| {
            let names: Vec<&str> = known
                .iter()
                .filter_map(|id| cascade_p2p::folder_id::name_of_folder_id(id))
                .collect();
            anyhow::anyhow!(
                "no P2P backend named `{name}` is registered; directional sharing only \
                 applies to P2P folders. Registered P2P backends: [{}]",
                names.join(", "),
            )
        })
}

/// The wildcard scope token a user passes on the command line to mean
/// "node-wide" — every path on the node.
const SCOPE_WILDCARD: &str = "*";

/// Resolve the local node owner's device id — the principal that issues a
/// grant created on this node.
///
/// The owner is this device's own identity. It is read from the first
/// configured P2P backend's identity (the device-wide identity the data plane
/// also uses); without a configured P2P backend a node has no device identity
/// to stamp, so the command fails loudly rather than inventing a placeholder.
pub(super) fn resolve_owner_device(ctx: &CliContext) -> Result<DeviceId> {
    resolve_owner_device_in(&ctx.config_dir)
}

/// [`resolve_owner_device`] for the node whose files are in `config_dir`.
pub(super) fn resolve_owner_device_in(config_dir: &Path) -> Result<DeviceId> {
    let identity = resolve_owner_identity_in(config_dir)?;
    Ok(DeviceId::new(identity.device_id))
}

/// Resolve the local node owner's full device identity — certificate and private
/// key — for signing a capability token.
///
/// Reads the same first-configured P2P backend identity `resolve_owner_device`
/// resolves, but returns the whole [`cascade_p2p::identity::DeviceIdentity`] so the caller can sign with
/// the node's real private key. Without a configured P2P backend a node has no
/// device identity, so the command fails loudly rather than inventing one.
pub(super) fn resolve_owner_identity(
    ctx: &CliContext,
) -> Result<cascade_p2p::identity::DeviceIdentity> {
    resolve_owner_identity_in(&ctx.config_dir)
}

/// [`resolve_owner_identity`] for the node whose files are in `config_dir`.
pub(super) fn resolve_owner_identity_in(
    config_dir: &Path,
) -> Result<cascade_p2p::identity::DeviceIdentity> {
    let main_config_path = config_dir.join("config.toml");
    let main_config: CascadeConfig = if main_config_path.exists() {
        let raw = std::fs::read_to_string(&main_config_path)
            .with_context(|| format!("reading {}", main_config_path.display()))?;
        toml::from_str(&raw).with_context(|| format!("parsing {}", main_config_path.display()))?
    } else {
        anyhow::bail!(
            "no config.toml at {} — run `cascade init` before issuing grants",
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
            "no P2P backend configured — the node has no device identity to stamp a grant's \
             issuer. Add one with `cascade backend-add p2p`.",
        )?;

    let backend_config_path = config_dir.join(format!("{p2p_name}.toml"));
    let raw = std::fs::read_to_string(&backend_config_path)
        .with_context(|| format!("reading {}", backend_config_path.display()))?;
    let backend_config: toml::Value = toml::from_str(&raw)
        .with_context(|| format!("parsing {}", backend_config_path.display()))?;
    cascade_backend_p2p::identity_from_config(&backend_config)
        .context("resolving local device identity")
}

/// Human-readable label for a scope: the wildcard token for a node-wide scope,
/// the path for a folder scope.
pub fn scope_label(scope: &Scope) -> String {
    match scope {
        Scope::Node => SCOPE_WILDCARD.to_owned(),
        Scope::Folder { path } => path.clone(),
    }
}
