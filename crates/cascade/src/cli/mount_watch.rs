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
//! * It never signals the agent. Terminating `webdavfs_agent` while its mount
//!   is being unmounted wedges the kernel mount, so this module never unmounts
//!   and never signals the agent. The only process it ever kills is the single
//!   `mount_webdav` child it started, when that child outlives its time limit.
//! * It mounts a loopback endpoint as `localhost`. `webdavfs_agent` looks up a
//!   keychain internet password for the exact host string, and an unrelated
//!   item for the numeric `127.0.0.1` makes the mount block on a prompt nobody
//!   can answer.
//! * It never mounts over a non-empty directory, since that would hide data a
//!   consumer wrote while the mount was gone, and it never mounts where
//!   something else is already mounted.
//!
//! Every call that touches the filesystem or a child process is bounded by a
//! time limit. Filesystem calls run on detached threads, so a wedged volume
//! costs one parked thread and can never keep the process from exiting.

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
/// How long a filesystem inspection may take.
const INSPECT_TIMEOUT: Duration = Duration::from_secs(5);

/// A validated description of the mount to keep: a loopback endpoint and the
/// directory it is mounted at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchSpec {
    url: Url,
    dir: PathBuf,
}

/// Directories, relative to the home directory, that coding-agent harnesses and their servers walk looking for sessions.
///
/// A network mount inside one is opened by every walk of it, and a walk that waits on the mount ties up a worker of the server doing it.
const HARNESS_SESSION_ROOTS: &[&str] = &[
    ".claude/projects",
    ".claude/sessions",
    ".codex/sessions",
    ".codex/archived_sessions",
    ".pi/agent/sessions",
    ".gemini/tmp",
];

/// The harness session directory `dir` is, or is inside, when it is one under `home`.
fn harness_session_root(dir: &Path, home: &Path) -> Option<&'static str> {
    HARNESS_SESSION_ROOTS
        .iter()
        .copied()
        .find(|root| dir.starts_with(home.join(root)))
}

impl WatchSpec {
    /// Validate the endpoint and directory.
    ///
    /// The endpoint must be an `http` URL on `localhost` or `127.0.0.1`, with a
    /// trailing slash and no credentials, query or fragment; `127.0.0.1` is
    /// rewritten to `localhost` (see the module documentation). The directory
    /// must be an absolute UTF-8 path without `..` components, and it is
    /// normalised so a trailing slash or `.` component does not make the same
    /// directory look like another one.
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
        match parsed.host_str().unwrap_or_default() {
            "localhost" => {}
            "127.0.0.1" => parsed
                .set_host(Some("localhost"))
                .context("could not rewrite 127.0.0.1 to localhost")?,
            other => bail!("the mount URL must use localhost or 127.0.0.1, not `{other}`"),
        }
        if !parsed.path().ends_with('/') {
            bail!("the mount URL must end with a slash");
        }
        if dir.to_str().is_none() {
            bail!("the mount directory must be valid UTF-8");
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
        if let Some(home) = dirs::home_dir()
            && let Some(root) = harness_session_root(dir, &home)
        {
            bail!(
                "the mount directory is inside `~/{root}`, which coding agents and their servers scan: a scan opening the mount can block every worker thread of a server that does it, so mount somewhere no tool scans (for example `~/.cascade/mounts/<name>`)"
            );
        }
        Ok(Self {
            url: parsed,
            dir: dir.components().collect(),
        })
    }

    /// The endpoint to mount, with `127.0.0.1` rewritten to `localhost`.
    #[must_use]
    pub const fn url(&self) -> &Url {
        &self.url
    }

    /// The normalised directory the endpoint is mounted at.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// Fail on a platform the supervisor cannot drive.
///
/// # Errors
///
/// Returns an error anywhere but macOS, where mounting goes through the system
/// `mount_webdav`.
pub fn ensure_supported() -> Result<()> {
    if cfg!(target_os = "macos") {
        Ok(())
    } else {
        bail!("mount-watch supports macOS only: it drives mount_webdav")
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
    /// The expected endpoint is mounted at the directory. The directory is not
    /// read.
    Mounted,
    /// Something other than the expected endpoint is mounted there. The
    /// directory is not read.
    OtherMount,
    /// Nothing is mounted there.
    Unmounted {
        /// What the plain directory holds.
        dir: DirState,
        /// Whether the endpoint answered a liveness request.
        endpoint_reachable: bool,
    },
}

/// Why a mount was not attempted, or could not be confirmed.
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
    /// A different filesystem or endpoint is already mounted there; this module
    /// never unmounts, so a person must.
    MountedElsewhere,
    /// `mount_webdav` succeeded but the path is still not the expected mount
    /// point, so another attempt could only stack mounts.
    MountNotVisible,
    /// Check mode only: the path is an unmounted empty directory.
    NotMounted,
}

impl Refusal {
    /// Whether waiting could cure the refusal. An unreachable endpoint can come
    /// back and a missing mount is what the supervisor repairs; a path that
    /// holds the wrong thing needs a person.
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
        Observation::OtherMount => Decision::Refuse(Refusal::MountedElsewhere),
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

/// Whether to repair a missing mount or only report it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Fail when the mount is missing.
    Check,
    /// Mount the endpoint again when it is missing.
    Repair,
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
    let url = spec.url();
    let message = match reason {
        Refusal::EndpointUnreachable => {
            format!("{dir} is not mounted and {url} did not answer, so it cannot be mounted")
        }
        Refusal::DirMissing => {
            format!("{dir} is not mounted and does not exist; it is not created")
        }
        Refusal::DirNotADirectory => {
            format!("{dir} is not mounted and is a file or symbolic link, not a directory")
        }
        Refusal::DirNotEmpty => format!(
            "{dir} is not mounted and holds files; mounting would hide them, so move them out first"
        ),
        Refusal::MountedElsewhere => format!(
            "{dir} has something other than {url} mounted on it; unmount it first, this command never unmounts"
        ),
        Refusal::MountNotVisible => format!(
            "mount_webdav succeeded but {dir} is still not a mount of {url}; not trying again, to avoid stacking mounts"
        ),
        Refusal::NotMounted => {
            format!("{dir} is an unmounted empty directory, not the mount of {url}")
        }
    };
    anyhow::Error::new(Refused { reason, message })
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
    /// Report what is mounted at the directory and, when nothing is, what the
    /// plain directory holds and whether the endpoint answers.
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
/// mounting, and a mount that reports success but is not visible is a
/// permanent [`Refusal::MountNotVisible`], so a mismatch can never stack
/// mounts.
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
                Observation::OtherMount | Observation::Unmounted { .. } => {
                    Err(refused(Refusal::MountNotVisible, spec))
                }
            }
        }
    }
}

/// Keep the mount in place until `max_rounds` passes have run (forever when
/// `None`; zero rounds returns at once).
///
/// A transient problem (the endpoint is down, a mount attempt failed or
/// stalled) is logged at error level and retried on the next round. A problem
/// waiting cannot cure (the path holds files, is not a directory, is missing or
/// has another mount on it) ends the loop with an error, so a service manager
/// reports the failure instead of retrying silently.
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
    while max_rounds != Some(rounds) {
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
        if max_rounds != Some(rounds) {
            tokio::time::sleep(interval).await;
        }
    }
    Ok(())
}

/// What the mount table says about a directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableEntry {
    /// Nothing is mounted at the directory.
    Absent,
    /// A `webdav` filesystem of the expected endpoint is mounted there.
    Expected,
    /// Some other filesystem, or another endpoint, is mounted there.
    Other,
}

/// A path reduced to a form that compares equal across spellings that name
/// the same directory on a case-insensitive volume: no trailing slash, no `.`
/// or doubled separators, lower case.
fn folded(path: &Path) -> String {
    path.components()
        .collect::<PathBuf>()
        .to_string_lossy()
        .to_lowercase()
}

/// Read `table`, the output of `mount`, for the directory.
///
/// Lines look like `source on /mount/point (fstype, option, ...)`. The mount
/// point is what lies between the first ` on ` and the last ` (`, so a path
/// with spaces or parentheses still matches. Paths compare case-insensitively
/// (the default volume format is case-insensitive); Unicode normalisation
/// forms are not folded. The filesystem is `Expected` only when its type is
/// `webdav` and its source is the endpoint URL.
#[must_use]
pub fn table_entry(table: &str, dir: &Path, url: &Url) -> TableEntry {
    let wanted = folded(dir);
    let mut entry = TableEntry::Absent;
    for line in table.lines() {
        let Some((source, rest)) = line.split_once(" on ") else {
            continue;
        };
        let Some((target, options)) = rest.rsplit_once(" (") else {
            continue;
        };
        if folded(Path::new(target)) != wanted {
            continue;
        }
        let webdav = options
            .split(',')
            .next()
            .is_some_and(|kind| kind.trim() == "webdav");
        if webdav && source == url.as_str() {
            return TableEntry::Expected;
        }
        entry = TableEntry::Other;
    }
    entry
}

/// A time limit that ran out.
#[derive(Debug)]
struct TimedOut {
    what: String,
    limit: Duration,
}

impl std::fmt::Display for TimedOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} did not finish within {:?}", self.what, self.limit)
    }
}

impl std::error::Error for TimedOut {}

/// Run blocking work on a detached thread and wait for it for at most `limit`.
///
/// A detached thread, not a runtime blocking task: when the work wedges on a
/// hung volume the thread stays parked, and the runtime can still shut down
/// and the process exit.
async fn bounded_blocking<T: Send + 'static>(
    what: &str,
    limit: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("mount-watch-io".to_owned())
        .spawn(move || {
            // The receiver is gone only after the time limit, when nobody wants the result.
            sender.send(work()).ok();
        })
        .context("could not start a worker thread")?;
    match tokio::time::timeout(limit, receiver).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(_)) => bail!("{what} ended without a result"),
        Err(_) => Err(anyhow::Error::new(TimedOut {
            what: what.to_owned(),
            limit,
        })),
    }
}

/// The directory path to compare with the mount table: the parent is resolved
/// through symbolic links and the final component is kept as given, so a
/// mount point is never itself looked up.
async fn comparable(dir: &Path) -> Result<PathBuf> {
    let (Some(parent), Some(name)) = (dir.parent(), dir.file_name()) else {
        return Ok(dir.to_path_buf());
    };
    let parent = parent.to_path_buf();
    let resolved = bounded_blocking(
        "resolving the parent directory",
        INSPECT_TIMEOUT,
        move || parent.canonicalize(),
    )
    .await?;
    Ok(resolved.map_or_else(|_| dir.to_path_buf(), |resolved| resolved.join(name)))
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
        .map_err(|_| {
            anyhow::Error::new(TimedOut {
                what: format!("`{program}`"),
                limit,
            })
        })?
        .with_context(|| format!("could not run `{program}`"))
}

/// What a plain directory holds, read on a detached thread under a time limit.
async fn inspect_dir(dir: &Path) -> Result<DirState> {
    let path = dir.to_path_buf();
    let inspected = bounded_blocking(
        &format!("inspecting {}", dir.display()),
        INSPECT_TIMEOUT,
        move || -> std::io::Result<DirState> {
            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(DirState::Missing);
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => {
                    return Ok(DirState::NotADirectory);
                }
                Err(error) => return Err(error),
            };
            if !metadata.is_dir() {
                return Ok(DirState::NotADirectory);
            }
            match std::fs::read_dir(&path)?.next() {
                None => Ok(DirState::Empty),
                Some(Ok(_)) => Ok(DirState::NonEmpty),
                Some(Err(error)) => Err(error),
            }
        },
    )
    .await?;
    inspected.with_context(|| format!("could not inspect {}", dir.display()))
}

/// Whether the endpoint answers an HTTP request at all.
///
/// Any response below 500 counts, since the point is that something is
/// serving; a 401 or 405 is an answer. The request never leaves the machine:
/// proxies are bypassed and redirects are not followed.
async fn endpoint_answers(url: &Url) -> bool {
    let Ok(client) = reqwest::Client::builder()
        .timeout(PROBE_TIMEOUT)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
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
        .is_ok_and(|response| !response.status().is_server_error())
}

/// The real host: reads the mount table, answers an HTTP request and runs
/// `mount_webdav`. Supported on macOS only.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemHost;

#[async_trait]
impl MountHost for SystemHost {
    async fn observe(&self, spec: &WatchSpec) -> Result<Observation> {
        ensure_supported()?;
        let table = run_bounded("/sbin/mount", &[], TABLE_TIMEOUT).await?;
        let table = String::from_utf8_lossy(&table.stdout);
        match table_entry(&table, &comparable(spec.dir()).await?, spec.url()) {
            TableEntry::Expected => return Ok(Observation::Mounted),
            TableEntry::Other => return Ok(Observation::OtherMount),
            TableEntry::Absent => {}
        }
        // The endpoint is probed first and the directory inspected last, so the
        // window between seeing it empty and mounting over it is as short as
        // it can be. It cannot be closed: a consumer writing into the plain
        // directory in that window has its files hidden by the mount.
        let endpoint_reachable = endpoint_answers(spec.url()).await;
        Ok(Observation::Unmounted {
            dir: inspect_dir(spec.dir()).await?,
            endpoint_reachable,
        })
    }

    async fn mount(&self, spec: &WatchSpec) -> Result<()> {
        ensure_supported()?;
        let dir = spec.dir().to_string_lossy();
        let output = run_bounded(
            "/sbin/mount_webdav",
            &["-S", "-o", "nobrowse", spec.url().as_str(), &dir],
            MOUNT_TIMEOUT,
        )
        .await
        .map_err(|error| {
            if error.downcast_ref::<TimedOut>().is_some() {
                error.context(
                    "mount_webdav stalled; a keychain prompt for this host is the usual cause, so use localhost",
                )
            } else {
                error
            }
        })
        .with_context(|| format!("mounting {} at {} failed", spec.url(), spec.dir().display()))?;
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
/// Returns an error on an unsupported platform, when the arguments are
/// invalid, in check mode when the mount is missing, and in supervise mode on a
/// refusal waiting cannot cure.
pub async fn run(url: &str, dir: &Path, interval_secs: u64, check: bool) -> Result<()> {
    ensure_supported()?;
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
