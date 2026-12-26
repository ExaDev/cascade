//! Reading a folder: its entries, where its blocks are held, and how well its copies are placed.
//!
//! A folder is a mounted backend, named by its folder id: a peer-to-peer backend's `p2p-<name>`, any other backend's own id. The caller names the folder in the request's `folder` field, which is the resource the authoriser checks, so a device that holds `status:read` over one folder reads that folder alone.

use crate::{
    Declaration, act_query,
    grants::{input, out, refused},
    node::Node,
    schema::Failure,
};
use cascade_engine::{
    backend::{Backend, mount_prefix_from_str},
    commit::CommitError,
    holdings::{HolderBlocks, ReplicationStatus},
    types::FileEntry as EngineEntry,
    vfs::tree::{merge_listing, resolve_listing_native_id},
};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// The most entries a page holds, and the number it holds when the request names none.
const DEFAULT_PAGE: usize = 50;
const MAX_PAGE: usize = 200;

/// A folder to read.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderRef {
    /// The folder id `backend.list` shows.
    #[schemars(length(min = 1))]
    pub folder: String,
}

/// A directory of a folder to list.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Children {
    /// The folder id `backend.list` shows.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// The directory within the folder. The folder's root when left out.
    #[serde(default)]
    pub path: String,
    /// How many entries to return, at most 200 and 50 when left out.
    #[serde(default)]
    pub limit: Option<usize>,
    /// The `next_cursor` of the previous page.
    #[serde(default)]
    pub cursor: Option<String>,
}

/// A path within a folder.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PathRef {
    /// The folder id `backend.list` shows.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// The path within the folder.
    pub path: String,
}

/// A search of one folder's root.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    /// The folder id `backend.list` shows.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// A substring of the entry's name, matched without regard to case.
    pub query: String,
    /// How many entries to return, at most 200 and 50 when left out.
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Whether an entry is a file or a directory.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    File,
    Dir,
}

/// One directory entry, or one file's metadata.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Entry {
    /// The id the node addresses the entry by, where it has one: the browser node lists a directory by passing its id as the folder. Absent on a node that addresses entries by folder and path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The entry's own name.
    pub name: String,
    /// Its path within the folder.
    pub path: String,
    pub kind: EntryKind,
    /// The size in bytes. A directory has none, and neither has a file its backend records no size for.
    pub size: Option<u64>,
    /// When it was last modified, as RFC 3339, when known.
    pub mtime: Option<String>,
    /// The version a conditional write names, when known.
    pub etag: Option<String>,
}

/// A page of a directory.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FolderChildren {
    pub folder: String,
    pub path: String,
    pub entries: Vec<Entry>,
    /// The cursor of the next page, or nothing when this was the last.
    pub next_cursor: Option<String>,
}

/// The entries of a folder that match a search.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct SearchResults {
    pub folder: String,
    pub query: String,
    pub entries: Vec<Entry>,
}

/// Which holders have which blocks of a file, and whether that meets the folder's replication policy.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Holdings {
    pub path: String,
    /// One entry per holder the node can see.
    pub holders: Vec<HolderBlocks>,
    /// How many holders that are not caches have every block.
    pub complete_holders: usize,
    /// The fewest copies any block has on holders that are not caches. It is more than `complete_holders` when the file is spread over several holders by block range.
    pub fewest_copies: usize,
    /// The copies of every block the replication policy requires, when one applies.
    pub required_copies: Option<u32>,
    /// Some block has fewer copies than the policy requires.
    pub degraded: bool,
}

/// The backend mounted as `folder` and the prefix it is mounted at in the tree.
pub(crate) fn mounted(
    node: &Node,
    folder: &str,
) -> Result<(Arc<cascade_engine::engine::NativeEngine>, PathBuf), Failure> {
    let engine = node.engine()?;
    let records = engine
        .db()
        .list_backends()
        .map_err(|e| Failure::store(&e))?;
    let prefix = records
        .into_iter()
        .find(|record| record.id == folder)
        .map(|record| {
            record
                .mount_path
                .as_deref()
                .map_or_else(|| PathBuf::from(&record.id), mount_prefix_from_str)
        })
        .ok_or_else(|| {
            refused(
                "not_found",
                format!("no folder with id `{folder}` is registered"),
            )
        })?;
    Ok((engine, prefix))
}

/// The backend serving `path` and the path relative to it, with the tree's lock released before anything is awaited.
pub(crate) fn resolve(
    engine: &cascade_engine::engine::NativeEngine,
    path: &Path,
) -> (Arc<dyn Backend>, PathBuf) {
    let vfs = engine.vfs();
    let tree = vfs
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (backend, relative) = tree.resolve(path);
    (backend.clone(), relative)
}

pub(crate) fn entry_of(path: &str, entry: &EngineEntry, etag: Option<String>) -> Entry {
    Entry {
        id: None,
        name: entry.name.clone(),
        path: path.to_owned(),
        kind: if entry.is_dir {
            EntryKind::Dir
        } else {
            EntryKind::File
        },
        size: entry.size,
        mtime: entry
            .mod_time
            .map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
        etag,
    }
}

/// The version a conditional write names: the backend's committed version when it reports one, otherwise the content hash. The quotes a backend's version carries are left off.
pub(crate) async fn etag(
    backend: &dyn Backend,
    relative: &Path,
    entry: &EngineEntry,
) -> Result<Option<String>, Failure> {
    match backend.committed_version(relative).await {
        Ok(Some(version)) => Ok(Some(version.as_str().trim_matches('"').to_owned())),
        Ok(None) => Ok(entry.hash.clone()),
        Err(error)
            if matches!(
                error.downcast_ref::<CommitError>(),
                Some(CommitError::Unsupported { .. })
            ) =>
        {
            Ok(entry.hash.clone())
        }
        Err(error) => Err(refused(
            "store",
            format!("could not read the file version: {error}"),
        )),
    }
}

/// Every entry of a directory, sorted by name: what its backend lists, merged with the mounts beneath it as the mounted tree itself does.
pub(crate) async fn list(
    engine: &cascade_engine::engine::NativeEngine,
    base: &Path,
    sub_path: &str,
) -> Result<Vec<(String, bool, Option<u64>)>, Failure> {
    let path = base.join(sub_path.trim_start_matches('/'));
    let (backend, backend_path, mounts) = {
        let vfs = engine.vfs();
        let tree = vfs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        tree.resolve_listing(&path)
            .map_err(|e| refused("invalid_input", format!("{e:#}")))?
    };
    let store = |e: anyhow::Error| refused("store", format!("could not list directory: {e}"));
    let native_id = resolve_listing_native_id(backend.as_ref(), &backend_path)
        .await
        .map_err(store)?;
    let children = backend.list_children(&native_id).await.map_err(store)?;
    let mut entries: Vec<_> = merge_listing(children, &mounts)
        .into_iter()
        .map(|entry| (entry.name, entry.is_dir, entry.size))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(entries)
}

fn listed_entry(sub_path: &str, (name, is_dir, size): &(String, bool, Option<u64>)) -> Entry {
    let path = if sub_path.is_empty() {
        name.clone()
    } else {
        format!("{}/{name}", sub_path.trim_end_matches('/'))
    };
    Entry {
        id: None,
        name: name.clone(),
        path,
        kind: if *is_dir {
            EntryKind::Dir
        } else {
            EntryKind::File
        },
        size: *size,
        mtime: None,
        etag: None,
    }
}

async fn folder_children(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Children {
        folder,
        path,
        limit,
        cursor,
    } = input(value)?;
    let (engine, base) = mounted(&node, &folder)?;
    let offset = cursor
        .as_deref()
        .map(|cursor| {
            cursor
                .parse::<usize>()
                .map_err(|_| refused("invalid_input", "malformed pagination cursor".to_owned()))
        })
        .transpose()?
        .unwrap_or(0);
    let limit = limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let all = list(&engine, &base, &path).await?;
    let entries: Vec<Entry> = all
        .iter()
        .skip(offset)
        .take(limit)
        .map(|entry| listed_entry(&path, entry))
        .collect();
    let next = offset.saturating_add(entries.len());
    out(&FolderChildren {
        folder,
        path,
        next_cursor: (next < all.len()).then(|| next.to_string()),
        entries,
    })
}

async fn folder_entry(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PathRef { folder, path } = input(value)?;
    let (engine, base) = mounted(&node, &folder)?;
    let (backend, relative) = resolve(&engine, &base.join(path.trim_start_matches('/')));
    let entry = backend
        .metadata(&relative)
        .await
        .map_err(|_| refused("not_found", format!("no entry at {path}")))?;
    let etag = if entry.is_dir {
        None
    } else {
        etag(backend.as_ref(), &relative, &entry).await?
    };
    out(&entry_of(&path, &entry, etag))
}

async fn folder_search(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Search {
        folder,
        query,
        limit,
    } = input(value)?;
    let (engine, base) = mounted(&node, &folder)?;
    let needle = query.to_lowercase();
    let limit = limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let entries = list(&engine, &base, "")
        .await?
        .iter()
        .filter(|(name, ..)| name.to_lowercase().contains(&needle))
        .take(limit)
        .map(|entry| listed_entry("", entry))
        .collect();
    out(&SearchResults {
        folder,
        query,
        entries,
    })
}

async fn folder_holdings(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PathRef { folder, path } = input(value)?;
    let (engine, base) = mounted(&node, &folder)?;
    let (backend, relative) = resolve(&engine, &base.join(path.trim_start_matches('/')));
    let holdings = backend
        .path_holdings(&relative)
        .await
        .map_err(|_| refused("not_found", format!("no entry at {path}")))?;
    out(&Holdings {
        complete_holders: holdings.complete_holders(),
        fewest_copies: holdings.fewest_copies(),
        degraded: holdings.degraded(),
        path: holdings.path,
        holders: holdings.holders,
        required_copies: holdings.required_copies,
    })
}

async fn folder_replication(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let FolderRef { folder } = input(value)?;
    let (engine, base) = mounted(&node, &folder)?;
    let (backend, _) = resolve(&engine, &base);
    let status: ReplicationStatus = backend.replication_status().ok_or_else(|| {
        refused(
            "not_found",
            format!("{folder} has no replication status: its backend places no copies or has not run a placement pass"),
        )
    })?;
    out(&status)
}

/// The folder read capabilities with their handlers. Each names the folder in its `folder` input, which is the resource the authoriser checks.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let mut all = vec![
        act_query::<Children, FolderChildren, _, _>(
            node,
            &Declaration {
                name: "folder.children",
                title: "List a folder's directory",
                description: "The entries of one directory of a folder, a page at a time, sorted by name.",
                needed: "status:read",
            },
            folder_children,
        ),
        act_query::<PathRef, Entry, _, _>(
            node,
            &Declaration {
                name: "folder.entry",
                title: "A folder entry's metadata",
                description: "One file's or directory's metadata, with the version a conditional write names.",
                needed: "status:read",
            },
            folder_entry,
        ),
        act_query::<Search, SearchResults, _, _>(
            node,
            &Declaration {
                name: "folder.search",
                title: "Search a folder by name",
                description: "The entries of a folder's root whose name contains the query, without regard to case.",
                needed: "status:read",
            },
            folder_search,
        ),
        act_query::<PathRef, Holdings, _, _>(
            node,
            &Declaration {
                name: "folder.holdings",
                title: "Where a file's blocks are held",
                description: "Which holders have which blocks of a file and whether that meets the folder's replication policy, answered from indexes without reading the file.",
                needed: "status:read",
            },
            folder_holdings,
        ),
        act_query::<FolderRef, ReplicationStatus, _, _>(
            node,
            &Declaration {
                name: "folder.replication",
                title: "A folder's verified replication",
                description: "The verified copy counts of the folder's last placement pass: files meeting the minimum, how many are placed by block range because too few targets have room for them whole, how many are under-replicated, the first of those by path with their verified and pending holders, and the targets placement passed over. It fails when the folder's backend places no copies or has not yet run a pass.",
                needed: "status:read",
            },
            folder_replication,
        ),
    ];
    for (contract, _) in &mut all {
        contract.resource = Some("/folder".to_owned());
    }
    all
}

/// `folder.children` as text for a terminal.
#[must_use]
pub fn children_text(result: &Value) -> String {
    let entries = result["entries"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if entries.is_empty() {
        return "(empty)".to_owned();
    }
    entries
        .iter()
        .map(|entry| {
            format!(
                "{} {}",
                if entry["kind"] == "dir" { "d" } else { "-" },
                entry["name"].as_str().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
