//! Adding and removing the `[[replica]]` entries of the configuration.

use anyhow::{Context as _, Result};
use cascade_config::Conflicts;
use cascade_replica::config::{ReplicaConfig, every_preset};
use std::path::{Path, PathBuf};

/// The directory a replica's state and status live in.
#[must_use]
pub fn state_dir(config_dir: &Path, name: &str) -> PathBuf {
    config_dir.join("replicas").join(name)
}

/// Add a replica entry to the configuration in `config_dir`, returning it.
///
/// # Errors
///
/// When `path` is not an existing directory, the entry is invalid, `folder` lies under no configured backend's mount, or the name or the directory (or one inside or around it) is already a replica.
pub fn add(
    config_dir: &Path,
    path: &Path,
    folder: &str,
    name: Option<String>,
    exclude: Option<Vec<String>>,
    conflicts: Conflicts,
    poll_secs: Option<u64>,
) -> Result<ReplicaConfig> {
    let path = std::fs::canonicalize(path)
        .with_context(|| format!("{} must be an existing directory", path.display()))?;
    if !path.is_dir() {
        anyhow::bail!("{} is not a directory", path.display());
    }
    let name = match name {
        Some(name) => name,
        None => path
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
            .ok_or_else(|| anyhow::anyhow!("{} has no name to use; pass --name", path.display()))?,
    };
    let entry = ReplicaConfig {
        name,
        path,
        folder: folder.trim_matches('/').to_owned(),
        exclude: exclude.unwrap_or_else(every_preset),
        conflicts: Some(conflicts),
        poll_secs,
    };
    entry.validate()?;
    let mut config = crate::read(config_dir)?;
    crate::mounts::mount_of(&crate::mounts::mount_prefixes(&config)?, &entry.folder)?;
    for existing in &config.replicas {
        if existing.name == entry.name {
            anyhow::bail!("a replica named {} already exists", entry.name);
        }
        if existing.path.starts_with(&entry.path) || entry.path.starts_with(&existing.path) {
            anyhow::bail!(
                "{} overlaps replica {} at {}",
                entry.path.display(),
                existing.name,
                existing.path.display()
            );
        }
    }
    config.replicas.push(entry.clone());
    crate::write(config_dir, &config)?;
    Ok(entry)
}

/// Remove the replica `name` and its state from the configuration in `config_dir`.
///
/// # Errors
///
/// When no replica has that name, or the configuration or state cannot be written.
pub fn remove(config_dir: &Path, name: &str) -> Result<()> {
    let mut config = crate::read(config_dir)?;
    let before = config.replicas.len();
    config.replicas.retain(|entry| entry.name != name);
    if config.replicas.len() == before {
        anyhow::bail!("no replica named {name}");
    }
    crate::write(config_dir, &config)?;
    let state = state_dir(config_dir, name);
    match std::fs::remove_dir_all(&state) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("removing {}", state.display())),
    }
}

#[cfg(test)]
#[path = "replicas_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
