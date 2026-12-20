//! The adoption itself: copy a directory's files into a shared tree without ever overwriting what is already there.
//!
//! Every file is offered to the shared tree at its own relative path with a create-only write. When the path is taken by the same bytes nothing is written; when it is taken by different bytes the file goes to `.hosts/<origin>/<relative path>` instead, so every host's original bytes stay readable and no host's adoption can replace another's. Running the same adoption again changes nothing.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Result, bail};
use async_trait::async_trait;
use cascade_backend_local::manifest::{WalkEvent, walk_visit};
use cascade_backend_local::preset::Preset;
use tokio::task::JoinSet;

/// What the shared tree holds at a path compared with a local file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    /// Nothing is stored at the path.
    Absent,
    /// The path holds exactly the local file's bytes.
    Same,
    /// The path holds other bytes.
    Different,
}

/// The result of a create-only write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Put {
    /// The file was stored.
    Created,
    /// The path was already taken, so nothing was written.
    Exists,
}

/// The shared tree an adoption writes into.
#[async_trait]
pub trait Remote: Send + Sync {
    /// Fail with a message naming the endpoint when the shared tree cannot be used at all, so an adoption stops before it walks a tree and reports every file failed.
    async fn ready(&self) -> Result<()> {
        Ok(())
    }

    /// Compare what is stored at `rel` with the local file `source` of `size` bytes.
    async fn probe(&self, rel: &str, source: &Path, size: u64) -> Result<Probe>;

    /// Store `source` at `rel` only when nothing is there, creating parent directories as needed.
    async fn put_new(&self, rel: &str, source: &Path, size: u64) -> Result<Put>;
}

/// What happened to one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Stored at its own path.
    Added,
    /// Already stored with the same bytes.
    Identical,
    /// The path holds other bytes, so the file is stored under `.hosts/<origin>/`.
    Variant,
}

/// Totals for a whole adoption.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RunReport {
    /// Files stored at their own path.
    pub added: u64,
    /// Files already stored with the same bytes.
    pub identical: u64,
    /// Files stored under the origin's variant path.
    pub variants: u64,
    /// Bytes of the files stored, at either path.
    pub bytes_stored: u64,
    /// Directories the exclusions left out, never entered.
    pub skipped_dirs: u64,
    /// Files the exclusions left out.
    pub skipped_files: u64,
    /// Symbolic links met and not stored.
    pub symlinks: u64,
    /// Entries the walk could not read, and files that could not be adopted, each with its reason.
    pub failed: Vec<(String, String)>,
}

/// The top-level directory that holds every origin's variants; a source file under it cannot be adopted, since its path would collide with a variant.
const RESERVED_PREFIX: &str = ".hosts/";

/// How many times a path refused as taken, yet not listed, is probed again before the file is reported as failed.
const STORE_ATTEMPTS: u32 = 6;

/// The pause before the first new probe; each later pause doubles.
const FIRST_RETRY_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

/// Whether a source path is the variant directory itself or lies under it, so adopting it would collide with a variant.
fn is_reserved(rel: &str) -> bool {
    rel == RESERVED_PREFIX.trim_end_matches('/') || rel.starts_with(RESERVED_PREFIX)
}

/// The path a file takes when its own path holds different bytes.
#[must_use]
pub fn variant_path(origin: &str, rel: &str) -> String {
    format!("{RESERVED_PREFIX}{origin}/{rel}")
}

/// Check an origin name is one path segment of letters, digits, `.`, `_` and `-`, so a variant path cannot leave `.hosts`.
///
/// # Errors
///
/// Returns an error naming the origin when it is empty, is `.` or `..`, or holds another character.
pub fn check_origin(origin: &str) -> Result<()> {
    let plain = !origin.is_empty()
        && origin != "."
        && origin != ".."
        && origin
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if plain {
        Ok(())
    } else {
        bail!("origin {origin:?} must be a single name of letters, digits, '.', '_' and '-'")
    }
}

/// Adopt one file: its own path when that is free or holds the same bytes, else its variant path.
///
/// With `write` false nothing is stored and the outcome is what a real run would report.
///
/// # Errors
///
/// Returns an error when the remote fails, when the variant path holds different bytes already, or when another adopter keeps taking the path first.
pub async fn adopt_file(
    remote: &dyn Remote,
    origin: &str,
    rel: &str,
    source: &Path,
    size: u64,
    write: bool,
) -> Result<Outcome> {
    // A path found absent can already be taken: a peer's file reaches the create-only write's check before this node's own listing shows it. The write then answers `Exists`, and probing again after a pause classifies what the peer stored.
    let mut pause = FIRST_RETRY_PAUSE;
    for attempt in 1..=STORE_ATTEMPTS {
        match remote.probe(rel, source, size).await? {
            Probe::Same => return Ok(Outcome::Identical),
            Probe::Different => {
                return adopt_variant(remote, origin, rel, source, size, write).await;
            }
            Probe::Absent => {
                if !write || remote.put_new(rel, source, size).await? == Put::Created {
                    return Ok(Outcome::Added);
                }
                if attempt < STORE_ATTEMPTS {
                    tokio::time::sleep(pause).await;
                    pause *= 2;
                }
            }
        }
    }
    bail!(
        "{rel} is refused as already taken but is still not listed after {STORE_ATTEMPTS} attempts"
    )
}

async fn adopt_variant(
    remote: &dyn Remote,
    origin: &str,
    rel: &str,
    source: &Path,
    size: u64,
    write: bool,
) -> Result<Outcome> {
    let variant = variant_path(origin, rel);
    match remote.probe(&variant, source, size).await? {
        Probe::Same => Ok(Outcome::Identical),
        Probe::Different => bail!("{variant} already holds different bytes"),
        Probe::Absent => {
            if write && remote.put_new(&variant, source, size).await? == Put::Exists {
                bail!("{variant} was taken while it was being stored");
            }
            Ok(Outcome::Variant)
        }
    }
}

/// Adopt every file the walk of `root` finds, at most `concurrency` at a time.
///
/// A file that fails is recorded in [`RunReport::failed`] and the rest carry on, so one unreadable file never stops an adoption; the caller decides whether failures are fatal.
///
/// # Errors
///
/// Returns an error when `origin` is not a plain name, `concurrency` is zero, the remote is not ready, or `root` cannot be walked.
pub async fn run_adoption(
    remote: Arc<dyn Remote>,
    origin: &str,
    root: &Path,
    presets: &[Preset],
    concurrency: usize,
    write: bool,
) -> Result<RunReport> {
    check_origin(origin)?;
    if concurrency == 0 {
        bail!("concurrency must be at least 1");
    }
    remote.ready().await?;
    let (files, mut report) = {
        let root = root.to_path_buf();
        let presets = presets.to_vec();
        tokio::task::spawn_blocking(move || -> Result<(Vec<(String, u64)>, RunReport)> {
            let mut files = Vec::new();
            let mut report = RunReport::default();
            walk_visit(&root, &presets, &mut |event| match event {
                WalkEvent::File { relative, .. } if is_reserved(&relative) => {
                    report.failed.push((
                        relative,
                        "inside the reserved variant directory".to_string(),
                    ));
                }
                WalkEvent::File { relative, size } => files.push((relative, size)),
                WalkEvent::Unreadable(reason) => report.failed.push((String::new(), reason)),
                WalkEvent::SkippedDir => report.skipped_dirs += 1,
                WalkEvent::SkippedFile => report.skipped_files += 1,
                WalkEvent::Symlink => report.symlinks += 1,
            })?;
            files.sort();
            Ok((files, report))
        })
        .await??
    };

    let origin: Arc<str> = Arc::from(origin);
    let mut running: JoinSet<(String, u64, Result<Outcome>)> = JoinSet::new();
    let finished =
        |report: &mut RunReport,
         joined: Result<(String, u64, Result<Outcome>), tokio::task::JoinError>| {
            match joined {
                Ok((_, size, Ok(Outcome::Added))) => {
                    report.added += 1;
                    report.bytes_stored += size;
                }
                Ok((_, _, Ok(Outcome::Identical))) => report.identical += 1,
                Ok((_, size, Ok(Outcome::Variant))) => {
                    report.variants += 1;
                    report.bytes_stored += size;
                }
                Ok((rel, _, Err(error))) => report.failed.push((rel, format!("{error:#}"))),
                Err(error) => report.failed.push((String::new(), error.to_string())),
            }
        };
    for (rel, size) in files {
        while running.len() >= concurrency {
            if let Some(joined) = running.join_next().await {
                finished(&mut report, joined);
            }
        }
        let remote = Arc::clone(&remote);
        let origin = Arc::clone(&origin);
        let source: PathBuf = root.join(&rel);
        running.spawn(async move {
            let outcome = adopt_file(remote.as_ref(), &origin, &rel, &source, size, write).await;
            (rel, size, outcome)
        });
    }
    while let Some(joined) = running.join_next().await {
        finished(&mut report, joined);
    }
    report.failed.sort();
    Ok(report)
}

#[cfg(test)]
#[path = "adopt_run_tests.rs"]
mod tests;
