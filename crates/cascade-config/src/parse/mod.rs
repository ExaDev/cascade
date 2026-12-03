//! Parsers for the four `.cascade` formats.

pub mod gitignore;
pub mod json;
pub mod toml;
pub mod yaml;

use crate::types::CascadeConfig;

/// Trait for loading config from a directory.
/// Production implementations walk the filesystem; tests use in-memory maps.
pub trait ConfigLoader {
    fn load(&self, dir: &std::path::Path) -> Option<CascadeConfig>;
}

/// Parse all `.cascade*` files in a directory, merging in deterministic order:
/// gitignore-style → TOML → YAML → JSON.
#[must_use]
pub fn load_dir(dir: &std::path::Path) -> Option<CascadeConfig> {
    let mut result: Option<CascadeConfig> = None;
    let mut merge = |config: CascadeConfig| {
        if let Some(existing) = result.as_mut() {
            existing.merge(config);
        } else {
            result = Some(config);
        }
    };

    // gitignore-style (no extension)
    let gitignore_path = dir.join(".cascade");
    if gitignore_path.exists()
        && let Ok(content) = std::fs::read_to_string(&gitignore_path)
    {
        match gitignore::parse(&content) {
            Ok(config) => merge(config),
            Err(error) => warn_unparsed(&gitignore_path, &error),
        }
    }

    // TOML
    let toml_path = dir.join(".cascade.toml");
    if toml_path.exists()
        && let Ok(content) = std::fs::read_to_string(&toml_path)
    {
        match toml::parse(&content) {
            Ok(config) => merge(config),
            Err(error) => warn_unparsed(&toml_path, &error),
        }
    }

    // YAML
    let yaml_path = dir.join(".cascade.yaml");
    if yaml_path.exists()
        && let Ok(content) = std::fs::read_to_string(&yaml_path)
    {
        match yaml::parse(&content) {
            Ok(config) => merge(config),
            Err(error) => warn_unparsed(&yaml_path, &error),
        }
    }

    // JSON
    let json_path = dir.join(".cascade.json");
    if json_path.exists()
        && let Ok(content) = std::fs::read_to_string(&json_path)
    {
        match json::parse(&content) {
            Ok(config) => merge(config),
            Err(error) => warn_unparsed(&json_path, &error),
        }
    }

    result
}

/// A `.cascade` file that does not parse is left out of the walk, and says so:
/// its rules (a lease policy among them) silently not applying would be worse.
fn warn_unparsed(path: &std::path::Path, error: &anyhow::Error) {
    tracing::warn!(path = %path.display(), %error, "ignoring a .cascade file that does not parse");
}
