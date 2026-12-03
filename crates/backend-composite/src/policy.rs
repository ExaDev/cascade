//! Where a composite backend reads each path's scope and replication policy.

use std::path::{Path, PathBuf};

use anyhow::Result;
use cascade_engine::commit::policy::ScopePolicy;
use cascade_engine::replication::{ReplicationPolicy, Target, resolve_targets};

/// A path's scope policy and replication policy.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResolvedScope {
    /// Writers, durability, conflicts and the rest of the commit keys.
    pub scope: ScopePolicy,
    /// `min_copies`, `max_copies`, `must_hold`.
    pub replication: ReplicationPolicy,
}

/// Resolves the policy for a backend-relative path.
pub trait PolicySource: Send + Sync {
    /// The policy that applies to `path`.
    ///
    /// # Errors
    ///
    /// The scope's keys contradict each other or name an undeclared target.
    fn resolve(&self, path: &Path) -> Result<ResolvedScope>;
}

/// One policy for every path.
#[derive(Debug, Clone, Default)]
pub struct FixedPolicy(pub ResolvedScope);

impl PolicySource for FixedPolicy {
    fn resolve(&self, _path: &Path) -> Result<ResolvedScope> {
        Ok(self.0.clone())
    }
}

/// The policy a directory tree's `.cascade` files set: `[[target]]` from the
/// root's file, the scope and replication keys from the walk down to each
/// path's directory.
#[derive(Debug, Clone)]
pub struct TreePolicy {
    root: PathBuf,
    targets: Vec<Target>,
}

impl TreePolicy {
    /// Read the targets the root `.cascade` declares.
    ///
    /// # Errors
    ///
    /// A target is declared twice.
    pub fn new(root: PathBuf) -> Result<Self> {
        let declared = cascade_config::parse::load_dir(&root)
            .map(|config| config.target)
            .unwrap_or_default();
        let targets = resolve_targets(&declared)?;
        Ok(Self { root, targets })
    }

    /// The declared targets.
    #[must_use]
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }
}

impl PolicySource for TreePolicy {
    fn resolve(&self, path: &Path) -> Result<ResolvedScope> {
        let dir = path
            .parent()
            .map_or_else(|| self.root.clone(), |parent| self.root.join(parent));
        let walked = cascade_config::merge::resolve(&self.root, &dir);
        let replication = ReplicationPolicy::resolve(walked.policy.as_ref())?;
        replication.check_against(&self.targets)?;
        Ok(ResolvedScope {
            scope: ScopePolicy::resolve(walked.policy.as_ref()),
            replication,
        })
    }
}
