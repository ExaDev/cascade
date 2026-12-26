//! The adoption itself: copy a directory's files into a shared tree without ever overwriting what is already there.
//!
//! Every file is offered to the shared tree at its own relative path with a create-only write. When the path is taken by the same bytes nothing is written; when it is taken by different bytes the file goes to `.hosts/<origin>/<relative path>` instead, and when an earlier content of the same file is there, beside it under a name that carries the content's digest. So every host's bytes stay readable and no adoption can replace anything. Running the same adoption again changes nothing.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use cascade_backend_local::manifest::{WalkEvent, walk_visit};
use cascade_backend_local::preset::Preset;
use cascade_engine::digest::{ContentDigest, DigestHasher, DigestKind};
use herald::Cancellation;
use tokio::io::AsyncReadExt;
use tokio::task::JoinSet;
use tokio::time::MissedTickBehavior;

use super::progress::{Progress, ProgressInterval, ProgressTracker};

/// How many bytes of a local file are read at a time to compute its digest.
const DIGEST_CHUNK: usize = 1 << 20;

/// The digest of a local file in form `kind`, read once in chunks.
pub(super) async fn digest_file(path: &Path, kind: DigestKind) -> Result<ContentDigest> {
    let mut file = tokio::fs::File::open(path)
        .await
        .with_context(|| format!("cannot open {}", path.display()))?;
    let mut hasher = DigestHasher::new(kind);
    let mut chunk = vec![0_u8; DIGEST_CHUNK];
    loop {
        let read = file.read(&mut chunk).await?;
        let Some(data) = chunk.get(..read).filter(|data| !data.is_empty()) else {
            return Ok(hasher.finish());
        };
        hasher.update(data);
    }
}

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

/// A failure to reach the shared tree at all, as opposed to the tree refusing one file: the request is worth repeating once the server is back.
#[derive(Debug)]
pub struct Unreachable(pub String);

impl fmt::Display for Unreachable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the shared tree is unreachable: {}", self.0)
    }
}

impl std::error::Error for Unreachable {}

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
    /// The run was stopped before every file was offered, so the totals cover only the files it reached.
    pub cancelled: bool,
    /// Why the run stopped early because the shared tree stayed unreachable. The files it could not store are not in [`Self::failed`].
    pub unreachable: Option<String>,
}

/// Where an adoption sends its progress reports, and how often.
pub struct ProgressReports<'a> {
    /// When a report is due.
    pub interval: ProgressInterval,
    /// Called with each report.
    pub send: Box<dyn FnMut(&Progress) + Send + 'a>,
}

impl fmt::Debug for ProgressReports<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProgressReports")
            .field("interval", &self.interval)
            .finish_non_exhaustive()
    }
}

/// The top-level directory that holds every origin's variants; a source file under it cannot be adopted, since its path would collide with a variant.
const RESERVED_PREFIX: &str = ".hosts/";

/// How many digits of a content's digest name a later variant.
const VARIANT_TAG: usize = 16;

/// How many times a path refused as taken, yet not listed, is probed again before the file is reported as failed.
const STORE_ATTEMPTS: u32 = 6;

/// The pause before the first new probe; each later pause doubles.
const FIRST_RETRY_PAUSE: Duration = Duration::from_millis(100);

/// How long a file waits for a shared tree that cannot be reached before the run stops. A run takes hours and starts over by comparing every file, so it waits out what ends by itself: a restart of the server, a sleeping machine, a tunnel that is opened again. It can be cancelled while it waits.
const UNREACHABLE_PATIENCE: Duration = Duration::from_hours(1);

/// The longest pause between two offers of a file to an unreachable tree, which is how late a run may be to notice that the tree is back.
const LONGEST_UNREACHABLE_PAUSE: Duration = Duration::from_mins(1);

/// The pauses before a file is offered again after the shared tree could not be reached: each twice the one before, up to [`LONGEST_UNREACHABLE_PAUSE`], until together they reach [`UNREACHABLE_PATIENCE`].
fn unreachable_pauses() -> impl Iterator<Item = Duration> {
    std::iter::successors(Some(Duration::from_secs(1)), |pause| {
        Some((*pause * 2).min(LONGEST_UNREACHABLE_PAUSE))
    })
    .scan(Duration::ZERO, |waited, pause| {
        (*waited < UNREACHABLE_PATIENCE).then(|| {
            *waited += pause;
            pause
        })
    })
}

/// How many times one file may go unanswered while the tree answers otherwise, before it is the file that fails.
const UNANSWERED_ATTEMPTS: u32 = 3;

/// [`adopt_file`], repeated after each of [`unreachable_pauses`] while the shared tree cannot be reached. A file that keeps going unanswered while the tree answers [`Remote::ready`] fails on its own after [`UNANSWERED_ATTEMPTS`], so it cannot stop the run. A repeat is safe: every write is create-only, so a file stored by an attempt whose answer was lost is found [`Outcome::Identical`].
async fn adopt_when_reachable(
    remote: &dyn Remote,
    origin: &str,
    rel: &str,
    source: &Path,
    size: u64,
    write: bool,
    cancel: &Cancellation,
) -> Result<Outcome> {
    let mut pauses = unreachable_pauses();
    let mut unanswered = 0;
    loop {
        let error = match adopt_file(remote, origin, rel, source, size, write).await {
            Ok(outcome) => return Ok(outcome),
            Err(error) => error,
        };
        if !error.is::<Unreachable>() || cancel.is_cancelled() {
            return Err(error);
        }
        let Some(pause) = pauses.next() else {
            return Err(error);
        };
        tokio::time::sleep(pause).await;
        if remote.ready().await.is_ok() {
            unanswered += 1;
            if unanswered >= UNANSWERED_ATTEMPTS {
                bail!(
                    "not stored after {UNANSWERED_ATTEMPTS} attempts, though the server answers other requests: {error:#}"
                );
            }
        }
    }
}

/// Whether a source path is the variant directory itself or lies under it, so adopting it would collide with a variant.
fn is_reserved(rel: &str) -> bool {
    rel == RESERVED_PREFIX.trim_end_matches('/') || rel.starts_with(RESERVED_PREFIX)
}

/// The path a file takes when its own path holds different bytes.
#[must_use]
pub fn variant_path(origin: &str, rel: &str) -> String {
    format!("{RESERVED_PREFIX}{origin}/{rel}")
}

/// The variant path of a content that differs from what the origin's [`variant_path`] already holds: the same path with the start of the content's digest before the last extension. It is named after the content, so every run stores a given content in one place and no content replaces another.
fn later_variant_path(origin: &str, rel: &str, content: &ContentDigest) -> String {
    let variant = variant_path(origin, rel);
    let digest = content.to_string();
    // The digits follow the name of the digest's form.
    let hex: String = digest
        .rsplit(['=', ':'])
        .next()
        .unwrap_or(&digest)
        .chars()
        .take(VARIANT_TAG)
        .collect();
    // A dot that starts a name starts no extension.
    let name = variant.rfind('/').map_or(0, |slash| slash + 1);
    let split = variant
        .char_indices()
        .rev()
        .find(|&(at, c)| c == '.' && at > name)
        .map_or(variant.len(), |(at, _)| at);
    let (stem, extension) = variant.split_at(split);
    format!("{stem}.adopt-{hex}{extension}")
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
/// Returns an error when the remote fails, when the file cannot be read, when the variant path named after its content holds different bytes, or when another adopter keeps taking a path first.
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
    let first = variant_path(origin, rel);
    if let Some(outcome) = store_variant(remote, &first, source, size, write).await? {
        return Ok(outcome);
    }
    // An earlier content of this file holds the origin's first variant path.
    let content = digest_file(source, DigestKind::Sha256).await?;
    let later = later_variant_path(origin, rel, &content);
    match store_variant(remote, &later, source, size, write).await? {
        Some(outcome) => Ok(outcome),
        None => bail!("{later} already holds different bytes"),
    }
}

/// Store a file at the variant path `variant`, or `None` when that path holds other bytes.
async fn store_variant(
    remote: &dyn Remote,
    variant: &str,
    source: &Path,
    size: u64,
    write: bool,
) -> Result<Option<Outcome>> {
    match remote.probe(variant, source, size).await? {
        Probe::Same => Ok(Some(Outcome::Identical)),
        Probe::Different => Ok(None),
        Probe::Absent => {
            if write && remote.put_new(variant, source, size).await? == Put::Exists {
                bail!("{variant} was taken while it was being stored");
            }
            Ok(Some(Outcome::Variant))
        }
    }
}

/// Adopt every file the walk of `root` finds, at most `concurrency` at a time, sending a progress report to `progress` whenever its interval says one is due.
///
/// A file that fails is recorded in [`RunReport::failed`] and the rest carry on, so one unreadable file never stops an adoption; the caller decides whether failures are fatal. A shared tree that cannot be reached is different: each file in flight waits and is offered again, and if the tree stays away no further file is started and [`RunReport::unreachable`] says why.
///
/// `cancel` is read before each file is offered: once it fires no further file is started, the ones in flight finish, and the report says it was [cancelled](RunReport::cancelled).
///
/// # Errors
///
/// Returns an error when `origin` is not a plain name, `concurrency` is zero, the progress period is zero, the remote is not ready, or `root` cannot be walked.
pub async fn run_adoption(
    remote: Arc<dyn Remote>,
    origin: &str,
    root: &Path,
    presets: &[Preset],
    concurrency: usize,
    write: bool,
    mut progress: ProgressReports<'_>,
    cancel: &Cancellation,
) -> Result<RunReport> {
    check_origin(origin)?;
    if concurrency == 0 {
        bail!("concurrency must be at least 1");
    }
    if progress.interval.period.is_zero() {
        bail!("the progress period must be longer than zero");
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
    let mut tracker = ProgressTracker::new(
        progress.interval,
        files.len() as u64,
        files.iter().map(|(_, size)| size).sum(),
        Instant::now(),
    );
    let mut ticker = tokio::time::interval_at(
        tokio::time::Instant::now() + progress.interval.period,
        progress.interval.period,
    );
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut pending = files.into_iter();
    let mut running: JoinSet<(String, u64, Result<Outcome>)> = JoinSet::new();
    loop {
        while running.len() < concurrency {
            if cancel.is_cancelled() {
                report.cancelled = true;
                break;
            }
            if report.unreachable.is_some() {
                break;
            }
            let Some((rel, size)) = pending.next() else {
                break;
            };
            let remote = Arc::clone(&remote);
            let origin = Arc::clone(&origin);
            let source: PathBuf = root.join(&rel);
            let cancel = cancel.clone();
            running.spawn(async move {
                let outcome = adopt_when_reachable(
                    remote.as_ref(),
                    &origin,
                    &rel,
                    &source,
                    size,
                    write,
                    &cancel,
                )
                .await;
                (rel, size, outcome)
            });
        }
        let due = tokio::select! {
            joined = running.join_next() => {
                // Nothing running once the queue is filled means nothing is left.
                let Some(joined) = joined else {
                    break;
                };
                let (outcome, size) = count(&mut report, joined);
                tracker.finished(outcome, size, Instant::now())
            }
            _ = ticker.tick() => tracker.tick(Instant::now()),
        };
        if let Some(due) = due {
            (progress.send)(&due);
        }
    }
    report.failed.sort();
    Ok(report)
}

/// Add one finished file to `report`, returning its outcome (`None` when it failed) and size. A task that panicked has no size to report, so it counts as a failed file of 0 bytes.
fn count(
    report: &mut RunReport,
    joined: Result<(String, u64, Result<Outcome>), tokio::task::JoinError>,
) -> (Option<Outcome>, u64) {
    match joined {
        Ok((_, size, Ok(outcome))) => {
            match outcome {
                Outcome::Added => report.added += 1,
                Outcome::Identical => report.identical += 1,
                Outcome::Variant => report.variants += 1,
            }
            if outcome != Outcome::Identical {
                report.bytes_stored += size;
            }
            (Some(outcome), size)
        }
        Ok((rel, size, Err(error))) => {
            if error.is::<Unreachable>() {
                report.unreachable = Some(format!("{rel}: {error:#}"));
            } else {
                report.failed.push((rel, format!("{error:#}")));
            }
            (None, size)
        }
        Err(error) => {
            report.failed.push((String::new(), error.to_string()));
            (None, 0)
        }
    }
}

#[cfg(test)]
#[path = "run_tests.rs"]
pub mod tests;
