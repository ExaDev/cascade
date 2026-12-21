//! Running a replica: passes driven by its change source and by a timer for the folder's changes, a status file after each pass, and a last pass on shutdown.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::watch;

use crate::engine::{Replica, Scope};
use crate::watch::{Batch, ChangeSource};

/// The scope a batch asks for.
#[must_use]
pub fn scope_of(batch: Batch) -> Scope {
    match batch {
        Batch::Paths(paths) => Scope::Local(paths.into_iter().collect()),
        Batch::Rescan(_) => Scope::Full,
    }
}

/// Run `replica` until `shutdown` turns true (or its sender is dropped): a pass for each batch `source` hands over and a full pass every `poll`, writing the status to `status_path` after each. On shutdown, whatever `source` holds is passed once more without waiting for it to settle, so a change made just before the stop is committed.
pub async fn run(
    mut replica: Replica,
    mut source: Box<dyn ChangeSource>,
    poll: Duration,
    mut shutdown: watch::Receiver<bool>,
    status_path: PathBuf,
) {
    let mut remote = tokio::time::interval_at(tokio::time::Instant::now() + poll, poll);
    remote.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        if *shutdown.borrow() {
            break;
        }
        let scope = tokio::select! {
            biased;
            changed = shutdown.changed() => {
                if changed.is_err() {
                    break;
                }
                continue;
            }
            batch = source.next() => scope_of(batch),
            _ = remote.tick() => Scope::Full,
        };
        pass(&mut replica, &scope, &status_path).await;
    }
    if let Some(batch) = source.drain() {
        pass(&mut replica, &scope_of(batch), &status_path).await;
    }
}

async fn pass(replica: &mut Replica, scope: &Scope, status_path: &Path) {
    match replica.pass(scope).await {
        Ok(report) => {
            for error in &report.errors {
                tracing::warn!(replica = %status_path.display(), "{error}");
            }
        }
        Err(error) => {
            tracing::error!(replica = %status_path.display(), "replica pass failed: {error:#}");
        }
    }
    if let Err(error) = write_status(replica, status_path) {
        tracing::warn!(path = %status_path.display(), "could not write the replica status: {error:#}");
    }
}

fn write_status(replica: &Replica, status_path: &Path) -> anyhow::Result<()> {
    let json = serde_json::to_vec_pretty(replica.status())?;
    let temporary = status_path.with_extension("json.tmp");
    std::fs::write(&temporary, json)?;
    std::fs::rename(&temporary, status_path)?;
    Ok(())
}

/// Read the status a running replica last wrote at `status_path`.
///
/// # Errors
///
/// When the file cannot be read or parsed.
pub fn read_status(status_path: &Path) -> anyhow::Result<crate::status::Status> {
    Ok(serde_json::from_slice(&std::fs::read(status_path)?)?)
}

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
