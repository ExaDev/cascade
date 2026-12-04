//! Constructing the backends the daemon mounts, by type, from their TOML
//! config.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use cascade_engine::commit::scoped::ScopedBackend;

/// The daemon's [`BackendFactory`](cascade_engine::backend::BackendFactory)
/// implementation — the composition-edge adapter that lets the engine build a
/// backend at runtime (the management-plane `BackendAdd` path) without depending
/// on any concrete backend crate. It parses the supplied TOML fragment and
/// routes to the same per-type [`create_backend`] factories the daemon uses at
/// startup, labelling conflict copies with `device`, as those do.
pub(super) struct CliBackendFactory {
    device: String,
}

impl cascade_engine::backend::BackendFactory for CliBackendFactory {
    fn create(
        &self,
        name: &str,
        backend_type: &str,
        config_toml: &str,
    ) -> Result<Arc<dyn cascade_engine::backend::Backend>> {
        let config: toml::Value = toml::from_str(config_toml)
            .with_context(|| format!("parsing config for backend `{name}`"))?;
        // The management-plane hot-reload path does not carry the daemon's
        // shared HTTP client; pass None so the gdrive backend builds its own
        // default pooled client (still on the daemon's runtime, so no stranding).
        let backend = create_backend(name, backend_type, &config, &self.device, None)?;
        Ok(Arc::from(backend))
    }
}

/// The factory a composite builds its children through: the same backends as
/// [`CliBackendFactory`] but not wrapped, since the [`ScopedBackend`] around
/// the composite is the one place its policy is applied. A wrapper around a
/// child would hold none of the leases taken on the composite's wrapper, so
/// it would refuse the composite's own deletes, moves and placement copies
/// in a lease scope.
struct UnscopedChildFactory;

impl cascade_engine::backend::BackendFactory for UnscopedChildFactory {
    fn create(
        &self,
        name: &str,
        backend_type: &str,
        config_toml: &str,
    ) -> Result<Arc<dyn cascade_engine::backend::Backend>> {
        let config: toml::Value = toml::from_str(config_toml)
            .with_context(|| format!("parsing config for composite child `{name}`"))?;
        let backend = create_unscoped_backend(name, backend_type, &config, None)?;
        Ok(Arc::from(backend))
    }
}

/// A shared [`CliBackendFactory`] for injection into an [`EngineConfig`](cascade_engine::engine::EngineConfig),
/// labelling the conflict copies of the backends it builds with `device`.
pub(super) fn cli_backend_factory(
    device: &str,
) -> Arc<dyn cascade_engine::backend::BackendFactory> {
    Arc::new(CliBackendFactory {
        device: device.to_owned(),
    })
}

/// This device's name, which every backend the daemon mounts labels its
/// conflict copies with: the name `DEVICE.name` evaluates to.
pub(super) fn this_device() -> String {
    cascade_expr::providers::DeviceProvider::name()
}

/// Instantiate a backend by type, using its per-backend TOML config.
///
/// When `shared_http` is `Some`, the gdrive backend uses the daemon's shared
/// pooled client; when `None` (the management-plane hot-reload path), it builds
/// its own default pooled client. All other backend types ignore it.
///
/// Every backend is wrapped in a [`ScopedBackend`], so every presenter's
/// reads and writes follow each path's scope policy (lease scopes, block
/// size, volume class, latest reads). A composite's wrapper reads the policy
/// tree at its `config_root`, the one the composite places and acknowledges
/// by; every other backend's reads the `.cascade` files it stores. A write
/// the wrapper forks is kept as a conflict copy named for `device`, the
/// device the write was made on, so two devices' copies of one file never
/// share a name.
pub(super) fn create_backend(
    name: &str,
    backend_type: &str,
    config: &toml::Value,
    device: &str,
    shared_http: Option<Arc<dyn cascade_engine::portable::HttpClient>>,
) -> Result<Box<dyn cascade_engine::backend::Backend>> {
    if backend_type == "composite" {
        let composite =
            cascade_backend_composite::create_backend(name, config, &UnscopedChildFactory)
                .with_context(|| format!("failed to create composite backend `{name}`"))?;
        let policy = composite.scope_source();
        return Ok(Box::new(ScopedBackend::new(
            Arc::new(composite),
            policy,
            device,
        )));
    }
    let inner = create_unscoped_backend(name, backend_type, config, shared_http)?;
    Ok(Box::new(ScopedBackend::reading_own_policy(
        Arc::from(inner),
        device,
    )))
}

/// Instantiate the backend `create_backend` wraps.
fn create_unscoped_backend(
    name: &str,
    backend_type: &str,
    config: &toml::Value,
    shared_http: Option<Arc<dyn cascade_engine::portable::HttpClient>>,
) -> Result<Box<dyn cascade_engine::backend::Backend>> {
    match backend_type {
        "gdrive" => {
            let store = Arc::new(cascade_backend_gdrive::token_store::PlatformTokenStore);
            match shared_http {
                Some(http) => {
                    cascade_backend_gdrive::create_backend_with_store_and_http(config, store, http)
                }
                None => cascade_backend_gdrive::create_backend_with_store(config, store),
            }
            .with_context(|| format!("failed to create gdrive backend `{name}`"))
        }
        "s3" => cascade_backend_s3::create_backend(config)
            .with_context(|| format!("failed to create s3 backend `{name}`")),
        "local" => cascade_backend_local::create_backend(config)
            .with_context(|| format!("failed to create local backend `{name}`")),
        "p2p" => cascade_backend_p2p::create_backend(config)
            .with_context(|| format!("failed to create p2p backend `{name}`")),
        "composite" => {
            let composite =
                cascade_backend_composite::create_backend(name, config, &UnscopedChildFactory)
                    .with_context(|| format!("failed to create composite backend `{name}`"))?;
            Ok(Box::new(composite))
        }
        other => anyhow::bail!("unsupported backend type: {other}"),
    }
}

#[cfg(test)]
#[path = "backends_tests.rs"]
mod tests;
