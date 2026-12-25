//! The placement pass: bring this node's share of every file in line with the
//! replication policy, and count the copies that are verified.
//!
//! Every node runs the same [`place`] over the same targets, so the pass needs
//! no coordinator. A copy counts only when it is verified: this node's own
//! blocks read from its store, a store child's copy read from the child, and a
//! machine target's copy once that machine has answered the holdings exchange
//! with every block of the version this node holds (see [`crate::verify`]).
//! A named machine that stops confirming copies is treated as down for the
//! files it owes, so placement names the next-ranked target instead.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use anyhow::Result;
use cascade_config::TargetRole;
use cascade_engine::holdings::{
    BlockHolder, HoldState, HolderBlocks, MAX_LISTED_UNDER_REPLICATED, PathHoldings, PeerHoldings,
    ReplicationStatus, StorageBudget, UnderReplicated,
};
use cascade_engine::replication::{
    Placement, ReplicationPolicy, Target, TargetState, infer_zones, place,
};
use cascade_engine::types::{Change, FileEntry};

use crate::verify::Ledger;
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
    /// The verified copy counts the pass found before it fetched or copied
    /// anything: files under `min_copies` with each one's verified and
    /// pending holders, and the targets that stopped confirming copies.
    pub replication: ReplicationStatus,
}

/// How many files a pass examines before it lets other tasks run.
const FILES_PER_YIELD: usize = 256;

/// Give up the worker thread every [`FILES_PER_YIELD`]th file, so that a pass over a large store does not hold up the requests sharing it.
async fn yield_between(index: usize) {
    if index % FILES_PER_YIELD == FILES_PER_YIELD - 1 {
        tokio::task::yield_now().await;
    }
}

/// Every live file the authority child knows, with its entry.
async fn files(inner: &Inner) -> Result<Vec<(String, FileEntry)>> {
    let (changes, _) = inner.authority()?.backend.changes(None).await?;
    // A feed read while the store is written can name a path twice; its later state is the one that stands.
    let mut files = BTreeMap::new();
    for change in changes {
        let (entry, live) = match change {
            Change::Created(entry) | Change::Updated { new: entry, .. } => (entry, true),
            Change::Deleted(entry) => (entry, false),
            Change::Moved { from, to } => {
                files.remove(from.id.native_id().trim_start_matches('/'));
                (to, true)
            }
        };
        let path = entry.id.native_id().trim_start_matches('/').to_owned();
        if live && !entry.is_dir {
            files.insert(path, entry);
        } else {
            files.remove(&path);
        }
    }
    Ok(files.into_iter().collect())
}

/// Whether `child` holds a copy of `entry` of the same size.
async fn child_holds(child: &Child, path: &str, entry: &FileEntry) -> bool {
    child
        .backend
        .metadata(Path::new(path))
        .await
        .is_ok_and(|held| held.size == entry.size)
}

/// [`place`] with every target `stalled` names for the file treated as down,
/// so the next-ranked live target is named in its place. A stalled
/// `must_hold` target stays named (it still owes its copy) and counts towards
/// the shortfall, and the copies the policy wants are filled from the ranking
/// without it.
fn place_verified(
    path: &str,
    size: u64,
    policy: &ReplicationPolicy,
    targets: &[Target],
    budgets: &HashMap<String, u64>,
    live: &impl Fn(&Target) -> bool,
    stalled: &impl Fn(&str) -> bool,
) -> Placement {
    let state = |t: &Target| TargetState {
        live: live(t) && !stalled(&t.name),
        used_bytes: 0,
        budget_bytes: budgets.get(&t.name).copied(),
    };
    let owed: Vec<String> = policy
        .must_hold
        .iter()
        .filter(|name| stalled(name))
        .cloned()
        .collect();
    if owed.is_empty() {
        return place(path, size, policy, targets, state);
    }
    let mut relaxed = policy.clone();
    relaxed.must_hold.retain(|name| !owed.contains(name));
    let mut placement = place(path, size, &relaxed, targets, state);
    placement.shortfall += owed.len();
    placement.holders.splice(0..0, owed);
    placement
}

/// The holders a file keeps when its verified copies already meet what its
/// policy wants and none it must hold is missing: exactly those copies, so a
/// placement that now names other targets (figures moved across a band edge,
/// or two nodes read them at different moments) never adds a copy for it.
/// `None` while the file is short of copies or of a required one.
fn settled_holders(
    verified: &[String],
    wanted: usize,
    missing_required: bool,
) -> Option<Vec<String>> {
    (!missing_required && verified.len() >= wanted).then(|| verified.to_vec())
}

/// One file's plan for this pass.
struct Plan<'a> {
    path: &'a str,
    entry: &'a FileEntry,
    placement: Placement,
    /// Machine targets other than this node with a verified copy.
    verified_peers: Vec<String>,
}

/// The verification half of a pass: ask every machine target that placement
/// names (or named before it stalled) about the files it owes, then plan each
/// file and count its verified copies.
async fn plan<'a>(
    inner: &Inner,
    targets: &[Target],
    holder: Option<&dyn BlockHolder>,
    me: Option<&str>,
    connected: &[String],
    budgets: &HashMap<String, u64>,
    files: &'a [(String, FileEntry)],
) -> Result<(Vec<Plan<'a>>, ReplicationStatus)> {
    let live = |target: &Target| -> bool {
        target.device.as_ref().map_or_else(
            || inner.child(&target.name).is_some(),
            |device| me == Some(device.as_str()) || connected.contains(device),
        )
    };
    let peer = |name: &str| -> Option<&Target> {
        inner.targets.iter().find(|t| {
            t.name == name
                && t.role == TargetRole::Store
                && t.device
                    .as_deref()
                    .is_some_and(|d| me != Some(d) && connected.iter().any(|c| c == d))
        })
    };
    // A path's policy is its directory's, so each directory is resolved once.
    let mut directories = HashMap::new();
    let mut policies = Vec::with_capacity(files.len());
    for (index, (path, _)) in files.iter().enumerate() {
        let parent = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
        let policy = match directories.entry(parent) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(new) => new.insert(inner.policy.resolve(Path::new(path))?.replication),
        };
        policies.push(policy.clone());
        yield_between(index).await;
    }
    // Who to ask about what, decided under the ledger as it stood.
    let asks: HashMap<String, Vec<String>> = {
        let mut ledger = lock(&inner.ledger);
        ledger.begin_pass();
        let live_paths: HashSet<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        ledger.retain_paths(|p| live_paths.contains(p));
        for target in &inner.targets {
            if target
                .device
                .as_deref()
                .is_some_and(|d| me != Some(d) && !connected.iter().any(|c| c == d))
            {
                ledger.disconnected(&target.name);
            }
        }
        let mut asks: HashMap<String, Vec<String>> = HashMap::new();
        for ((path, entry), policy) in files.iter().zip(&policies) {
            let size = entry.size.unwrap_or(0);
            let base = place_verified(path, size, policy, targets, budgets, &live, &|_| false);
            let now = place_verified(path, size, policy, targets, budgets, &live, &|t| {
                ledger.stalled(t, path)
            });
            let named: HashSet<&String> = base.holders.iter().chain(&now.holders).collect();
            for name in named {
                if peer(name).is_some() && ledger.due(name) {
                    asks.entry(name.clone()).or_default().push(path.clone());
                }
            }
        }
        asks
    };
    let mut answers: Vec<(String, Vec<String>, PeerHoldings)> = Vec::new();
    if let Some(holder) = holder {
        for (name, paths) in asks {
            let Some(device) = peer(&name).and_then(|t| t.device.clone()) else {
                continue;
            };
            let answer = holder.peer_holdings(&device, &paths).await?;
            answers.push((name, paths, answer));
        }
    }
    // What the ledger says of each file, taken under its lock, which is never
    // held across an await.
    let mut status = ReplicationStatus {
        files: files.len(),
        budgets: budgets.iter().map(|(t, b)| (t.clone(), *b)).collect(),
        zones: targets
            .iter()
            .filter_map(|t| Some((t.name.clone(), t.zone.clone()?)))
            .collect(),
        ..ReplicationStatus::default()
    };
    let mut seen: Vec<(Placement, Placement, Vec<HolderBlocks>)> = Vec::with_capacity(files.len());
    let mut causes: HashMap<String, String> = HashMap::new();
    {
        let mut ledger = lock(&inner.ledger);
        for (name, paths, answer) in answers {
            ledger.observe(&name, &paths, answer);
        }
        status.pass = ledger.pass;
        status.stalled_targets = ledger.stalled_targets();
        for target in &inner.targets {
            if let Some(cause) = ledger.cause(&target.name) {
                causes.insert(target.name.clone(), cause.to_owned());
            }
        }
        for ((path, entry), policy) in files.iter().zip(&policies) {
            let size = entry.size.unwrap_or(0);
            let base = place_verified(path, size, policy, targets, budgets, &live, &|_| false);
            let placement = place_verified(path, size, policy, targets, budgets, &live, &|t| {
                ledger.stalled(t, path)
            });
            if placement.holders != base.holders {
                status.promoted_files += 1;
            }
            seen.push((base, placement, ledger.copies(path).to_vec()));
        }
    }
    let mut plans = Vec::with_capacity(files.len());
    let own = inner.own_target();
    for (index, (((path, entry), policy), (base, mut placement, copies))) in
        files.iter().zip(&policies).zip(seen).enumerate()
    {
        yield_between(index).await;
        let verified_peers: Vec<String> = copies
            .iter()
            .filter(|h| h.state == HoldState::Complete && peer(&h.holder).is_some())
            .map(|h| h.holder.clone())
            .collect();
        let mut verified = verified_peers.clone();
        let own_blocks = if let (Some(holder), Some(own)) = (holder, own) {
            let mut blocks = holder.holdings(Path::new(path)).await?;
            blocks.holder.clone_from(&own.name);
            if own.role == TargetRole::Store && blocks.state == HoldState::Complete {
                verified.push(own.name.clone());
            }
            Some(blocks)
        } else {
            None
        };
        for child in inner.children.iter().filter(|c| {
            c.target
                .as_ref()
                .is_some_and(|t| t.role == TargetRole::Store)
        }) {
            if child_holds(child, path, entry).await {
                verified.push(child.name.clone());
            }
        }
        let required = usize::try_from(policy.min_copies).unwrap_or(usize::MAX);
        let missing_required = policy.must_hold.iter().any(|n| !verified.contains(n));
        let missing_zones = policy.zones_short(&verified, targets);
        let settled =
            settled_holders(&verified, policy.wanted_copies(), missing_required).map(|held| {
                // Copies short only of zones are all kept, and one is added for
                // each missing zone placement can name.
                policy.spread(&held, &placement.holders, targets)
            });
        if verified.len() >= required {
            status.met_min_copies += 1;
        }
        let short = verified.len() < required || missing_required || missing_zones > 0;
        if short {
            status.under_replicated_files += 1;
        }
        // Only the listed files are described: the status must not grow with
        // the number of files.
        if short && status.under_replicated.len() < MAX_LISTED_UNDER_REPLICATED {
            // Every target named now or before a stall, so a passed-over
            // target stays listed with its cause.
            let pending = placement
                .holders
                .iter()
                .chain(
                    base.holders
                        .iter()
                        .filter(|n| !placement.holders.contains(n)),
                )
                .filter(|name| !verified.contains(name))
                .map(|name| pending_copy(name, &copies, &causes, own_blocks.as_ref(), &live, inner))
                .collect();
            status.under_replicated.push(UnderReplicated {
                path: path.clone(),
                required_copies: policy.min_copies,
                required_zones: policy.min_zones,
                missing_zones,
                verified,
                pending,
            });
        }
        // A file that already holds the copies its policy wants stays where
        // it is: figures drifting across a band edge, or two nodes reading
        // them at different moments, never name a further target for it.
        if let Some(held) = settled {
            placement.shortfall = policy.zones_short(&held, targets);
            placement.holders = held;
        }
        plans.push(Plan {
            path,
            entry,
            placement,
            verified_peers,
        });
    }
    Ok((plans, status))
}

/// What a named target that has not confirmed its copy has so far, and why.
fn pending_copy(
    name: &str,
    copies: &[HolderBlocks],
    causes: &HashMap<String, String>,
    own: Option<&HolderBlocks>,
    live: &impl Fn(&Target) -> bool,
    inner: &Inner,
) -> HolderBlocks {
    if let Some(own) = own.filter(|o| o.holder == name) {
        return own.clone();
    }
    if let Some(held) = copies.iter().find(|h| h.holder == name) {
        return held.clone();
    }
    let target = inner.targets.iter().find(|t| t.name == name);
    let cause = match target {
        Some(t) if !live(t) => "not reachable".to_owned(),
        Some(t) if t.device.is_none() => "not copied yet".to_owned(),
        _ => causes
            .get(name)
            .cloned()
            .unwrap_or_else(|| "not answered yet".to_owned()),
    };
    HolderBlocks {
        holder: name.to_owned(),
        total_blocks: 0,
        held_blocks: 0,
        missing_blocks: Vec::new(),
        state: HoldState::Streaming,
        version: None,
        error: Some(cause),
        cache: false,
    }
}

fn lock(ledger: &std::sync::Mutex<Ledger>) -> std::sync::MutexGuard<'_, Ledger> {
    ledger
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// What each store target can hold, as the weight placement shares copies by:
/// a machine target's own report (this node reads its disk, a connected peer
/// is asked), banded so a drifting figure does not move files, and a target
/// that reports nothing (a cloud store) by its declared capacity. A machine
/// that cannot be asked this pass keeps the figure it last had in `last`, and
/// one that never reported is left out. While any store target is left out
/// placement shares copies evenly, as it did before budgets existed.
async fn target_budgets(
    targets: &[Target],
    holder: Option<&dyn BlockHolder>,
    me: Option<&str>,
    connected: &[String],
    last: &HashMap<String, u64>,
) -> HashMap<String, u64> {
    let mut budgets = HashMap::new();
    for target in targets.iter().filter(|t| t.role == TargetRole::Store) {
        let weight = match (target.device.as_deref(), holder) {
            (Some(device), Some(holder)) if me == Some(device) => holder
                .own_budget()
                .await
                .ok()
                .map(StorageBudget::weight)
                .or_else(|| last.get(&target.name).copied()),
            (Some(device), Some(holder)) if connected.iter().any(|c| c == device) => holder
                .peer_budget(device)
                .await
                .ok()
                .map(StorageBudget::weight)
                .or_else(|| last.get(&target.name).copied()),
            (Some(_), _) => None,
            (None, _) => target.capacity,
        };
        if let Some(weight) = weight {
            budgets.insert(target.name.clone(), weight);
        }
    }
    budgets
}

/// The targets with the zone each undeclared machine's local link implies,
/// after asking this node and every connected machine what it hears.
async fn zoned_targets(
    inner: &Inner,
    holder: Option<&dyn BlockHolder>,
    me: Option<&str>,
    connected: &[String],
) -> Vec<Target> {
    let mut answers = Vec::new();
    if let Some(holder) = holder {
        for device in inner.targets.iter().filter_map(|t| t.device.as_deref()) {
            let answer = if me == Some(device) {
                Ok(holder.own_neighbours().await)
            } else if connected.iter().any(|c| c == device) {
                holder.peer_neighbours(device).await
            } else {
                continue;
            };
            answers.push((device.to_owned(), answer));
        }
    }
    let mut neighbours = inner
        .neighbours
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (device, answer) in answers {
        // A machine that cannot tell (it has just started) or did not answer
        // keeps what it said before.
        if let Ok(Some(heard)) = answer {
            neighbours.insert(device, heard);
        }
    }
    infer_zones(&inner.targets, &neighbours)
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
    let files = files(inner).await?;
    let last = inner
        .budgets
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let budgets = target_budgets(
        &inner.targets,
        mesh.map(|(_, h)| h),
        me.as_deref(),
        &connected,
        &last,
    )
    .await;
    budgets.clone_into(
        &mut inner
            .budgets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    let targets = zoned_targets(inner, mesh.map(|(_, h)| h), me.as_deref(), &connected).await;
    let (plans, status) = plan(
        inner,
        &targets,
        mesh.map(|(_, h)| h),
        me.as_deref(),
        &connected,
        &budgets,
        &files,
    )
    .await?;
    publish(inner, &status);
    report.replication = status;
    for plan in &plans {
        let (path, entry) = (plan.path, plan.entry);
        // One file that cannot be fetched or copied must not stop the rest.
        let placed: Result<()> = async {
            let named = |name: &str| plan.placement.holders.iter().any(|h| h == name);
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
            let first_machine = plan.placement.holders.iter().find_map(|name| {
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
            report.failed_files.push(path.to_owned());
        }
    }
    if let (Some(own), Some((_, holder))) = (&own, mesh)
        && own.role == TargetRole::Cache
    {
        evict_cache(inner, &targets, own, holder, &plans, &mut report).await?;
    }
    Ok(report)
}

/// Keep `status` as the backend's last replication status, logging when the
/// set of under-replicated files changes size.
fn publish(inner: &Inner, status: &ReplicationStatus) {
    let mut last = inner
        .replication
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let before = last.as_ref().map(|s| s.under_replicated_files);
    if before != Some(status.under_replicated_files) {
        tracing::info!(
            target: "cascade::backend::composite",
            files = status.files,
            met_min_copies = status.met_min_copies,
            under_replicated = status.under_replicated_files,
            stalled_targets = status.stalled_targets.len(),
            promoted_files = status.promoted_files,
            "verified replication changed"
        );
    }
    *last = Some(status.clone());
    // Outside the lock, since a watcher reads the status when it wakes.
    drop(last);
    inner.replication_observers.notify();
}

/// Drop a cache's least recently read files until it is within its capacity,
/// skipping any file whose verified copies elsewhere are below `min_copies`
/// or `min_zones`.
async fn evict_cache(
    inner: &Inner,
    targets: &[Target],
    own: &Target,
    holder: &dyn BlockHolder,
    plans: &[Plan<'_>],
    report: &mut ReconcileReport,
) -> Result<()> {
    let Some(capacity) = own.capacity else {
        return Ok(());
    };
    let mut held: Vec<(u64, &Plan<'_>, u64)> = Vec::new();
    let mut total = 0u64;
    let last_read = inner.last_read.lock().await.clone();
    for plan in plans {
        let blocks = holder.holdings(Path::new(plan.path)).await?;
        if blocks.held_blocks == 0 || blocks.total_blocks == 0 {
            continue;
        }
        let bytes = plan
            .entry
            .size
            .unwrap_or(0)
            .saturating_mul(blocks.held_blocks)
            / blocks.total_blocks;
        total = total.saturating_add(bytes);
        held.push((last_read.get(plan.path).copied().unwrap_or(0), plan, bytes));
    }
    held.sort_by_key(|(tick, plan, _)| (*tick, plan.path));
    for (_, plan, _) in held {
        if total <= capacity {
            break;
        }
        let policy = inner.policy.resolve(Path::new(plan.path))?.replication;
        // Copies on store children are read again: this pass may have just
        // written them.
        let mut verified = plan.verified_peers.clone();
        for child in inner.children.iter().filter(|c| {
            c.target
                .as_ref()
                .is_some_and(|t| t.role == TargetRole::Store)
        }) {
            if child_holds(child, plan.path, plan.entry).await {
                verified.push(child.name.clone());
            }
        }
        if verified.len() < usize::try_from(policy.min_copies).unwrap_or(usize::MAX)
            || policy.zones_short(&verified, targets) > 0
        {
            continue;
        }
        let freed = holder.evict(Path::new(plan.path)).await?;
        total = total.saturating_sub(freed);
        report.evicted_files += 1;
        report.evicted_bytes = report.evicted_bytes.saturating_add(freed);
    }
    Ok(())
}

/// The composite's answer to the verification query: this node's blocks of
/// `path` (named after its machine target when it has one), what each
/// connected machine target last confirmed of it, and each store child
/// holding it, with the copies the policy requires.
pub async fn holdings(inner: &Inner, path: &Path) -> Result<PathHoldings> {
    let key = path.to_string_lossy().trim_start_matches('/').to_owned();
    let mut holders: Vec<HolderBlocks> = Vec::new();
    if let Some(holder) = inner.mesh().and_then(|m| m.backend.block_holder())
        && let Ok(mut own) = holder.holdings(path).await
    {
        if let Some(target) = inner.own_target() {
            own.holder.clone_from(&target.name);
            own.cache = target.role == TargetRole::Cache;
        }
        holders.push(own);
        let connected = holder.connected_holders().await;
        let peers = lock(&inner.ledger).copies(&key).to_vec();
        holders.extend(peers.into_iter().filter(|held| {
            inner.targets.iter().any(|t| {
                t.name == held.holder && t.device.as_ref().is_some_and(|d| connected.contains(d))
            })
        }));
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

#[cfg(test)]
#[path = "budget_tests.rs"]
mod budget_tests;
