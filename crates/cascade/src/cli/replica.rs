//! `cascade replica`: keep an ordinary directory in sync both ways with a folder of the shared tree.
//!
//! These commands edit the `[[replica]]` entries of `config.toml` and read the status a running daemon writes; the daemon runs the replicas (`cascade start`). Removing a replica deletes its entry and its state, never the directory or the shared folder.

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use cascade_config::Conflicts;
use cascade_replica::config::{ReplicaConfig, every_preset};
use cascade_replica::runner::read_status;
use clap::{Subcommand, ValueEnum};

use super::CliContext;
use super::init::CascadeConfig;

/// What `cascade replica` can do.
#[derive(Debug, Subcommand)]
pub enum ReplicaCommand {
    /// Keep a directory in sync with a shared folder; takes effect at the next `cascade start`
    Add {
        /// The directory to keep in sync
        path: PathBuf,

        /// The shared folder, as a path in the mounted tree (`<backend mount>/<folder>`)
        #[arg(long)]
        folder: String,

        /// The replica's name (default: the directory's name)
        #[arg(long)]
        name: Option<String>,

        /// Exclusion presets, comma-separated (default: every preset); `secrets` applies whether named or not
        #[arg(long, value_delimiter = ',')]
        exclude: Option<Vec<String>>,

        /// What a file changed on both sides does
        #[arg(long, value_enum, default_value_t = ConflictsArg::Fork)]
        conflicts: ConflictsArg,

        /// Seconds between listings of the shared folder
        #[arg(long)]
        poll_secs: Option<u64>,
    },
    /// List the configured replicas
    List,
    /// Show what the running daemon last reported for each replica, or for one
    Status {
        /// Only this replica
        name: Option<String>,
    },
    /// Stop keeping a directory in sync; deletes the replica's entry and state, not the directory or the shared folder
    Remove {
        /// The replica's name
        name: String,
    },
}

/// What a file changed on both sides does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ConflictsArg {
    /// Keep the shared version at the path and the local one beside it as a conflict copy
    Fork,
    /// Change neither side and report the conflict
    Reject,
}

impl From<ConflictsArg> for Conflicts {
    fn from(value: ConflictsArg) -> Self {
        match value {
            ConflictsArg::Fork => Self::Fork,
            ConflictsArg::Reject => Self::Reject,
        }
    }
}

/// The directory a replica's state and status live in.
#[must_use]
pub fn state_dir(config_dir: &Path, name: &str) -> PathBuf {
    config_dir.join("replicas").join(name)
}

/// Run a `cascade replica` command.
///
/// # Errors
///
/// When the configuration cannot be read or written, or the command's arguments are refused.
pub fn run(ctx: &CliContext, command: ReplicaCommand) -> Result<()> {
    match command {
        ReplicaCommand::Add {
            path,
            folder,
            name,
            exclude,
            conflicts,
            poll_secs,
        } => {
            let entry = add(
                &ctx.config_dir,
                &path,
                &folder,
                name,
                exclude,
                conflicts.into(),
                poll_secs,
            )?;
            println!(
                "Added replica {}: {} <-> {}",
                entry.name,
                entry.path.display(),
                entry.folder
            );
            println!("It starts with the next `cascade start`.");
            Ok(())
        }
        ReplicaCommand::List => {
            let config = read_config(&ctx.config_dir)?;
            if config.replicas.is_empty() {
                println!("No replicas configured.");
            }
            for entry in &config.replicas {
                println!(
                    "{}  {} <-> {}  exclude={}  conflicts={:?}",
                    entry.name,
                    entry.path.display(),
                    entry.folder,
                    entry.exclude.join(","),
                    entry.conflicts()
                );
            }
            Ok(())
        }
        ReplicaCommand::Status { name } => {
            let config = read_config(&ctx.config_dir)?;
            let mut shown = 0;
            for entry in config
                .replicas
                .iter()
                .filter(|entry| name.as_ref().is_none_or(|name| *name == entry.name))
            {
                shown += 1;
                print_status(&ctx.config_dir, entry);
            }
            if let Some(name) = name
                && shown == 0
            {
                anyhow::bail!("no replica named {name}");
            }
            Ok(())
        }
        ReplicaCommand::Remove { name } => {
            remove(&ctx.config_dir, &name)?;
            println!("Removed replica {name}; the directory and the shared folder are unchanged.");
            Ok(())
        }
    }
}

fn print_status(config_dir: &Path, entry: &ReplicaConfig) {
    let status_path = state_dir(config_dir, &entry.name).join("status.json");
    println!("{}  {}", entry.name, entry.path.display());
    match read_status(&status_path) {
        Ok(status) => {
            println!("  tracked:    {}", status.tracked);
            println!("  pending:    {}", status.pending);
            println!(
                "  conflicts:  {} conflict copies, {} held",
                status.conflicts, status.held
            );
            println!("  excluded:   {}", status.excluded);
            println!("  collisions: {}", status.collisions);
            println!("  symlinks:   {} (never followed)", status.symlinks);
            println!(
                "  last error: {}",
                status.last_error.as_deref().unwrap_or("none")
            );
        }
        Err(error) => println!("  no status yet ({error:#}); is the daemon running?"),
    }
}

fn config_path(config_dir: &Path) -> PathBuf {
    config_dir.join("config.toml")
}

fn read_config(config_dir: &Path) -> Result<CascadeConfig> {
    let path = config_path(config_dir);
    match std::fs::read_to_string(&path) {
        Ok(raw) => toml::from_str(&raw).with_context(|| format!("parsing {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(CascadeConfig::default()),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}

fn write_config(config_dir: &Path, config: &CascadeConfig) -> Result<()> {
    std::fs::create_dir_all(config_dir)?;
    std::fs::write(config_path(config_dir), toml::to_string_pretty(config)?)?;
    Ok(())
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
    let mut config = read_config(config_dir)?;
    super::replica_daemon::mount_of(
        &super::replica_daemon::mount_prefixes(&config)?,
        &entry.folder,
    )?;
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
    write_config(config_dir, &config)?;
    Ok(entry)
}

/// Remove the replica `name` and its state from the configuration in `config_dir`.
///
/// # Errors
///
/// When no replica has that name, or the configuration or state cannot be written.
pub fn remove(config_dir: &Path, name: &str) -> Result<()> {
    let mut config = read_config(config_dir)?;
    let before = config.replicas.len();
    config.replicas.retain(|entry| entry.name != name);
    if config.replicas.len() == before {
        anyhow::bail!("no replica named {name}");
    }
    write_config(config_dir, &config)?;
    let state = state_dir(config_dir, name);
    match std::fs::remove_dir_all(&state) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("removing {}", state.display())),
    }
}

#[cfg(test)]
#[path = "replica_tests.rs"]
mod tests;
