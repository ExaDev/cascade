//! A `[[replica]]` entry of the daemon's `config.toml`.

use std::path::PathBuf;
use std::time::Duration;

use cascade_backend_local::preset::Preset;
use cascade_config::Conflicts;
use serde::{Deserialize, Serialize};

/// How often a replica lists its folder for changes made elsewhere, when the entry does not say.
pub const DEFAULT_POLL_SECS: u64 = 30;

/// One replica: a directory, the shared folder it mirrors and how.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplicaConfig {
    /// Unique name: the CLI's handle and the name of the replica's state directory.
    pub name: String,
    /// Absolute path of the directory.
    pub path: PathBuf,
    /// VFS path of the shared folder, below a configured backend's mount.
    pub folder: String,
    /// Exclusion presets by name; `secrets` applies whether named or not.
    #[serde(default = "every_preset")]
    pub exclude: Vec<String>,
    /// What a conflict does; the folder's own `.cascade` policy can only make it stricter. Default `fork`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflicts: Option<Conflicts>,
    /// Seconds between listings of the folder. Default [`DEFAULT_POLL_SECS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_secs: Option<u64>,
}

/// Every preset's name, the default `exclude`.
#[must_use]
pub fn every_preset() -> Vec<String> {
    Preset::ALL
        .into_iter()
        .map(|preset| preset.name().to_owned())
        .collect()
}

/// The presets a replica applies for the `named` ones: `secrets` first, whether named or not, then the others named, each once.
#[must_use]
pub fn effective_presets(named: &[Preset]) -> Vec<Preset> {
    let mut presets = vec![Preset::Secrets];
    for preset in named {
        if !presets.contains(preset) {
            presets.push(*preset);
        }
    }
    presets
}

impl ReplicaConfig {
    /// Refuse an entry the daemon could not run.
    ///
    /// # Errors
    ///
    /// When the name is empty or not made of letters, digits, `.`, `_` and `-`, the path is not absolute, the folder is empty, a preset name is unknown, or the poll interval is zero.
    pub fn validate(&self) -> anyhow::Result<()> {
        let name_ok = !self.name.is_empty()
            && !self.name.starts_with('.')
            && self
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
        if !name_ok {
            anyhow::bail!(
                "replica name {:?} must be letters, digits, '.', '_' and '-', not starting with '.'",
                self.name
            );
        }
        if !self.path.is_absolute() {
            anyhow::bail!(
                "replica {}: path {} is not absolute",
                self.name,
                self.path.display()
            );
        }
        if self.folder.trim_matches('/').is_empty() {
            anyhow::bail!("replica {}: folder is empty", self.name);
        }
        if self.poll_secs == Some(0) {
            anyhow::bail!("replica {}: poll_secs must be at least 1", self.name);
        }
        self.presets()?;
        Ok(())
    }

    /// The presets this replica applies.
    ///
    /// # Errors
    ///
    /// When `exclude` names an unknown preset.
    pub fn presets(&self) -> anyhow::Result<Vec<Preset>> {
        let named = self
            .exclude
            .iter()
            .map(|name| Preset::from_name(name))
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(effective_presets(&named))
    }

    /// What a conflict does, before the folder's policy is applied.
    #[must_use]
    pub fn conflicts(&self) -> Conflicts {
        self.conflicts.unwrap_or(Conflicts::Fork)
    }

    /// How often the folder is listed.
    #[must_use]
    pub fn poll_interval(&self) -> Duration {
        Duration::from_secs(self.poll_secs.unwrap_or(DEFAULT_POLL_SECS))
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
