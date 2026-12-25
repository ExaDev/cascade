//! The node's `config.toml`: its types, how it is read and written, and the edits made to it.
//!
//! The command line, the daemon and the capabilities all read and change this file, so what it holds and how it is edited lives here once.

#![forbid(unsafe_code)]

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub mod mounts;
pub mod replicas;

/// Top-level configuration persisted to `~/.config/cascade/config.toml`.
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct CascadeConfig {
    #[serde(default)]
    pub backends: toml::Table,
    #[serde(default)]
    pub mount: MountConfig,
    #[serde(default)]
    pub p2p: P2pConfig,
    #[serde(default)]
    pub web: WebConfig,
    /// Directories kept in sync with a shared folder (`[[replica]]`).
    #[serde(default, rename = "replica", skip_serializing_if = "Vec::is_empty")]
    pub replicas: Vec<cascade_replica::config::ReplicaConfig>,
}

/// HTTP JSON API configuration — the front door the PWA drives.
///
/// Off by default; the daemon serves the API only when `[web].enabled = true`
/// or `cascade start --web` is passed. Mirrors the CLI flags so an operator can
/// configure the bind, the advertised bundle URL, and the CORS allowlist from
/// `config.toml` without repeating them on every start.
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct WebConfig {
    /// Whether to serve the HTTP API. Overridden on by `--web`.
    #[serde(default)]
    pub enabled: bool,
    /// The socket to bind. Absent means the loopback default `127.0.0.1:7842`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<String>,
    /// The hosted PWA bundle URL the daemon advertises in `/v1/bundle`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_url: Option<String>,
    /// Operator-configured CORS origins, in addition to the bundle's origin
    /// and the API's own loopback origins. A wildcard `*` is refused at startup.
    #[serde(default)]
    pub cors_origins: Vec<String>,
    /// Host names the API answers to besides IP literals and `localhost`: the
    /// names a reverse proxy or the network forwards to it. A request naming
    /// any other host is refused, which stops DNS-rebinding pages.
    #[serde(default)]
    pub allowed_hosts: Vec<String>,
    /// Server-side request timeout in seconds. Absent means the default 3600.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_timeout_secs: Option<u64>,
    /// Maximum request body size in bytes. Absent means the default 1 GiB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_body_bytes: Option<usize>,
}

/// Mount configuration.
///
/// The `point` field is the physical filesystem path where the neutral virtual
/// root is exposed to the OS — the top-level directory the OS mount command
/// binds to. Individual backends appear as named subdirectories under it
/// (e.g. `~/Cloud/personal/`, `~/Cloud/work/`), unless a backend is explicitly
/// mounted at `"/"`, in which case it occupies the root directly.
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct MountConfig {
    pub point: String,
}

/// P2P engine configuration.
///
/// The P2P layer sits between the VFS and each cloud backend as an
/// optimisation: when a file isn't in the local cache, the engine
/// checks LAN peers for the blocks first before falling back to the
/// cloud. Default off — opt-in via `[p2p] enabled = true` in
/// `config.toml`, or `--p2p` on the CLI.
///
/// The `posture`, `relay_endpoint`, and `relay_shared_secret` fields extend the
/// optimisation-layer P2P (i.e. a cloud-backed node that also shares blocks) so
/// it can express a `DiscoveryReach` posture and a WAN relay endpoint rather than
/// always running with built-in defaults. A pure-P2P backend (type = "p2p") has
/// its own per-backend TOML for these; these fields serve the case where a node
/// is backed by gdrive/s3 but also wants `posture = public` with a relay for NAT
/// traversal of the optimisation-layer P2P.
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct P2pConfig {
    #[serde(default)]
    pub enabled: bool,
    /// Discovery reach for the optimisation-layer P2P engine.
    ///
    /// Accepted values: `lan-only`, `private`, `public`. Absent means the
    /// engine default (`private`) applies. Stored as a free-form string so the
    /// config file can be round-tripped without importing the backend crate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posture: Option<String>,
    /// `host:port` of the cascade-relay server used for WAN NAT traversal.
    ///
    /// Required when `posture = "public"` and the node is behind NAT. Absent
    /// means no relay strategy is provisioned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay_endpoint: Option<String>,
    /// 64-character hex HMAC shared secret for authenticating this node to the
    /// relay server. Required when `relay_endpoint` is set. Never placed on
    /// argv — stays in the config file with mode 0600.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay_shared_secret: Option<String>,
}

/// A single backend configuration entry stored in `config.toml`.
///
/// Each entry in the `[backends]` table deserialises to one of these.
/// The `mount` field controls where the backend appears in the VFS tree:
///
/// - `None` (field absent) — defaults to the backend name at startup.
/// - `Some(name)` — mounted at that name under the neutral root.
/// - `Some("/")` — mounted at the root prefix (single-backend, at-root mode).
#[derive(Debug, Serialize, Deserialize)]
pub struct BackendConfig {
    #[serde(rename = "type")]
    pub backend_type: String,
    /// Optional VFS mount path for this backend.
    ///
    /// When absent the backend's name is used as the mount path.
    /// Use `"/"` to mount a backend at the neutral root (single-backend mode).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

/// Where the configuration file is in `config_dir`.
#[must_use]
pub fn path(config_dir: &Path) -> PathBuf {
    config_dir.join("config.toml")
}

/// The configuration in `config_dir`, or the default when there is no file yet.
///
/// # Errors
///
/// When the file cannot be read or parsed.
pub fn read(config_dir: &Path) -> Result<CascadeConfig> {
    let path = path(config_dir);
    match std::fs::read_to_string(&path) {
        Ok(raw) => toml::from_str(&raw).with_context(|| format!("parsing {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(CascadeConfig::default()),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}

/// Writes `config` as the configuration in `config_dir`, creating the directory if need be.
///
/// # Errors
///
/// When the directory or file cannot be written.
pub fn write(config_dir: &Path, config: &CascadeConfig) -> Result<()> {
    std::fs::create_dir_all(config_dir)?;
    std::fs::write(path(config_dir), toml::to_string_pretty(config)?)?;
    Ok(())
}
