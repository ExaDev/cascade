//! `adopt.run`: copy a directory's files into a shared tree over `WebDAV` without replacing anything already there.
//!
//! The adoption is idempotent by construction (every file is offered with a create-only write), so a run that was stopped or lost is finished by running it again. A run reports its progress as notes (each an object with the counts and a `text` line), which a durable runtime records as events and the local command prints on standard error, and stops starting files when it is cancelled.

use super::{
    presets,
    progress::ProgressInterval,
    run::{ProgressReports, RunReport, run_adoption},
    webdav::WebDavRemote,
};
use crate::{Declaration, Flags, node::Node, schema};
use herald::{Cancellation, Contract, Handler, Outcome, PortFuture, Request};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::PathBuf, sync::Arc};

/// What to adopt, and where to.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunInput {
    /// The directory to adopt. It is only read.
    pub dir: PathBuf,
    /// Base URL of the shared tree's `WebDAV` endpoint, with a trailing slash.
    pub url: String,
    /// Name of this host, used in the variant path `.hosts/<origin>/` (letters, digits, `.`, `_`, `-`).
    pub origin: String,
    /// Index the directories a build or a package manager recreates instead of leaving them out. Credential files are always left out.
    #[serde(default)]
    pub keep_regenerable: bool,
    /// Files stored at once.
    #[serde(default = "default_concurrency")]
    #[schemars(range(min = 1))]
    pub concurrency: usize,
    /// Compare against the shared tree and report what would be stored, without writing anything.
    #[serde(default)]
    pub dry_run: bool,
}

const fn default_concurrency() -> usize {
    8
}

/// A file that could not be adopted, or an entry that could not be read.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Failed {
    /// The path relative to the directory, empty for an entry the walk could not name.
    pub path: String,
    /// Why.
    pub reason: String,
}

/// What an adoption did, or with `dry_run` would do.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RunOutput {
    /// The directory, resolved.
    pub root: String,
    /// Nothing was written.
    pub dry_run: bool,
    /// Files stored at their own path.
    pub added: u64,
    /// Files already stored with the same bytes.
    pub identical: u64,
    /// Files stored under `.hosts/<origin>/` because their path holds other bytes.
    pub variants: u64,
    /// Bytes of the files stored, at either path.
    pub bytes_stored: u64,
    /// Directories the exclusions left out, never entered.
    pub skipped_dirs: u64,
    /// Files the exclusions left out.
    pub skipped_files: u64,
    /// Symbolic links met and not followed.
    pub symlinks: u64,
    /// The run was stopped before every file was offered.
    pub cancelled: bool,
    /// Files that could not be adopted and entries that could not be read.
    pub failed: Vec<Failed>,
    /// Why the run stopped early because the shared tree stayed unreachable. Run it again once the server is back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreachable: Option<String>,
}

impl RunOutput {
    fn new(root: &std::path::Path, dry_run: bool, report: RunReport) -> Self {
        Self {
            root: root.display().to_string(),
            dry_run,
            added: report.added,
            identical: report.identical,
            variants: report.variants,
            bytes_stored: report.bytes_stored,
            skipped_dirs: report.skipped_dirs,
            skipped_files: report.skipped_files,
            symlinks: report.symlinks,
            cancelled: report.cancelled,
            unreachable: report.unreachable,
            failed: report
                .failed
                .into_iter()
                .map(|(path, reason)| Failed { path, reason })
                .collect(),
        }
    }

    /// The totals as text for a terminal, followed by a line for each failure: a run takes too long to repeat for the ones left out.
    #[must_use]
    pub fn text(&self) -> String {
        let verb = if self.dry_run { "would be" } else { "were" };
        let state = match (self.cancelled || self.unreachable.is_some(), self.dry_run) {
            (true, _) => "stopped before every file was offered",
            (false, true) => "dry run",
            (false, false) => "finished",
        };
        let mut lines = vec![
            format!("{}: adoption {state}.", self.root),
            format!(
                "Stored at their own path: {} files {verb} added.",
                self.added
            ),
            format!("Already stored with the same bytes: {}.", self.identical),
            format!(
                "Stored under .hosts/<origin>/ because the path holds other bytes: {}.",
                self.variants
            ),
            format!("Bytes {verb} stored: {}.", self.bytes_stored),
            format!(
                "Left out: {} directories (never entered), {} files, and {} symbolic links not followed.",
                self.skipped_dirs, self.skipped_files, self.symlinks
            ),
            format!("Failed: {}.", self.failed.len()),
        ];
        if let Some(reason) = &self.unreachable {
            lines.insert(
                1,
                format!("Stopped: {reason}. Run it again once it is back."),
            );
        }
        lines.extend(
            self.failed
                .iter()
                .map(|failed| format!("  {}: {}", failed.path, failed.reason)),
        );
        lines.join("\n")
    }
}

/// `adopt.run` as text for a terminal, from its JSON.
#[must_use]
pub fn run_text(output: &Value) -> String {
    serde_json::from_value::<RunOutput>(output.clone())
        .map_or_else(|_| output.to_string(), |output| output.text())
}

struct Run;

impl Handler for Run {
    fn invoke<'a>(
        &'a self,
        request: &'a Request,
        cancellation: Cancellation,
    ) -> PortFuture<'a, Outcome> {
        Box::pin(async move {
            match run(&request.input, &cancellation).await {
                Ok(output) if output.cancelled => to_outcome(Outcome::Unknown, &output),
                Ok(output) if output.unreachable.is_some() => to_outcome(
                    Outcome::Error,
                    &schema::Failure {
                        code: "unreachable".to_owned(),
                        message: output.text(),
                    },
                ),
                Ok(output) if output.failed.is_empty() => to_outcome(Outcome::Success, &output),
                // The failures are the result; the totals ride in the message so nothing is lost.
                Ok(output) => to_outcome(
                    Outcome::Error,
                    &schema::Failure {
                        code: "files_failed".to_owned(),
                        message: format!(
                            "{} files could not be adopted\n{}",
                            output.failed.len(),
                            output.text()
                        ),
                    },
                ),
                Err(failure) => to_outcome(Outcome::Error, &failure),
            }
        })
    }
}

fn to_outcome(kind: fn(Value) -> Outcome, value: &impl Serialize) -> Outcome {
    kind(serde_json::to_value(value).unwrap_or_default())
}

async fn run(input: &Value, cancellation: &Cancellation) -> Result<RunOutput, schema::Failure> {
    let failure = |code: &str, message: String| schema::Failure {
        code: code.to_owned(),
        message,
    };
    let input: RunInput = serde_json::from_value(input.clone())
        .map_err(|error| failure("invalid_input", error.to_string()))?;
    let root = input.dir.canonicalize().map_err(|error| {
        failure(
            "walk",
            format!("cannot read {}: {error}", input.dir.display()),
        )
    })?;
    let remote = Arc::new(
        WebDavRemote::new(&input.url).map_err(|error| failure("endpoint", format!("{error:#}")))?,
    );
    let report = run_adoption(
        remote,
        &input.origin,
        &root,
        &presets(input.keep_regenerable),
        input.concurrency,
        !input.dry_run,
        ProgressReports {
            interval: ProgressInterval::default(),
            send: Box::new(|progress| cancellation.progress(progress.note())),
        },
        cancellation,
    )
    .await
    .map_err(|error| failure("adoption", format!("{error:#}")))?;
    Ok(RunOutput::new(&root, input.dry_run, report))
}

/// What the contract says `adopt.run` does.
const DESCRIPTION: &str = "Copy a directory's files into a shared tree over WebDAV without replacing anything already there. A file whose path holds the same bytes is skipped; one whose path holds other bytes is stored under .hosts/<origin>/<path>, or beside an earlier content there under <name>.adopt-<digest>.<extension>. Running it again changes nothing, so a stopped run is finished by running it again. A path that is taken is compared by the content digest the server sends, so no stored content is downloaded; only a server that sends no digest has the content read back. Progress (files and bytes done, each outcome, the rate) is reported every 1000 files or 10 seconds.";

/// The `adopt.run` contract and its handler.
#[must_use]
pub fn capabilities(_node: &Arc<Node>) -> Vec<(Contract, Arc<dyn Handler>)> {
    let handler: Arc<dyn Handler> = Arc::new(Run);
    vec![(
        crate::contract::<RunInput, RunOutput>(
            herald::Kind::Operation,
            &Declaration {
                name: "adopt.run",
                title: "Adopt a directory",
                description: DESCRIPTION,
                needed: "data:write",
            },
            Flags::IDEMPOTENT,
        ),
        handler,
    )]
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn output(dry_run: bool) -> RunOutput {
        RunOutput {
            root: "/src".to_owned(),
            dry_run,
            added: 3,
            identical: 2,
            variants: 1,
            bytes_stored: 40,
            skipped_dirs: 4,
            skipped_files: 5,
            symlinks: 6,
            cancelled: false,
            unreachable: None,
            failed: vec![Failed {
                path: "a/b".to_owned(),
                reason: "boom".to_owned(),
            }],
        }
    }

    #[test]
    fn the_text_names_each_outcome_and_every_failure() {
        let text = output(false).text();
        assert!(text.contains("adoption finished"), "{text}");
        assert!(text.contains("3 files were added"), "{text}");
        assert!(text.contains("same bytes: 2"), "{text}");
        assert!(text.contains("other bytes: 1"), "{text}");
        assert!(
            text.contains("4 directories (never entered), 5 files, and 6 symbolic links"),
            "{text}"
        );
        assert!(text.contains("Failed: 1"), "{text}");
        assert!(text.contains("  a/b: boom"), "{text}");
        let mut many = output(false);
        many.failed = (0..1000)
            .map(|at| Failed {
                path: format!("f{at}"),
                reason: "boom".to_owned(),
            })
            .collect();
        let listed = many.text();
        for failed in &many.failed {
            assert!(
                listed.contains(&format!("  {}: boom", failed.path)),
                "{}",
                failed.path
            );
        }
        let dry = output(true).text();
        assert!(dry.contains("dry run"), "{dry}");
        assert!(dry.contains("would be added"), "{dry}");
        let mut stopped = output(false);
        stopped.cancelled = true;
        assert!(stopped.text().contains("stopped before every file"));
    }

    /// The description names the progress interval the constants set, so the two cannot drift apart.
    #[test]
    fn the_description_states_the_progress_interval_of_the_constants() {
        use super::super::progress::{PROGRESS_EVERY, PROGRESS_EVERY_FILES};
        let interval = format!(
            "every {PROGRESS_EVERY_FILES} files or {} seconds",
            PROGRESS_EVERY.as_secs()
        );
        assert!(DESCRIPTION.contains(&interval), "{DESCRIPTION}");
    }

    #[test]
    fn the_text_is_read_back_from_the_json_the_capability_returns() {
        let value = serde_json::to_value(output(false)).unwrap();
        assert_eq!(run_text(&value), output(false).text());
    }
}
