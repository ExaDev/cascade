//! Built-in exclusion presets for a directory the local backend adopts.
//!
//! A `.cascade` file excludes by name, and an adopted tree is rarely the place to write one: a developer folder holds hundreds of repositories, none of which carries the rules this backend needs. A preset is a named, tested set of exclusions selected in the backend config (`exclude = ["secrets", "regenerable"]`), so the same rules apply to the walk, the quota and every listing on every host that adopts the tree.

use std::path::Path;

/// A named set of exclusions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Files that hold credentials. They are never indexed, so they can never be served to another device.
    Secrets,
    /// Directories a build or a package manager recreates from the files beside them.
    Regenerable,
}

impl Preset {
    /// The preset a config value names.
    ///
    /// # Errors
    ///
    /// Returns an error naming the value when it is not a preset.
    pub fn from_name(name: &str) -> anyhow::Result<Self> {
        match name {
            "secrets" => Ok(Self::Secrets),
            "regenerable" => Ok(Self::Regenerable),
            other => anyhow::bail!("unknown exclude preset: {other}"),
        }
    }

    /// Whether this preset leaves `path` out, `is_dir` saying what it is.
    ///
    /// Reads the filesystem only for the two directory kinds whose name alone is ambiguous (`target`, `venv`), looking at their siblings or children.
    #[must_use]
    pub fn excludes(self, path: &Path, is_dir: bool) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        match self {
            Self::Secrets => !is_dir && is_secret_file(name),
            Self::Regenerable => {
                if is_dir {
                    is_regenerable_dir(path, name)
                } else {
                    is_desktop_litter(name)
                }
            }
        }
    }
}

/// Files a desktop creates beside real content and recreates on demand: Finder's folder state, `AppleDouble` forks and Windows thumbnail caches.
fn is_desktop_litter(name: &str) -> bool {
    name == ".DS_Store" || name.starts_with("._") || name.eq_ignore_ascii_case("Thumbs.db")
}

/// File names that hold credentials: environment files, private keys and keystores, package-manager and registry auth files, Terraform state and anything named for a secret. Public keys (`*.pub`) are not secrets.
fn is_secret_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let extension = Path::new(&lower).extension().and_then(|ext| ext.to_str());
    lower == ".env"
        || lower.starts_with(".env.")
        || matches!(
            extension,
            Some(
                "env"
                    | "pem"
                    | "p12"
                    | "pfx"
                    | "key"
                    | "p8"
                    | "jks"
                    | "keystore"
                    | "ppk"
                    | "tfstate"
                    | "tfvars"
            )
        )
        || matches!(
            lower.as_str(),
            ".npmrc"
                | ".yarnrc"
                | ".yarnrc.yml"
                | ".pypirc"
                | ".netrc"
                | ".pgpass"
                | ".htpasswd"
                | ".git-credentials"
                | ".dev.vars"
                | "credentials"
        )
        || ["id_rsa", "id_ed25519", "id_ecdsa", "id_dsa"]
            .iter()
            .any(|prefix| lower.starts_with(prefix) && extension != Some("pub"))
        || lower.contains("kubeconfig")
        || lower.contains("secret")
}

/// Directories recreated by a build or an install. `target` and a virtual environment are only regenerable beside the file that says what they were built from.
fn is_regenerable_dir(path: &Path, name: &str) -> bool {
    match name {
        "node_modules" | "__pycache__" | ".pytest_cache" | ".mypy_cache" | ".ruff_cache"
        | "DerivedData" | ".gradle" => true,
        "target" => path
            .parent()
            .is_some_and(|dir| dir.join("Cargo.toml").is_file()),
        ".venv" | "venv" => path.join("pyvenv.cfg").is_file(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    #[test]
    fn secrets_excludes_credential_files_and_not_ordinary_ones() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            ".env",
            ".env.production",
            "server.pem",
            "tls.key",
            ".npmrc",
            "id_ed25519",
            "prod-kubeconfig.yaml",
            "client_secret.json",
        ] {
            assert!(
                Preset::Secrets.excludes(&dir.path().join(name), false),
                "{name} must be excluded"
            );
        }
        for name in [
            "prod.env",
            "id_rsa_work",
            "id_ecdsa",
            "id_ed25519_sk",
            ".git-credentials",
            "credentials",
            ".dev.vars",
            "terraform.tfstate",
            "prod.tfvars",
            ".pgpass",
            ".htpasswd",
            "AuthKey_ABC123.p8",
            "release.jks",
            "upload.keystore",
            "putty.ppk",
        ] {
            assert!(
                Preset::Secrets.excludes(&dir.path().join(name), false),
                "{name} must be excluded"
            );
        }
        for name in [
            "README.md",
            "environment.ts",
            "keyboard.rs",
            "main.rs",
            "credits.txt",
        ] {
            assert!(
                !Preset::Secrets.excludes(&dir.path().join(name), false),
                "{name} must be kept"
            );
        }
    }

    #[test]
    fn secrets_never_excludes_a_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!Preset::Secrets.excludes(&dir.path().join(".env"), true));
    }

    #[test]
    fn regenerable_excludes_package_and_cache_directories() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "node_modules",
            "__pycache__",
            ".pytest_cache",
            "DerivedData",
        ] {
            assert!(
                Preset::Regenerable.excludes(&dir.path().join("pkg").join(name), true),
                "{name} must be excluded"
            );
        }
        assert!(!Preset::Regenerable.excludes(&dir.path().join("node_modules"), false));
    }

    #[test]
    fn regenerable_excludes_the_files_a_desktop_recreates() {
        let dir = tempfile::tempdir().unwrap();
        for name in [".DS_Store", "._photo.jpg", "Thumbs.db"] {
            assert!(
                Preset::Regenerable.excludes(&dir.path().join("a").join(name), false),
                "{name} must be excluded"
            );
        }
        assert!(!Preset::Regenerable.excludes(&dir.path().join("a/photo.jpg"), false));
    }

    #[test]
    fn target_is_regenerable_only_beside_a_cargo_manifest() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("crate/Cargo.toml"));
        std::fs::create_dir_all(dir.path().join("crate/target")).unwrap();
        std::fs::create_dir_all(dir.path().join("notes/target")).unwrap();
        assert!(Preset::Regenerable.excludes(&dir.path().join("crate/target"), true));
        assert!(!Preset::Regenerable.excludes(&dir.path().join("notes/target"), true));
    }

    #[test]
    fn a_venv_is_regenerable_only_with_a_pyvenv_cfg() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("app/.venv/pyvenv.cfg"));
        std::fs::create_dir_all(dir.path().join("docs/venv")).unwrap();
        assert!(Preset::Regenerable.excludes(&dir.path().join("app/.venv"), true));
        assert!(!Preset::Regenerable.excludes(&dir.path().join("docs/venv"), true));
    }

    #[test]
    fn a_preset_is_selected_by_name() {
        assert_eq!(Preset::from_name("secrets").unwrap(), Preset::Secrets);
        assert_eq!(
            Preset::from_name("regenerable").unwrap(),
            Preset::Regenerable
        );
        assert!(Preset::from_name("everything").is_err());
    }
}
