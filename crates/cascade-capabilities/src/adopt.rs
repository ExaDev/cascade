//! Planning an adoption: what indexing a directory would cost, before a byte is read or written.

mod job;
pub mod progress;
pub mod run;
pub mod webdav;

pub use job::{Failed, RunInput, RunOutput, capabilities, run_text};

use crate::schema::Failure;
use cascade_backend_local::{manifest::walk_plan, preset::Preset};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf};

/// The exclusions adoption applies: credential files always, regenerable directories unless asked to keep them.
#[must_use]
pub fn presets(keep_regenerable: bool) -> Vec<Preset> {
    if keep_regenerable {
        vec![Preset::Secrets]
    } else {
        vec![Preset::Secrets, Preset::Regenerable]
    }
}

/// Which directory to plan, and how.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanInput {
    /// The directory to adopt.
    pub dir: PathBuf,
    /// Index the directories a build or a package manager recreates (`node_modules`, `target` beside a `Cargo.toml`, virtual environments, caches) instead of leaving them out. Credential files are always left out.
    #[serde(default)]
    pub keep_regenerable: bool,
}

/// Files and bytes under one top-level entry.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct Extent {
    pub files: u64,
    pub bytes: u64,
}

/// One of the largest files.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Largest {
    pub path: String,
    pub bytes: u64,
}

/// What adopting a directory would index.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Plan {
    /// The directory, resolved.
    pub root: String,
    /// Regular files that would be indexed.
    pub files: u64,
    /// Their total size in bytes.
    pub bytes: u64,
    /// Directories left out by an exclusion, each counted once and never entered.
    pub skipped_dirs: u64,
    /// Files left out by an exclusion, inside directories the walk entered.
    pub skipped_files: u64,
    /// Symbolic links met. The walk never follows them and indexes none.
    pub symlinks: u64,
    /// Entries the walk could not read, with the reason.
    pub unreadable: Vec<String>,
    /// Files and bytes per top-level entry of the root.
    pub top_level: BTreeMap<String, Extent>,
    /// The largest files, biggest first.
    pub largest: Vec<Largest>,
}

/// Walks the directory `input` names.
///
/// # Errors
///
/// A failure with code `invalid_input` when the input is not a [`PlanInput`], and `walk` when the directory cannot be read or walked.
pub fn plan(input: &Value) -> Result<Plan, Failure> {
    let input: PlanInput = serde_json::from_value(input.clone()).map_err(|error| Failure {
        code: "invalid_input".to_owned(),
        message: error.to_string(),
    })?;
    let walk_failure = |what: String, error: &dyn std::fmt::Display| Failure {
        code: "walk".to_owned(),
        message: format!("{what}: {error}"),
    };
    let root = input
        .dir
        .canonicalize()
        .map_err(|error| walk_failure(format!("cannot read {}", input.dir.display()), &error))?;
    let walked = walk_plan(&root, &presets(input.keep_regenerable))
        .map_err(|error| walk_failure(format!("cannot walk {}", root.display()), &error))?;
    Ok(Plan {
        root: root.display().to_string(),
        files: walked.files,
        bytes: walked.bytes,
        skipped_dirs: walked.skipped_dirs,
        skipped_files: walked.skipped_files,
        symlinks: walked.symlinks,
        unreadable: walked.unreadable,
        top_level: walked
            .top_level
            .into_iter()
            .map(|(name, (files, bytes))| (name, Extent { files, bytes }))
            .collect(),
        largest: walked
            .largest
            .into_iter()
            .map(|(path, bytes)| Largest { path, bytes })
            .collect(),
    })
}

/// The plan as text for a terminal, from its JSON: the totals, what the exclusions left out, the biggest top-level entries and files, and every unreadable entry with its reason.
#[must_use]
pub fn human(plan: &Value) -> String {
    let number = |name: &str| plan[name].as_u64().unwrap_or_default();
    let unreadable: Vec<&str> = plan["unreadable"]
        .as_array()
        .map(|reasons| reasons.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut lines = vec![
        format!(
            "{}: {} files, {} bytes would be indexed.",
            plan["root"].as_str().unwrap_or_default(),
            number("files"),
            number("bytes")
        ),
        format!(
            "Left out by exclusions: {} directories (never entered), {} files.",
            number("skipped_dirs"),
            number("skipped_files")
        ),
        format!(
            "Symbolic links met and not followed: {}.",
            number("symlinks")
        ),
        format!("Unreadable entries: {}.", unreadable.len()),
    ];
    if let Some(top) = plan["top_level"].as_object().filter(|top| !top.is_empty()) {
        lines.push("By top-level entry (files, bytes):".to_owned());
        lines.extend(top.iter().map(|(name, extent)| {
            format!(
                "  {name}: {}, {}",
                extent["files"].as_u64().unwrap_or_default(),
                extent["bytes"].as_u64().unwrap_or_default()
            )
        }));
    }
    if let Some(largest) = plan["largest"].as_array().filter(|l| !l.is_empty()) {
        lines.push("Largest files:".to_owned());
        lines.extend(largest.iter().map(|file| {
            format!(
                "  {} {}",
                file["bytes"].as_u64().unwrap_or_default(),
                file["path"].as_str().unwrap_or_default()
            )
        }));
    }
    lines.extend(
        unreadable
            .iter()
            .map(|reason| format!("Unreadable: {reason}")),
    );
    lines.join("\n")
}
