//! Built-in exclusion presets for a directory the local backend adopts.
//!
//! A `.cascade` file excludes by name, and an adopted tree is rarely the place to write one: a developer folder holds hundreds of repositories, none of which carries the rules this backend needs. A preset is a named, tested set of exclusions selected in the backend config (`exclude = ["secrets", "regenerable"]`), so the same rules apply to the walk, the quota and every listing on every host that adopts the tree.
//!
//! The presets a replicated directory needs beyond those two leave out what belongs to one device or one tool rather than to the content: version control metadata (`vcs`), coding agents' session state (`agent-state`), a trash folder (`trash`) and Obsidian's per-device window layout and cache (`obsidian-device-state`).

use std::path::Path;

/// A named set of exclusions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Files that hold credentials. They are never indexed, so they can never be served to another device.
    Secrets,
    /// Directories a build or a package manager recreates from the files beside them.
    Regenerable,
    /// Version control metadata: a `.git` directory, or the `.git` file a linked worktree or a submodule holds instead, and `.hg` and `.svn` directories. A repository's history belongs to the repository, and replicating it between two checkouts corrupts both.
    Vcs,
    /// Session state coding agents keep in the directory they work in: `.claude` (Claude Code), `.pi` (pi) and `.playwright-mcp` (the Playwright MCP server's snapshots and downloads).
    AgentState,
    /// The `.trash` directory Obsidian moves deleted notes to when its trash setting is "move to Obsidian trash".
    Trash,
    /// Obsidian state that describes one device rather than the vault: the window layout (`.obsidian/workspace.json`, and `.obsidian/workspace-<device kind>.json` such as `workspace-mobile.json`) and `.obsidian/cache`. The saved layouts of the Workspaces plugin (`.obsidian/workspaces.json`) are shared configuration and are kept.
    ObsidianDeviceState,
}

impl Preset {
    /// Every preset, in the order the documentation lists them.
    pub const ALL: [Self; 6] = [
        Self::Secrets,
        Self::Regenerable,
        Self::Vcs,
        Self::AgentState,
        Self::Trash,
        Self::ObsidianDeviceState,
    ];

    /// The name a config selects this preset by.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Secrets => "secrets",
            Self::Regenerable => "regenerable",
            Self::Vcs => "vcs",
            Self::AgentState => "agent-state",
            Self::Trash => "trash",
            Self::ObsidianDeviceState => "obsidian-device-state",
        }
    }

    /// The preset a config value names.
    ///
    /// # Errors
    ///
    /// Returns an error naming the value when it is not a preset.
    pub fn from_name(name: &str) -> anyhow::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|preset| preset.name() == name)
            .ok_or_else(|| anyhow::anyhow!("unknown exclude preset: {name}"))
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
            Self::Vcs => name == ".git" || (is_dir && matches!(name, ".hg" | ".svn")),
            Self::AgentState => is_dir && matches!(name, ".claude" | ".pi" | ".playwright-mcp"),
            Self::Trash => is_dir && name == ".trash",
            Self::ObsidianDeviceState => is_obsidian_device_state(path, name, is_dir),
        }
    }
}

/// Whether `path`, named `name`, is a per-device entry directly inside a vault's `.obsidian` directory.
fn is_obsidian_device_state(path: &Path, name: &str, is_dir: bool) -> bool {
    let in_obsidian = path
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|parent| parent == ".obsidian");
    if !in_obsidian {
        return false;
    }
    if name == "cache" {
        return true;
    }
    !is_dir
        && name
            .strip_suffix(".json")
            .and_then(|stem| stem.strip_prefix("workspace"))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

/// Files a desktop creates beside real content and recreates on demand: Finder's folder state, `AppleDouble` forks and Windows thumbnail caches.
fn is_desktop_litter(name: &str) -> bool {
    name == ".DS_Store" || name.starts_with("._") || name.eq_ignore_ascii_case("Thumbs.db")
}

/// File names that hold credentials: environment files, private keys and keystores, package-manager and registry auth files, MCP server configuration (`.mcp.json`, which carries server tokens and API keys in its `env` and `headers` entries), Terraform state and anything named for a secret. Public keys (`*.pub`) are not secrets.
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
                | ".mcp.json"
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

/// Every file name the [`Preset::Secrets`] tests hold to be a credential, shared with the walk tests that check no preset combination lets one through.
#[cfg(test)]
pub(crate) const CREDENTIAL_FILE_NAMES: &[&str] = &[
    ".env",
    ".env.production",
    "server.pem",
    "tls.key",
    ".npmrc",
    "id_ed25519",
    "prod-kubeconfig.yaml",
    "client_secret.json",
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
    ".mcp.json",
    ".MCP.JSON",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Which presets exclude `relative` below a fresh directory.
    fn excluders(dir: &Path, relative: &str, is_dir: bool) -> Vec<&'static str> {
        let path = relative
            .split('/')
            .fold(dir.to_path_buf(), |path, part| path.join(part));
        Preset::ALL
            .into_iter()
            .filter(|preset| preset.excludes(&path, is_dir))
            .map(Preset::name)
            .collect()
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    #[test]
    fn secrets_excludes_credential_files_and_not_ordinary_ones() {
        let dir = tempfile::tempdir().unwrap();
        for name in CREDENTIAL_FILE_NAMES {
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
            "mcp.json",
            ".mcp.json.md",
            "mcp-notes.md",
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
        assert_eq!(Preset::from_name("vcs").unwrap(), Preset::Vcs);
        assert_eq!(
            Preset::from_name("agent-state").unwrap(),
            Preset::AgentState
        );
        assert_eq!(Preset::from_name("trash").unwrap(), Preset::Trash);
        assert_eq!(
            Preset::from_name("obsidian-device-state").unwrap(),
            Preset::ObsidianDeviceState
        );
        assert!(Preset::from_name("everything").is_err());
        assert!(Preset::from_name("Secrets").is_err());
    }

    #[test]
    fn every_preset_name_selects_that_preset() {
        for preset in Preset::ALL {
            assert_eq!(Preset::from_name(preset.name()).unwrap(), preset);
        }
    }

    #[test]
    fn vcs_excludes_repository_metadata_and_nothing_named_like_it() {
        let dir = tempfile::tempdir().unwrap();
        for (path, is_dir) in [
            (".git", true),
            ("repo/.git", true),
            ("repo/worktree/.git", false),
            ("repo/.hg", true),
            ("repo/.svn", true),
        ] {
            assert_eq!(excluders(dir.path(), path, is_dir), ["vcs"], "{path}");
        }
        for (path, is_dir) in [
            (".gitignore", false),
            (".gitattributes", false),
            (".gitmodules", false),
            (".gitkeep", false),
            (".github", true),
            ("git", true),
            (".git.md", false),
            ("notes/.git-notes", true),
            (".hgignore", false),
            (".hg", false),
            (".svn", false),
        ] {
            assert!(
                !Preset::Vcs.excludes(&dir.path().join(path), is_dir),
                "{path} must be kept"
            );
        }
    }

    #[test]
    fn agent_state_excludes_agent_session_directories_only() {
        let dir = tempfile::tempdir().unwrap();
        for path in [".claude", "vault/.claude", ".pi", "project/.playwright-mcp"] {
            assert_eq!(excluders(dir.path(), path, true), ["agent-state"], "{path}");
        }
        for (path, is_dir) in [
            ("CLAUDE.md", false),
            ("AGENTS.md", false),
            (".claude", false),
            (".claude.md", false),
            ("claude", true),
            (".pi", false),
            ("pi", true),
            (".piano", true),
            (".playwright", true),
            ("playwright-mcp", true),
        ] {
            assert!(
                !Preset::AgentState.excludes(&dir.path().join(path), is_dir),
                "{path} must be kept"
            );
        }
    }

    #[test]
    fn trash_excludes_the_trash_directory_only() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(excluders(dir.path(), ".trash", true), ["trash"]);
        assert_eq!(excluders(dir.path(), "vault/.trash", true), ["trash"]);
        for (path, is_dir) in [
            (".trash", false),
            ("trash", true),
            ("Trash.md", false),
            (".trashed", true),
            ("notes/trash-day.md", false),
        ] {
            assert!(
                !Preset::Trash.excludes(&dir.path().join(path), is_dir),
                "{path} must be kept"
            );
        }
    }

    #[test]
    fn obsidian_device_state_excludes_the_layout_and_cache_only() {
        let dir = tempfile::tempdir().unwrap();
        for (path, is_dir) in [
            (".obsidian/workspace.json", false),
            (".obsidian/workspace-mobile.json", false),
            ("vault/.obsidian/workspace-tablet.json", false),
            (".obsidian/cache", true),
            (".obsidian/cache", false),
        ] {
            assert_eq!(
                excluders(dir.path(), path, is_dir),
                ["obsidian-device-state"],
                "{path}"
            );
        }
        for (path, is_dir) in [
            (".obsidian/workspaces.json", false),
            (".obsidian/app.json", false),
            (".obsidian/appearance.json", false),
            (".obsidian/community-plugins.json", false),
            (".obsidian/plugins/x/workspace.json", false),
            (".obsidian/workspace.json.bak", false),
            (".obsidian/workspace.json", true),
            ("notes/workspace.json", false),
            ("notes/cache", true),
            ("obsidian/workspace.json", false),
            (".obsidian", true),
        ] {
            assert!(
                !Preset::ObsidianDeviceState.excludes(&dir.path().join(path), is_dir),
                "{path} must be kept"
            );
        }
    }

    #[test]
    fn no_preset_excludes_ordinary_notes() {
        let dir = tempfile::tempdir().unwrap();
        for path in [
            "Daily/2026-12-21.md",
            "attachments/diagram.png",
            ".obsidian/app.json",
            "Projects/git notes.md",
        ] {
            assert!(
                excluders(dir.path(), path, false).is_empty(),
                "{path} must be kept"
            );
        }
    }
}
