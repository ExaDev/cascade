//! Sync runner — orchestrates change polling across all backends.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::backend::Backend;
use crate::cache::pin::PinMatcher;
#[cfg(feature = "native")]
use crate::changefeed::ChangeFeed;
use crate::config::ConfigResolver;
#[cfg(feature = "p2p")]
use crate::p2p_bridge::P2pBridge;
use crate::portable::{FileSystem, RuntimeHandle, StateStorage};
use crate::presenter::VfsPresenter;
use crate::sync::conflict::{ConflictCheck, check_conflict, conflict_name, conflict_vfs_path};
use crate::sync::mount_path::{apply_mount_prefix, strip_mount_prefix};
use crate::types::{
    CacheState, Change, FileEntry, FileId, ItemId, ParkCause, ParkedChange, VfsItem,
};

/// Default poll interval when the backend doesn't specify one.
#[allow(unknown_lints, clippy::duration_suboptimal_units)]
const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(60);

/// The number a runner gives its first sync cycle of each backend.
const FIRST_CYCLE: u64 = 1;

/// Scheduled attempts a parked change gets; after the last, only its parent
/// being stored makes it tried again.
const PARK_RETRY_LIMIT: u32 = 8;

/// Cycles from a failed attempt to the next scheduled one: one after the
/// first attempt, doubling with each attempt after it.
const fn retry_delay(attempts: u32) -> u64 {
    1 << attempts.saturating_sub(1)
}

/// What one application of parked and new changes did.
#[derive(Debug, Default)]
struct ApplyOutcome {
    /// The changes applied, in application order, each with its assembled
    /// path.
    applied: Vec<Change>,
    /// The changes not applied, to be stored as parked.
    parked: Vec<ParkedChange>,
}

/// A change waiting to be applied within one cycle.
#[derive(Debug)]
struct Pending {
    change: Change,
    /// Whether this cycle is one the change is scheduled to be tried in.
    scheduled: bool,
    /// Whether the change's last failure was a missing parent.
    waits_for_parent: bool,
    /// The parked record the change came from, if it was parked before.
    record: Option<ParkedChange>,
    /// The cause of this cycle's failed attempt, if one was made.
    failure: Option<ParkCause>,
}

/// A failure to apply a change other than a missing parent.
fn failed(error: impl std::fmt::Display) -> ParkCause {
    ParkCause::Failed {
        message: format!("{error:#}"),
    }
}

/// The parked record for a change left unapplied in `cycle`, logging a
/// change when it is first parked and when its scheduled attempts run out.
fn park(item: Pending, cycle: u64, backend_id: &str) -> ParkedChange {
    let id = item.change.entry().id.clone();
    let Some(cause) = item.failure else {
        // Not tried this cycle: off its schedule, or held behind an earlier
        // change to the same item.
        return item.record.unwrap_or(ParkedChange {
            change: item.change,
            cause: ParkCause::Behind { id },
            attempts: 0,
            retry_at_cycle: cycle,
        });
    };
    // An unscheduled try (only a parked change has one: its parent was looked
    // up) is not an attempt.
    let record = match item.record {
        Some(record) if !item.scheduled => return ParkedChange { cause, ..record },
        record => record,
    };
    let previous = record.as_ref().map_or(0, |record| record.attempts);
    let attempts = previous.saturating_add(1);
    if record.is_none() {
        tracing::warn!(
            backend = %backend_id,
            item = ?id,
            cause = %cause,
            "change parked: it is retried on a backoff and applied once it can be"
        );
    } else if attempts == PARK_RETRY_LIMIT {
        tracing::error!(
            backend = %backend_id,
            item = ?id,
            cause = %cause,
            attempts,
            "parked change still cannot be applied: no more scheduled retries"
        );
    } else {
        tracing::debug!(backend = %backend_id, item = ?id, cause = %cause, attempts, "parked change retried");
    }
    ParkedChange {
        change: item.change,
        cause,
        attempts,
        retry_at_cycle: cycle.saturating_add(retry_delay(attempts)),
    }
}

/// A backend paired with the VFS mount prefix it is mounted at in the tree.
///
/// The runner sources both halves from the same `VfsTree` mount table the
/// router uses ([`VfsTree::children`](crate::vfs::VfsTree::children)), so the
/// prefix the runner stamps into each item's path cannot drift from the prefix
/// the router resolves on. A backend mounted at `/` carries the empty prefix,
/// for which [`apply_mount_prefix`]/[`strip_mount_prefix`] are no-ops and the
/// VFS path is byte-identical to the backend-relative path.
#[derive(Clone)]
pub struct MountedRunnerBackend {
    /// The VFS prefix the backend is mounted at (empty for a backend at `/`).
    pub mount_prefix: PathBuf,
    /// The backend instance.
    pub backend: Arc<dyn Backend>,
}

impl MountedRunnerBackend {
    /// Pair a backend with its VFS mount prefix.
    #[must_use]
    pub fn new(mount_prefix: PathBuf, backend: Arc<dyn Backend>) -> Self {
        Self {
            mount_prefix,
            backend,
        }
    }
}

impl std::fmt::Debug for MountedRunnerBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MountedRunnerBackend")
            .field("mount_prefix", &self.mount_prefix)
            .field("backend_id", &self.backend.id())
            .finish()
    }
}

/// Orchestrates change polling across all registered backends.
///
/// For each backend, periodically calls `changes(cursor)` to get incremental
/// updates, applies them to the state database, and notifies the presenter.
///
/// Uses portable traits ([`StateStorage`], [`RuntimeHandle`], [`FileSystem`])
/// instead of concrete tokio/rusqlite types so it compiles to both native and
/// WASM targets.
pub struct SyncRunner<R: RuntimeHandle> {
    storage: Arc<dyn StateStorage>,
    fs: Arc<dyn FileSystem>,
    runtime: R,
    backends: Vec<MountedRunnerBackend>,
    presenter: Arc<dyn VfsPresenter>,
    config: Arc<ConfigResolver>,
    #[cfg(feature = "p2p")]
    p2p: Option<P2pBridge>,
    /// Optional engine-side change index. When present, every applied
    /// batch is also filed here so presenters can serve per-parent
    /// `enumerateChanges` deltas without running a second poll loop.
    /// Available only on native builds (uses `tokio::sync::RwLock`).
    #[cfg(feature = "native")]
    change_feed: Option<Arc<ChangeFeed>>,
    /// The sync cycles run so far, per backend id, counting the backoff of
    /// parked changes.
    cycles: Mutex<HashMap<String, u64>>,
}

impl<R: RuntimeHandle> std::fmt::Debug for SyncRunner<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let backend_count = self.backends.len();
        let mut binding = f.debug_struct("SyncRunner");
        let s = binding.field("backend_count", &backend_count);
        #[cfg(feature = "p2p")]
        {
            s.field("p2p_enabled", &self.p2p.is_some());
        }
        s.finish_non_exhaustive()
    }
}

impl<R: RuntimeHandle> SyncRunner<R> {
    /// Create a new sync runner backed by portable traits.
    pub fn new(
        storage: Arc<dyn StateStorage>,
        fs: Arc<dyn FileSystem>,
        runtime: R,
        backends: Vec<MountedRunnerBackend>,
        presenter: Arc<dyn VfsPresenter>,
        config: Arc<ConfigResolver>,
    ) -> Self {
        Self {
            storage,
            fs,
            runtime,
            backends,
            presenter,
            config,
            #[cfg(feature = "p2p")]
            p2p: None,
            #[cfg(feature = "native")]
            change_feed: None,
            cycles: Mutex::new(HashMap::new()),
        }
    }

    /// Attach a P2P bridge for block-level file sharing.
    #[must_use]
    #[cfg(feature = "p2p")]
    pub fn with_p2p(mut self, p2p: P2pBridge) -> Self {
        self.p2p = Some(p2p);
        self
    }

    /// Attach the engine-side change feed.
    ///
    /// Once attached, each applied poll batch is filed into the feed so
    /// presenters (e.g. the File Provider bridge's `enumerateChanges`) can
    /// serve per-parent deltas from the same poll loop the runner already
    /// drives.
    ///
    /// Only available on native builds (the change feed uses
    /// `tokio::sync::RwLock`).
    #[must_use]
    #[cfg(feature = "native")]
    pub fn with_change_feed(mut self, change_feed: Arc<ChangeFeed>) -> Self {
        self.change_feed = Some(change_feed);
        self
    }

    /// Perform an initial sync for all backends, then start the polling loop.
    ///
    /// This runs until `cancel` is set to `true`.
    pub async fn run(self, cancel: Arc<std::sync::atomic::AtomicBool>) -> anyhow::Result<()> {
        use std::sync::atomic::Ordering;

        // Initial sync — get full snapshot for each backend.
        for mounted in &self.backends {
            if cancel.load(Ordering::Relaxed) {
                tracing::info!(backend = %mounted.backend.id(), "sync cancelled during initial sync");
                return Ok(());
            }

            match self.sync_backend(mounted).await {
                Ok(count) => {
                    tracing::info!(backend = %mounted.backend.id(), changes = count, "initial sync complete");
                }
                Err(e) => {
                    tracing::error!(backend = %mounted.backend.id(), error = %e, "initial sync failed");
                    #[cfg(feature = "native")]
                    self.record_failure(mounted.backend.id(), &e);
                }
            }
        }

        // Flush any dirty files after initial sync so pending writes
        // are uploaded before entering the polling loop.
        self.flush_dirty_files().await;

        // Hydrate the presenter with all existing DB items.
        // The sync loop only emits incremental changes, so without this
        // the presenter would remain empty on restart when no new changes exist.
        if let Err(e) = self.hydrate_presenter().await {
            tracing::warn!(error = %e, "failed to hydrate presenter from DB");
        }

        // Polling loop.
        loop {
            let interval = self.effective_poll_interval().await;
            let () = self.runtime.sleep(interval).await;

            if cancel.load(Ordering::Relaxed) {
                tracing::info!("sync runner cancelled");
                return Ok(());
            }

            for mounted in &self.backends {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(());
                }

                match self.sync_backend(mounted).await {
                    Ok(count) if count > 0 => {
                        tracing::debug!(backend = %mounted.backend.id(), changes = count, "sync cycle");
                    }
                    Ok(_) => {}
                    Err(e) => {
                        tracing::warn!(backend = %mounted.backend.id(), error = %e, "sync cycle failed");
                        #[cfg(feature = "native")]
                        self.record_failure(mounted.backend.id(), &e);
                    }
                }
            }

            // Flush dirty files after each remote sync cycle.
            // Remote changes are applied first, then local writes are uploaded.
            self.flush_dirty_files().await;
        }
    }

    /// Sync a single backend: fetch changes, apply to DB, notify presenter.
    /// Returns the number of changes applied.
    ///
    /// The changes parked for the backend in earlier cycles are applied
    /// together with the new batch (see [`Self::apply_changes`]); whatever is
    /// still unapplied is stored as parked before the backend's new cursor,
    /// so the cursor always moves past the batch and nothing it carried is
    /// lost. An error is returned only when the backend's feed or the state
    /// store fails, never because one change could not be applied.
    async fn sync_backend(&self, mounted: &MountedRunnerBackend) -> anyhow::Result<usize> {
        let backend = &mounted.backend;
        let backend_id = backend.id();
        let cycle = self.next_cycle(backend_id);
        let cursor = self
            .storage
            .get_cursor(backend_id)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let (changes, new_cursor) = backend.changes(cursor.as_ref()).await?;
        let parked = self
            .storage
            .get_parked(backend_id)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;

        let outcome = self.apply_changes(mounted, parked, &changes, cycle).await;

        self.storage
            .set_parked(backend_id, &outcome.parked)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        self.storage
            .set_cursor(backend_id, &new_cursor)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;

        // File the applied (post-ignore-filter) changes into the engine's
        // per-parent change index, if one is attached. This is the single
        // canonical poll loop — the feed never polls backends itself.
        #[cfg(feature = "native")]
        if let Some(feed) = &self.change_feed {
            feed.record(backend_id, &outcome.applied);
        }

        Ok(outcome.applied.len())
    }

    /// Tell the change feed, if one is attached, that a cycle for `backend_id` failed.
    #[cfg(feature = "native")]
    fn record_failure(&self, backend_id: &str, error: &anyhow::Error) {
        if let Some(feed) = &self.change_feed {
            feed.record_failure(backend_id, &format!("{error:#}"));
        }
    }

    /// Advance and return the sync cycle count of `backend_id`, starting at
    /// [`FIRST_CYCLE`].
    fn next_cycle(&self, backend_id: &str) -> u64 {
        let mut cycles = self
            .cycles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let cycle = cycles
            .entry(backend_id.to_owned())
            .or_insert(FIRST_CYCLE - 1);
        *cycle += 1;
        *cycle
    }

    /// Apply the changes parked in earlier cycles, then `changes`, to the
    /// state database and the presenter, in the order the backend reported
    /// them except where an entry's parent comes later. Files matching
    /// `.cascade` ignore rules are skipped.
    ///
    /// A change that cannot be applied does not stop the others. A change
    /// whose parent is not stored yet waits, and is tried again in the same
    /// cycle once a pass applies something, so a batch listing a child before
    /// its parent is applied whole, parent first. A change to an item that
    /// has an earlier change waiting waits behind it, so changes to one item
    /// are never applied out of order. Whatever remains is returned as
    /// parked: a change is retried on a backoff counted in cycles (see
    /// [`retry_delay`]) for [`PARK_RETRY_LIMIT`] attempts, each in the first
    /// cycle of a runner too, and a change waiting for its parent is also
    /// tried in every cycle, at the cost of one lookup, so it applies in the
    /// cycle its parent does. Parking is logged once, and so is reaching the
    /// limit.
    ///
    /// # Path assembly
    ///
    /// For every `Created`, `Updated`, and `Moved` entry the runner assembles
    /// the item's full, mount-prefixed VFS path *once, on the way in*, before
    /// any of the four downstream consumers see it (`upsert_file`,
    /// `presenter.upsert_item`, and the `is_ignored_entry` / `is_pinned_entry`
    /// / `exceeds_max_file_length` rule checks). The assembled path is the
    /// mount prefix joined with the parent's already-stored VFS path joined
    /// with the entry's basename — see [`Self::repath_entry`]. A backend
    /// mounted at `/` carries the empty prefix, so its assembled path is
    /// byte-identical to the pre-refactor mount-relative path.
    ///
    /// `Deleted` carries no surviving entry to re-path: deletion is keyed on
    /// the stable [`ItemId`], which the mount prefix never
    /// touches.
    async fn apply_changes(
        &self,
        mounted: &MountedRunnerBackend,
        parked: Vec<ParkedChange>,
        changes: &[Change],
        cycle: u64,
    ) -> ApplyOutcome {
        let mut pending: Vec<Pending> = parked
            .into_iter()
            .map(|record| {
                let scheduled = record.attempts < PARK_RETRY_LIMIT
                    && (cycle == FIRST_CYCLE || cycle >= record.retry_at_cycle);
                Pending {
                    change: record.change.clone(),
                    scheduled,
                    waits_for_parent: matches!(record.cause, ParkCause::MissingParent { .. }),
                    record: Some(record),
                    failure: None,
                }
            })
            .chain(changes.iter().map(|change| Pending {
                change: change.clone(),
                scheduled: true,
                waits_for_parent: false,
                record: None,
                failure: None,
            }))
            .collect();
        let mut applied = Vec::new();

        loop {
            let mut progressed = false;
            let mut held: HashSet<ItemId> = HashSet::new();
            let mut waiting = Vec::new();
            for mut item in pending {
                let id = item.change.entry().id.clone();
                let tried_before = item.failure.is_some();
                // A change already tried this cycle is tried again only while
                // it waits for its parent; a parked change off its schedule
                // only when it waits for its parent too.
                let due = if tried_before {
                    item.waits_for_parent
                } else {
                    item.scheduled || item.waits_for_parent
                };
                if held.contains(&id) || !due {
                    held.insert(id);
                    waiting.push(item);
                    continue;
                }
                match self.apply_change(mounted, &item.change).await {
                    Ok(change) => {
                        applied.extend(change);
                        progressed = true;
                    }
                    Err(cause) => {
                        item.waits_for_parent = matches!(cause, ParkCause::MissingParent { .. });
                        item.failure = Some(cause);
                        held.insert(id);
                        waiting.push(item);
                    }
                }
            }
            pending = waiting;
            if !progressed || pending.is_empty() {
                break;
            }
        }

        let parked = pending
            .into_iter()
            .map(|item| park(item, cycle, mounted.backend.id()))
            .collect();
        ApplyOutcome { applied, parked }
    }

    /// Apply one change, returning it as applied (with its assembled path)
    /// or `None` when a rule skipped it.
    async fn apply_change(
        &self,
        mounted: &MountedRunnerBackend,
        change: &Change,
    ) -> Result<Option<Change>, ParkCause> {
        let prefix = &mounted.mount_prefix;
        let backend = mounted.backend.as_ref();
        // Re-assemble the surviving entry of each variant with its full,
        // mount-prefixed VFS path stamped into `entry.path`. The applied
        // change carries the re-pathed entry so the change feed and any later
        // consumer observe the same VFS path.
        let repathed = match change {
            Change::Created(entry) => {
                Change::Created(self.repath_entry(prefix, backend, entry).await?)
            }
            Change::Updated { old, new } => Change::Updated {
                old: old.clone(),
                new: self.repath_entry(prefix, backend, new).await?,
            },
            Change::Moved { from, to } => Change::Moved {
                from: from.clone(),
                to: self.repath_entry(prefix, backend, to).await?,
            },
            // Deletion is keyed on the stable ItemId; there is no path to
            // assemble.
            Change::Deleted(entry) => Change::Deleted(entry.clone()),
        };

        match &repathed {
            Change::Created(entry) => {
                if self.is_ignored_entry(entry) {
                    return Ok(None);
                }
                if self.exceeds_max_file_length(entry).await {
                    tracing::warn!(
                        path = %entry.path,
                        "file exceeds max file length rule — skipped"
                    );
                    return Ok(None);
                }
                self.storage.upsert_file(entry).await.map_err(failed)?;
                self.apply_pin_rules(entry).await.map_err(failed)?;
                // Index cached files for P2P sharing.
                #[cfg(feature = "p2p")]
                if let Some(bridge) = &self.p2p
                    && entry.size.is_some_and(|s| s > 0)
                    && let Err(e) = bridge.index_file(&entry.path, &Vec::new()).await
                {
                    tracing::debug!(
                        path = %entry.path,
                        error = %e,
                        "P2P indexing skipped for file without local data"
                    );
                }
                let item: VfsItem = entry.clone().into();
                self.presenter.upsert_item(item).await.map_err(failed)?;
            }
            Change::Updated { new, .. } => {
                if self.is_ignored_entry(new) {
                    return Ok(None);
                }
                if self.exceeds_max_file_length(new).await {
                    tracing::warn!(
                        path = %new.path,
                        "file exceeds max file length rule — skipped"
                    );
                    return Ok(None);
                }
                // Check for conflict: if the local file is dirty and remote changed.
                let local = self.storage.get_file(&new.id).await.map_err(failed)?;
                if let Some(local) = local {
                    match check_conflict(&local, new, false) {
                        ConflictCheck::Conflict {
                            local_entry,
                            remote_entry: _,
                        } => {
                            // The remote version wins. The local version is
                            // kept as a conflict copy at the same VFS path
                            // as the original, with a timestamped device
                            // suffix inserted before the extension.
                            //
                            // `conflict_vfs_path` operates on the full,
                            // mount-prefixed VFS path so the conflict copy
                            // lands inside the correct directory under the
                            // mount — not just at the bare basename.
                            let conflict_file_name = conflict_name(&local_entry.name, "cascade");
                            let conflict_path = conflict_vfs_path(&local_entry.path, "cascade");
                            tracing::warn!(
                                original = %local_entry.path,
                                conflict = %conflict_path,
                                "conflict detected — local version preserved as conflict copy"
                            );
                            // Synthesise a conflict-copy entry: a new ItemId
                            // (the native id with a `.conflict` suffix so it
                            // is distinct in the backend's namespace) stamped
                            // with the full, mount-prefixed conflict path.
                            let conflict_id = ItemId::new(
                                local_entry.id.backend_id(),
                                &format!("{}.conflict", local_entry.id.native_id()),
                            );
                            let conflict_entry = FileEntry::file(
                                conflict_id,
                                local_entry.parent_id.clone(),
                                conflict_file_name,
                            )
                            .with_path(conflict_path)
                            .with_size(local_entry.size)
                            .with_hash(local_entry.hash.clone());
                            if let Err(e) = self.storage.upsert_file(&conflict_entry).await {
                                tracing::warn!(
                                    error = %e,
                                    "failed to store conflict copy entry"
                                );
                            } else {
                                let conflict_item: VfsItem = conflict_entry.into();
                                if let Err(e) = self.presenter.upsert_item(conflict_item).await {
                                    tracing::warn!(
                                        error = %e,
                                        "failed to surface conflict copy in presenter"
                                    );
                                }
                            }
                        }
                        ConflictCheck::NoConflict => {}
                    }
                }
                self.storage.upsert_file(new).await.map_err(failed)?;
                self.apply_pin_rules(new).await.map_err(failed)?;
                let item: VfsItem = new.clone().into();
                self.presenter.upsert_item(item).await.map_err(failed)?;
            }
            Change::Deleted(entry) => {
                self.storage.delete_file(&entry.id).await.map_err(failed)?;
                self.presenter
                    .delete_item(&entry.id)
                    .await
                    .map_err(failed)?;
            }
            Change::Moved { to, .. } => {
                if self.is_ignored_entry(to) {
                    return Ok(None);
                }
                if self.exceeds_max_file_length(to).await {
                    tracing::warn!(
                        path = %to.path,
                        "file exceeds max file length rule — skipped"
                    );
                    return Ok(None);
                }
                self.storage.upsert_file(to).await.map_err(failed)?;
                self.apply_pin_rules(to).await.map_err(failed)?;
                let item: VfsItem = to.clone().into();
                self.presenter.upsert_item(item).await.map_err(failed)?;
            }
        }

        Ok(Some(repathed))
    }

    /// Return a clone of `entry` with its full, mount-prefixed VFS path stamped
    /// into [`FileEntry::path`].
    ///
    /// The parent's already-stored VFS path (the full, mount-prefixed
    /// `files.path` value) is looked up via [`StateStorage::get_file_path`] and
    /// the entry's basename is joined onto it.
    ///
    /// When the parent has no stored path, the parent is either a recognised
    /// backend root container, in which case the entry sits directly under the
    /// mount prefix and its path is `apply_mount_prefix(prefix, name)`, or it
    /// has not been applied yet, which is [`ParkCause::MissingParent`]: the
    /// path is never guessed from the basename.
    async fn repath_entry(
        &self,
        prefix: &Path,
        backend: &dyn Backend,
        entry: &FileEntry,
    ) -> Result<FileEntry, ParkCause> {
        let vfs_path = match self
            .storage
            .get_file_path(&entry.parent_id)
            .await
            .map_err(failed)?
        {
            // The parent's stored path is already the full, mount-prefixed VFS
            // path; the child sits directly beneath it.
            Some(parent_path) => format!("{parent_path}/{}", entry.name),
            // No stored parent: a recognised backend root container places the
            // entry directly under the mount prefix.
            None if backend.is_root_native_id(entry.parent_id.native_id()) => {
                apply_mount_prefix(prefix, &entry.name)
            }
            None => {
                return Err(ParkCause::MissingParent {
                    parent: entry.parent_id.clone(),
                });
            }
        };
        Ok(entry.clone().with_path(vfs_path))
    }

    /// Pin `entry` when it matches a pin rule (see [`Self::is_pinned_entry`]).
    ///
    /// Storing an entry resets its cache state to online, so this runs after
    /// every store of a created, updated or moved entry.
    async fn apply_pin_rules(&self, entry: &crate::types::FileEntry) -> anyhow::Result<()> {
        if self.is_pinned_entry(entry).await {
            self.storage
                .update_cache_state(&entry.id, CacheState::Pinned)
                .await
                .map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        Ok(())
    }

    /// Check if a file entry matches any pin rule.
    ///
    /// Pin globs are matched against the entry's full, mount-prefixed VFS path,
    /// the same path the entry is stored under. For a backend mounted at `/`
    /// the prefix is empty, so the matched string is byte-identical to the
    /// pre-refactor mount-relative path and existing pin rules behave
    /// unchanged.
    async fn is_pinned_entry(&self, entry: &crate::types::FileEntry) -> bool {
        let path = Path::new(&entry.path);
        PinMatcher::load(&*self.storage)
            .await
            .is_ok_and(|matcher| matcher.is_pinned(path))
    }

    /// Check if a file entry exceeds an applicable max file length rule.
    ///
    /// Returns `true` when the file should be skipped (its size exceeds the
    /// limit). Files with no known size (`None`) are not blocked — the size
    /// is only known after listing, not after download. Rules are checked in
    /// priority order (highest first); the first matching rule wins.
    async fn exceeds_max_file_length(&self, entry: &crate::types::FileEntry) -> bool {
        let Some(size) = entry.size else {
            return false;
        };
        let Ok(rules) = self
            .storage
            .list_max_file_length_rules()
            .await
            .map_err(|e| {
                tracing::debug!(error = %e, "failed to load max file length rules");
                e
            })
        else {
            return false;
        };
        // Match against the full, mount-prefixed VFS path. At-root backends
        // carry an empty prefix, so this is byte-identical to the pre-refactor
        // mount-relative path.
        let path_str = entry.path.as_str();
        for rule in &rules {
            if glob_matches(&rule.path_glob, path_str) && size > rule.max_bytes {
                return true;
            }
        }
        false
    }

    /// Check if a file entry should be ignored based on `.cascade` config.
    ///
    /// Ignore rules are matched against the entry's full, mount-prefixed VFS
    /// path — the same anchoring as the pin and max-file-length checks. For a
    /// backend mounted at `/` the prefix is empty, so the matched string is
    /// byte-identical to the pre-refactor mount-relative path.
    fn is_ignored_entry(&self, entry: &crate::types::FileEntry) -> bool {
        let path = Path::new(&entry.path);
        self.config.is_ignored(path, entry.is_dir)
    }

    /// Determine the effective poll interval. Uses the shortest interval
    /// reported by any backend, falling back to the default.
    async fn effective_poll_interval(&self) -> Duration {
        let mut interval = DEFAULT_POLL_INTERVAL;
        for mounted in &self.backends {
            if let Some(backend_interval) = mounted.backend.poll_interval().await
                && backend_interval < interval
            {
                interval = backend_interval;
            }
        }
        interval
    }

    /// Flush all dirty files: upload each to its owning backend and clear
    /// the dirty flag on success. Failures are logged and skipped so that
    /// one failing upload does not block the rest.
    ///
    /// Returns the number of files successfully uploaded.
    ///
    /// # Write-back mechanism
    ///
    /// This function is the upload half of the write-back cache: a presenter
    /// that writes data to a local `cache_dir` should call
    /// `StateStorage::mark_dirty` after the write so that this function picks it
    /// up on the next sync cycle and uploads to the backend.
    ///
    /// Currently no presenter implements write-back (the `WebDAV` PUT path
    /// uploads directly; the NFS WRITE proc returns ROFS), so this
    /// function always returns 0 in production. The mechanism is in place for
    /// future write-back presenters (FUSE, local-backend adopt-and-sync).
    async fn flush_dirty_files(&self) -> usize {
        let dirty_files = match self.storage.list_dirty_files().await {
            Ok(files) => files,
            Err(e) => {
                tracing::error!(error = %e, "failed to list dirty files");
                return 0;
            }
        };

        let mut flushed = 0;

        for record in &dirty_files {
            let Some(mounted) = self
                .backends
                .iter()
                .find(|m| m.backend.id() == record.backend_id)
            else {
                tracing::warn!(
                    file = %record.id,
                    backend_id = %record.backend_id,
                    "no backend found for dirty file — skipping"
                );
                continue;
            };
            let backend = &mounted.backend;

            let Some(local_path_str) = &record.local_path else {
                tracing::warn!(
                    file = %record.id,
                    "dirty file has no local path — skipping"
                );
                continue;
            };
            let local_path = std::path::PathBuf::from(local_path_str);

            if self
                .fs
                .exists(&local_path)
                .await
                .is_ok_and(|exists| !exists)
            {
                tracing::warn!(
                    file = %record.id,
                    path = %local_path.display(),
                    "dirty file missing from disk — skipping"
                );
                continue;
            }

            let data = match self.fs.read_file(&local_path).await {
                Ok(d) => d,
                Err(e) => {
                    tracing::error!(
                        file = %record.id,
                        path = %local_path.display(),
                        error = %e,
                        "failed to read dirty file — skipping"
                    );
                    continue;
                }
            };

            // The stored `record.path` is the full, mount-prefixed VFS path.
            // The backend understands only its own native, mount-relative paths,
            // so strip the mount prefix on the way out — the exact inverse of
            // the assembly the runner performed on the way in. A backend mounted
            // at `/` carries the empty prefix, so this is a no-op and the path
            // is byte-identical to the pre-refactor value.
            let Some(native_path) = strip_mount_prefix(&mounted.mount_prefix, &record.path) else {
                tracing::error!(
                    file = %record.id,
                    path = %record.path,
                    mount_prefix = %mounted.mount_prefix.display(),
                    "dirty file path does not lie under its backend's mount prefix \
                     — routing bug, skipping"
                );
                continue;
            };
            let upload_path = PathBuf::from(native_path);
            let parent_file_id = FileId(record.parent_id.native_id().to_string());

            match backend.upload(&upload_path, &data, &parent_file_id).await {
                Ok(_updated_entry) => {
                    if let Err(e) = self.storage.clear_dirty(&record.id).await {
                        tracing::error!(
                            file = %record.id,
                            error = %e,
                            "failed to clear dirty flag after upload"
                        );
                    } else {
                        flushed += 1;
                    }
                }
                Err(e) => {
                    tracing::warn!(
                        file = %record.id,
                        path = %record.path,
                        error = %e,
                        "upload failed for dirty file — will retry next cycle"
                    );
                }
            }
        }

        if flushed > 0 {
            tracing::info!(flushed, "dirty file flush complete");
        }

        flushed
    }

    /// Hydrate the presenter with the existing mount layout from the state DB.
    ///
    /// Called once after the initial sync so a cold restart shows the same view
    /// the lazy `read_dir`/`PROPFIND` path would build, without waiting for a new
    /// change to arrive. Two things are surfaced for each configured mount:
    ///
    /// 1. The mount's top-level entries — the immediate children of the backend's
    ///    declared root container ([`Backend::root_native_id`]), each carrying its
    ///    already-stored, mount-prefixed [`FileEntry::path`]. There is no
    ///    `{backend}:root` literal or most-common-parent heuristic: the backend
    ///    names its own root container.
    /// 2. The neutral root's own child — the synthetic mount-point directory for
    ///    a backend mounted directly beneath the neutral root (a single-segment
    ///    mount prefix), mirroring the directory [`VfsTree::read_dir`](crate::vfs::VfsTree::read_dir) injects
    ///    lazily so the mount point is visible from a cold start even when the
    ///    backend holds no files yet. A backend mounted at `/` (the empty prefix)
    ///    is the root itself and injects no mount-point directory; a nested mount
    ///    (a multi-segment prefix) is the child of another backend's subtree, not
    ///    of the neutral root, so `read_dir` injects it lazily and hydration
    ///    leaves it alone.
    ///
    /// Deeper directories stay lazy — presenters expand them on demand.
    ///
    /// The mount table ([`Self::backends`]) is the single source of truth for the
    /// prefix and root id, the same table the router resolves on, so hydration
    /// cannot disagree with routing about where a backend lives.
    async fn hydrate_presenter(&self) -> anyhow::Result<()> {
        let mut total = 0;
        for mounted in &self.backends {
            let backend = mounted.backend.as_ref();
            let root_id = ItemId::new(backend.id(), backend.root_native_id());

            // The mount's top-level entries: direct children of the backend's
            // root container, already stored at their full mount-prefixed paths.
            let entries = self
                .storage
                .list_children(&root_id.0)
                .await
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            for entry in &entries {
                let item: VfsItem = entry.clone().into();
                if let Err(e) = self.presenter.upsert_item(item).await {
                    tracing::debug!(id = %entry.id, error = %e, "failed to hydrate item");
                }
            }
            total += entries.len();

            // The neutral root's child: the synthetic mount-point directory.
            // Inject it exactly once per top-level mount so the mount point shows
            // on a cold start regardless of content.
            if let Some(mount_dir) = mount_point_item(&mounted.mount_prefix, &root_id) {
                if let Err(e) = self.presenter.upsert_item(mount_dir).await {
                    tracing::debug!(prefix = %mounted.mount_prefix.display(), error = %e, "failed to hydrate mount point");
                } else {
                    total += 1;
                }
            }
        }
        tracing::info!(count = total, "presenter hydrated from DB");
        Ok(())
    }
}

/// Build the synthetic mount-point directory a top-level mount contributes to
/// the neutral root, or `None` when the mount contributes no such directory.
///
/// A mount-point directory exists only for a backend mounted directly beneath
/// the neutral root — a single-segment prefix such as `personal`. Its
/// `parent_id` is the neutral root's container so presenters list it under the
/// absolute root; its `id` is the backend's root container so a request that
/// descends into it routes straight to the owning backend; and its `path` is the
/// mount prefix itself.
///
/// Returns `None` for:
/// - the empty prefix (a backend mounted at `/`), which *is* the root rather
///   than a directory under it, so it injects nothing; and
/// - a multi-segment prefix (a nested mount), whose mount-point directory is a
///   child of another backend's subtree — [`VfsTree::read_dir`](crate::vfs::VfsTree::read_dir) injects that one
///   lazily into the parent backend's listing, so eager hydration must not also
///   surface it under the neutral root.
fn mount_point_item(prefix: &Path, root_id: &ItemId) -> Option<VfsItem> {
    let mut components = prefix.components();
    let first = components.next()?;
    // A nested mount has a further component beyond the first; its mount-point
    // directory belongs to the parent backend's subtree, not the neutral root.
    if components.next().is_some() {
        return None;
    }
    let name = first.as_os_str().to_string_lossy().into_owned();
    Some(VfsItem {
        id: root_id.clone(),
        parent_id: crate::vfs::neutral_root_item_id(),
        name,
        path: prefix.to_string_lossy().into_owned(),
        is_dir: true,
        size: None,
        mod_time: None,
        cache_state: CacheState::Online,
        mime_type: None,
    })
}

/// Match a glob pattern against a path string.
///
/// Supports `*` (any non-slash characters), `**` (any path segments including
/// slashes), and exact matching. This is a lightweight implementation matching
/// the glob semantics used throughout Cascade for pin and lifecycle rules.
fn glob_matches(pattern: &str, path: &str) -> bool {
    if pattern.contains("**") {
        let parts: Vec<&str> = pattern.split("**").collect();
        if parts.len() == 2 {
            let prefix = parts.first().copied().unwrap_or("");
            let suffix = parts.get(1).copied().unwrap_or("");
            if !prefix.is_empty() && !path.starts_with(prefix) {
                return false;
            }
            let suffix = suffix.strip_prefix('/').unwrap_or(suffix);
            if suffix.is_empty() {
                return true;
            }
            let after_prefix = path.get(prefix.len()..).unwrap_or("");
            let after_prefix = after_prefix.strip_prefix('/').unwrap_or(after_prefix);
            if after_prefix.is_empty() {
                return false;
            }
            if suffix.contains('/') {
                let trimmed = suffix.trim_start_matches('*');
                if let Some(pos) = after_prefix.rfind(trimmed) {
                    let from_pos = after_prefix.get(pos..).unwrap_or("");
                    if from_pos.ends_with(trimmed) {
                        return true;
                    }
                }
                return false;
            }
            let last_segment = after_prefix.rsplit('/').next().unwrap_or(after_prefix);
            if suffix.contains('*') {
                return star_match(suffix, last_segment);
            }
            return last_segment == suffix;
        }
    }
    if pattern.contains('*') {
        return star_match(pattern, path);
    }
    pattern == path
}

/// Match a single-segment pattern with `*` wildcards against a string.
fn star_match(pattern: &str, path: &str) -> bool {
    let segments: Vec<&str> = pattern.split('*').collect();
    if segments.len() == 1 {
        return pattern == path;
    }
    let first = segments.first().copied().unwrap_or("");
    let last = segments.last().copied().unwrap_or("");
    if !first.is_empty() && !path.starts_with(first) {
        return false;
    }
    if !last.is_empty() && !path.ends_with(last) {
        return false;
    }
    let start = if first.is_empty() { 0 } else { first.len() };
    let end = if last.is_empty() {
        path.len()
    } else {
        path.len().saturating_sub(last.len())
    };
    if start > end {
        return false;
    }
    let remaining = path.get(start..end).unwrap_or("");
    let mut search_from = 0;
    let middle = segments
        .get(1..segments.len().saturating_sub(1))
        .unwrap_or(&[]);
    for seg in middle {
        if seg.is_empty() {
            continue;
        }
        let rest = remaining.get(search_from..).unwrap_or("");
        if let Some(pos) = rest.find(seg) {
            search_from += pos + seg.len();
        } else {
            return false;
        }
    }
    true
}

#[cfg(all(test, feature = "native"))]
#[path = "runner_tests.rs"]
mod tests;
