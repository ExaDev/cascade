//! Running the configured replicas inside the daemon: one task per `[[replica]]` entry, started once a presenter is serving the backends and given a last pass at shutdown, before the presenter closes them.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use cascade_engine::backend::{Backend, MountedBackend};
use cascade_replica::config::ReplicaConfig;
use cascade_replica::engine::Replica;
use cascade_replica::scan::Scanner;
use cascade_replica::state::State;
use cascade_replica::tree::BackendTree;
use cascade_replica::watch::{self, Limits};
use tokio::sync::watch as signal;
use tokio::task::JoinHandle;

use super::init::{BackendConfig, CascadeConfig};

/// How long a stopping daemon waits for its replicas' last passes before it exits anyway. A pass cut short loses nothing: the files are still on disk, and the next start rescans.
const FLUSH_GRACE: Duration = Duration::from_secs(1);

/// How many characters of the device ID name a conflict copy.
const DEVICE_SHORT_ID: usize = 7;

/// The configured backends' mount prefixes by backend name: the backend's `mount`, or its name, with `/` for the root as the empty prefix.
///
/// # Errors
///
/// When a backend's entry does not parse.
pub(super) fn mount_prefixes(config: &CascadeConfig) -> Result<Vec<(String, String)>> {
    config
        .backends
        .iter()
        .map(|(name, value)| {
            let backend: BackendConfig = value
                .clone()
                .try_into()
                .with_context(|| format!("invalid config for backend `{name}`"))?;
            let mount = backend.mount.as_deref().unwrap_or(name).trim();
            let prefix = if mount == "/" {
                String::new()
            } else {
                mount.trim_matches('/').to_owned()
            };
            Ok((name.clone(), prefix))
        })
        .collect()
}

/// Where a replica's folder lives: the backend whose mount prefix is the longest prefix of the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FolderMount {
    /// The backend's name.
    pub backend: String,
    /// The backend's mount prefix, empty for the root.
    pub prefix: String,
    /// The folder relative to the backend, empty for its root.
    pub folder: String,
}

/// The mount of `folder` among `prefixes`.
///
/// # Errors
///
/// When no backend's mount holds the folder.
pub(super) fn mount_of(prefixes: &[(String, String)], folder: &str) -> Result<FolderMount> {
    let folder = folder.trim_matches('/');
    prefixes
        .iter()
        .filter_map(|(name, prefix)| {
            let rest = if prefix.is_empty() {
                Some(folder)
            } else if folder == prefix {
                Some("")
            } else {
                folder
                    .strip_prefix(prefix.as_str())
                    .and_then(|rest| rest.strip_prefix('/'))
            }?;
            Some(FolderMount {
                backend: name.clone(),
                prefix: prefix.clone(),
                folder: rest.to_owned(),
            })
        })
        .max_by_key(|mount| mount.prefix.len())
        .ok_or_else(|| anyhow::anyhow!("no configured backend's mount holds {folder}"))
}

/// Refuse replica entries the daemon could not run: an invalid entry, a folder under no configured backend's mount, or a name used twice.
///
/// # Errors
///
/// The first entry refused, and why.
pub(super) fn check(config: &CascadeConfig) -> Result<()> {
    if config.replicas.is_empty() {
        return Ok(());
    }
    let prefixes = mount_prefixes(config)?;
    let mut names = std::collections::HashSet::new();
    for entry in &config.replicas {
        entry.validate()?;
        mount_of(&prefixes, &entry.folder).with_context(|| format!("replica {}", entry.name))?;
        if !names.insert(entry.name.as_str()) {
            anyhow::bail!("two replicas are named {}", entry.name);
        }
    }
    Ok(())
}

/// The replicas a daemon runs.
#[derive(Debug)]
pub(super) struct Replicas {
    stop: signal::Sender<bool>,
    tasks: Vec<JoinHandle<()>>,
}

impl Replicas {
    /// Start a task for each replica in `config` on the backends `mounted`, the ones the running presenter serves (a backend such as P2P owns a data directory and a listener, so a second instance would contend with the presenter's).
    ///
    /// # Errors
    ///
    /// When an entry is refused by [`check`], its backend is not among `mounted`, or its state or the device identity cannot be opened.
    pub(super) fn spawn(
        config_dir: &Path,
        config: &CascadeConfig,
        mounted: &[MountedBackend],
    ) -> Result<Self> {
        let (stop, stopped) = signal::channel(false);
        let mut tasks = Vec::new();
        if config.replicas.is_empty() {
            return Ok(Self { stop, tasks });
        }
        check(config)?;
        let prefixes = mount_prefixes(config)?;
        let device = device_short_id(config_dir)?;
        for entry in &config.replicas {
            let mount = mount_of(&prefixes, &entry.folder)?;
            let backend = mounted
                .iter()
                .find(|mounted| mounted.resolve_prefix() == Path::new(&mount.prefix))
                .map(|mounted| Arc::clone(&mounted.backend))
                .ok_or_else(|| anyhow::anyhow!("backend `{}` is not mounted", mount.backend))?;
            tasks.push(start(
                config_dir,
                entry,
                backend,
                &mount.folder,
                &device,
                stopped.clone(),
            )?);
            tracing::info!(replica = %entry.name, path = %entry.path.display(), folder = %entry.folder, "replica started");
        }
        Ok(Self { stop, tasks })
    }

    /// Ask every replica to stop after a last pass, and wait for them up to [`FLUSH_GRACE`]. The daemon calls it at the shutdown signal, before the presenter's teardown closes the backends.
    pub(super) async fn finish(self) {
        let _ = self.stop.send(true);
        let join = async {
            for task in self.tasks {
                if let Err(error) = task.await {
                    tracing::warn!(%error, "a replica task ended abnormally");
                }
            }
        };
        if tokio::time::timeout(FLUSH_GRACE, join).await.is_err() {
            tracing::warn!(
                "replicas did not finish their last pass before the daemon stopped; the next start rescans"
            );
        }
    }
}

fn start(
    config_dir: &Path,
    entry: &ReplicaConfig,
    backend: Arc<dyn Backend>,
    folder: &str,
    device: &str,
    stopped: signal::Receiver<bool>,
) -> Result<JoinHandle<()>> {
    let state_dir = super::replica::state_dir(config_dir, &entry.name);
    let state = State::open(&state_dir.join("state.db"))?;
    let presets = entry.presets()?;
    let scanner = Scanner::new(&entry.path, &presets);
    let source = watch::open(scanner.clone(), Limits::default(), entry.poll_interval());
    let replica = Replica::new(
        scanner,
        Arc::new(BackendTree::new(backend, folder)),
        state,
        entry.conflicts(),
        device,
        Arc::new(chrono::Utc::now),
    );
    Ok(tokio::spawn(cascade_replica::runner::run(
        replica,
        source,
        entry.poll_interval(),
        stopped,
        state_dir.join("status.json"),
    )))
}

/// The first characters of this device's P2P device ID, which conflict copies are named for.
fn device_short_id(config_dir: &Path) -> Result<String> {
    let identity = cascade_p2p::identity::DeviceIdentity::load_or_generate(
        &config_dir.join(cascade_p2p::P2P_DIR).join("identity"),
    )
    .context("loading the device identity conflict copies are named for")?;
    Ok(identity.device_id.chars().take(DEVICE_SHORT_ID).collect())
}

#[cfg(test)]
#[path = "replica_daemon_tests.rs"]
mod tests;
