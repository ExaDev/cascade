//! Changing the entries of a folder: making a directory, moving or renaming an entry, and removing one.
//!
//! Each names the folder in its `folder` input, which is the resource the authoriser checks against `data:write`, so a device holding it over one folder changes that folder alone. What a file holds is not touched here: its bytes travel through the content capabilities.

use crate::{
    Declaration, Flags,
    folders::{Entry, PathRef, entry_of, etag, mounted, resolve},
    grants::{input, out, refused},
    node::Node,
    operation,
    schema::Failure,
};
use cascade_engine::{commit::CommitError, types::FileId};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::Path, sync::Arc};

/// Where an entry moves from and to, both within one folder.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Move {
    /// The folder id `backend.list` shows.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// The entry's path within the folder.
    pub from: String,
    /// The path it takes within the folder.
    pub to: String,
}

/// What a removal removed.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Removed {
    pub folder: String,
    /// The path that held the entry.
    pub path: String,
}

/// A write the backend's commit, or the scope policy around it, refused, named by its cause: a version the caller did not read, a lease another device holds, a scope that allows no such write, or a backend that cannot check a precondition atomically. Any other fault is the node's own.
pub(crate) fn write_failure(error: &anyhow::Error, what: &str) -> Failure {
    match error.downcast_ref::<CommitError>() {
        Some(CommitError::PreconditionFailed { .. }) => refused(
            "precondition_failed",
            "the entry is not at the version the request named".to_owned(),
        ),
        Some(
            refusal @ (CommitError::Rejected { .. }
            | CommitError::FenceRequired { .. }
            | CommitError::StaleFence { .. }
            | CommitError::FenceOutOfScope { .. }),
        ) => refused("conflict", refusal.to_string()),
        Some(refusal @ CommitError::PolicyUnavailable { .. }) => {
            refused("forbidden", refusal.to_string())
        }
        Some(refusal @ CommitError::Unsupported { .. }) => refused(
            "unsupported",
            format!("this folder's backend cannot do that in one step: {refusal}"),
        ),
        None => refused("store", format!("could not {what}: {error}")),
    }
}

/// What a change that is not a removal declares: it alters state, and repeating it is not a no-op.
const CHANGES: Flags = Flags {
    destructive: false,
    idempotent: false,
    confirm: false,
};

/// The path with the separators at its ends removed, which must name something below the folder's root.
fn below_root(path: &str, what: &str) -> Result<String, Failure> {
    let trimmed = path.trim_matches('/');
    if trimmed.is_empty() {
        return Err(refused(
            "invalid_input",
            format!("{what} must name an entry below the folder's root"),
        ));
    }
    Ok(trimmed.to_owned())
}

async fn file_mkdir(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PathRef { folder, path } = input(value)?;
    let path = below_root(&path, "the directory")?;
    let (engine, base) = mounted(&node, &folder)?;
    let (backend, relative) = resolve(&engine, &base.join(&path));
    let name = Path::new(&path)
        .file_name()
        .map_or_else(|| path.clone(), |name| name.to_string_lossy().into_owned());
    let parent = relative.parent().unwrap_or_else(|| Path::new(""));
    let created = if parent.as_os_str().is_empty() {
        backend.create_dir(&relative).await
    } else {
        let parent = backend.metadata(parent).await.map_err(|error| {
            refused(
                "not_found",
                format!("the parent directory does not exist: {error}"),
            )
        })?;
        backend
            .create_dir_with_parent(&name, &FileId(parent.id.0.clone()))
            .await
    }
    .map_err(|error| write_failure(&error, "create the directory"))?;
    out(&entry_of(&path, &created, None))
}

async fn file_move(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Move { folder, from, to } = input(value)?;
    let (from, to) = (
        below_root(&from, "the entry to move")?,
        below_root(&to, "the destination")?,
    );
    let (engine, base) = mounted(&node, &folder)?;
    let (source, source_path) = resolve(&engine, &base.join(&from));
    let (target, target_path) = resolve(&engine, &base.join(&to));
    if !Arc::ptr_eq(&source, &target) {
        return Err(refused(
            "unsupported",
            "the path to move to is served by another backend, and a move does not cross backends"
                .to_owned(),
        ));
    }
    let moved = source
        .move_entry(&source_path, &target_path)
        .await
        .map_err(|error| write_failure(&error, "move the entry"))?;
    let version = if moved.is_dir {
        None
    } else {
        etag(source.as_ref(), &target_path, &moved).await?
    };
    out(&entry_of(&to, &moved, version))
}

async fn file_remove(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PathRef { folder, path } = input(value)?;
    let path = below_root(&path, "the entry to remove")?;
    let (engine, base) = mounted(&node, &folder)?;
    let (backend, relative) = resolve(&engine, &base.join(&path));
    let entry = backend
        .metadata(&relative)
        .await
        .map_err(|_| refused("not_found", format!("no entry at {path}")))?;
    backend
        .delete(&entry)
        .await
        .map_err(|error| write_failure(&error, "remove the entry"))?;
    out(&Removed { folder, path })
}

/// The folder write capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let mut all = vec![
        operation::<PathRef, Entry, _, _>(
            node,
            &Declaration {
                name: "file.mkdir",
                title: "Make a directory",
                description: "Create a directory in a folder. Its parent must exist.",
                needed: "data:write",
            },
            CHANGES,
            file_mkdir,
        ),
        operation::<Move, Entry, _, _>(
            node,
            &Declaration {
                name: "file.move",
                title: "Move or rename an entry",
                description: "Move a file or directory to another path of the same backend, or rename it. A move does not cross backends.",
                needed: "data:write",
            },
            CHANGES,
            file_move,
        ),
        operation::<PathRef, Removed, _, _>(
            node,
            &Declaration {
                name: "file.remove",
                title: "Remove a file or directory",
                description: "Delete a file or a directory from a folder, in the backend itself. It asks for confirmation first.",
                needed: "data:write",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            file_remove,
        ),
    ];
    for (contract, _) in &mut all {
        contract.resource = Some("/folder".to_owned());
    }
    all
}

/// `file.mkdir` as text for a terminal.
#[must_use]
pub fn made_text(result: &Value) -> String {
    format!(
        "Created directory {}\n",
        result["path"].as_str().unwrap_or_default()
    )
}

/// `file.move` as text for a terminal.
#[must_use]
pub fn moved_text(result: &Value) -> String {
    format!("Moved to {}\n", result["path"].as_str().unwrap_or_default())
}

/// `file.remove` as text for a terminal.
#[must_use]
pub fn removed_text(result: &Value) -> String {
    format!("Removed {}\n", result["path"].as_str().unwrap_or_default())
}
