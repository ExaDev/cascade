//! A bounded, debounced source of changes to a directory tree.
//!
//! The source says where to look, never what changed: a batch is a set of paths below the root for the replica to walk and compare with what it last synced, or a request to walk the whole root. Losing an event can therefore cost a later pass, never a change: whenever the watcher cannot vouch for what it saw (it started, it overflowed, it failed, or more paths changed than a batch holds), the batch is a full rescan, which is the local backend's walk-and-diff reconciliation.
//!
//! Memory is bounded by work, not by time: a batch holds at most [`Limits::max_paths`] paths before it collapses into a rescan, and a stream of events that never pauses is cut into a batch every [`Limits::max_events`] events, so a re-index that writes thousands of small files costs one rescan rather than thousands of paths or a batch that never ends. A batch is otherwise handed over once no event has arrived for [`Limits::settle`], so the halves of an atomic save (write a temporary file, rename it over the note) land in one batch.
//!
//! [`NotifySource`] feeds the debouncer from the platform's watcher (`FSEvents`, inotify, `ReadDirectoryChangesW`); [`PollSource`] asks for a full rescan on an interval and is what [`open`] falls back to when the platform watcher cannot start (an exhausted inotify watch limit, an unsupported filesystem).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use crate::scan::Scanner;

/// Why a batch asks for the whole root to be walked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rescan {
    /// The source has just started: nothing it saw before now is known.
    Start,
    /// More changed than a batch holds, or the platform watcher dropped events.
    Overflow,
    /// The platform watcher reported an error.
    WatcherError(String),
    /// The polling source's interval came round.
    Poll,
}

/// Where to look for changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Batch {
    /// Paths below the root, as named on disk, whose subtrees may have changed.
    Paths(BTreeSet<PathBuf>),
    /// Walk the whole root.
    Rescan(Rescan),
}

/// One report from a platform watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawEvent {
    /// These absolute paths changed.
    Paths(Vec<PathBuf>),
    /// The watcher lost events and cannot say which paths changed.
    Overflow,
    /// The watcher failed.
    Error(String),
}

/// The bounds of a debounced batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Most paths a batch holds; one more turns it into a rescan.
    pub max_paths: usize,
    /// Most events a batch absorbs before it is handed over without waiting for a quiet period.
    pub max_events: u64,
    /// The quiet period after the last event before a batch is handed over.
    pub settle: Duration,
}

impl Default for Limits {
    /// 4,096 paths, 65,536 events, a quarter-second quiet period.
    fn default() -> Self {
        Self {
            max_paths: 4_096,
            max_events: 65_536,
            settle: Duration::from_millis(250),
        }
    }
}

/// Collects raw events into batches within [`Limits`].
#[derive(Debug)]
pub struct Debouncer {
    roots: Vec<PathBuf>,
    scanner: Scanner,
    limits: Limits,
    pending: BTreeSet<PathBuf>,
    rescan: Option<Rescan>,
    events: u64,
    last_event: Option<Instant>,
}

impl Debouncer {
    /// A debouncer for `scanner`'s root, whose first batch is [`Rescan::Start`].
    ///
    /// Events are matched against the root as given and, when it differs, against its canonical form, since a watcher reports the paths the kernel resolved (`/private/var/...` for a root under `/var` on macOS).
    #[must_use]
    pub fn new(scanner: Scanner, limits: Limits) -> Self {
        let mut roots = vec![scanner.root().to_path_buf()];
        if let Ok(canonical) = std::fs::canonicalize(scanner.root())
            && canonical != scanner.root()
        {
            roots.push(canonical);
        }
        Self {
            roots,
            scanner,
            limits,
            pending: BTreeSet::new(),
            rescan: Some(Rescan::Start),
            events: 0,
            last_event: None,
        }
    }

    /// Paths held for the next batch.
    #[must_use]
    pub fn pending_paths(&self) -> usize {
        self.pending.len()
    }

    /// Take in one event that arrived at `now`.
    pub fn record(&mut self, event: RawEvent, now: Instant) {
        match event {
            RawEvent::Overflow => self.overflow(Rescan::Overflow),
            RawEvent::Error(error) => self.overflow(Rescan::WatcherError(error)),
            RawEvent::Paths(paths) => {
                let mut relevant = false;
                for path in paths {
                    relevant |= self.note_path(&path);
                }
                if !relevant {
                    return;
                }
            }
        }
        self.events += 1;
        self.last_event = Some(now);
    }

    /// Hold `path` for the next batch unless it lies outside the root or is excluded; whether it counted.
    fn note_path(&mut self, path: &Path) -> bool {
        let Some(relative) = self
            .roots
            .iter()
            .find_map(|root| path.strip_prefix(root).ok())
        else {
            return false;
        };
        if relative.as_os_str().is_empty() {
            self.overflow(Rescan::Overflow);
            return true;
        }
        if self.scanner.ignores_change_at(relative) {
            return false;
        }
        if self.rescan.is_some() {
            return true;
        }
        if relative
            .ancestors()
            .any(|ancestor| self.pending.contains(ancestor))
        {
            return true;
        }
        if self.pending.len() >= self.limits.max_paths {
            self.overflow(Rescan::Overflow);
            return true;
        }
        self.pending.insert(relative.to_path_buf());
        true
    }

    fn overflow(&mut self, reason: Rescan) {
        self.pending.clear();
        if self.rescan.is_none() {
            self.rescan = Some(reason);
        }
    }

    /// When the held batch settles, if one is held.
    #[must_use]
    pub fn deadline(&self) -> Option<Instant> {
        if self.pending.is_empty() && self.rescan.is_none() {
            return None;
        }
        self.last_event.map(|last| last + self.limits.settle)
    }

    /// Whatever is held, without waiting for it to settle: what a shutdown flushes.
    pub fn take_now(&mut self) -> Option<Batch> {
        if self.pending.is_empty() && self.rescan.is_none() {
            return None;
        }
        self.events = 0;
        self.last_event = None;
        Some(match self.rescan.take() {
            Some(reason) => {
                self.pending.clear();
                Batch::Rescan(reason)
            }
            None => Batch::Paths(std::mem::take(&mut self.pending)),
        })
    }

    /// The held batch, if it is ready at `now`: at once for the first batch or one that has absorbed [`Limits::max_events`], otherwise once [`Limits::settle`] has passed since its last event.
    pub fn ready(&mut self, now: Instant) -> Option<Batch> {
        if self.pending.is_empty() && self.rescan.is_none() {
            return None;
        }
        let due = match self.last_event {
            None => true,
            Some(last) => self.events >= self.limits.max_events || now >= last + self.limits.settle,
        };
        if !due {
            return None;
        }
        self.take_now()
    }
}

/// A source of batches.
#[async_trait::async_trait]
pub trait ChangeSource: Send + std::fmt::Debug {
    /// The next batch, waiting until one is ready.
    async fn next(&mut self) -> Batch;

    /// What the source holds now, without waiting: the last batch a shutdown flushes before the replica stops.
    fn drain(&mut self) -> Option<Batch>;
}

/// A debouncer fed by the platform's filesystem watcher.
#[derive(Debug)]
pub struct NotifySource {
    _watcher: notify::RecommendedWatcher,
    shared: Arc<Shared>,
}

#[derive(Debug)]
struct Shared {
    debouncer: Mutex<Debouncer>,
    wake: tokio::sync::Notify,
}

impl Shared {
    fn debouncer(&self) -> std::sync::MutexGuard<'_, Debouncer> {
        // A panic while the lock was held leaves a debouncer that at worst holds a partial batch; the next batch is still correct because every batch is only a hint to walk.
        self.debouncer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl NotifySource {
    /// Watch `scanner`'s root recursively, never following symbolic links.
    ///
    /// # Errors
    ///
    /// When the platform watcher cannot be created or cannot watch the root.
    pub fn start(scanner: Scanner, limits: Limits) -> notify::Result<Self> {
        use notify::Watcher as _;

        let root = scanner.root().to_path_buf();
        let shared = Arc::new(Shared {
            debouncer: Mutex::new(Debouncer::new(scanner, limits)),
            wake: tokio::sync::Notify::new(),
        });
        let handler_shared = Arc::clone(&shared);
        let handler = move |result: notify::Result<notify::Event>| {
            let event = match result {
                Ok(event) if event.need_rescan() => RawEvent::Overflow,
                Ok(event) => RawEvent::Paths(event.paths),
                Err(error) => RawEvent::Error(error.to_string()),
            };
            handler_shared.debouncer().record(event, Instant::now());
            handler_shared.wake.notify_one();
        };
        let config = notify::Config::default().with_follow_symlinks(false);
        let mut watcher = <notify::RecommendedWatcher as notify::Watcher>::new(handler, config)?;
        watcher.watch(&root, notify::RecursiveMode::Recursive)?;
        Ok(Self {
            _watcher: watcher,
            shared,
        })
    }
}

#[async_trait::async_trait]
impl ChangeSource for NotifySource {
    async fn next(&mut self) -> Batch {
        loop {
            let deadline = {
                let mut debouncer = self.shared.debouncer();
                if let Some(batch) = debouncer.ready(Instant::now()) {
                    return batch;
                }
                debouncer.deadline()
            };
            match deadline {
                Some(deadline) => {
                    tokio::select! {
                        () = tokio::time::sleep_until(deadline) => {}
                        () = self.shared.wake.notified() => {}
                    }
                }
                None => self.shared.wake.notified().await,
            }
        }
    }

    fn drain(&mut self) -> Option<Batch> {
        self.shared.debouncer().take_now()
    }
}

/// Asks for a full rescan at start and then once per interval.
#[derive(Debug, Clone, Copy)]
pub struct PollSource {
    interval: Duration,
    started: bool,
}

impl PollSource {
    /// A source that rescans every `interval`.
    #[must_use]
    pub const fn new(interval: Duration) -> Self {
        Self {
            interval,
            started: false,
        }
    }
}

#[async_trait::async_trait]
impl ChangeSource for PollSource {
    async fn next(&mut self) -> Batch {
        if !self.started {
            self.started = true;
            return Batch::Rescan(Rescan::Start);
        }
        tokio::time::sleep(self.interval).await;
        Batch::Rescan(Rescan::Poll)
    }

    /// A polling source holds nothing between polls, so what changed since the last one is unknown: a shutdown rescans.
    fn drain(&mut self) -> Option<Batch> {
        Some(Batch::Rescan(Rescan::Poll))
    }
}

/// The platform watcher for `scanner`'s root, or a [`PollSource`] rescanning every `poll_interval` when the platform watcher cannot start (the reason is logged).
#[must_use]
pub fn open(scanner: Scanner, limits: Limits, poll_interval: Duration) -> Box<dyn ChangeSource> {
    let root = scanner.root().to_path_buf();
    match NotifySource::start(scanner, limits) {
        Ok(source) => Box::new(source),
        Err(error) => {
            tracing::warn!(root = %root.display(), %error, "filesystem watcher unavailable; polling for changes instead");
            Box::new(PollSource::new(poll_interval))
        }
    }
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
