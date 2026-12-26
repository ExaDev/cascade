#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! A backend that stores one tree on several child backends and keeps each
//! file on the targets its replication policy names.
//!
//! The children are the backends a node can reach directly: at most one P2P
//! backend (the *mesh child*, the node's own member of the P2P folder, through
//! which every machine target is reached) and any number of whole-object
//! stores such as S3, Google Drive or a local directory, each of which is a
//! target in its own right. Machine targets are the `[[target]]` entries with
//! a `device`; every other target names a child.
//!
//! - **Writes** go to the *authority* child (the mesh child when there is one,
//!   otherwise the first fast store child), through [`Backend::commit`] when
//!   the caller commits, and then to every target the scope's `durability`
//!   names before the write returns. Every other target the placement names
//!   receives the file eventually, from [`CompositeBackend::reconcile`].
//! - **Reads** go to the fastest child that has the file, and through the mesh
//!   child its peers are asked for blocks fastest target first. Under
//!   `reads = latest` only the authority serves the read, so the bytes are
//!   those of the version [`Backend::committed_version`] reports.
//! - **Policy** comes from one [`PolicySource`]; [`CompositeBackend::scope_source`]
//!   hands its scope keys to the `ScopedBackend` that wraps the composite, so
//!   the wrapper's lease and class checks and the composite's placement and
//!   `durability` read the same tree. The children are not wrapped.
//! - **Placement** ([`CompositeBackend::reconcile`]) runs the same
//!   [`cascade_engine::replication::place`] on every node: a node whose own
//!   machine target is named fetches every block it lacks (this is how merged
//!   rows are prefetched, by policy and not for every row), or its ranges of
//!   the blocks when too few targets have room for the whole file
//!   ([`cascade_engine::replication::place_ranges`]), the first live
//!   named machine holding the file copies it to each named store child that
//!   lacks it, and a cache target evicts what it read once it is over its
//!   capacity, never a file whose other verified copies are below
//!   `min_copies`. A copy on another machine is verified only once that
//!   machine has answered the holdings exchange with every block of the
//!   current version; a named machine that stops confirming is passed over for
//!   the next-ranked target, and each pass's counts are kept for
//!   [`Backend::replication_status`].
//! - **Changes** merge every child's feed under one cursor (a JSON map of child
//!   name to child cursor), one change per path: a path the authority knows is
//!   reported from the authority alone, so a replica arriving on a store child
//!   does not report the file again.

mod assign;
mod cursor;
mod placement;
mod policy;
mod verify;

use std::collections::BTreeMap;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
use cascade_config::{Reads, TargetClass, TargetRole};
use cascade_engine::backend::{
    Backend, BackendError, BackendFactory, entry_path_of_native_id, native_id_of_path,
};
use cascade_engine::commit::{Commit, CommitError, Committed, ContentVersion, Fence, Precondition};
use cascade_engine::content::Content;
use cascade_engine::digest::ContentDigest;
use cascade_engine::holdings::{HolderRole, PathHoldings, ReplicationStatus};
use cascade_engine::manage::DataAuthority;
use cascade_engine::replication::{ReplicationError, Target, read_order};
use cascade_engine::types::{Change, Cursor, FileEntry, FileId, ItemId, Quota};
use tokio::sync::Mutex;

pub use placement::ReconcileReport;
pub use policy::{FixedPolicy, PolicySource, ResolvedScope, ScopeSource, TreePolicy};
pub use verify::{IDLE_PASSES_BEFORE_PROMOTION, MAX_BACKOFF_PASSES};

/// One child backend and the target it is, if it is one.
struct Child {
    name: String,
    backend: Arc<dyn Backend>,
    /// The declared target this child is; `None` for the mesh child, whose
    /// targets are the machines.
    target: Option<Target>,
    /// Bytes reads have taken from this child.
    served: AtomicU64,
}

impl std::fmt::Debug for Child {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Child")
            .field("name", &self.name)
            .field("backend", &self.backend.id())
            .field("target", &self.target)
            .finish_non_exhaustive()
    }
}

impl Child {
    const fn class(&self) -> TargetClass {
        match &self.target {
            Some(target) => target.class,
            None => TargetClass::Fast,
        }
    }

    /// The id of the child's root container, the parent of its top-level
    /// entries.
    fn root(&self) -> FileId {
        FileId(format!(
            "{}:{}",
            self.backend.id(),
            self.backend.root_native_id()
        ))
    }

    /// The id, in this child's namespace, of the directory `path` sits in: the
    /// child's root for a top-level path. A child that names a new file by its
    /// parent id and file name (P2P) needs it to write at `path`; a child that
    /// names it by the path ignores it.
    fn parent_id(&self, path: &Path) -> FileId {
        match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => FileId(format!(
                "{}:{}",
                self.backend.id(),
                native_id_of_path(&parent.to_string_lossy())
            )),
            _ => self.root(),
        }
    }

    fn is_mesh(&self) -> bool {
        self.backend.block_holder().is_some()
    }
}

/// How to build a [`CompositeBackend`].
pub struct CompositeConfig {
    /// The backend id.
    pub id: String,
    /// Display name.
    pub display_name: String,
    /// The children, by name. A child that stores blocks (P2P) is the mesh
    /// child; every other child must be a declared target of the same name.
    pub children: Vec<(String, Arc<dyn Backend>)>,
    /// Every declared target: one per store child, plus machine targets.
    pub targets: Vec<Target>,
    /// Where each path's scope and replication policy come from.
    pub policy: Arc<dyn PolicySource>,
}

impl std::fmt::Debug for CompositeConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompositeConfig")
            .field("id", &self.id)
            .field(
                "children",
                &self
                    .children
                    .iter()
                    .map(|(name, _)| name)
                    .collect::<Vec<_>>(),
            )
            .field("targets", &self.targets)
            .finish_non_exhaustive()
    }
}

struct Inner {
    id: String,
    display_name: String,
    children: Vec<Child>,
    targets: Vec<Target>,
    policy: Arc<dyn PolicySource>,
    /// When each path was last read through this composite, for cache
    /// eviction (least recently read first). A counter, not a clock.
    last_read: Mutex<HashMap<String, u64>>,
    reads: AtomicU64,
    /// What placement has verified of other machines' copies, across passes.
    ledger: std::sync::Mutex<verify::Ledger>,
    /// The last weight and room placement used for each store target, so a machine
    /// that fails to answer one pass keeps its last measured figure.
    budgets: std::sync::Mutex<HashMap<String, assign::Figure>>,
    /// What each machine last said it hears on its local link, by device id.
    /// A machine that does not answer keeps its last report, so it keeps its
    /// inferred zone.
    neighbours: std::sync::Mutex<BTreeMap<String, Vec<String>>>,
    /// The last placement pass's verified replication counts.
    replication: std::sync::Mutex<Option<ReplicationStatus>>,
    /// Woken after each pass publishes its status.
    replication_observers: cascade_engine::observers::Observers,
}

/// The running placement loop: the signal that stops it and its task.
type PlacementLoop = (
    tokio::sync::watch::Sender<bool>,
    tokio::task::JoinHandle<()>,
);

/// A backend over several children; see the [crate documentation](crate).
pub struct CompositeBackend {
    inner: Arc<Inner>,
    /// The placement loop, stopped by [`Backend::close`] or, failing that,
    /// when the backend is dropped.
    placement: std::sync::Mutex<Option<PlacementLoop>>,
}

impl std::fmt::Debug for CompositeBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompositeBackend")
            .field("id", &self.inner.id)
            .field("children", &self.inner.children)
            .finish_non_exhaustive()
    }
}

impl Drop for CompositeBackend {
    fn drop(&mut self) {
        let running = self.placement_loop().take();
        if let Some((stop, _)) = running {
            // No receiver left means the loop already ended.
            let _ = stop.send(true);
        }
    }
}

impl CompositeBackend {
    /// Build a composite from its children and targets.
    ///
    /// # Errors
    ///
    /// More than one child stores blocks, a store child has no declared target
    /// of its name, a target is declared twice, or no child can take writes.
    pub fn new(config: CompositeConfig) -> Result<Self> {
        let CompositeConfig {
            id,
            display_name,
            children,
            targets,
            policy,
        } = config;
        for (i, target) in targets.iter().enumerate() {
            if targets.iter().skip(i + 1).any(|t| t.name == target.name) {
                return Err(ReplicationError::DuplicateTarget(target.name.clone()).into());
            }
        }
        let mut built = Vec::with_capacity(children.len());
        for (name, backend) in children {
            let target = if backend.block_holder().is_some() {
                if built.iter().any(Child::is_mesh) {
                    anyhow::bail!(
                        "composite {id}: more than one child stores blocks; at most one P2P child"
                    );
                }
                None
            } else {
                Some(
                    targets
                        .iter()
                        .find(|t| t.name == name)
                        .cloned()
                        .ok_or_else(|| {
                            anyhow::anyhow!(
                                "composite {id}: child {name} has no [[target]] of its name"
                            )
                        })?,
                )
            };
            built.push(Child {
                name,
                backend,
                target,
                served: AtomicU64::new(0),
            });
        }
        let inner = Inner {
            id,
            display_name,
            children: built,
            targets,
            policy,
            last_read: Mutex::new(HashMap::new()),
            reads: AtomicU64::new(0),
            ledger: std::sync::Mutex::new(verify::Ledger::default()),
            budgets: std::sync::Mutex::new(HashMap::new()),
            neighbours: std::sync::Mutex::default(),
            replication: std::sync::Mutex::new(None),
            replication_observers: cascade_engine::observers::Observers::default(),
        };
        inner.authority()?;
        // The mesh child keeps blocks as the target this node is: a store
        // stays within its capacity and keeps its room for its share.
        if let (Some(holder), Some(own)) = (
            inner.mesh().and_then(|m| m.backend.block_holder()),
            inner.own_target(),
        ) {
            holder.hold_as(match own.role {
                TargetRole::Store => HolderRole::Store {
                    capacity: own.capacity,
                },
                TargetRole::Cache => HolderRole::Cache,
            });
        }
        Ok(Self {
            inner: Arc::new(inner),
            placement: std::sync::Mutex::new(None),
        })
    }

    fn placement_loop(&self) -> std::sync::MutexGuard<'_, Option<PlacementLoop>> {
        self.placement
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The scope keys of this composite's policy, for the
    /// [`ScopedBackend`](cascade_engine::commit::scoped::ScopedBackend) that
    /// wraps it, so the wrapper and the composite read one policy.
    #[must_use]
    pub fn scope_source(&self) -> Arc<dyn cascade_engine::commit::scoped::PolicySource> {
        Arc::new(ScopeSource(Arc::clone(&self.inner.policy)))
    }

    /// Run [`Self::reconcile`] every `interval` until the backend is dropped.
    ///
    /// # Errors
    ///
    /// Called outside a Tokio runtime.
    pub fn start_placement(&self, interval: Duration) -> Result<()> {
        let runtime = tokio::runtime::Handle::try_current()
            .context("the composite backend's placement loop needs a Tokio runtime")?;
        let (stop, mut stopped) = tokio::sync::watch::channel(false);
        let inner = Arc::clone(&self.inner);
        let task = runtime.spawn(async move {
            loop {
                match placement::reconcile(&inner).await {
                    Ok(report) => tracing::debug!(target: "cascade::backend::composite", ?report, "placement pass"),
                    Err(error) => tracing::warn!(target: "cascade::backend::composite", %error, "placement pass failed"),
                }
                tokio::select! {
                    () = tokio::time::sleep(interval) => {}
                    _ = stopped.changed() => return,
                }
            }
        });
        *self.placement_loop() = Some((stop, task));
        Ok(())
    }

    /// One placement pass: fetch what this node's target is named for, copy to
    /// named store children, evict from a cache over capacity.
    ///
    /// # Errors
    ///
    /// A child cannot be read or written, or a scope's policy is invalid.
    pub async fn reconcile(&self) -> Result<ReconcileReport> {
        placement::reconcile(&self.inner).await
    }

    /// Bytes reads have taken from the child named `child`, or `None` for an
    /// unknown child.
    #[must_use]
    pub fn bytes_served(&self, child: &str) -> Option<u64> {
        self.inner
            .child(child)
            .map(|c| c.served.load(Ordering::Relaxed))
    }
}

impl Inner {
    fn child(&self, name: &str) -> Option<&Child> {
        self.children.iter().find(|c| c.name == name)
    }

    fn mesh(&self) -> Option<&Child> {
        self.children.iter().find(|c| c.is_mesh())
    }

    /// The child writes land on first: the mesh child, else the first fast
    /// store child.
    fn authority(&self) -> Result<&Child> {
        self.mesh()
            .or_else(|| {
                self.children.iter().find(|c| {
                    c.target.as_ref().is_some_and(|t| {
                        t.role == TargetRole::Store && t.class == TargetClass::Fast
                    })
                })
            })
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "composite {}: no P2P child and no fast store child to write to",
                    self.id
                )
            })
    }

    /// This node's own machine target: the one whose device is the mesh
    /// child's device id.
    fn own_target(&self) -> Option<&Target> {
        let me = self.mesh()?.backend.block_holder()?.holder_id();
        self.targets
            .iter()
            .find(|t| t.device.as_deref() == Some(me.as_str()))
    }

    fn entry(&self, path: &str, child: &FileEntry) -> FileEntry {
        let parent = path.rsplit_once('/').map_or("root", |(parent, _)| parent);
        FileEntry {
            id: ItemId::new(&self.id, native_id_of_path(path)),
            parent_id: ItemId::new(
                &self.id,
                if path.contains('/') {
                    native_id_of_path(parent)
                } else {
                    parent
                },
            ),
            ..child.clone()
        }
    }

    /// Children that have `path`, fastest first, with their entries. Under
    /// `reads = latest` only the authority is asked, so the bytes read are
    /// those of the version [`Backend::committed_version`] reports.
    ///
    /// # Errors
    ///
    /// No child has the path: [`BackendError::NotFound`] when every child
    /// said so, otherwise the first other error, since a child that could not
    /// answer may hold it.
    async fn sources(&self, path: &Path, reads: Reads) -> Result<Vec<(&Child, FileEntry)>> {
        let asked: Vec<&Child> = match reads {
            Reads::Latest => vec![self.authority()?],
            Reads::Local => self.children.iter().collect(),
        };
        let mut found = Vec::new();
        let mut failure = None;
        for child in asked {
            match child.backend.metadata(path).await {
                Ok(entry) => found.push((child, entry)),
                Err(error) if is_not_found(&error) => {}
                Err(error) => {
                    failure.get_or_insert_with(|| {
                        error.context(format!("{} on {}", path.display(), child.name))
                    });
                }
            }
        }
        if found.is_empty() {
            return Err(failure.unwrap_or_else(|| {
                BackendError::NotFound(path.to_string_lossy().into_owned()).into()
            }));
        }
        found.sort_by_key(|(child, _)| child.class());
        Ok(found)
    }

    /// The children a read of `path` may be served from, per its scope's
    /// `reads`.
    async fn read_sources(&self, path: &Path) -> Result<Vec<(&Child, FileEntry)>> {
        let reads = self.policy.resolve(path)?.scope.reads;
        self.sources(path, reads).await
    }

    /// Point the mesh child's block fetches at the machine targets fastest
    /// first.
    async fn prefer_fast_machines(&self) {
        let Some(holder) = self.mesh().and_then(|m| m.backend.block_holder()) else {
            return;
        };
        let machines: Vec<&Target> = self.targets.iter().filter(|t| t.device.is_some()).collect();
        let order = read_order(&machines)
            .into_iter()
            .filter_map(|t| t.device.clone())
            .collect();
        holder.prefer_holders(order).await;
    }

    async fn note_read(&self, path: &str) {
        let tick = self.reads.fetch_add(1, Ordering::Relaxed);
        self.last_read.lock().await.insert(path.to_owned(), tick);
    }

    /// The store children the scope's `durability` at `path` names, besides
    /// the authority and this node's own machine target.
    fn durability_children(&self, path: &Path) -> Result<Vec<&Child>> {
        let scope = self.policy.resolve(path)?.scope;
        let authority = self.authority()?;
        let own = self.own_target().map(|t| t.name.as_str());
        scope
            .durability
            .iter()
            .filter(|name| *name != &self.id && *name != &authority.name && own != Some(name.as_str()))
            .map(|name| {
                self.child(name).ok_or_else(|| {
                    CommitError::PolicyUnavailable {
                        key: "durability",
                        value: name.clone(),
                        reason: "only this node and the composite's store children can acknowledge a write before it returns",
                    }
                    .into()
                })
            })
            .collect()
    }

    /// Raise `fence` on every durability child of `path` before anything is
    /// written, so a child that has seen a newer lease ([`CommitError::StaleFence`])
    /// or cannot fence ([`CommitError::Unsupported`]) refuses the commit
    /// before the authority takes it. Raising a lower mark to the presented
    /// token is what the commit itself would do.
    async fn admit_fence(&self, path: &Path, fence: &Fence) -> Result<()> {
        for child in self.durability_children(path)? {
            child.backend.advance_fence(fence).await.with_context(|| {
                format!(
                    "durability target {} did not accept the fence for {}",
                    child.name,
                    path.display()
                )
            })?;
        }
        Ok(())
    }

    /// Write `data` at `path` to every target the scope's `durability` names,
    /// besides the authority, before the write returns. A store child is
    /// written with a conditional commit against the version it holds now,
    /// under the same `fence` as the authority's write, so a durability target
    /// that has seen a newer lease since [`Self::admit_fence`] refuses a stale
    /// holder's copy.
    async fn acknowledge(
        &self,
        path: &Path,
        content: Content<'_>,
        fence: Option<&Fence>,
    ) -> Result<()> {
        for child in self.durability_children(path)? {
            let precondition = child
                .backend
                .committed_version(path)
                .await?
                .map_or(Precondition::CreateIfAbsent, Precondition::ReplaceIfVersion);
            child
                .backend
                .commit(&Commit {
                    path,
                    content,
                    precondition,
                    fence: fence.cloned(),
                    block_size: None,
                })
                .await
                .with_context(|| {
                    format!(
                        "durability target {} did not acknowledge {}",
                        child.name,
                        path.display()
                    )
                })?;
        }
        Ok(())
    }

    /// Refuse, before anything is written, a `durability` naming a target
    /// that cannot acknowledge.
    fn check_durability(&self, path: &Path) -> Result<()> {
        let scope = self.policy.resolve(path)?.scope;
        let own = self.own_target().map(|t| t.name.as_str());
        for name in &scope.durability {
            let acknowledges = name == &self.id
                || own == Some(name.as_str())
                || self.child(name).is_some_and(|c| c.target.is_some());
            if !acknowledges {
                return Err(CommitError::PolicyUnavailable {
                    key: "durability",
                    value: name.clone(),
                    reason: "only this node and the composite's store children can acknowledge a write before it returns",
                }
                .into());
            }
        }
        Ok(())
    }
}

fn path_of(file: &FileEntry) -> &str {
    entry_path_of_native_id(file.id.native_id()).trim_start_matches('/')
}

/// Whether `error` says the path does not exist.
fn is_not_found(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<BackendError>(),
        Some(BackendError::NotFound(_))
    )
}

fn split_version<'a>(authority: &str, version: &'a ContentVersion) -> Option<&'a str> {
    version
        .as_str()
        .strip_prefix(authority)
        .and_then(|rest| rest.strip_prefix(':'))
}

impl CompositeBackend {
    /// The backend-relative path a composite id names: ids are paths, and the root's id names the empty path.
    fn path_of(&self, native_id: &str) -> PathBuf {
        if self.is_root_native_id(native_id) || native_id.is_empty() {
            return PathBuf::new();
        }
        PathBuf::from(native_id.trim_start_matches('/'))
    }
}

#[async_trait]
impl Backend for CompositeBackend {
    fn id(&self) -> &str {
        &self.inner.id
    }

    fn display_name(&self) -> &str {
        &self.inner.display_name
    }

    async fn quota(&self) -> Result<Option<Quota>> {
        Ok(None)
    }

    async fn changes(&self, cursor: Option<&Cursor>) -> Result<(Vec<Change>, Cursor)> {
        cursor::merged_changes(&self.inner, cursor).await
    }

    async fn metadata(&self, path: &Path) -> Result<FileEntry> {
        let key = path.to_string_lossy().trim_start_matches('/').to_owned();
        let (_, entry) = self
            .inner
            .sources(path, Reads::Local)
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| BackendError::NotFound(key.clone()))?;
        Ok(self.inner.entry(&key, &entry))
    }

    async fn download(&self, file: &FileEntry) -> Result<Vec<u8>> {
        let path = path_of(file).to_owned();
        self.inner.prefer_fast_machines().await;
        let mut failures = Vec::new();
        for (child, entry) in self.inner.read_sources(Path::new(&path)).await? {
            match child.backend.download(&entry).await {
                Ok(data) => {
                    child
                        .served
                        .fetch_add(u64::try_from(data.len())?, Ordering::Relaxed);
                    self.inner.note_read(&path).await;
                    return Ok(data);
                }
                Err(error) => failures.push(format!("{}: {error:#}", child.name)),
            }
        }
        anyhow::bail!("no child could read {path}: {}", failures.join("; "))
    }

    async fn read_range(&self, file: &FileEntry, offset: u64, length: u32) -> Result<Vec<u8>> {
        let path = path_of(file).to_owned();
        self.inner.prefer_fast_machines().await;
        let mut failures = Vec::new();
        for (child, entry) in self.inner.read_sources(Path::new(&path)).await? {
            match child.backend.read_range(&entry, offset, length).await {
                Ok(data) => {
                    child
                        .served
                        .fetch_add(u64::try_from(data.len())?, Ordering::Relaxed);
                    self.inner.note_read(&path).await;
                    return Ok(data);
                }
                Err(error) => failures.push(format!("{}: {error:#}", child.name)),
            }
        }
        anyhow::bail!("no child could read {path}: {}", failures.join("; "))
    }

    async fn upload(&self, path: &Path, data: &[u8], parent_id: &FileId) -> Result<FileEntry> {
        // Under the root the path is the whole backend-relative path, as a
        // wrapping `ScopedBackend` admitted it; under a directory it is the
        // file's name in that directory, joined with `/` because children
        // name paths with `/` on every platform.
        let full = match self.path_of_native_id(parent_id.native_id()) {
            Some(parent) if parent.as_os_str().is_empty() => {
                PathBuf::from(path.to_string_lossy().trim_start_matches('/'))
            }
            parent => PathBuf::from(format!(
                "{}/{}",
                parent.unwrap_or_default().to_string_lossy(),
                path.file_name().unwrap_or_default().to_string_lossy()
            )),
        };
        self.inner.check_durability(&full)?;
        let authority = self.inner.authority()?;
        let written = authority
            .backend
            .upload(&full, data, &authority.parent_id(&full))
            .await?;
        // An unconditional write carries no fence: a `writers = lease` scope
        // admits only fenced commits (`ScopedBackend`).
        self.inner
            .acknowledge(&full, Content::Bytes(data), None)
            .await?;
        Ok(self.inner.entry(&full.to_string_lossy(), &written))
    }

    async fn update(&self, file_id: &FileId, data: &[u8]) -> Result<FileEntry> {
        let path = file_id.native_id().trim_start_matches('/').to_owned();
        self.inner.check_durability(Path::new(&path))?;
        let authority = self.inner.authority()?;
        let current = authority.backend.metadata(Path::new(&path)).await?;
        let written = authority
            .backend
            .update(&FileId(current.id.0.clone()), data)
            .await?;
        self.inner
            .acknowledge(Path::new(&path), Content::Bytes(data), None)
            .await?;
        Ok(self.inner.entry(&path, &written))
    }

    async fn create_dir(&self, path: &Path) -> Result<FileEntry> {
        let authority = self.inner.authority()?;
        let entry = authority.backend.create_dir(path).await?;
        Ok(self.inner.entry(&path.to_string_lossy(), &entry))
    }

    async fn delete(&self, file: &FileEntry) -> Result<()> {
        let path = path_of(file).to_owned();
        for (child, entry) in self.inner.sources(Path::new(&path), Reads::Local).await? {
            child
                .backend
                .delete(&entry)
                .await
                .with_context(|| format!("deleting {path} from {}", child.name))?;
        }
        Ok(())
    }

    /// Deleted from the authority only if it holds `expected`, checked and deleted there in one step; then from every other child that holds the path, as [`Backend::delete`] does.
    async fn delete_if_version(&self, path: &Path, expected: &ContentVersion) -> Result<()> {
        let authority = self.inner.authority()?;
        let Some(own) = split_version(&authority.name, expected) else {
            return Err(CommitError::PreconditionFailed {
                path: path.to_path_buf(),
                expected: Some(expected.clone()),
                actual: self.committed_version(path).await?,
            }
            .into());
        };
        authority
            .backend
            .delete_if_version(path, &ContentVersion::new(own))
            .await
            .map_err(|error| prefix_versions(error, &authority.name))?;
        let key = path.to_string_lossy();
        let others = match self.inner.sources(path, Reads::Local).await {
            Ok(others) => others,
            // The authority held the only copy.
            Err(error) if is_not_found(&error) => return Ok(()),
            Err(error) => return Err(error),
        };
        for (child, entry) in others {
            if child.name == authority.name {
                continue;
            }
            child
                .backend
                .delete(&entry)
                .await
                .with_context(|| format!("deleting {key} from {}", child.name))?;
        }
        Ok(())
    }

    async fn move_entry(&self, src: &Path, dst: &Path) -> Result<FileEntry> {
        let mut moved = None;
        for (child, _) in self.inner.sources(src, Reads::Local).await? {
            let entry = child
                .backend
                .move_entry(src, dst)
                .await
                .with_context(|| format!("moving {} on {}", src.display(), child.name))?;
            moved.get_or_insert(entry);
        }
        let entry =
            moved.ok_or_else(|| BackendError::NotFound(src.to_string_lossy().into_owned()))?;
        Ok(self.inner.entry(&dst.to_string_lossy(), &entry))
    }

    /// Commit to the authority child, then to every `durability` target.
    /// A fenced commit first raises its fence on every durability target, so
    /// one that refuses the fence refuses before anything is written.
    /// Versions are the authority's, prefixed with its name.
    async fn commit(&self, commit: &Commit<'_>) -> Result<Committed> {
        self.inner.check_durability(commit.path)?;
        if let Some(fence) = &commit.fence {
            self.inner.admit_fence(commit.path, fence).await?;
        }
        let authority = self.inner.authority()?;
        let precondition = match &commit.precondition {
            Precondition::CreateIfAbsent => Precondition::CreateIfAbsent,
            Precondition::ReplaceIfVersion(version) => {
                match split_version(&authority.name, version) {
                    Some(own) => Precondition::ReplaceIfVersion(ContentVersion::new(own)),
                    None => {
                        return Err(CommitError::PreconditionFailed {
                            path: commit.path.to_path_buf(),
                            expected: Some(version.clone()),
                            actual: self.committed_version(commit.path).await?,
                        }
                        .into());
                    }
                }
            }
        };
        let landed = authority
            .backend
            .commit(&Commit {
                precondition,
                ..commit.clone()
            })
            .await
            .map_err(|error| prefix_versions(error, &authority.name))?;
        self.inner
            .acknowledge(commit.path, commit.content, commit.fence.as_ref())
            .await?;
        Ok(Committed {
            entry: self
                .inner
                .entry(&commit.path.to_string_lossy(), &landed.entry),
            version: ContentVersion::new(format!("{}:{}", authority.name, landed.version)),
        })
    }

    /// The authority's digest: every child holds the content the authority
    /// records, whichever one a read is served from.
    async fn content_digest(&self, path: &Path) -> Result<Option<ContentDigest>> {
        self.inner.authority()?.backend.content_digest(path).await
    }

    async fn committed_version(&self, path: &Path) -> Result<Option<ContentVersion>> {
        let authority = self.inner.authority()?;
        Ok(authority
            .backend
            .committed_version(path)
            .await?
            .map(|v| ContentVersion::new(format!("{}:{v}", authority.name))))
    }

    /// Raise the fence on every child that keeps fences. A store child that
    /// cannot (S3 offers no fencing) is skipped: it is written only through
    /// conditional commits against the version it holds. The authority must
    /// keep fences.
    async fn advance_fence(&self, fence: &Fence) -> Result<()> {
        let authority = self.inner.authority()?;
        authority.backend.advance_fence(fence).await?;
        for child in self
            .inner
            .children
            .iter()
            .filter(|c| c.name != authority.name)
        {
            match child.backend.advance_fence(fence).await {
                Ok(()) => {}
                Err(error)
                    if matches!(
                        error.downcast_ref::<CommitError>(),
                        Some(CommitError::Unsupported { .. })
                    ) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Composite ids are backend-relative paths; the root's id names the
    /// empty path.
    fn path_of_native_id(&self, native_id: &str) -> Option<PathBuf> {
        Some(self.path_of(native_id))
    }

    /// Hand the authority to every child, so the mesh child gates each peer's
    /// access as it does when it is mounted on its own. Without it that child
    /// would serve the folder to every trusted peer whatever its grants say.
    async fn set_data_authority(&self, authority: Arc<dyn DataAuthority>) {
        for child in &self.inner.children {
            child.backend.set_data_authority(authority.clone()).await;
        }
    }

    /// Stop the placement loop and wait for it to end, then close every
    /// child. Every child is closed even when one fails; the errors are
    /// reported together.
    async fn close(&self) -> Result<()> {
        let running = self.placement_loop().take();
        let mut failures = Vec::new();
        if let Some((stop, task)) = running {
            // No receiver left means the loop already ended.
            let _ = stop.send(true);
            if let Err(error) = task.await {
                failures.push(format!("placement loop: {error}"));
            }
        }
        for child in &self.inner.children {
            if let Err(error) = child.backend.close().await {
                failures.push(format!("{}: {error:#}", child.name));
            }
        }
        if failures.is_empty() {
            Ok(())
        } else {
            anyhow::bail!(
                "closing composite {}: {}",
                self.inner.id,
                failures.join("; ")
            )
        }
    }

    fn acknowledges(&self, target: &str) -> bool {
        target == self.inner.id
            || self.inner.child(target).is_some_and(|c| c.target.is_some())
            || self.inner.own_target().is_some_and(|t| t.name == target)
    }

    async fn path_holdings(&self, path: &Path) -> Result<PathHoldings> {
        placement::holdings(&self.inner, path).await
    }

    fn observe_replication(&self, listener: &Arc<cascade_engine::observers::Listener>) -> bool {
        self.inner.replication_observers.add(listener);
        true
    }

    fn replication_status(&self) -> Option<ReplicationStatus> {
        self.inner
            .replication
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The union of the children's listings of the directory, each child asked by its own id for it: its root container for the composite's root, otherwise the id its metadata gives the directory's path. A child that does not hold the directory contributes nothing.
    async fn list_children(&self, parent_native_id: &str) -> Result<Vec<FileEntry>> {
        let parent = self.path_of(parent_native_id);
        let mut seen: Vec<FileEntry> = Vec::new();
        let mut names = HashSet::new();
        for child in &self.inner.children {
            let child_parent = if parent.as_os_str().is_empty() {
                child.backend.root_native_id().to_owned()
            } else {
                match child.backend.metadata(&parent).await {
                    Ok(entry) => entry.id.native_id().to_owned(),
                    Err(error) if is_not_found(&error) => continue,
                    Err(error) => return Err(error),
                }
            };
            for entry in child.backend.list_children(&child_parent).await? {
                if names.insert(entry.name.clone()) {
                    let path = entry.id.native_id().trim_start_matches('/').to_owned();
                    seen.push(self.inner.entry(&path, &entry));
                }
            }
        }
        Ok(seen)
    }

    async fn poll_interval(&self) -> Option<Duration> {
        let mut shortest: Option<Duration> = None;
        for child in &self.inner.children {
            if let Some(interval) = child.backend.poll_interval().await {
                shortest = Some(shortest.map_or(interval, |s| s.min(interval)));
            }
        }
        shortest
    }
}

/// Prefix the versions a child's commit error carries with the child's name,
/// so the caller can pass them back as preconditions.
fn prefix_versions(error: anyhow::Error, authority: &str) -> anyhow::Error {
    let prefix =
        |v: Option<ContentVersion>| v.map(|v| ContentVersion::new(format!("{authority}:{v}")));
    match error.downcast::<CommitError>() {
        Ok(CommitError::PreconditionFailed {
            path,
            expected,
            actual,
        }) => CommitError::PreconditionFailed {
            path,
            expected: prefix(expected),
            actual: prefix(actual),
        }
        .into(),
        Ok(other) => other.into(),
        Err(error) => error,
    }
}

/// Build a composite backend from its TOML config, constructing each child
/// through `factory`.
///
/// ```toml
/// config_root = "/path/to/tree"      # its .cascade declares [[target]] and [policy]
/// placement_interval_secs = 30
/// [children.mesh]
/// type = "p2p"
/// # ...the P2P backend's own keys
/// [children.r2]
/// type = "s3"
/// # ...the S3 backend's own keys
/// ```
///
/// # Errors
///
/// A missing or malformed key, a child the factory cannot build, an invalid
/// target list, or no Tokio runtime for the placement loop.
pub fn create_backend(
    name: &str,
    config: &toml::Value,
    factory: &dyn BackendFactory,
) -> Result<CompositeBackend> {
    let root = config
        .get("config_root")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("composite {name}: config_root is required"))?;
    let interval = config
        .get("placement_interval_secs")
        .map(|v| {
            v.as_integer()
                .and_then(|secs| u64::try_from(secs).ok())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "composite {name}: placement_interval_secs must be a positive integer"
                    )
                })
        })
        .transpose()?
        .unwrap_or(30);
    let tree = TreePolicy::new(PathBuf::from(root))?;
    let targets = tree.targets().to_vec();
    let mut children = Vec::new();
    let table = config
        .get("children")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| anyhow::anyhow!("composite {name}: [children] is required"))?;
    for (child_name, child_config) in table {
        let child_type = child_config
            .get("type")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("composite {name}: child {child_name} has no type"))?;
        let body = toml::to_string(child_config)?;
        children.push((
            child_name.clone(),
            factory.create(child_name, child_type, &body)?,
        ));
    }
    let backend = CompositeBackend::new(CompositeConfig {
        id: name.to_owned(),
        display_name: name.to_owned(),
        children,
        targets,
        policy: Arc::new(tree),
    })?;
    backend.start_placement(Duration::from_secs(interval))?;
    Ok(backend)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
