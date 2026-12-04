//! Applying a scope's `.cascade` policy to a commit.
//!
//! The backend checks the precondition and the fence; this module decides
//! what the scope's policy makes of the outcome: whether a commit needs a
//! fence at all, what block size it uses, and whether a commit whose
//! precondition failed is refused or kept as a conflict copy.

use std::path::{Path, PathBuf};

use cascade_config::{Conflicts, PolicyConfig, Reads, ScopeClass, Writers};

use super::scoped::is_cascade_file;
use super::{Commit, CommitError, CommitOutcome, Precondition};
use crate::backend::Backend;
use crate::sync::conflict::conflict_vfs_path;

/// A scope's policy with every unset key resolved to its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopePolicy {
    /// Who may write. Default `any`.
    pub writers: Writers,
    /// Targets that must acknowledge a commit. Default empty: the backend
    /// serving the path alone.
    pub durability: Vec<String>,
    /// What a commit whose precondition failed does. Default `reject` in a
    /// `writers = lease` scope (a lease exists so one writer's history is the
    /// file's history) and `fork` otherwise.
    pub conflicts: Conflicts,
    /// Where reads are served from. Default `local`.
    pub reads: Reads,
    /// Block size override in bytes. Default `None`: the block store's
    /// size-adaptive choice.
    pub block_size: Option<u32>,
    /// Workload class. Default `sync`.
    pub class: ScopeClass,
}

impl Default for ScopePolicy {
    fn default() -> Self {
        Self::resolve(None)
    }
}

impl ScopePolicy {
    /// Resolve the policy a `.cascade` walk produced, defaulting unset keys.
    #[must_use]
    pub fn resolve(config: Option<&PolicyConfig>) -> Self {
        let writers = config.and_then(|c| c.writers).unwrap_or(Writers::Any);
        let default_conflicts = match writers {
            Writers::Any => Conflicts::Fork,
            Writers::Lease => Conflicts::Reject,
        };
        Self {
            writers,
            durability: config
                .and_then(|c| c.durability.clone())
                .unwrap_or_default(),
            conflicts: config
                .and_then(|c| c.conflicts)
                .unwrap_or(default_conflicts),
            reads: config.and_then(|c| c.reads).unwrap_or(Reads::Local),
            block_size: config
                .and_then(|c| c.block_size)
                .map(cascade_config::BlockSize::as_bytes),
            class: config.and_then(|c| c.class).unwrap_or(ScopeClass::Sync),
        }
    }
}

/// The error refusing a `class = volume` scope while the class is disabled.
///
/// [`super::scoped::ScopedBackend`] and [`commit_with_policy`] give it to
/// every read and write in such a scope, other than of the scope's own
/// `.cascade` files, which stay readable and writable so the setting can be
/// removed; writing a `.cascade` file that sets `class = volume` gets it too.
///
/// The volume class is disabled: it stays so until positional block writes,
/// a flush acknowledged by the scope's `durability` targets, and a stale
/// writer's refusal by every target pass the volume acceptance gate (cascade
/// issue 152). There is no switch to enable it, since nothing could serve an
/// enabled volume scope.
#[must_use]
pub fn volume_class_disabled() -> CommitError {
    CommitError::PolicyUnavailable {
        key: "class",
        value: "volume".to_owned(),
        reason: "the volume class is disabled until positional writes, durable flush and fencing on every target pass its acceptance gate; a volume scope can be neither configured, read nor written, so remove `class = volume` from its .cascade file",
    }
}

/// Commit `commit` to `backend` under `policy`.
///
/// The policy's block size, when set, replaces the commit's. A `writers =
/// lease` scope refuses a commit without a fence. A failed precondition is
/// refused with [`CommitError::Rejected`] under `conflicts = reject`, and
/// under `conflicts = fork` the content is committed as a conflict copy named
/// for `device_name` (created only if absent, under the same fence).
///
/// # Errors
///
/// [`CommitError::PolicyUnavailable`] for `class = volume` (see
/// [`volume_class_disabled`]; a `.cascade` file is exempt) and for a
/// `durability` naming a target `backend` cannot collect an acknowledgement
/// from ([`Backend::acknowledges`]: only itself, unless it is a composite), [`CommitError::FenceRequired`],
/// [`CommitError::Rejected`], and any error the backend's commit returns other
/// than a failed precondition.
pub async fn commit_with_policy(
    backend: &dyn Backend,
    policy: &ScopePolicy,
    commit: &Commit<'_>,
    device_name: &str,
) -> anyhow::Result<CommitOutcome> {
    if policy.class == ScopeClass::Volume && !is_cascade_file(commit.path) {
        return Err(volume_class_disabled().into());
    }
    if policy
        .durability
        .iter()
        .any(|target| !backend.acknowledges(target))
    {
        return Err(CommitError::PolicyUnavailable {
            key: "durability",
            value: policy.durability.join(","),
            reason: "the backend serving the path cannot collect an acknowledgement from that target",
        }
        .into());
    }
    if let Some(fence) = &commit.fence {
        fence.check_covers(commit.path)?;
    }
    if policy.writers == Writers::Lease && commit.fence.is_none() {
        return Err(CommitError::FenceRequired {
            path: commit.path.to_path_buf(),
        }
        .into());
    }
    let mut commit = commit.clone();
    if policy.block_size.is_some() {
        commit.block_size = policy.block_size;
    }
    let failure = match backend.commit(&commit).await {
        Ok(committed) => return Ok(CommitOutcome::Landed(committed)),
        Err(error) => error,
    };
    let Some(CommitError::PreconditionFailed { actual, .. }) =
        failure.downcast_ref::<CommitError>()
    else {
        return Err(failure);
    };
    let actual = actual.clone();
    match policy.conflicts {
        Conflicts::Reject => Err(CommitError::Rejected {
            path: commit.path.to_path_buf(),
            actual,
        }
        .into()),
        Conflicts::Fork => {
            let base = conflict_vfs_path(&path_str(commit.path)?, device_name);
            // A copy from the same device on the same day already holds the
            // base name: number the next one rather than refuse the write.
            for attempt in 1u32.. {
                let copy_path = PathBuf::from(numbered_copy(&base, attempt));
                match backend
                    .commit(&Commit {
                        path: &copy_path,
                        precondition: Precondition::CreateIfAbsent,
                        ..commit.clone()
                    })
                    .await
                {
                    Ok(copy) => {
                        return Ok(CommitOutcome::Forked {
                            current: actual,
                            copy_path,
                            copy,
                        });
                    }
                    Err(error)
                        if matches!(
                            error.downcast_ref::<CommitError>(),
                            Some(CommitError::PreconditionFailed { .. })
                        ) => {}
                    Err(error) => return Err(error),
                }
            }
            anyhow::bail!("no free conflict-copy name for {}", commit.path.display())
        }
    }
}

/// The `attempt`th conflict-copy name for `base`: `base` itself first, then
/// `report (laptop 2026-05-27 2).conflict.pdf` and so on.
fn numbered_copy(base: &str, attempt: u32) -> String {
    if attempt == 1 {
        return base.to_owned();
    }
    base.rfind(").conflict").map_or_else(
        || format!("{base} {attempt}"),
        |at| {
            let (head, tail) = base.split_at(at);
            format!("{head} {attempt}{tail}")
        },
    )
}

fn path_str(path: &Path) -> anyhow::Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!("non-UTF-8 path {}", path.display()))
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
