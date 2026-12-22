//! The `.cascade` files that govern a folder: what they resolve to for a directory, and whether every one in a tree is one the daemon would accept.
//!
//! They are read from this host's own directories, so these capabilities are never offered to a network caller.

use crate::{
    Declaration, act_query,
    grants::{input, out, refused},
    node::Node,
    schema::Failure,
};
use anyhow::Result;
use cascade_config::{ScopeClass, merge};
use cascade_engine::commit::{policy::volume_class_disabled, scoped::CASCADE_FILES};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// A directory whose `.cascade` configuration to resolve.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigShow {
    /// The directory. Its own files and those of the directories above it apply.
    pub path: PathBuf,
}

/// A directory tree whose `.cascade` files to check.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigValidate {
    /// The directory the tree starts at, the current directory when left out.
    #[serde(default)]
    pub path: Option<PathBuf>,
}

/// One ignore rule.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct IgnoreRule {
    pub pattern: String,
    /// The rule re-includes what an earlier rule excluded.
    pub negated: bool,
    /// The rule matches directories only.
    pub dir_only: bool,
}

/// The cache limits a directory's configuration sets.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CacheLimits {
    pub max_size: Option<String>,
    pub max_age: Option<String>,
    pub default_state: Option<String>,
}

/// What a directory's `.cascade` files resolve to.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ResolvedConfig {
    pub path: String,
    pub ignores: Vec<IgnoreRule>,
    /// The paths the configuration pins.
    pub pins: Vec<String>,
    pub cache: Option<CacheLimits>,
}

/// The directories whose `.cascade` files were checked, all of them valid.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Validated {
    pub directories: Vec<String>,
}

fn show(path: &Path) -> Result<Value, Failure> {
    if !path.exists() {
        return Err(refused(
            "not_found",
            format!("directory does not exist: {}", path.display()),
        ));
    }
    let resolved = merge::resolve(path, path);
    out(&ResolvedConfig {
        path: path.display().to_string(),
        ignores: resolved
            .ignores
            .iter()
            .map(|rule| IgnoreRule {
                pattern: rule.pattern.clone(),
                negated: rule.negated,
                dir_only: rule.dir_only,
            })
            .collect(),
        pins: resolved.pins.iter().map(|pin| pin.path.clone()).collect(),
        cache: resolved.cache.as_ref().map(|cache| CacheLimits {
            max_size: cache.max_size.as_ref().map(ToString::to_string),
            max_age: cache.max_age.as_ref().map(ToString::to_string),
            default_state: cache
                .default_state
                .as_ref()
                .map(|state| format!("{state:?}")),
        }),
    })
}

/// Checks every `.cascade` file under `dir`, in each format the daemon reads, and adds each directory that has one to `found`.
///
/// # Errors
///
/// A file that cannot be read or parsed (the daemon fails every operation in its scope), an empty ignore pattern, or a `class = volume` setting, which is refused while the volume class is disabled.
fn validate_tree(dir: &Path, found: &mut Vec<String>) -> Result<()> {
    let mut has_files = false;
    for (name, parse) in CASCADE_FILES {
        let path = dir.join(name);
        if !path.exists() {
            continue;
        }
        has_files = true;
        let config = parse(&std::fs::read_to_string(&path)?)
            .map_err(|error| error.context(format!("parse {}", path.display())))?;
        if config.ignore.iter().any(|rule| rule.pattern.is_empty()) {
            anyhow::bail!("empty ignore pattern in {}", path.display());
        }
        if config.policy.and_then(|policy| policy.class) == Some(ScopeClass::Volume) {
            return Err(anyhow::Error::from(volume_class_disabled())
                .context(format!("{} sets class = volume", path.display())));
        }
    }
    if has_files {
        found.push(dir.display().to_string());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            validate_tree(&entry.path(), found)?;
        }
    }
    Ok(())
}

async fn config_show(_: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ConfigShow { path } = input(value)?;
    tokio::task::spawn_blocking(move || show(&path))
        .await
        .map_err(|e| Failure::store(&e))?
}

async fn config_validate(_: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ConfigValidate { path } = input(value)?;
    tokio::task::spawn_blocking(move || {
        let root = match path {
            Some(path) => path,
            None => std::env::current_dir().map_err(|e| Failure::store(&e))?,
        };
        let mut directories = Vec::new();
        validate_tree(&root, &mut directories)
            .map_err(|error| refused("invalid_config", format!("{error:#}")))?;
        out(&Validated { directories })
    })
    .await
    .map_err(|e| Failure::store(&e))?
}

/// The configuration capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        act_query::<ConfigShow, ResolvedConfig, _, _>(
            node,
            &Declaration {
                name: "config.show",
                title: "Show a directory's resolved configuration",
                description: "What the `.cascade` files that apply to a directory resolve to: its ignore rules, pins and cache limits.",
                needed: "status:read",
            },
            config_show,
        ),
        act_query::<ConfigValidate, Validated, _, _>(
            node,
            &Declaration {
                name: "config.validate",
                title: "Validate the `.cascade` files in a tree",
                description: "Check every `.cascade` file under a directory in each format the daemon reads. It fails on the first file the daemon would refuse.",
                needed: "status:read",
            },
            config_validate,
        ),
    ]
}

/// `config.show` as text for a terminal.
#[must_use]
pub fn show_text(result: &Value) -> String {
    let mut lines = vec![
        format!(
            "Resolved config for: {}",
            result["path"].as_str().unwrap_or_default()
        ),
        String::new(),
    ];
    let ignores = result["ignores"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if ignores.is_empty() {
        lines.push("  No ignore rules.".to_owned());
    } else {
        lines.push("  Ignore rules:".to_owned());
        for rule in ignores {
            lines.push(format!(
                "    {}{}{}",
                if rule["negated"] == Value::Bool(true) {
                    "!"
                } else {
                    ""
                },
                rule["pattern"].as_str().unwrap_or_default(),
                if rule["dir_only"] == Value::Bool(true) {
                    "/"
                } else {
                    ""
                },
            ));
        }
    }
    let pins = result["pins"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if pins.is_empty() {
        lines.push("  No pin rules.".to_owned());
    } else {
        lines.push("  Pin rules:".to_owned());
        lines.extend(
            pins.iter()
                .map(|pin| format!("    {}", pin.as_str().unwrap_or_default())),
        );
    }
    let cache = &result["cache"];
    if !cache.is_null() {
        lines.push("  Cache:".to_owned());
        for (key, label) in [
            ("max_size", "Max size"),
            ("max_age", "Max age"),
            ("default_state", "Default state"),
        ] {
            if let Some(value) = cache[key].as_str() {
                lines.push(format!("    {label}: {value}"));
            }
        }
    }
    lines.join("\n")
}

/// `config.validate` as text for a terminal.
#[must_use]
pub fn validate_text(result: &Value) -> String {
    let directories = result["directories"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut lines: Vec<String> = directories
        .iter()
        .map(|dir| format!("  OK: {}", dir.as_str().unwrap_or_default()))
        .collect();
    lines.push("Validation complete.".to_owned());
    lines.join("\n")
}

#[cfg(test)]
#[path = "config_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
