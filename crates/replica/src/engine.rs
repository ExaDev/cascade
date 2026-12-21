//! One replica's sync pass: the directory, the tree and the base compared per path, and each difference resolved without losing an acknowledged write.
//!
//! A side has changed when it differs from the base (the version both sides last agreed). Changed on one side only, the change is carried to the other. Changed on both, the bytes decide: identical bytes are recorded as synced, different bytes are a conflict, forked or held by the `conflicts` policy. A delete is carried only when the deleted version is the base; against an edit, the edit wins.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cascade_config::Conflicts;
use cascade_engine::commit::{CommitError, ContentVersion, Precondition};

use crate::disk::{self, DiskError, Expect};
use crate::name::{disk_path, fold_key, tree_path};
use crate::scan::{LocalFile, Scan, Scanner, Stable, Work, sha256_hex};
use crate::state::{Base, State, Synced};
use crate::status::Status;
use crate::tree::{Listed, SharedTree};

/// Which paths a pass looks at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// Every path on both sides.
    Full,
    /// Only the paths below these, named on disk relative to the root, as a watcher reported them.
    Local(Vec<PathBuf>),
}

/// What one pass did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PassReport {
    /// Local changes committed to the tree.
    pub pushed: u64,
    /// Tree changes written into the directory.
    pub pulled: u64,
    /// Files removed from the directory because the tree deleted the synced version.
    pub removed_local: u64,
    /// Files deleted from the tree because the directory deleted the synced version.
    pub removed_remote: u64,
    /// Paths found to hold the same bytes on both sides and recorded as synced.
    pub matched: u64,
    /// Conflicts kept as a conflict copy.
    pub forked: u64,
    /// Conflicts held unresolved under `conflicts = reject`.
    pub held: u64,
    /// Paths left for a later pass (a file being written, a side that moved during the pass, an operation that failed).
    pub pending: u64,
    /// Paths skipped because their name collides with another's or the write would pass through a symbolic link.
    pub skipped: u64,
    /// What went wrong, one line per path.
    pub errors: Vec<String>,
}

/// How the local side of a path stands against its base.
#[derive(Debug)]
enum LocalSide {
    /// Nothing at the path.
    Absent,
    /// The base's version, unread (its stamp matched) or read and hashed to the base's bytes.
    Unchanged(LocalFile),
    /// Different from the base (or new): the bytes read.
    Changed(LocalFile, Read),
    /// Being written: leave it to a later pass.
    Busy,
}

/// A stable read of a local file.
#[derive(Debug, Clone)]
struct Read {
    data: Vec<u8>,
    sha256: String,
    stamp: crate::scan::Stamp,
}

/// How the tree side of a path stands against its base.
#[derive(Debug)]
enum RemoteSide {
    Absent,
    Unchanged(ContentVersion),
    Changed(ContentVersion),
    /// Still the version this replica deleted.
    Stale(ContentVersion),
}

/// Produces the time a conflict copy is named for.
pub type Clock = Arc<dyn Fn() -> chrono::DateTime<chrono::Utc> + Send + Sync>;

/// One replica: a directory, its folder of the tree and the state between them.
pub struct Replica {
    scanner: Scanner,
    tree: Arc<dyn SharedTree>,
    state: State,
    conflicts: Conflicts,
    device: String,
    clock: Clock,
    work: Work,
    status: Status,
}

impl std::fmt::Debug for Replica {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Replica")
            .field("root", &self.scanner.root())
            .field("tree", &self.tree)
            .finish_non_exhaustive()
    }
}

/// The per-path inputs of a pass.
struct Inputs {
    /// Tree paths left out because an earlier tree path holds their folded name, with that holder.
    listing_collisions: Vec<(String, String)>,
    local: BTreeMap<String, LocalFile>,
    listed: Option<HashMap<String, String>>,
    candidates: BTreeSet<String>,
    local_folds: HashMap<String, String>,
}

impl Replica {
    /// A replica of `scanner`'s root against `tree`, recording bases in `state`, resolving conflicts by `conflicts` (made stricter by the folder's own policy) and naming conflict copies for `device` at the time `clock` gives.
    #[must_use]
    pub fn new(
        scanner: Scanner,
        tree: Arc<dyn SharedTree>,
        state: State,
        conflicts: Conflicts,
        device: &str,
        clock: Clock,
    ) -> Self {
        Self {
            scanner,
            tree,
            state,
            conflicts,
            device: device.to_owned(),
            clock,
            work: Work::default(),
            status: Status::default(),
        }
    }

    /// The filesystem work done so far.
    #[must_use]
    pub const fn work(&self) -> &Work {
        &self.work
    }

    /// What the last pass reported.
    #[must_use]
    pub const fn status(&self) -> &Status {
        &self.status
    }

    /// Run one pass over `scope`.
    ///
    /// A failure at one path is recorded in the report and the pass goes on; the pass itself fails only when a side cannot be read at all.
    ///
    /// # Errors
    ///
    /// When the directory cannot be walked, the tree cannot be listed or the state cannot be read or written.
    pub async fn pass(&mut self, scope: &Scope) -> anyhow::Result<PassReport> {
        let mut report = PassReport::default();
        // One transaction per pass: every row records something already done on a side, so all of it is committed even when the pass fails part way; a pass cut short by a crash leaves rows the next pass rebuilds by finding both sides equal.
        self.state.begin()?;
        let result = self.pass_inner(scope, &mut report).await;
        self.state.commit()?;
        self.status
            .record_pass(&report, result.as_ref().err(), self.state.synced_count()?);
        result.map(|()| report)
    }

    async fn pass_inner(&mut self, scope: &Scope, report: &mut PassReport) -> anyhow::Result<()> {
        let scan = match scope {
            Scope::Full => self.scanner.scan(&self.work)?,
            Scope::Local(paths) => self.scanner.scan_within(paths, &self.work)?,
        };
        if *scope == Scope::Full {
            self.remove_temporaries(&scan);
            self.status.record_scan(&scan);
        }
        report.skipped += u64::try_from(scan.collisions.len())?;
        let inputs = self.inputs(scope, scan).await?;
        for (path, holder) in &inputs.listing_collisions {
            report.skipped += 1;
            report
                .errors
                .push(format!("{path}: name collides with {holder} in the tree"));
        }
        for path in &inputs.candidates {
            if let Err(error) = self.reconcile(path, &inputs, report).await {
                report.pending += 1;
                report.errors.push(format!("{path}: {error:#}"));
            }
        }
        Ok(())
    }

    /// Remove what writes cut short left behind.
    fn remove_temporaries(&self, scan: &Scan) {
        for temporary in &scan.temporaries {
            let abs = self.scanner.root().join(temporary);
            if let Err(error) = std::fs::remove_file(&abs) {
                tracing::warn!(path = %abs.display(), %error, "could not remove a temporary file a cut-short write left");
            }
        }
    }

    async fn inputs(&self, scope: &Scope, scan: Scan) -> anyhow::Result<Inputs> {
        let mut exclusions = self.scanner.exclusions();
        let mut excluded =
            |path: &str| exclusions.is_excluded(&disk_path(Path::new(""), path), false);
        let local = scan.files;
        let local_folds = local
            .keys()
            .map(|path| (fold_key(path), path.clone()))
            .collect();
        let mut candidates: BTreeSet<String> = local.keys().cloned().collect();
        let mut listing_collisions = Vec::new();
        let listed = match scope {
            Scope::Full => {
                let mut listed = HashMap::new();
                let mut folds = HashMap::new();
                for Listed { path, fingerprint } in self.tree.list().await? {
                    if excluded(&path) {
                        continue;
                    }
                    if let Some(holder) = folds.get(&fold_key(&path)) {
                        // Two tree paths a case- or normalisation-insensitive filesystem would merge: the first in order is replicated.
                        listing_collisions.push((path, String::clone(holder)));
                        continue;
                    }
                    folds.insert(fold_key(&path), path.clone());
                    candidates.insert(path.clone());
                    listed.insert(path, fingerprint);
                }
                for (path, _) in self.state.all()? {
                    if !excluded(&path) {
                        candidates.insert(path);
                    }
                }
                Some(listed)
            }
            Scope::Local(paths) => {
                for path in paths {
                    let Ok(prefix) = tree_path(path) else {
                        continue;
                    };
                    for (path, _) in self.state.under(&prefix)? {
                        if !excluded(&path) {
                            candidates.insert(path);
                        }
                    }
                }
                None
            }
        };
        Ok(Inputs {
            listing_collisions,
            local,
            listed,
            candidates,
            local_folds,
        })
    }

    fn local_side(
        &self,
        file: Option<&LocalFile>,
        base: Option<&Base>,
    ) -> anyhow::Result<LocalSide> {
        let Some(file) = file else {
            return Ok(LocalSide::Absent);
        };
        if let Some(Base::Synced(synced)) = base
            && synced.stamp == file.stamp
        {
            return Ok(LocalSide::Unchanged(file.clone()));
        }
        Ok(match self.scanner.read_stable(&file.disk, &self.work)? {
            Stable::Changing => LocalSide::Busy,
            Stable::Gone | Stable::NotAFile => LocalSide::Absent,
            Stable::Read {
                data,
                sha256,
                stamp,
            } => {
                let file = LocalFile {
                    stamp,
                    ..file.clone()
                };
                match base {
                    Some(Base::Synced(synced)) if synced.sha256 == sha256 => {
                        // Touched but not changed: remember the new stamp, so the next pass need not read it again.
                        self.state.set_synced(
                            &file.path,
                            &Synced {
                                stamp,
                                ..synced.clone()
                            },
                        )?;
                        LocalSide::Unchanged(file)
                    }
                    _ => LocalSide::Changed(
                        file,
                        Read {
                            data,
                            sha256,
                            stamp,
                        },
                    ),
                }
            }
        })
    }

    async fn remote_side(
        &self,
        path: &str,
        listed: Option<&HashMap<String, String>>,
        base: Option<&Base>,
    ) -> anyhow::Result<(RemoteSide, Option<String>)> {
        let fingerprint = match listed {
            Some(listed) => match listed.get(path) {
                None => return Ok((RemoteSide::Absent, None)),
                Some(fingerprint) => Some(fingerprint.clone()),
            },
            None => None,
        };
        if let (Some(Base::Synced(synced)), Some(fingerprint)) = (base, &fingerprint)
            && synced.fingerprint.as_ref() == Some(fingerprint)
        {
            return Ok((
                RemoteSide::Unchanged(ContentVersion::new(synced.version.clone())),
                None,
            ));
        }
        let Some(version) = self.tree.version(path).await? else {
            return Ok((RemoteSide::Absent, None));
        };
        let side = match base {
            Some(Base::Synced(synced)) if synced.version == version.as_str() => {
                if let Some(fingerprint) = &fingerprint {
                    self.state.set_synced(
                        path,
                        &Synced {
                            fingerprint: Some(fingerprint.clone()),
                            ..synced.clone()
                        },
                    )?;
                }
                RemoteSide::Unchanged(version)
            }
            Some(Base::Tombstone { version: deleted }) if *deleted == version.as_str() => {
                RemoteSide::Stale(version)
            }
            _ => RemoteSide::Changed(version),
        };
        Ok((side, fingerprint))
    }

    async fn reconcile(
        &self,
        path: &str,
        inputs: &Inputs,
        report: &mut PassReport,
    ) -> anyhow::Result<()> {
        let base = self.state.get(path)?;
        let file = inputs.local.get(path);
        let local = self.local_side(file, base.as_ref())?;
        if matches!(local, LocalSide::Busy) {
            report.pending += 1;
            return Ok(());
        }
        let (remote, fingerprint) = self
            .remote_side(path, inputs.listed.as_ref(), base.as_ref())
            .await?;
        match (local, remote) {
            (LocalSide::Busy, _) | (LocalSide::Unchanged(_), RemoteSide::Unchanged(_)) => {}
            (LocalSide::Unchanged(file), RemoteSide::Changed(version)) => {
                self.pull(path, Some(&file), &version, fingerprint, inputs, report)
                    .await?;
            }
            (LocalSide::Unchanged(file), RemoteSide::Absent | RemoteSide::Stale(_)) => {
                // Only a synced base makes a file unchanged, so the tree deleted the version both sides held.
                let Some(Base::Synced(synced)) = &base else {
                    anyhow::bail!("an unchanged file has no synced base");
                };
                match disk::remove_if(self.scanner.root(), &file.disk, file.stamp, &self.work) {
                    Ok(()) => {
                        self.state.set_tombstone(path, &synced.version)?;
                        report.removed_local += 1;
                    }
                    Err(DiskError::Moved(_)) => report.pending += 1,
                    Err(error) => return Err(error.into()),
                }
            }
            (
                LocalSide::Changed(_, read),
                RemoteSide::Unchanged(version) | RemoteSide::Stale(version),
            ) => {
                self.push(path, &read, Precondition::ReplaceIfVersion(version), report)
                    .await?;
            }
            (LocalSide::Changed(_, read), RemoteSide::Absent) => {
                // A new file, or an edit whose tree version was deleted meanwhile: the edit wins.
                self.push(path, &read, Precondition::CreateIfAbsent, report)
                    .await?;
            }
            (LocalSide::Changed(file, read), RemoteSide::Changed(_)) => {
                self.concurrent(path, &file, &read, base.as_ref(), report)
                    .await?;
            }
            (LocalSide::Absent, RemoteSide::Changed(version)) => {
                // A new tree file, or an edit that wins over a local delete.
                self.pull(path, None, &version, fingerprint, inputs, report)
                    .await?;
            }
            (LocalSide::Absent, RemoteSide::Unchanged(version) | RemoteSide::Stale(version)) => {
                self.delete_remote(path, &version, report).await?;
            }
            (LocalSide::Absent, RemoteSide::Absent) => {
                if let Some(Base::Synced(synced)) = &base {
                    self.state.set_tombstone(path, &synced.version)?;
                }
            }
        }
        Ok(())
    }

    async fn push(
        &self,
        path: &str,
        read: &Read,
        precondition: Precondition,
        report: &mut PassReport,
    ) -> anyhow::Result<()> {
        match self.tree.commit(path, &read.data, precondition).await {
            Ok(version) => {
                self.state.set_synced(
                    path,
                    &Synced {
                        version: version.as_str().to_owned(),
                        sha256: read.sha256.clone(),
                        stamp: read.stamp,
                        fingerprint: None,
                    },
                )?;
                report.pushed += 1;
                Ok(())
            }
            Err(error) if is_precondition_failure(&error) => {
                // The tree moved on since the pass looked: the next pass sees both changes.
                report.pending += 1;
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    async fn pull(
        &self,
        path: &str,
        local: Option<&LocalFile>,
        version: &ContentVersion,
        fingerprint: Option<String>,
        inputs: &Inputs,
        report: &mut PassReport,
    ) -> anyhow::Result<()> {
        if local.is_none()
            && let Some(holder) = inputs.local_folds.get(&fold_key(path))
            && holder != path
        {
            report.skipped += 1;
            report.errors.push(format!(
                "{path}: name collides with {holder} in the directory"
            ));
            return Ok(());
        }
        let relative =
            local.map_or_else(|| disk_path(Path::new(""), path), |file| file.disk.clone());
        let Some(fetched) = self.tree.read(path).await? else {
            report.pending += 1;
            return Ok(());
        };
        let expect = local.map_or(Expect::Absent, |file| Expect::File(file.stamp));
        match disk::write_atomic(
            self.scanner.root(),
            &relative,
            &fetched.data,
            expect,
            &self.work,
        ) {
            Ok(stamp) => {
                let fingerprint = fingerprint.filter(|_| fetched.version == *version);
                self.state.set_synced(
                    path,
                    &Synced {
                        version: fetched.version.as_str().to_owned(),
                        sha256: sha256_hex(&fetched.data),
                        stamp,
                        fingerprint,
                    },
                )?;
                report.pulled += 1;
                Ok(())
            }
            Err(DiskError::Moved(_)) => {
                report.pending += 1;
                Ok(())
            }
            Err(DiskError::Blocked(blocked)) => {
                report.skipped += 1;
                report.errors.push(format!(
                    "{path}: not written, {} is a symbolic link or not a directory",
                    blocked.display()
                ));
                Ok(())
            }
            Err(DiskError::Io(error)) => Err(error.into()),
        }
    }

    async fn delete_remote(
        &self,
        path: &str,
        version: &ContentVersion,
        report: &mut PassReport,
    ) -> anyhow::Result<()> {
        match self.tree.delete(path, version).await {
            Ok(()) => {
                self.state.set_tombstone(path, version.as_str())?;
                report.removed_remote += 1;
                Ok(())
            }
            Err(error) if is_precondition_failure(&error) => {
                // Edited in the tree since: the edit wins, and the next pass writes it back.
                report.pending += 1;
                Ok(())
            }
            Err(error)
                if matches!(
                    error.downcast_ref::<CommitError>(),
                    Some(CommitError::Unsupported { .. })
                ) =>
            {
                // Without a conditional delete the tree's version could be an edit this replica never saw: keep the delete pending rather than risk it.
                self.state.set_tombstone(path, version.as_str())?;
                report.pending += 1;
                report
                    .errors
                    .push(format!("{path}: not deleted from the tree: {error}"));
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Both sides changed since the base.
    async fn concurrent(
        &self,
        path: &str,
        file: &LocalFile,
        read: &Read,
        base: Option<&Base>,
        report: &mut PassReport,
    ) -> anyhow::Result<()> {
        let Some(fetched) = self.tree.read(path).await? else {
            report.pending += 1;
            return Ok(());
        };
        let remote_sha = sha256_hex(&fetched.data);
        if remote_sha == read.sha256 {
            self.state.set_synced(
                path,
                &Synced {
                    version: fetched.version.as_str().to_owned(),
                    sha256: remote_sha,
                    stamp: read.stamp,
                    fingerprint: None,
                },
            )?;
            report.matched += 1;
            return Ok(());
        }
        if self.policy(path).await? == Conflicts::Reject {
            report.held += 1;
            report.pending += 1;
            report.errors.push(format!(
                "{path}: changed on both sides; held under conflicts = reject"
            ));
            return Ok(());
        }
        let first_sync = base.is_none();
        if first_sync {
            // The local file stays at the path; the tree's version becomes the conflict copy on both sides.
            let Some((copy, copy_version)) = self.commit_copy(path, &fetched.data).await? else {
                report.pending += 1;
                return Ok(());
            };
            let copy_disk = sibling(&file.disk, &copy);
            let stamp = match disk::write_atomic(
                self.scanner.root(),
                &copy_disk,
                &fetched.data,
                Expect::Absent,
                &self.work,
            ) {
                Ok(stamp) => stamp,
                Err(DiskError::Moved(_)) => {
                    report.pending += 1;
                    return Ok(());
                }
                Err(error) => return Err(error.into()),
            };
            self.state.set_synced(
                &copy,
                &Synced {
                    version: copy_version.as_str().to_owned(),
                    sha256: remote_sha,
                    stamp,
                    fingerprint: None,
                },
            )?;
            report.forked += 1;
            return self
                .push(
                    path,
                    read,
                    Precondition::ReplaceIfVersion(fetched.version),
                    report,
                )
                .await;
        }
        // The tree's version stays at the path; the local version moves beside it as the conflict copy.
        let Some((copy, copy_version)) = self.commit_copy(path, &read.data).await? else {
            report.pending += 1;
            return Ok(());
        };
        let copy_disk = sibling(&file.disk, &copy);
        match disk::rename_if(
            self.scanner.root(),
            &file.disk,
            &copy_disk,
            read.stamp,
            &self.work,
        ) {
            Ok(()) => {}
            Err(DiskError::Moved(_)) => {
                // Edited again since it was read: the copy in the tree holds what was read, and the next pass sees the newer edit.
                report.pending += 1;
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        }
        self.state.set_synced(
            &copy,
            &Synced {
                version: copy_version.as_str().to_owned(),
                sha256: read.sha256.clone(),
                stamp: read.stamp,
                fingerprint: None,
            },
        )?;
        report.forked += 1;
        match disk::write_atomic(
            self.scanner.root(),
            &file.disk,
            &fetched.data,
            Expect::Absent,
            &self.work,
        ) {
            Ok(stamp) => {
                self.state.set_synced(
                    path,
                    &Synced {
                        version: fetched.version.as_str().to_owned(),
                        sha256: remote_sha,
                        stamp,
                        fingerprint: None,
                    },
                )?;
                report.pulled += 1;
            }
            Err(DiskError::Moved(_)) => report.pending += 1,
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }

    /// The stricter of this replica's `conflicts` and the folder's policy for `path`.
    async fn policy(&self, path: &str) -> anyhow::Result<Conflicts> {
        if self.conflicts == Conflicts::Reject {
            return Ok(Conflicts::Reject);
        }
        self.tree.conflicts(path).await
    }

    /// Commit `data` as a conflict copy of `path` under the first free name, returning the name and its version; `None` when no name is free.
    async fn commit_copy(
        &self,
        path: &str,
        data: &[u8],
    ) -> anyhow::Result<Option<(String, ContentVersion)>> {
        let at = (self.clock)();
        for attempt in 1..=MAX_COPY_ATTEMPTS {
            let copy = conflict_name(path, at, &self.device, attempt);
            let local = self.scanner.root().join(disk_path(Path::new(""), &copy));
            if self.work.lstat(&local).is_ok() {
                continue;
            }
            match self
                .tree
                .commit(&copy, data, Precondition::CreateIfAbsent)
                .await
            {
                Ok(version) => return Ok(Some((copy, version))),
                Err(error) if is_precondition_failure(&error) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(None)
    }
}

/// How many numbered names a conflict copy tries before the conflict is left for a later pass.
const MAX_COPY_ATTEMPTS: u32 = 64;

/// The conflict-copy name of `path`: `<stem>.sync-conflict-<YYYYMMDD-HHMMSS>-<device><ext>`, with `-<attempt>` before the extension from the second attempt on.
#[must_use]
pub fn conflict_name(
    path: &str,
    at: chrono::DateTime<chrono::Utc>,
    device: &str,
    attempt: u32,
) -> String {
    let (directory, name) = path.rsplit_once('/').unwrap_or(("", path));
    let (stem, extension) = match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    };
    let number = if attempt > 1 {
        format!("-{attempt}")
    } else {
        String::new()
    };
    let copy = format!(
        "{stem}.sync-conflict-{}-{device}{number}{extension}",
        at.format("%Y%m%d-%H%M%S")
    );
    if directory.is_empty() {
        copy
    } else {
        format!("{directory}/{copy}")
    }
}

/// The on-disk path of tree path `copy`, a sibling of the file at `disk`: the original's directory as named on disk, joined with the copy's name.
fn sibling(disk: &Path, copy: &str) -> PathBuf {
    let name = copy.rsplit_once('/').map_or(copy, |(_, name)| name);
    disk.parent()
        .map_or_else(|| PathBuf::from(name), |parent| parent.join(name))
}

fn is_precondition_failure(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<CommitError>(),
        Some(CommitError::PreconditionFailed { .. })
    )
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
