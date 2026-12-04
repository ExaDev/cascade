//! The placement pass: bring this node's share of every file in line with the
//! replication policy.
//!
//! Every node runs the same [`place`] over the same targets, so the pass needs
//! no coordinator. What a node knows of its peers is which are connected; it
//! does not read their block stores. So a copy on another machine is counted
//! as present when placement names that machine and it is connected, while a
//! copy on one of this node's store children is checked by reading the child.

use std::path::Path;

use anyhow::Result;
use cascade_config::TargetRole;
use cascade_engine::holdings::{HoldState, HolderBlocks, PathHoldings};
use cascade_engine::replication::{Target, TargetState, place};
use cascade_engine::types::{Change, FileEntry};

use crate::{Child, Inner};

/// What one placement pass did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReconcileReport {
    /// Files this node fetched blocks for because placement names it.
    pub prefetched_files: usize,
    /// Files the pass could not place (a fetch or a copy failed), each logged
    /// with its error; the pass carries on with the rest.
    pub failed_files: Vec<String>,
    /// Bytes those fetches brought in.
    pub prefetched_bytes: u64,
    /// Copies written to store children.
    pub uploaded_files: usize,
    /// Files a cache dropped its blocks of.
    pub evicted_files: usize,
    /// Bytes the cache freed.
    pub evicted_bytes: u64,
    /// Files with fewer live named holders than their policy wants.
    pub under_replicated: Vec<String>,
}

/// Every live file the authority child knows, with its entry.
async fn files(inner: &Inner) -> Result<Vec<(String, FileEntry)>> {
    let (changes, _) = inner.authority()?.backend.changes(None).await?;
    Ok(changes
        .into_iter()
        .filter_map(|change| match change {
            Change::Created(entry) | Change::Updated { new: entry, .. } if !entry.is_dir => Some((
                entry.id.native_id().trim_start_matches('/').to_owned(),
                entry,
            )),
            _ => None,
        })
        .collect())
}

/// Whether `child` holds a copy of `entry` of the same size.
async fn child_holds(child: &Child, path: &str, entry: &FileEntry) -> bool {
    child
        .backend
        .metadata(Path::new(path))
        .await
        .is_ok_and(|held| held.size == entry.size)
}

pub async fn reconcile(inner: &Inner) -> Result<ReconcileReport> {
    let mut report = ReconcileReport::default();
    let mesh = inner
        .mesh()
        .and_then(|m| m.backend.block_holder().map(|h| (m, h)));
    let me = mesh.map(|(_, holder)| holder.holder_id());
    let connected = match mesh {
        Some((_, holder)) => holder.connected_holders().await,
        None => Vec::new(),
    };
    let own = inner.own_target().cloned();
    let live = |target: &Target| -> bool {
        target.device.as_ref().map_or_else(
            || inner.child(&target.name).is_some(),
            |device| me.as_deref() == Some(device.as_str()) || connected.contains(device),
        )
    };
    let state = |target: &Target| TargetState {
        live: live(target),
        used_bytes: 0,
    };
    let files = files(inner).await?;
    for (path, entry) in &files {
        // One file that cannot be fetched or copied must not stop the rest.
        let placed: Result<()> = async {
            let policy = inner.policy.resolve(Path::new(path))?.replication;
            let size = entry.size.unwrap_or(0);
            let placement = place(path, size, &policy, &inner.targets, state);
            if placement.shortfall > 0 {
                report.under_replicated.push(path.clone());
            }
            let named = |name: &str| placement.holders.iter().any(|h| h == name);
            let Some((mesh_child, holder)) = mesh else {
                return Ok(());
            };
            let own_named = own
                .as_ref()
                .is_some_and(|t| t.role == TargetRole::Store && named(&t.name));
            if own_named && holder.holdings(Path::new(path)).await?.state != HoldState::Complete {
                report.prefetched_bytes = report
                    .prefetched_bytes
                    .saturating_add(holder.prefetch(Path::new(path)).await?);
                report.prefetched_files += 1;
            }
            // The first live machine placement names copies the file to named
            // store children; with no live machine named, the connected node with
            // the lowest device id that holds it does.
            let complete = holder.holdings(Path::new(path)).await?.state == HoldState::Complete;
            let first_machine = placement.holders.iter().find_map(|name| {
                inner
                    .targets
                    .iter()
                    .find(|t| &t.name == name && t.device.is_some() && live(t))
            });
            let uploader = first_machine.map_or_else(
                || {
                    me.as_deref()
                        .is_some_and(|me| connected.iter().all(|peer| peer.as_str() > me))
                },
                |target| target.device.as_deref() == me.as_deref(),
            );
            if complete && uploader {
                for child in inner
                    .children
                    .iter()
                    .filter(|c| c.target.is_some() && named(&c.name))
                {
                    if !child_holds(child, path, entry).await {
                        let data = mesh_child.backend.download(entry).await?;
                        child
                            .backend
                            .upload(Path::new(path), &data, &child.parent_id(Path::new(path)))
                            .await?;
                        report.uploaded_files += 1;
                    }
                }
            }
            Ok(())
        }
        .await;
        if let Err(error) = placed {
            tracing::warn!(target: "cascade::backend::composite", path = %path, error = %format!("{error:#}"), "placement of a file failed");
            report.failed_files.push(path.clone());
        }
    }
    if let (Some(own), Some((_, holder))) = (&own, mesh)
        && own.role == TargetRole::Cache
    {
        evict_cache(inner, own, holder, &files, &state, &mut report).await?;
    }
    Ok(report)
}

/// Drop a cache's least recently read files until it is within its capacity,
/// skipping any file whose confirmed copies elsewhere are below `min_copies`.
async fn evict_cache(
    inner: &Inner,
    own: &Target,
    holder: &dyn cascade_engine::holdings::BlockHolder,
    files: &[(String, FileEntry)],
    state: &(impl Fn(&Target) -> TargetState + Sync),
    report: &mut ReconcileReport,
) -> Result<()> {
    let Some(capacity) = own.capacity else {
        return Ok(());
    };
    let mut held: Vec<(u64, &str, &FileEntry, u64)> = Vec::new();
    let mut total = 0u64;
    let last_read = inner.last_read.lock().await.clone();
    for (path, entry) in files {
        let blocks = holder.holdings(Path::new(path)).await?;
        if blocks.held_blocks == 0 || blocks.total_blocks == 0 {
            continue;
        }
        let bytes =
            entry.size.unwrap_or(0).saturating_mul(blocks.held_blocks) / blocks.total_blocks;
        total = total.saturating_add(bytes);
        held.push((
            last_read.get(path).copied().unwrap_or(0),
            path,
            entry,
            bytes,
        ));
    }
    held.sort_by_key(|(tick, path, _, _)| (*tick, *path));
    for (_, path, entry, _) in held {
        if total <= capacity {
            break;
        }
        let policy = inner.policy.resolve(Path::new(path))?.replication;
        let placement = place(
            path,
            entry.size.unwrap_or(0),
            &policy,
            &inner.targets,
            state,
        );
        let mut confirmed = 0usize;
        for name in &placement.holders {
            let Some(target) = inner.targets.iter().find(|t| &t.name == name) else {
                continue;
            };
            let present = match inner.child(name) {
                Some(child) => child_holds(child, path, entry).await,
                None => target.device.is_some() && name != &own.name && state(target).live,
            };
            if present {
                confirmed += 1;
            }
        }
        if confirmed < usize::try_from(policy.min_copies).unwrap_or(usize::MAX) {
            continue;
        }
        let freed = holder.evict(Path::new(path)).await?;
        total = total.saturating_sub(freed);
        report.evicted_files += 1;
        report.evicted_bytes = report.evicted_bytes.saturating_add(freed);
    }
    Ok(())
}

/// The composite's answer to the verification query: this node's blocks of
/// `path` (named after its machine target when it has one) and each store
/// child holding it, with the copies the policy requires.
pub async fn holdings(inner: &Inner, path: &Path) -> Result<PathHoldings> {
    let key = path.to_string_lossy().trim_start_matches('/').to_owned();
    let mut holders: Vec<HolderBlocks> = Vec::new();
    if let Some(holder) = inner.mesh().and_then(|m| m.backend.block_holder())
        && let Ok(mut own) = holder.holdings(path).await
    {
        if let Some(target) = inner.own_target() {
            own.holder.clone_from(&target.name);
        }
        holders.push(own);
    }
    for child in inner.children.iter().filter(|c| c.target.is_some()) {
        if let Ok(entry) = child.backend.metadata(path).await {
            holders.push(HolderBlocks::whole_object(child.name.clone(), entry.hash));
        }
    }
    if holders.is_empty() {
        return Err(cascade_engine::backend::BackendError::NotFound(key).into());
    }
    let policy = inner.policy.resolve(path)?.replication;
    Ok(PathHoldings {
        path: key,
        holders,
        required_copies: Some(policy.min_copies),
    })
}
