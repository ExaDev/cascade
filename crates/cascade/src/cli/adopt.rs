//! `cascade adopt`: bring an existing directory under Cascade without changing it.
//!
//! `adopt plan` reads a directory's entries and file sizes, applies the exclusions adoption would apply and reports what would be indexed. It never opens a file's content and never writes, so it is safe to run on a tree that other tools are using.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cascade_backend_local::manifest::{WalkPlan, walk_plan};
use cascade_backend_local::preset::Preset;
use clap::Subcommand;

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
/// Returns an error when the directory cannot be read.
pub fn run(command: &AdoptCommand) -> Result<()> {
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
    }
}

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
