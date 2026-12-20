//! `cascade mount-watch`: keep a `WebDAV` mount of a loopback Cascade endpoint in place.
//!
//! A consumer app can use a directory that is really a `WebDAV` mount of a
//! Cascade endpoint, for example one reached through an SSH tunnel. When the
//! `webdavfs_agent` that backs the mount exits, the path silently turns back
//! into an empty local directory and the consumer sees no data. This module
//! detects that state and mounts the endpoint again, or, in check mode, fails
//! so the state cannot pass unnoticed.
//!
//! The design rests on facts that were measured, not assumed:
//!
//! * It holds no privacy grant. macOS gates reading and writing files on a
//!   network volume (Network Volumes, Full Disk Access) by the process that
//!   opens the file, which is the consumer. Mounting, reading the mount table
//!   and a plain HTTP request need no grant, so the supervisor only does those
//!   and never opens a file through the mount.
//! * It never kills the agent. Terminating `webdavfs_agent` while its mount is
//!   being unmounted wedges the kernel mount, so this module never unmounts and
//!   never signals the agent; it only starts the single `mount_webdav` child it
//!   waits for, bounded by a timeout.
//! * It mounts a loopback endpoint as `localhost`. `webdavfs_agent` looks up a
//!   keychain internet password for the exact host string, and an unrelated
//!   item for the numeric `127.0.0.1` makes the mount block on a prompt nobody
//!   can answer.
//! * It never mounts over a non-empty directory, since that would hide data a
//!   consumer wrote while the mount was gone.

use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use reqwest::Url;

/// How long `mount_webdav` may run before the mount is reported as stalled.
const MOUNT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the endpoint may take to answer a liveness request.
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
/// How long reading the mount table may take.
const TABLE_TIMEOUT: Duration = Duration::from_secs(10);
/// How long inspecting an unmounted directory may take.
const INSPECT_TIMEOUT: Duration = Duration::from_secs(5);

/// A validated description of the mount to keep: a loopback endpoint and the
/// directory it is mounted at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchSpec {
    url: Url,
    dir: PathBuf,
}

impl WatchSpec {
    /// Validate the endpoint and directory.
    ///
    /// The endpoint must be an `http` loopback URL with an explicit port, a
    /// trailing slash and no credentials, query or fragment. A numeric loopback
    /// host is rewritten to `localhost` (see the module documentation). The
    /// directory must be absolute and free of `..` components.
    ///
    /// # Errors
    ///
    /// Returns an error naming the first rule the input breaks.
    pub fn new(url: &str, dir: &Path) -> Result<Self> {
        let mut parsed = Url::parse(url).with_context(|| format!("invalid mount URL `{url}`"))?;
        if parsed.scheme() != "http" {
            bail!("the mount URL must use http: it is a loopback endpoint");
        }
        if !parsed.username().is_empty() || parsed.password().is_some() {
            bail!("the mount URL must not carry credentials");
        }
        if parsed.query().is_some() || parsed.fragment().is_some() {
            bail!("the mount URL must not have a query or fragment");
        }
        let host = parsed.host_str().unwrap_or_default();
        let numeric_loopback = host
            .trim_matches(['[', ']'])
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
        if numeric_loopback {
            parsed
                .set_host(Some("localhost"))
                .context("could not rewrite the loopback address to localhost")?;
        } else if host != "localhost" {
            bail!("the mount URL must point at a loopback address, not `{host}`");
        }
        if parsed.port().is_none() {
            bail!("the mount URL must name an explicit port");
        }
        if !parsed.path().ends_with('/') {
            bail!("the mount URL must end with a slash");
        }
        if !dir.is_absolute() {
            bail!("the mount directory must be an absolute path");
        }
        if dir
            .components()
            .any(|part| matches!(part, Component::ParentDir))
        {
            bail!("the mount directory must not contain `..`");
        }
        Ok(Self {
            url: parsed,
            dir: dir.to_path_buf(),
        })
    }

    /// The endpoint to mount, with a numeric loopback host rewritten to `localhost`.
    #[must_use]
    pub const fn url(&self) -> &Url {
        &self.url
    }

    /// The directory the endpoint is mounted at.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// What an unmounted path holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirState {
    /// Nothing exists at the path.
    Missing,
    /// A file or a symbolic link exists at the path.
    NotADirectory,
    /// An empty directory.
    Empty,
    /// A directory that holds entries.
    NonEmpty,
}

/// What the host reported about the mount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observation {
    /// A filesystem is mounted at the directory. The directory is not read.
    Mounted,
    /// Nothing is mounted there.
    Unmounted {
        /// What the plain directory holds.
        dir: DirState,
        /// Whether the endpoint answered a liveness request.
        endpoint_reachable: bool,
    },
}

/// Why a mount was not attempted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The endpoint did not answer; mounting would stall or fail.
    EndpointUnreachable,
    /// The directory does not exist and is never created here.
    DirMissing,
    /// A file or symbolic link occupies the path.
    DirNotADirectory,
    /// The directory holds entries a mount would hide.
    DirNotEmpty,
    /// Check mode only: the path is an unmounted empty directory.
    NotMounted,
}

impl Refusal {
    /// Whether waiting could cure the refusal. An unreachable endpoint can come
    /// back; a path that holds the wrong thing needs a person.
    #[must_use]
    pub const fn is_transient(self) -> bool {
        matches!(self, Self::EndpointUnreachable | Self::NotMounted)
    }
}

/// The decision for one observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// The mount is in place.
    Healthy,
    /// The path is an empty directory and the endpoint answers: mount it.
    Mount,
    /// Do not mount, for the stated reason.
    Refuse(Refusal),
}

/// Decide what to do for an observation. Pure, so every state is testable.
#[must_use]
pub const fn decide(observation: Observation) -> Decision {
    match observation {
        Observation::Mounted => Decision::Healthy,
        Observation::Unmounted {
            dir,
            endpoint_reachable,
        } => match dir {
            DirState::Missing => Decision::Refuse(Refusal::DirMissing),
            DirState::NotADirectory => Decision::Refuse(Refusal::DirNotADirectory),
            DirState::NonEmpty => Decision::Refuse(Refusal::DirNotEmpty),
            DirState::Empty if endpoint_reachable => Decision::Mount,
            DirState::Empty => Decision::Refuse(Refusal::EndpointUnreachable),
        },
    }
}

/// Decide what to do for an observation in a given mode.
///
/// Check mode never mounts and reports an unmounted empty directory as not
/// mounted whether or not the endpoint answers, so the failure names the real
/// problem (the mount is missing) and not a side issue.
#[must_use]
pub const fn decide_for(mode: Mode, observation: Observation) -> Decision {
    match (mode, decide(observation)) {
        (Mode::Check, Decision::Mount | Decision::Refuse(Refusal::EndpointUnreachable)) => {
            Decision::Refuse(Refusal::NotMounted)
        }
        (_, decision) => decision,
    }
}

/// A refusal carried as an error, so callers can tell it from an I/O failure.
#[derive(Debug)]
pub struct Refused {
    reason: Refusal,
    message: String,
}

impl Refused {
    /// The reason behind the refusal.
    #[must_use]
    pub const fn reason(&self) -> Refusal {
        self.reason
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refused {}

fn refused(reason: Refusal, spec: &WatchSpec) -> anyhow::Error {
    let dir = spec.dir().display();
    let message = match reason {
        Refusal::EndpointUnreachable => format!(
            "{dir} is not mounted and {} did not answer, so it was not mounted",
            spec.url()
        ),
        Refusal::DirMissing => {
            format!("{dir} is not mounted and does not exist; it is not created")
        }
        Refusal::DirNotADirectory => {
            format!("{dir} is not mounted and is a file or symbolic link, not a directory")
        }
        Refusal::DirNotEmpty => format!(
            "{dir} is not mounted and holds files; mounting would hide them, so it was not mounted"
        ),
        Refusal::NotMounted => format!(
            "{dir} is an unmounted empty directory, not the adopted project mount of {}",
            spec.url()
        ),
    };
    anyhow::Error::new(Refused { reason, message })
}

/// Whether to repair a missing mount or only report it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fail when the mount is missing.
    Check,
    /// Mount the endpoint again when it is missing.
    Repair,
}

/// The result of one successful pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The mount was already in place.
    Healthy,
    /// The mount was missing and has been mounted again.
    Remounted,
}

/// The side effects the supervisor needs, so the logic runs against a fake.
#[async_trait]
pub trait MountHost: Send + Sync {
    /// Report whether the directory is a mount point and, when it is not, what
    /// it holds and whether the endpoint answers.
    async fn observe(&self, spec: &WatchSpec) -> Result<Observation>;

    /// Mount the endpoint at the directory, bounded by a timeout.
    async fn mount(&self, spec: &WatchSpec) -> Result<()>;
}

/// One pass: observe, decide and, in repair mode, mount again.
///
/// # Errors
///
/// Returns a [`Refused`] error when the mount is missing and must not or cannot
/// be mounted, and any I/O error from the host. The mount is verified after
/// mounting, so a mount that reports success but is absent is an error.
pub async fn run_once<H: MountHost + ?Sized>(
    host: &H,
    spec: &WatchSpec,
    mode: Mode,
) -> Result<Outcome> {
    match decide_for(mode, host.observe(spec).await?) {
        Decision::Healthy => Ok(Outcome::Healthy),
        Decision::Refuse(reason) => Err(refused(reason, spec)),
        Decision::Mount => {
            host.mount(spec).await?;
            match host.observe(spec).await? {
                Observation::Mounted => Ok(Outcome::Remounted),
                Observation::Unmounted { .. } => bail!(
                    "mount_webdav succeeded but {} is still not a mount point",
                    spec.dir().display()
                ),
            }
        }
    }
}

/// Keep the mount in place until `max_rounds` passes have run (forever when
/// `None`).
///
/// A transient problem (the endpoint is down, a mount attempt failed or
/// stalled) is logged at error level and retried on the next round. A problem
/// waiting cannot cure (the path holds files, is not a directory or is missing)
/// ends the loop with an error, so a service manager reports the failure
/// instead of retrying silently.
///
/// # Errors
///
/// Returns the first permanent refusal.
pub async fn watch<H: MountHost + ?Sized>(
    host: &H,
    spec: &WatchSpec,
    interval: Duration,
    max_rounds: Option<u64>,
) -> Result<()> {
    let mut rounds = 0_u64;
    loop {
        match run_once(host, spec, Mode::Repair).await {
            Ok(Outcome::Healthy) => {}
            Ok(Outcome::Remounted) => {
                tracing::warn!(dir = %spec.dir().display(), "the mount was missing and has been mounted again");
            }
            Err(error) => {
                let permanent = error
                    .downcast_ref::<Refused>()
                    .is_some_and(|refusal| !refusal.reason().is_transient());
                if permanent {
                    return Err(error);
                }
                tracing::error!(dir = %spec.dir().display(), error = %format!("{error:#}"), "the mount is missing and could not be restored; retrying");
            }
        }
        rounds += 1;
        if max_rounds == Some(rounds) {
            return Ok(());
        }
        tokio::time::sleep(interval).await;
    }
}

/// Whether `table`, the output of `mount`, lists a filesystem mounted at `dir`.
///
/// Lines look like `source on /mount/point (fstype, option, ...)`. The mount
/// point is what lies between the first ` on ` and the last ` (`, so a path with
/// spaces or parentheses still matches.
#[must_use]
pub fn mounted_at(table: &str, dir: &Path) -> bool {
    table.lines().any(|line| {
        let Some((_, rest)) = line.split_once(" on ") else {
            return false;
        };
        let Some((target, _)) = rest.rsplit_once(" (") else {
            return false;
        };
        Path::new(target) == dir
    })
}

/// The real host: reads the mount table, answers an HTTP request and runs
/// `mount_webdav`. Supported on macOS only.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemHost;

/// The directory path to compare with the mount table: the parent is resolved
/// through symbolic links and the final component is kept as given, so a
/// mount point is never itself looked up.
fn comparable(dir: &Path) -> PathBuf {
    match (dir.parent(), dir.file_name()) {
        (Some(parent), Some(name)) => parent
            .canonicalize()
            .map_or_else(|_| dir.to_path_buf(), |resolved| resolved.join(name)),
        _ => dir.to_path_buf(),
    }
}

async fn run_bounded(
    program: &str,
    args: &[&str],
    limit: Duration,
) -> Result<std::process::Output> {
    let mut command = tokio::process::Command::new(program);
    command.args(args).stdin(Stdio::null()).kill_on_drop(true);
    tokio::time::timeout(limit, command.output())
        .await
        .with_context(|| format!("`{program}` did not finish within {limit:?}"))?
        .with_context(|| format!("could not run `{program}`"))
}

async fn inspect_dir(dir: &Path) -> Result<DirState> {
    let path = dir.to_path_buf();
    let work = tokio::task::spawn_blocking(move || -> std::io::Result<DirState> {
        let metadata = match std::fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(DirState::Missing);
            }
            Err(error) => return Err(error),
        };
        if !metadata.is_dir() {
            return Ok(DirState::NotADirectory);
        }
        Ok(if std::fs::read_dir(&path)?.next().is_some() {
            DirState::NonEmpty
        } else {
            DirState::Empty
        })
    });
    tokio::time::timeout(INSPECT_TIMEOUT, work)
        .await
        .with_context(|| {
            format!(
                "inspecting {} did not finish within {INSPECT_TIMEOUT:?}",
                dir.display()
            )
        })?
        .context("the directory inspection task failed")?
        .with_context(|| format!("could not inspect {}", dir.display()))
}

async fn endpoint_answers(url: &Url) -> bool {
    let Ok(client) = reqwest::Client::builder().timeout(PROBE_TIMEOUT).build() else {
        return false;
    };
    let Ok(method) = reqwest::Method::from_bytes(b"PROPFIND") else {
        return false;
    };
    client
        .request(method, url.clone())
        .header("Depth", "0")
        .send()
        .await
        .is_ok_and(|response| response.status().is_success())
}

#[async_trait]
impl MountHost for SystemHost {
    async fn observe(&self, spec: &WatchSpec) -> Result<Observation> {
        if !cfg!(target_os = "macos") {
            bail!("mount-watch supports macOS only: it drives mount_webdav");
        }
        let table = run_bounded("/sbin/mount", &[], TABLE_TIMEOUT).await?;
        let table = String::from_utf8_lossy(&table.stdout);
        if mounted_at(&table, &comparable(spec.dir())) {
            return Ok(Observation::Mounted);
        }
        Ok(Observation::Unmounted {
            dir: inspect_dir(spec.dir()).await?,
            endpoint_reachable: endpoint_answers(spec.url()).await,
        })
    }

    async fn mount(&self, spec: &WatchSpec) -> Result<()> {
        if !cfg!(target_os = "macos") {
            bail!("mount-watch supports macOS only: it drives mount_webdav");
        }
        let dir = spec.dir().to_string_lossy();
        let output = run_bounded(
            "/sbin/mount_webdav",
            &["-S", "-o", "nobrowse", spec.url().as_str(), &dir],
            MOUNT_TIMEOUT,
        )
        .await
        .with_context(|| {
            format!(
                "mounting {} at {} failed; if mount_webdav stalled, a keychain prompt for this host is the usual cause, so use localhost",
                spec.url(),
                spec.dir().display()
            )
        })?;
        if !output.status.success() {
            bail!(
                "mount_webdav failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(())
    }
}

/// Run the command: supervise forever, or check once.
///
/// # Errors
///
/// Returns an error when the arguments are invalid, in check mode when the mount
/// is missing, and in supervise mode on a refusal waiting cannot cure.
pub async fn run(url: &str, dir: &Path, interval_secs: u64, check: bool) -> Result<()> {
    let spec = WatchSpec::new(url, dir)?;
    if check {
        run_once(&SystemHost, &spec, Mode::Check).await?;
        println!("ok: {} is mounted", spec.dir().display());
        return Ok(());
    }
    watch(
        &SystemHost,
        &spec,
        Duration::from_secs(interval_secs.max(1)),
        None,
    )
    .await
}

#[cfg(test)]
#[path = "mount_watch_tests.rs"]
mod tests;
