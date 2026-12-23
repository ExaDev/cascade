//! Where a composite backend reads each path's scope and replication policy.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context as _, Result};
use async_trait::async_trait;
use cascade_config::CascadeConfig;
use cascade_engine::commit::policy::ScopePolicy;
use cascade_engine::commit::scoped::CASCADE_FILES;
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
    /// The policy that applies to `path`. It depends only on the directory the path is in, so a caller with many paths may ask once per directory.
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
/// root's files, the scope and replication keys from the walk down to each
/// path's directory.
///
/// A `.cascade` file that exists but cannot be read or parsed is an error,
/// never skipped: a scope's `writers = lease` must not quietly become the
/// permissive default.
#[derive(Debug, Clone)]
pub struct TreePolicy {
    root: PathBuf,
    targets: Vec<Target>,
}

impl TreePolicy {
    /// Read the targets the root's `.cascade` files declare.
    ///
    /// # Errors
    ///
    /// A root `.cascade` file cannot be read or parsed, or a target is
    /// declared twice.
    pub fn new(root: PathBuf) -> Result<Self> {
        let declared = layer(&root)?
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

/// The merged `.cascade` files of directory `dir`, `None` when it has none.
fn layer(dir: &Path) -> Result<Option<CascadeConfig>> {
    let mut merged: Option<CascadeConfig> = None;
    for (name, parse) in CASCADE_FILES {
        let file = dir.join(name);
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(anyhow::Error::new(error).context(format!("read {}", file.display())));
            }
        };
        let config = parse(&text).with_context(|| format!("parse {}", file.display()))?;
        match merged.as_mut() {
            Some(existing) => existing.merge(config),
            None => merged = Some(config),
        }
    }
    Ok(merged)
}

impl PolicySource for TreePolicy {
    fn resolve(&self, path: &Path) -> Result<ResolvedScope> {
        let mut layers = Vec::new();
        let mut dir = self.root.clone();
        layers.extend(layer(&dir)?);
        let parent = path.parent().unwrap_or_else(|| Path::new(""));
        for component in parent.components() {
            if let std::path::Component::Normal(name) = component {
                dir.push(name);
                layers.extend(layer(&dir)?);
            }
        }
        let walked = cascade_config::merge::resolve_from_configs(layers);
        let replication = ReplicationPolicy::resolve(walked.policy.as_ref())?;
        replication.check_against(&self.targets)?;
        Ok(ResolvedScope {
            scope: ScopePolicy::resolve(walked.policy.as_ref()),
            replication,
        })
    }
}

/// The scope half of a composite's [`PolicySource`].
///
/// The engine's [`ScopedBackend`](cascade_engine::commit::scoped::ScopedBackend)
/// reads it, so the wrapper around a composite and the composite itself apply
/// one policy to every path.
pub struct ScopeSource(pub Arc<dyn PolicySource>);

impl std::fmt::Debug for ScopeSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScopeSource").finish_non_exhaustive()
    }
}

#[async_trait]
impl cascade_engine::commit::scoped::PolicySource for ScopeSource {
    async fn policy_for(&self, path: &Path) -> Result<ScopePolicy> {
        Ok(self.0.resolve(path)?.scope)
    }

    /// Nothing is cached: every resolve reads the tree.
    fn invalidate(&self) {}
}
