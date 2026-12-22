//! Progress of an adoption while it runs: how many files and bytes are done, what happened to them and how fast it is going, reported every [`PROGRESS_EVERY_FILES`] files or every [`PROGRESS_EVERY`], whichever comes first, so a long run can be watched and an interrupted one restarted knowing how far it got.

use std::time::{Duration, Instant};

use super::run::Outcome;

/// Finished files between two reports.
pub const PROGRESS_EVERY_FILES: u64 = 1000;

/// The longest wait between two reports, so a run of large or slow files still reports, and a stalled one shows a rate of zero.
pub const PROGRESS_EVERY: Duration = Duration::from_secs(10);

/// When an adoption reports its progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressInterval {
    /// Report after this many more files have finished.
    pub files: u64,
    /// Report when this long has passed since the last report.
    pub period: Duration,
}

impl Default for ProgressInterval {
    fn default() -> Self {
        Self {
            files: PROGRESS_EVERY_FILES,
            period: PROGRESS_EVERY,
        }
    }
}

/// One progress report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// Files finished, whatever their outcome.
    pub files_done: u64,
    /// Files the walk found to adopt.
    pub files_total: u64,
    /// Bytes of the files finished.
    pub bytes_done: u64,
    /// Bytes of the files the walk found to adopt.
    pub bytes_total: u64,
    /// Files stored at their own path.
    pub added: u64,
    /// Files already stored with the same bytes.
    pub identical: u64,
    /// Files stored under `.hosts/<origin>/` because their path holds other bytes.
    pub variants: u64,
    /// Files that could not be adopted.
    pub failed: u64,
    /// Whole seconds since the adoption started.
    pub elapsed_secs: u64,
    /// Bytes of files finished per second since the previous report; `None` when no time has passed.
    pub bytes_per_second: Option<u64>,
    /// Files finished per second since the previous report; `None` when no time has passed.
    pub files_per_second: Option<u64>,
}

impl Progress {
    /// The report as one line of text.
    #[must_use]
    pub fn text_line(&self) -> String {
        let rate = match (self.bytes_per_second, self.files_per_second) {
            (Some(bytes), Some(files)) => format!("{}/s, {files} files/s", human_bytes(bytes)),
            _ => "rate not yet known".to_string(),
        };
        format!(
            "progress: {}/{} files, {}/{}, added {}, same bytes {}, variants {}, failed {}, {rate}, {} s elapsed",
            self.files_done,
            self.files_total,
            human_bytes(self.bytes_done),
            human_bytes(self.bytes_total),
            self.added,
            self.identical,
            self.variants,
            self.failed,
            self.elapsed_secs,
        )
    }

    /// The report as one line of JSON, an object with a field for each count; a rate not yet known is `null`.
    #[must_use]
    pub fn json_line(&self) -> String {
        self.fields().to_string()
    }

    /// The report as a progress note of an operation: the same fields as [`Progress::json_line`] plus `text`, the line [`Progress::text_line`] gives, which is what a terminal shows when it does not print JSON.
    #[must_use]
    pub fn note(&self) -> serde_json::Value {
        let mut note = self.fields();
        if let Some(fields) = note.as_object_mut() {
            fields.insert("text".to_owned(), self.text_line().into());
        }
        note
    }

    fn fields(&self) -> serde_json::Value {
        serde_json::json!({
            "files_done": self.files_done,
            "files_total": self.files_total,
            "bytes_done": self.bytes_done,
            "bytes_total": self.bytes_total,
            "added": self.added,
            "identical": self.identical,
            "variants": self.variants,
            "failed": self.failed,
            "elapsed_secs": self.elapsed_secs,
            "bytes_per_second": self.bytes_per_second,
            "files_per_second": self.files_per_second,
        })
    }
}

/// The binary units [`human_bytes`] names, smallest first, each 1024 times the one before.
const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

/// The factor between two neighbouring [`UNITS`].
const UNIT_STEP: u64 = 1024;

/// `bytes` in the largest binary unit it reaches, to one decimal place, rounded down.
#[must_use]
pub fn human_bytes(bytes: u64) -> String {
    let mut unit_size = 1_u128;
    let mut name = None;
    for unit in UNITS {
        if u128::from(bytes) < unit_size * u128::from(UNIT_STEP) {
            break;
        }
        unit_size *= u128::from(UNIT_STEP);
        name = Some(unit);
    }
    name.map_or_else(
        || format!("{bytes} B"),
        |name| {
            let tenths = u128::from(bytes) * 10 / unit_size;
            format!("{}.{} {name}", tenths / 10, tenths % 10)
        },
    )
}

/// The running totals of an adoption and the point of its last report, which decide when the next report is due.
#[derive(Debug, Clone, Copy)]
pub struct ProgressTracker {
    interval: ProgressInterval,
    started: Instant,
    report: Progress,
    last_at: Instant,
    last_files: u64,
    last_bytes: u64,
}

impl ProgressTracker {
    /// A tracker for an adoption of `files_total` files holding `bytes_total` bytes, started at `started`.
    #[must_use]
    pub const fn new(
        interval: ProgressInterval,
        files_total: u64,
        bytes_total: u64,
        started: Instant,
    ) -> Self {
        Self {
            interval,
            started,
            report: Progress {
                files_done: 0,
                files_total,
                bytes_done: 0,
                bytes_total,
                added: 0,
                identical: 0,
                variants: 0,
                failed: 0,
                elapsed_secs: 0,
                bytes_per_second: None,
                files_per_second: None,
            },
            last_at: started,
            last_files: 0,
            last_bytes: 0,
        }
    }

    /// Count a file of `size` bytes finished at `now` with `outcome` (`None` when it failed), returning a report when [`ProgressInterval::files`] more have finished since the last one.
    pub fn finished(
        &mut self,
        outcome: Option<Outcome>,
        size: u64,
        now: Instant,
    ) -> Option<Progress> {
        let report = &mut self.report;
        report.files_done += 1;
        report.bytes_done += size;
        match outcome {
            Some(Outcome::Added) => report.added += 1,
            Some(Outcome::Identical) => report.identical += 1,
            Some(Outcome::Variant) => report.variants += 1,
            None => report.failed += 1,
        }
        (report.files_done - self.last_files >= self.interval.files).then(|| self.take(now))
    }

    /// A report when [`ProgressInterval::period`] has passed at `now` since the last one, whether or not any file finished.
    pub fn tick(&mut self, now: Instant) -> Option<Progress> {
        (now.saturating_duration_since(self.last_at) >= self.interval.period)
            .then(|| self.take(now))
    }

    /// The report at `now`, with rates over the window since the last report, which it then closes.
    fn take(&mut self, now: Instant) -> Progress {
        let window = now.saturating_duration_since(self.last_at).as_millis();
        let rate = |done: u64, before: u64| {
            (window > 0)
                .then(|| u128::from(done - before) * 1000 / window)
                .and_then(|rate| u64::try_from(rate).ok())
        };
        self.report.elapsed_secs = now.saturating_duration_since(self.started).as_secs();
        self.report.bytes_per_second = rate(self.report.bytes_done, self.last_bytes);
        self.report.files_per_second = rate(self.report.files_done, self.last_files);
        self.last_at = now;
        self.last_files = self.report.files_done;
        self.last_bytes = self.report.bytes_done;
        self.report
    }
}

#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
