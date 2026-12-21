//! What a replica reports after each pass, written where `cascade replica status` reads it.

use serde::{Deserialize, Serialize};

use crate::engine::PassReport;
use crate::scan::Scan;

/// The marker a conflict copy's name carries.
pub const CONFLICT_MARKER: &str = ".sync-conflict-";

/// A replica's state as of its last pass.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// Files synced on both sides.
    pub tracked: u64,
    /// Paths the last pass left for a later one.
    pub pending: u64,
    /// Conflict copies in the directory as of the last full pass.
    pub conflicts: u64,
    /// Conflicts held unresolved under `conflicts = reject` by the last pass.
    pub held: u64,
    /// Directory entries the exclusions left out as of the last full pass (a directory counts once).
    pub excluded: u64,
    /// Symbolic links in the directory as of the last full pass; none is followed or replicated.
    pub symlinks: u64,
    /// Names left out of the last pass because another name holds their case- and normalisation-folded form.
    pub collisions: u64,
    /// Passes run since the replica started.
    pub passes: u64,
    /// The last error, from the last pass that had one.
    pub last_error: Option<String>,
}

impl Status {
    /// Take in what a full walk found.
    pub fn record_scan(&mut self, scan: &Scan) {
        self.conflicts = scan
            .files
            .keys()
            .filter(|path| {
                path.rsplit('/')
                    .next()
                    .is_some_and(|name| name.contains(CONFLICT_MARKER))
            })
            .count()
            .try_into()
            .unwrap_or(u64::MAX);
        self.excluded = scan.excluded;
        self.symlinks = scan.symlinks;
    }

    /// Take in a pass's report, the error that ended it if one did, and the count of synced files.
    pub fn record_pass(
        &mut self,
        report: &PassReport,
        failure: Option<&anyhow::Error>,
        tracked: u64,
    ) {
        self.tracked = tracked;
        self.pending = report.pending;
        self.held = report.held;
        self.collisions = report.skipped;
        self.passes += 1;
        if let Some(error) = failure {
            self.last_error = Some(format!("{error:#}"));
        } else if let Some(error) = report.errors.last() {
            self.last_error = Some(error.clone());
        }
    }
}
