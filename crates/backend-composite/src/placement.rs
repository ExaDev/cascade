//! The placement pass: bring this node's share of every file in line with the
//! replication policy, and count the copies that are verified.
//!
//! Every node runs the same placement ([`crate::assign`]) over the same targets,
//! so the pass needs no coordinator. A copy counts only when it is verified: this node's own
//! blocks read from its store, a store child's copy read from the child, and a
//! machine target's copy once that machine has answered the holdings exchange
//! with every block of the version this node holds (see [`crate::verify`]).
//! A file too large for its holders is spread over them by block range; then
//! copies are counted for the range that has the fewest, from the block maps
//! the machines answer with.
//! A named machine that stops confirming copies is treated as down for the
//! files it owes, so placement names the next-ranked target instead.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::path::Path;

use anyhow::Result;
use cascade_config::TargetRole;
use cascade_engine::holdings::{
    BlockHolder, Blocks, HoldState, HolderBlocks, IndexSet, MAX_LISTED_UNDER_REPLICATED,
    PathHoldings, PeerHoldings, ReplicationStatus, StorageBudget, UnderReplicated,
};
use cascade_engine::replication::{
    BlockRanges, FileCopies, ReplicationPolicy, Target, infer_zones,
};
use cascade_engine::types::{Change, FileEntry};

use crate::assign::{Assigner, Assignment, Decision, Figure, Rooms, Subject};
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
    /// Files a cache dropped blocks of.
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

/// One file's plan for this pass.
struct Plan<'a> {
    path: &'a str,
    entry: &'a FileEntry,
    assignment: Assignment,
    /// The verified copies the pass found.
    copies: FileCopies,
    ranges: Option<BlockRanges>,
    /// The verified copies on machine targets other than this node.
    peers: FileCopies,
}

/// What the pass knows of the targets.
struct Survey<'a> {
    inner: &'a Inner,
    targets: &'a [Target],
    holder: Option<&'a dyn BlockHolder>,
    me: Option<&'a str>,
    connected: &'a [String],
    figures: &'a HashMap<String, Figure>,
    /// The device ids, this node's among them, that can say which blocks of a
    /// file they have.
    part_holders: &'a [String],
}

/// What this node reads for itself about one file.
struct Local {
    /// The version its row is at.
    version: Option<String>,
    /// Whether its store target has every block.
    whole: bool,
    /// Whether it has some blocks and not all.
    part: bool,
    /// The store children that hold the file.
    children: Vec<String>,
}

impl Survey<'_> {
    fn live(&self, target: &Target) -> bool {
        target.device.as_ref().map_or_else(
            || self.inner.child(&target.name).is_some(),
            |device| self.me == Some(device.as_str()) || self.connected.contains(device),
        )
    }

    /// The connected machine store target `name`, unless it is this node.
    fn peer(&self, name: &str) -> Option<&Target> {
        self.inner.targets.iter().find(|t| {
            t.name == name
                && t.role == TargetRole::Store
                && t.device
                    .as_deref()
                    .is_some_and(|d| self.me != Some(d) && self.connected.iter().any(|c| c == d))
        })
    }

    /// Each file's policy. A path's is its directory's, so each directory is
    /// resolved once.
    async fn policies(&self, files: &[(String, FileEntry)]) -> Result<Vec<ReplicationPolicy>> {
        let mut directories = HashMap::new();
        let mut policies = Vec::with_capacity(files.len());
        for (index, (path, _)) in files.iter().enumerate() {
            let parent = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
            let policy = match directories.entry(parent) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(new) => {
                    new.insert(self.inner.policy.resolve(Path::new(path))?.replication)
                }
            };
            policies.push(policy.clone());
            yield_between(index).await;
        }
        Ok(policies)
    }

    /// What this node holds of `path` and which store children hold it.
    async fn local(&self, path: &str, entry: &FileEntry) -> Result<Local> {
        let mut local = Local {
            version: None,
            whole: false,
            part: false,
            children: Vec::new(),
        };
        if let Some(holder) = self.holder {
            let blocks = holder.holdings(Path::new(path)).await?;
            if self
                .inner
                .own_target()
                .is_some_and(|own| own.role == TargetRole::Store)
            {
                local.whole = blocks.state == HoldState::Complete;
                local.part = !local.whole && blocks.held_blocks > 0;
            }
            local.version = blocks.version;
        }
        for child in self.inner.children.iter().filter(|c| {
            c.target
                .as_ref()
                .is_some_and(|t| t.role == TargetRole::Store)
        }) {
            if child_holds(child, path, entry).await {
                local.children.push(child.name.clone());
            }
        }
        Ok(local)
    }

    /// Ask each target of `asks` about its paths and record what it says,
    /// adding each answer to `answers`.
    async fn ask(
        &self,
        asks: BTreeMap<String, Vec<String>>,
        answers: &mut BTreeMap<String, PeerHoldings>,
    ) -> Result<()> {
        let Some(holder) = self.holder else {
            return Ok(());
        };
        for (name, paths) in asks {
            let Some(device) = self.peer(&name).and_then(|t| t.device.clone()) else {
                continue;
            };
            let answer = holder.peer_holdings(&device, &paths).await?;
            lock(&self.inner.ledger).record(&name, &paths, &answer);
            // The second question of a pass leaves the first's progress when
            // it was answered without asking.
            let said = answers.entry(name).or_default();
            said.progress = answer.progress.or(said.progress);
            said.failure = answer.failure.or_else(|| said.failure.take());
        }
        Ok(())
    }

    /// `path`'s ranges when the file is held or may have to be placed by
    /// them: this node or a peer has part of it, or some machine has no room
    /// for all of it.
    async fn ranges(&self, path: &str, size: u64, split: bool) -> Result<Option<BlockRanges>> {
        match self.holder {
            Some(holder) if split => {
                let block_size = holder.block_size(Path::new(path)).await?;
                Ok(Some(BlockRanges::new(size, block_size)))
            }
            _ => Ok(None),
        }
    }

    /// The verified copies of one file on other machines, by the ledger. What
    /// a machine said of another version counts for nothing.
    fn peer_copies(
        &self,
        ledger: &Ledger,
        path: &str,
        local: &Local,
        ranges: Option<BlockRanges>,
    ) -> FileCopies {
        let mut copies = FileCopies::default();
        for held in ledger.copies(path) {
            if self.peer(&held.holder).is_none() || held.version != local.version {
                continue;
            }
            if held.state == HoldState::Complete {
                copies.whole.push(held.holder.clone());
            } else if let Some(ranges) = ranges
                && let Some((_, map)) = ledger
                    .maps(path)
                    .iter()
                    .find(|(name, _)| *name == held.holder)
            {
                let covered = ranges.covered(|block| map.contains(block));
                if !covered.is_empty() {
                    copies.parts.push((held.holder.clone(), covered));
                }
            }
        }
        copies
    }

    /// `peers` with this node's own copy and the store children's added.
    async fn with_local(
        &self,
        mut copies: FileCopies,
        path: &str,
        local: &Local,
        ranges: Option<BlockRanges>,
    ) -> Result<FileCopies> {
        if let (Some(holder), Some(own)) = (self.holder, self.inner.own_target()) {
            if local.whole {
                copies.whole.push(own.name.clone());
            } else if let (true, Some(ranges)) = (local.part, ranges) {
                let blocks = holder.holdings(Path::new(path)).await?;
                let covered = ranges.covered_by(&blocks);
                if !covered.is_empty() {
                    copies.parts.push((own.name.clone(), covered));
                }
            }
        }
        copies.whole.extend(local.children.iter().cloned());
        Ok(copies)
    }

    /// The rooms of the pass: what each machine reported, and what each store
    /// child's declared capacity leaves beside the files it holds.
    fn rooms(&self, files: &[(String, FileEntry)], locals: &[Local]) -> Rooms {
        let mut rooms = Rooms::new(self.figures);
        for ((_, entry), local) in files.iter().zip(locals) {
            for child in &local.children {
                rooms.take(child, entry.size.unwrap_or(0));
            }
        }
        rooms
    }
}

/// The verification half of a pass: ask every machine target that placement
/// names (or named before it stalled) about the files it owes, and every one
/// about a file that may be spread over them; then plan each file and count
/// its verified copies.
async fn plan<'a>(
    survey: &Survey<'_>,
    files: &'a [(String, FileEntry)],
) -> Result<(Vec<Plan<'a>>, ReplicationStatus)> {
    let Survey { inner, targets, .. } = *survey;
    let live = |target: &Target| survey.live(target);
    let verifies_parts = |target: &Target| {
        target
            .device
            .as_ref()
            .is_some_and(|device| survey.part_holders.contains(device))
    };
    let assigner = Assigner {
        targets,
        figures: survey.figures,
        live: &live,
        verifies_parts: &verifies_parts,
    };
    let policies = survey.policies(files).await?;
    let mut locals = Vec::with_capacity(files.len());
    for (index, (path, entry)) in files.iter().enumerate() {
        yield_between(index).await;
        locals.push(survey.local(path, entry).await?);
    }
    let rooms = survey.rooms(files, &locals);

    // Who to ask about what, decided under the ledger as it stood.
    let mut asks: BTreeMap<String, Vec<String>> = BTreeMap::new();
    {
        let mut ledger = lock(&inner.ledger);
        ledger.begin_pass();
        let live_paths: HashSet<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        ledger.retain_paths(|p| live_paths.contains(p));
        for target in &inner.targets {
            if target
                .device
                .as_deref()
                .is_some_and(|d| survey.me != Some(d) && !survey.connected.iter().any(|c| c == d))
            {
                ledger.disconnected(&target.name);
            }
        }
        for ((path, entry), policy) in files.iter().zip(&policies) {
            let file = Subject {
                path,
                size: entry.size.unwrap_or(0),
                policy,
                copies: FileCopies::default(),
                ranges: None,
            };
            let base = assigner.place_whole(&file, None, &|_| false).0;
            let now = assigner
                .place_whole(&file, None, &|t| ledger.stalled(t, path))
                .0;
            let holders: HashSet<String> = base.holders.into_iter().chain(now.holders).collect();
            let known = ledger.copies(path).iter().map(|held| &held.holder);
            let asked: HashSet<&String> = holders.iter().chain(known).collect();
            for name in asked {
                if survey.peer(name).is_some() && ledger.due(name) {
                    asks.entry(name.clone()).or_default().push(path.clone());
                }
            }
        }
    }
    let mut answers: BTreeMap<String, PeerHoldings> = BTreeMap::new();
    let first: HashMap<String, HashSet<String>> = asks
        .iter()
        .map(|(name, paths)| (name.clone(), paths.iter().cloned().collect()))
        .collect();
    survey.ask(asks, &mut answers).await?;

    // A file still short of copies that may be spread over the machines is
    // asked of every one of them.
    let mut subjects = Vec::with_capacity(files.len());
    let mut asks: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (index, (((path, entry), policy), local)) in
        files.iter().zip(&policies).zip(&locals).enumerate()
    {
        yield_between(index).await;
        let size = entry.size.unwrap_or(0);
        let in_parts = local.part || !lock(&inner.ledger).maps(path).is_empty();
        let split = in_parts || rooms.tight(targets, size);
        let ranges = survey.ranges(path, size, split).await?;
        let peers = survey.peer_copies(&lock(&inner.ledger), path, local, ranges);
        let file = Subject {
            path,
            size,
            policy,
            copies: survey.with_local(peers, path, local, ranges).await?,
            ranges,
        };
        if split && !file.settled(targets) {
            let ledger = lock(&inner.ledger);
            for target in &inner.targets {
                let name = &target.name;
                let asked = first.get(name).is_some_and(|paths| paths.contains(path));
                let silent = answers.get(name).is_some_and(|a| a.failure.is_some());
                if !asked && !silent && survey.peer(name).is_some() && ledger.due(name) {
                    asks.entry(name.clone()).or_default().push(path.clone());
                }
            }
        }
        subjects.push(file);
    }
    let again: HashSet<String> = asks.values().flatten().cloned().collect();
    survey.ask(asks, &mut answers).await?;
    let mut peers = Vec::with_capacity(files.len());
    for (index, (file, local)) in subjects.iter_mut().zip(&locals).enumerate() {
        yield_between(index).await;
        let held = survey.peer_copies(&lock(&inner.ledger), file.path, local, file.ranges);
        if again.contains(file.path) {
            file.copies = survey
                .with_local(held.clone(), file.path, local, file.ranges)
                .await?;
        }
        peers.push(held);
    }

    let (decisions, bases) = decide(inner, &assigner, &subjects, &rooms, &answers);
    let mut status = ReplicationStatus {
        files: files.len(),
        budgets: survey
            .figures
            .iter()
            .map(|(target, figure)| (target.clone(), figure.weight))
            .collect(),
        zones: targets
            .iter()
            .filter_map(|t| Some((t.name.clone(), t.zone.clone()?)))
            .collect(),
        ..ReplicationStatus::default()
    };
    let mut causes: HashMap<String, String> = HashMap::new();
    {
        let ledger = lock(&inner.ledger);
        status.pass = ledger.pass;
        status.stalled_targets = ledger.stalled_targets();
        for target in &inner.targets {
            if let Some(cause) = ledger.cause(&target.name) {
                causes.insert(target.name.clone(), cause.to_owned());
            }
        }
    }
    let mut plans = Vec::with_capacity(files.len());
    let decided = subjects.into_iter().zip(decisions).zip(bases).zip(peers);
    for (index, ((path, entry), (((file, decision), base), peers))) in
        files.iter().zip(decided).enumerate()
    {
        yield_between(index).await;
        if base.as_ref().is_some_and(|base| *base != decision.named) {
            status.promoted_files += 1;
        }
        if matches!(decision.assignment, Assignment::Split(_)) {
            status.split_files += 1;
        }
        let required = usize::try_from(file.policy.min_copies).unwrap_or(usize::MAX);
        let fewest_copies = file.fewest();
        let missing_zones = file.zones_short(targets);
        if fewest_copies >= required {
            status.met_min_copies += 1;
        }
        let short = fewest_copies < required || file.lacks_required() || missing_zones > 0;
        if short {
            status.under_replicated_files += 1;
        }
        // Only the listed files are described: the status must not grow with
        // the number of files.
        if short && status.under_replicated.len() < MAX_LISTED_UNDER_REPLICATED {
            // Every target named now or before a stall, so a passed-over
            // target stays listed with its cause.
            let mut behind: Vec<&str> = Vec::new();
            for assignment in std::iter::once(&decision.named).chain(&base) {
                for name in assignment.holders() {
                    if !behind.contains(&name) && assignment.owes(name, &file.copies) {
                        behind.push(name);
                    }
                }
            }
            let own = match survey.holder {
                Some(holder) => Some(holder.holdings(Path::new(file.path)).await?),
                None => None,
            };
            let copies = lock(&inner.ledger).copies(file.path).to_vec();
            status.under_replicated.push(UnderReplicated {
                path: file.path.to_owned(),
                required_copies: file.policy.min_copies,
                required_zones: file.policy.min_zones,
                missing_zones,
                verified: file.copies.whole.clone(),
                fewest_copies,
                pending: behind
                    .into_iter()
                    .map(|name| pending_copy(name, &copies, &causes, own.as_ref(), &live, inner))
                    .collect(),
            });
        }
        plans.push(Plan {
            path,
            entry,
            assignment: decision.assignment,
            copies: file.copies,
            ranges: file.ranges,
            peers,
        });
    }
    Ok((plans, status))
}

/// Decide where every file goes.
///
/// What each target owes is judged by where the files would go with no target
/// passed over, so one that stopped fetching still owes its share while the
/// file is short of copies, and one that was never given a share, for want of
/// room or because the copies are elsewhere, owes nothing. The second list is
/// that decision, where any target is passed over.
fn decide(
    inner: &Inner,
    assigner: &Assigner<'_>,
    files: &[Subject<'_>],
    rooms: &Rooms,
    answers: &BTreeMap<String, PeerHoldings>,
) -> (Vec<Decision>, Vec<Option<Assignment>>) {
    let run = |stalled: &dyn Fn(&str, &str) -> bool| -> Vec<Decision> {
        let mut rooms = rooms.clone();
        files
            .iter()
            .map(|file| assigner.assign(file, &mut rooms, &|target| stalled(target, file.path)))
            .collect()
    };
    let base = run(&|_, _| false);
    let mut ledger = lock(&inner.ledger);
    for (name, answer) in answers {
        let owes = files
            .iter()
            .zip(&base)
            .any(|(file, decision)| decision.assignment.owes(name, &file.copies));
        ledger.note_progress(name, owes, answer);
    }
    if !ledger.any_stalled() {
        let none = files.iter().map(|_| None).collect();
        return (base, none);
    }
    let decisions = run(&|target, path| ledger.stalled(target, path));
    let bases = base.into_iter().map(|d| Some(d.named)).collect();
    (decisions, bases)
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
    if let Some(own) = own
        && inner.own_target().is_some_and(|target| target.name == name)
    {
        return HolderBlocks {
            holder: name.to_owned(),
            ..own.clone()
        };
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
/// that reports nothing (a cloud store) by its declared capacity; and the room
/// each has, a cloud store's being its whole capacity. A machine
/// that cannot be asked this pass keeps the figure it last had in `last`, and
/// one that never reported is left out. While any store target is left out
/// placement shares copies evenly, as it did before budgets existed.
async fn target_budgets(
    targets: &[Target],
    holder: Option<&dyn BlockHolder>,
    me: Option<&str>,
    connected: &[String],
    last: &HashMap<String, Figure>,
) -> HashMap<String, Figure> {
    let mut budgets = HashMap::new();
    for target in targets.iter().filter(|t| t.role == TargetRole::Store) {
        let measured = |budget: StorageBudget| Figure {
            weight: budget.weight(),
            room: budget.room(target.capacity),
        };
        let figure = match (target.device.as_deref(), holder) {
            (Some(device), Some(holder)) if me == Some(device) => holder
                .own_budget()
                .await
                .ok()
                .map(measured)
                .or_else(|| last.get(&target.name).copied()),
            (Some(device), Some(holder)) if connected.iter().any(|c| c == device) => holder
                .peer_budget(device)
                .await
                .ok()
                .map(measured)
                .or_else(|| last.get(&target.name).copied()),
            (Some(_), _) => None,
            (None, _) => target.capacity.map(|capacity| Figure {
                weight: capacity,
                room: capacity,
            }),
        };
        if let Some(figure) = figure {
            budgets.insert(target.name.clone(), figure);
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
    let part_holders = match mesh {
        Some((_, holder)) => {
            let mut devices = holder.part_holders().await;
            devices.extend(me.clone());
            devices
        }
        None => Vec::new(),
    };
    let survey = Survey {
        inner,
        targets: &targets,
        holder: mesh.map(|(_, h)| h),
        me: me.as_deref(),
        connected: &connected,
        figures: &budgets,
        part_holders: &part_holders,
    };
    let (plans, status) = plan(&survey, &files).await?;
    publish(inner, &status);
    report.replication = status;
    for plan in &plans {
        let (path, entry) = (plan.path, plan.entry);
        // One file that cannot be fetched or copied must not stop the rest.
        let placed: Result<()> = async {
            let Some((mesh_child, holder)) = mesh else {
                return Ok(());
            };
            if let Some(own) = own.as_ref().filter(|t| t.role == TargetRole::Store)
                && let Some(bytes) = fetch_share(holder, plan, &own.name).await?
            {
                report.prefetched_bytes = report.prefetched_bytes.saturating_add(bytes);
                report.prefetched_files += 1;
            }
            // The first live machine placement names copies the file to named
            // store children; with no live machine named, the connected node with
            // the lowest device id that holds it does. No machine holds all of
            // a file spread over them, so its uploader reads what it lacks
            // from the others.
            let readable = holder.holdings(Path::new(path)).await?.state == HoldState::Complete
                || (matches!(plan.assignment, Assignment::Split(_))
                    && plan
                        .ranges
                        .is_some_and(|ranges| plan.copies.fewest(ranges.count()) > 0));
            let first_machine = plan.assignment.holders().into_iter().find_map(|name| {
                inner
                    .targets
                    .iter()
                    .find(|t| t.name == name && t.device.is_some() && live(t))
            });
            let uploader = first_machine.map_or_else(
                || {
                    me.as_deref()
                        .is_some_and(|me| connected.iter().all(|peer| peer.as_str() > me))
                },
                |target| target.device.as_deref() == me.as_deref(),
            );
            if readable && uploader {
                for child in inner
                    .children
                    .iter()
                    .filter(|c| c.target.is_some() && plan.assignment.names(&c.name))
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

/// Fetch what this node, as the target `own`, is named for of a file and lacks.
/// Returns the bytes fetched, or `None` when it lacks nothing.
async fn fetch_share(holder: &dyn BlockHolder, plan: &Plan<'_>, own: &str) -> Result<Option<u64>> {
    let path = Path::new(plan.path);
    match &plan.assignment {
        Assignment::Whole(_) => {
            if !plan.assignment.names(own)
                || holder.holdings(path).await?.state == HoldState::Complete
            {
                return Ok(None);
            }
            Ok(Some(holder.prefetch(path, Blocks::All).await?))
        }
        Assignment::Split(split) => {
            let missing = split.missing(own, &plan.copies);
            if missing.is_empty() {
                return Ok(None);
            }
            let blocks = block_ranges(split.ranges, &missing);
            Ok(Some(holder.prefetch(path, Blocks::Ranges(&blocks)).await?))
        }
    }
}

/// The blocks of `chosen`, a set of `ranges`, neighbouring ranges joined.
fn block_ranges(ranges: BlockRanges, chosen: &IndexSet) -> Vec<Range<u64>> {
    let mut blocks: Vec<Range<u64>> = Vec::new();
    for range in (0..ranges.count()).filter(|range| chosen.contains(*range)) {
        let next = ranges.blocks(range);
        match blocks.last_mut() {
            Some(last) if last.end == next.start => last.end = next.end,
            _ => blocks.push(next),
        }
    }
    blocks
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
/// keeping every block whose verified copies elsewhere are below `min_copies`
/// or `min_zones`. Of a file spread over several targets the ranges that have
/// their copies are dropped and the others kept.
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
        let mut verified = plan.peers.clone();
        for child in inner.children.iter().filter(|c| {
            c.target
                .as_ref()
                .is_some_and(|t| t.role == TargetRole::Store)
        }) {
            if child_holds(child, plan.path, plan.entry).await {
                verified.whole.push(child.name.clone());
            }
        }
        let enough = |holders: &[String]| {
            holders.len() >= usize::try_from(policy.min_copies).unwrap_or(usize::MAX)
                && policy.zones_short(holders, targets) == 0
        };
        let path = Path::new(plan.path);
        let freed = if enough(&verified.whole) {
            holder.evict(path, Blocks::All).await?
        } else if let Some(ranges) = plan.ranges.filter(|_| !verified.parts.is_empty()) {
            let mut safe = IndexSet::new(ranges.count());
            for range in (0..ranges.count()).filter(|r| enough(&verified.holders(*r))) {
                safe.insert(range);
            }
            if safe.is_empty() {
                continue;
            }
            let blocks = block_ranges(ranges, &safe);
            holder.evict(path, Blocks::Ranges(&blocks)).await?
        } else {
            continue;
        };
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
        let peers: Vec<HolderBlocks> = {
            let ledger = lock(&inner.ledger);
            let maps = ledger.maps(&key);
            ledger
                .copies(&key)
                .iter()
                .map(|held| {
                    let map = maps.iter().find(|(name, _)| *name == held.holder);
                    HolderBlocks {
                        missing_blocks: map
                            .map_or_else(Vec::new, |(_, map)| map.missing().collect()),
                        ..held.clone()
                    }
                })
                .collect()
        };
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
