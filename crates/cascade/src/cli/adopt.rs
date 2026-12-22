//! `cascade adopt`: bring an existing directory under Cascade without changing it.
//!
//! `adopt run` reports its progress on standard error every [`PROGRESS_EVERY_FILES`](super::adopt_progress::PROGRESS_EVERY_FILES) files or [`PROGRESS_EVERY`](super::adopt_progress::PROGRESS_EVERY), as text or, with `--json`, one JSON object per line.
//!
//! `adopt plan` reads a directory's entries and file sizes, applies the exclusions adoption would apply and reports what would be indexed. It never opens a file's content and never writes, so it is safe to run on a tree that other tools are using.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use cascade_backend_local::manifest::{WalkEvent, walk_visit};
use cascade_backend_local::preset::Preset;
use cascade_capabilities::adopt::presets;
use clap::Subcommand;

use super::adopt_progress::ProgressInterval;
use super::adopt_remote::WebDavRemote;
use super::adopt_run::{ProgressReports, RunReport, run_adoption};

/// What `cascade adopt` can do.
#[derive(Debug, Subcommand)]
pub enum AdoptCommand {
    /// Print a manifest of a directory's files (path, size, SHA-256, modification time in nanoseconds), one tab-separated line each
    ///
    /// The walk and the exclusions are the ones `adopt run` uses, so the manifest lists exactly the files an adoption would offer. Nothing is written but standard output; a file that cannot be read or whose name holds a tab or a newline is reported on standard error and makes the exit status non-zero after every other line has been printed.
    Manifest {
        /// The directory to list
        dir: PathBuf,

        /// List the directories a build or a package manager recreates instead of leaving them out; credential files are always left out
        #[arg(long)]
        keep_regenerable: bool,
    },

    /// Copy a directory's files into a shared tree over `WebDAV` without replacing anything already there
    ///
    /// A file whose path holds the same bytes is skipped. A file whose path holds other bytes is stored under `.hosts/<origin>/<path>`, so every host's bytes stay readable. Running it again changes nothing. The directory itself is only read.
    ///
    /// A path that is taken is compared by the content digest the server sends, so no stored content is downloaded; only a server that sends no digest has the content read back. Progress (files and bytes done, each outcome, the rate) is reported on standard error every 1000 files or 10 seconds.
    Run {
        /// The directory to adopt
        dir: PathBuf,

        /// Base URL of the shared tree's `WebDAV` endpoint, with a trailing slash
        #[arg(long)]
        url: String,

        /// Name of this host, used in the variant path `.hosts/<origin>/` (letters, digits, `.`, `_`, `-`)
        #[arg(long)]
        origin: String,

        /// Index the directories a build or a package manager recreates instead of leaving them out; credential files are always left out
        #[arg(long)]
        keep_regenerable: bool,

        /// Files stored at once
        #[arg(long, default_value_t = 8)]
        concurrency: usize,

        /// Compare against the shared tree and report what would be stored, without writing anything
        #[arg(long)]
        dry_run: bool,

        /// Write each progress report to standard error, and the final report to standard output, as one JSON object per line instead of text
        #[arg(long)]
        json: bool,
    },
}

/// Run an `adopt` subcommand.
///
/// # Errors
///
/// Returns an error when the directory cannot be read, the endpoint is not a usable URL, or any file could not be adopted (after reporting every outcome).
pub async fn run(command: &AdoptCommand) -> Result<()> {
    match command {
        AdoptCommand::Manifest {
            dir,
            keep_regenerable,
        } => {
            let root = dir
                .canonicalize()
                .with_context(|| format!("cannot read {}", dir.display()))?;
            let stdout = std::io::stdout();
            let failures = write_manifest(
                &root,
                &presets(*keep_regenerable),
                &mut std::io::BufWriter::new(stdout.lock()),
                &mut std::io::stderr(),
            )?;
            if failures == 0 {
                Ok(())
            } else {
                anyhow::bail!("{failures} entries could not be listed")
            }
        }
        AdoptCommand::Run {
            dir,
            url,
            origin,
            keep_regenerable,
            concurrency,
            dry_run,
            json,
        } => {
            let root = dir
                .canonicalize()
                .with_context(|| format!("cannot read {}", dir.display()))?;
            let remote = Arc::new(WebDavRemote::new(url)?);
            let report = run_adoption(
                remote,
                origin,
                &root,
                &presets(*keep_regenerable),
                *concurrency,
                !dry_run,
                ProgressReports {
                    interval: ProgressInterval::default(),
                    send: Box::new(|progress| {
                        if *json {
                            eprintln!("{}", progress.json_line());
                        } else {
                            eprintln!("{}", progress.text_line());
                        }
                    }),
                },
            )
            .await?;
            if *json {
                println!("{}", render_report_json(&report, *dry_run));
            } else {
                println!("{}", render_report(&root, &report, *dry_run));
            }
            if report.failed.is_empty() {
                Ok(())
            } else {
                anyhow::bail!("{} files could not be adopted", report.failed.len())
            }
        }
    }
}

/// Write the manifest of `root` to `out` and each problem to `problems`, returning how many problems there were.
///
/// A line is `path`, `size`, `sha256` and `mtime_ns`, tab-separated, in walk order. Content is hashed as it is read, in chunks, so memory does not grow with the tree.
///
/// # Errors
///
/// Returns an error when `root` cannot be walked or `out` cannot be written.
pub fn write_manifest(
    root: &Path,
    presets: &[Preset],
    out: &mut dyn std::io::Write,
    problems: &mut dyn std::io::Write,
) -> Result<u64> {
    use sha2::{Digest, Sha256};
    use std::io::Read;

    let mut failures = 0_u64;
    let mut write_error: Option<std::io::Error> = None;
    walk_visit(root, presets, &mut |event| {
        let mut problem = |text: String| {
            failures += 1;
            if let Err(error) = writeln!(problems, "{text}") {
                write_error.get_or_insert(error);
            }
        };
        match event {
            WalkEvent::Unreadable(reason) => problem(format!("unreadable: {reason}")),
            WalkEvent::File { relative, .. } if relative.contains(['\t', '\n']) => {
                problem(format!("name holds a tab or newline: {relative:?}"));
            }
            WalkEvent::File { relative, .. } => {
                let path = root.join(&relative);
                let listed = (|| -> std::io::Result<String> {
                    let mut file = std::fs::File::open(&path)?;
                    let mtime = file
                        .metadata()?
                        .modified()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_nanos());
                    let mut hasher = Sha256::new();
                    let mut size = 0_u64;
                    let mut chunk = vec![0_u8; 1 << 20];
                    loop {
                        let read = file.read(&mut chunk)?;
                        if read == 0 {
                            break;
                        }
                        size += read as u64;
                        hasher.update(chunk.get(..read).unwrap_or_default());
                    }
                    Ok(format!(
                        "{relative}\t{size}\t{}\t{mtime}",
                        data_encoding::HEXLOWER.encode(&hasher.finalize())
                    ))
                })();
                match listed {
                    Ok(line) => {
                        if let Err(error) = writeln!(out, "{line}") {
                            write_error.get_or_insert(error);
                        }
                    }
                    Err(error) => problem(format!("{relative}: {error}")),
                }
            }
            WalkEvent::SkippedDir | WalkEvent::SkippedFile | WalkEvent::Symlink => {}
        }
    })?;
    if let Some(error) = write_error {
        return Err(error.into());
    }
    out.flush()?;
    Ok(failures)
}

/// An adoption's totals as text, naming up to [`FAILURES_SHOWN`] failures.
#[must_use]
pub fn render_report(root: &Path, report: &RunReport, dry_run: bool) -> String {
    let verb = if dry_run { "would be" } else { "were" };
    let mut lines = vec![
        format!(
            "{}: adoption {}.",
            root.display(),
            if dry_run { "dry run" } else { "finished" }
        ),
        format!(
            "Stored at their own path: {} files {verb} added.",
            report.added
        ),
        format!("Already stored with the same bytes: {}.", report.identical),
        format!(
            "Stored under .hosts/<origin>/ because the path holds other bytes: {}.",
            report.variants
        ),
        format!("Bytes {verb} stored: {}.", report.bytes_stored),
        format!(
            "Left out: {} directories (never entered), {} files, and {} symbolic links not followed.",
            report.skipped_dirs, report.skipped_files, report.symlinks
        ),
        format!("Failed: {}.", report.failed.len()),
    ];
    lines.extend(
        report
            .failed
            .iter()
            .take(FAILURES_SHOWN)
            .map(|(rel, reason)| format!("  {rel}: {reason}")),
    );
    lines.join("\n")
}

/// An adoption's totals as one line of JSON, with every failure as an object naming its path and reason.
#[must_use]
pub fn render_report_json(report: &RunReport, dry_run: bool) -> String {
    let failed: Vec<serde_json::Value> = report
        .failed
        .iter()
        .map(|(path, reason)| serde_json::json!({ "path": path, "reason": reason }))
        .collect();
    serde_json::json!({
        "dry_run": dry_run,
        "added": report.added,
        "identical": report.identical,
        "variants": report.variants,
        "bytes_stored": report.bytes_stored,
        "skipped_dirs": report.skipped_dirs,
        "skipped_files": report.skipped_files,
        "symlinks": report.symlinks,
        "failed": failed,
    })
    .to_string()
}

/// How many failures [`render_report`] names.
const FAILURES_SHOWN: usize = 20;

#[cfg(test)]
#[path = "adopt_tests.rs"]
mod tests;
