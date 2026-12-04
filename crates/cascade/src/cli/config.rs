use anyhow::Result;
use cascade_config::{ScopeClass, merge};
use cascade_engine::commit::policy::volume_class_disabled;
use cascade_engine::commit::scoped::CASCADE_FILES;
use std::path::Path;

/// Show the resolved .cascade config for a directory.
pub fn show(path: &str) -> Result<()> {
    let dir = Path::new(path);
    if !dir.exists() {
        anyhow::bail!("directory does not exist: {path}");
    }

    let resolved = merge::resolve(dir, dir);

    println!("Resolved config for: {path}");
    println!();

    if resolved.ignores.is_empty() {
        println!("  No ignore rules.");
    } else {
        println!("  Ignore rules:");
        for rule in &resolved.ignores {
            let neg = if rule.negated { "!" } else { "" };
            let d = if rule.dir_only { "/" } else { "" };
            println!("    {}{}{}", neg, rule.pattern, d);
        }
    }

    if resolved.pins.is_empty() {
        println!("  No pin rules.");
    } else {
        println!("  Pin rules:");
        for pin in &resolved.pins {
            println!("    {}", pin.path);
        }
    }

    if let Some(cache) = &resolved.cache {
        println!("  Cache:");
        if let Some(max) = &cache.max_size {
            println!("    Max size: {max}");
        }
        if let Some(age) = &cache.max_age {
            println!("    Max age: {age}");
        }
        if let Some(state) = &cache.default_state {
            println!("    Default state: {state:?}");
        }
    }

    Ok(())
}

/// Validate all .cascade files in the current tree.
pub fn validate() -> Result<()> {
    let current = std::env::current_dir()?;

    println!("Validating .cascade files under: {}", current.display());

    validate_tree(&current)?;

    println!("Validation complete.");
    Ok(())
}

/// Validate every `.cascade` file under `dir`, in each format the daemon
/// reads.
///
/// # Errors
///
/// A file that cannot be read or parsed (the daemon fails every operation in
/// its scope), an empty ignore pattern, or a `class = volume` setting, which
/// is refused while the volume class is disabled.
fn validate_tree(dir: &Path) -> Result<()> {
    let mut found = false;
    for (name, parse) in CASCADE_FILES {
        let path = dir.join(name);
        if !path.exists() {
            continue;
        }
        found = true;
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
    if found {
        println!("  OK: {}", dir.display());
    }

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            validate_tree(&entry.path())?;
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
