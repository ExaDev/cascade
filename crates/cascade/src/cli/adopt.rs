//! `cascade adopt`: bring an existing directory under Cascade without changing it.
//!
//! `adopt plan` reads a directory's entries and file sizes, applies the exclusions adoption would apply and reports what would be indexed. It never opens a file's content and never writes, so it is safe to run on a tree that other tools are using.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use cascade_backend_local::manifest::{WalkPlan, walk_plan};
use cascade_backend_local::preset::Preset;
use clap::Subcommand;

use super::adopt_remote::WebDavRemote;
use super::adopt_run::{RunReport, run_adoption};

/// What `cascade adopt` can do.
#[derive(Debug, Subcommand)]
pub enum AdoptCommand {
    /// Report what adopting a directory would index, without reading content or writing anything
    Plan {
        /// The directory to adopt
        dir: PathBuf,

        /// Index the directories a build or a package manager recreates (`node_modules`, `target` beside a `Cargo.toml`, virtual environments, caches) instead of leaving them out; credential files are always left out
        #[arg(long)]
        keep_regenerable: bool,

        /// Print the plan as JSON
        #[arg(long)]
        json: bool,
    },

    /// Copy a directory's files into a shared tree over `WebDAV` without replacing anything already there
    ///
    /// A file whose path holds the same bytes is skipped. A file whose path holds other bytes is stored under `.hosts/<origin>/<path>`, so every host's bytes stay readable. Running it again changes nothing. The directory itself is only read.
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
    },
}

/// The exclusions adoption applies: credential files always, regenerable directories unless asked to keep them.
#[must_use]
pub fn presets(keep_regenerable: bool) -> Vec<Preset> {
    if keep_regenerable {
        vec![Preset::Secrets]
    } else {
        vec![Preset::Secrets, Preset::Regenerable]
    }
}

/// Run an `adopt` subcommand.
///
/// # Errors
///
/// Returns an error when the directory cannot be read, the endpoint is not a usable URL, or any file could not be adopted (after reporting every outcome).
pub async fn run(command: &AdoptCommand) -> Result<()> {
    match command {
        AdoptCommand::Plan {
            dir,
            keep_regenerable,
            json,
        } => {
            let root = dir
                .canonicalize()
                .with_context(|| format!("cannot read {}", dir.display()))?;
            let plan = walk_plan(&root, &presets(*keep_regenerable))
                .with_context(|| format!("cannot walk {}", root.display()))?;
            println!("{}", render(&root, &plan, *json)?);
            Ok(())
        }
        AdoptCommand::Run {
            dir,
            url,
            origin,
            keep_regenerable,
            concurrency,
            dry_run,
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
            )
            .await?;
            println!("{}", render_report(&root, &report, *dry_run));
            if report.failed.is_empty() {
                Ok(())
            } else {
                anyhow::bail!("{} files could not be adopted", report.failed.len())
            }
        }
    }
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

/// How many failures [`render_report`] names.
const FAILURES_SHOWN: usize = 20;

/// The plan as text, or as JSON when `json` is set.
///
/// # Errors
///
/// Returns an error only if the plan cannot be serialised.
pub fn render(root: &Path, plan: &WalkPlan, json: bool) -> Result<String> {
    if json {
        let top_level: serde_json::Map<String, serde_json::Value> = plan
            .top_level
            .iter()
            .map(|(name, (files, bytes))| {
                (
                    name.clone(),
                    serde_json::json!({"files": files, "bytes": bytes}),
                )
            })
            .collect();
        let largest: Vec<serde_json::Value> = plan
            .largest
            .iter()
            .map(|(path, bytes)| serde_json::json!({"path": path, "bytes": bytes}))
            .collect();
        return Ok(serde_json::to_string_pretty(&serde_json::json!({
            "root": root.display().to_string(),
            "files": plan.files,
            "bytes": plan.bytes,
            "skipped_dirs": plan.skipped_dirs,
            "skipped_files": plan.skipped_files,
            "symlinks": plan.symlinks,
            "unreadable": plan.unreadable,
            "top_level": top_level,
            "largest": largest,
        }))?);
    }
    let mut lines = vec![
        format!(
            "{}: {} files, {} bytes would be indexed.",
            root.display(),
            plan.files,
            plan.bytes
        ),
        format!(
            "Left out by exclusions: {} directories (never entered), {} files.",
            plan.skipped_dirs, plan.skipped_files
        ),
        format!("Symbolic links met and not followed: {}.", plan.symlinks),
        format!("Unreadable entries: {}.", plan.unreadable.len()),
    ];
    if !plan.top_level.is_empty() {
        lines.push("By top-level entry (files, bytes):".to_string());
        lines.extend(
            plan.top_level
                .iter()
                .map(|(name, (files, bytes))| format!("  {name}: {files}, {bytes}")),
        );
    }
    if !plan.largest.is_empty() {
        lines.push("Largest files:".to_string());
        lines.extend(
            plan.largest
                .iter()
                .map(|(path, bytes)| format!("  {bytes} {path}")),
        );
    }
    lines.extend(
        plan.unreadable
            .iter()
            .map(|reason| format!("Unreadable: {reason}")),
    );
    let out = lines.join("\n");
    Ok(out)
}

#[cfg(test)]
#[path = "adopt_tests.rs"]
mod tests;
