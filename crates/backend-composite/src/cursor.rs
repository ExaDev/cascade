//! The merged change feed: every child's changes under one cursor.
//!
//! The cursor is a JSON object mapping each child's name to that child's own
//! cursor. A child missing from the map (one added since the cursor was
//! issued) is read from the start; an entry for a child that is gone is
//! dropped. Each change is reported once per path: the authority child's
//! changes as they come, another child's only for a path the authority does
//! not know, so a replica landing on a store child is not a new file. A child
//! other than the authority that cannot answer keeps its cursor and the rest
//! are reported without it.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result};
use cascade_engine::types::{Change, Cursor, FileEntry};

use crate::Inner;

fn path_of(change: &Change) -> &str {
    let entry = match change {
        Change::Created(entry)
        | Change::Deleted(entry)
        | Change::Updated { new: entry, .. }
        | Change::Moved { to: entry, .. } => entry,
    };
    native_path(entry)
}

fn native_path(entry: &FileEntry) -> &str {
    entry.id.native_id().trim_start_matches('/')
}

fn remap(inner: &Inner, change: Change) -> Change {
    let path = path_of(&change).to_owned();
    let map = |entry: &FileEntry| inner.entry(&path, entry);
    match change {
        Change::Created(entry) => Change::Created(map(&entry)),
        Change::Deleted(entry) => Change::Deleted(map(&entry)),
        Change::Updated { old, new } => Change::Updated {
            old: map(&old),
            new: map(&new),
        },
        Change::Moved { from, to } => Change::Moved {
            from: inner.entry(native_path(&from), &from),
            to: map(&to),
        },
    }
}

pub async fn merged_changes(
    inner: &Inner,
    cursor: Option<&Cursor>,
) -> Result<(Vec<Change>, Cursor)> {
    let previous: BTreeMap<String, String> = match cursor {
        Some(cursor) => serde_json::from_str(&cursor.0).with_context(|| {
            format!(
                "composite {} cursor is not a map of child cursors",
                inner.id
            )
        })?,
        None => BTreeMap::new(),
    };
    let authority = inner.authority()?;
    let mut next = BTreeMap::new();
    let mut changes = Vec::new();
    let mut reported: HashSet<String> = HashSet::new();
    // The authority first, so its view of a path wins.
    let ordered = std::iter::once(authority)
        .chain(inner.children.iter().filter(|c| c.name != authority.name));
    for child in ordered {
        let since = previous.get(&child.name).map(|c| Cursor(c.clone()));
        let (child_changes, child_cursor) = match child.backend.changes(since.as_ref()).await {
            Ok(polled) => polled,
            // The authority's view decides every path, so the feed cannot go
            // on without it. Any other child that cannot answer keeps its
            // cursor and is read from there next poll, so one unreachable
            // store does not hold back the changes of the rest.
            Err(error) if child.name != authority.name => {
                tracing::warn!(
                    composite = %inner.id,
                    child = %child.name,
                    error = %format!("{error:#}"),
                    "child changes unavailable; read again from its cursor next poll"
                );
                if let Some(kept) = previous.get(&child.name) {
                    next.insert(child.name.clone(), kept.clone());
                }
                continue;
            }
            Err(error) => {
                return Err(error.context(format!("changes from child {}", child.name)));
            }
        };
        next.insert(child.name.clone(), child_cursor.0);
        for change in child_changes {
            let path = path_of(&change).to_owned();
            if reported.contains(&path) {
                continue;
            }
            if child.name != authority.name
                && authority.backend.metadata(Path::new(&path)).await.is_ok()
            {
                continue;
            }
            reported.insert(path);
            changes.push(remap(inner, change));
        }
    }
    Ok((changes, Cursor(serde_json::to_string(&next)?)))
}
