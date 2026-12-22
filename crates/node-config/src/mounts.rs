//! Where each backend is mounted in the shared tree, and which backend holds a folder.

use crate::{BackendConfig, CascadeConfig};
use anyhow::{Context as _, Result};

/// The configured backends' mount prefixes by backend name: the backend's `mount`, or its name, with `/` for the root as the empty prefix.
///
/// # Errors
///
/// When a backend's entry does not parse.
pub fn mount_prefixes(config: &CascadeConfig) -> Result<Vec<(String, String)>> {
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
pub struct FolderMount {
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
pub fn mount_of(prefixes: &[(String, String)], folder: &str) -> Result<FolderMount> {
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn prefixes() -> Vec<(String, String)> {
        vec![
            ("root".to_owned(), String::new()),
            ("shared".to_owned(), "shared".to_owned()),
            ("team".to_owned(), "shared/team".to_owned()),
        ]
    }

    #[test]
    fn a_folder_belongs_to_the_backend_with_the_longest_mount_prefix() {
        let mount = mount_of(&prefixes(), "shared/team/notes").unwrap();
        assert_eq!(
            mount,
            FolderMount {
                backend: "team".to_owned(),
                prefix: "shared/team".to_owned(),
                folder: "notes".to_owned(),
            }
        );
        assert_eq!(
            mount_of(&prefixes(), "/shared/vault/").unwrap().folder,
            "vault"
        );
        assert_eq!(mount_of(&prefixes(), "shared").unwrap().folder, "");
        assert_eq!(
            mount_of(&prefixes(), "elsewhere/x").unwrap().backend,
            "root"
        );
        // A prefix matches whole components only.
        assert_eq!(
            mount_of(&prefixes(), "sharedfolder").unwrap().backend,
            "root"
        );
    }

    #[test]
    fn a_folder_under_no_mount_is_refused() {
        let prefixes = vec![("shared".to_owned(), "shared".to_owned())];
        assert!(mount_of(&prefixes, "other/notes").is_err());
    }

    #[test]
    fn mount_prefixes_follow_the_backend_entries() {
        let config: CascadeConfig = toml::from_str(
            r#"
            [backends.notes]
            type = "local"

            [backends.everything]
            type = "local"
            mount = "/"

            [backends.team]
            type = "p2p"
            mount = "shared/team/"
            "#,
        )
        .unwrap();
        let mut prefixes = mount_prefixes(&config).unwrap();
        prefixes.sort();
        assert_eq!(
            prefixes,
            [
                ("everything".to_owned(), String::new()),
                ("notes".to_owned(), "notes".to_owned()),
                ("team".to_owned(), "shared/team".to_owned()),
            ]
        );
    }
}
