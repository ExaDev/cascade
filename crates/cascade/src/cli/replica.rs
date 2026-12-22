//! `cascade replica`: keep an ordinary directory in sync both ways with a folder of the shared tree.
//!
//! These commands edit the `[[replica]]` entries of `config.toml` and read the status a running daemon writes; the daemon runs the replicas (`cascade start`). Removing a replica deletes its entry and its state, never the directory or the shared folder.

use std::path::{Path, PathBuf};

use anyhow::Result;
use cascade_config::Conflicts;
use cascade_replica::config::ReplicaConfig;
use cascade_replica::runner::read_status;
use clap::{Subcommand, ValueEnum};

use super::CliContext;
use cascade_node_config::read as read_config;
use cascade_node_config::replicas::{add, remove, state_dir};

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

#[cfg(test)]
#[path = "replica_tests.rs"]
mod tests;
