//! The commit primitive: a write that replaces a file's content only when a
//! stated precondition holds, optionally fenced by a lease's token.
//!
//! [`Backend::upload`](crate::backend::Backend::upload) and
//! [`Backend::update`](crate::backend::Backend::update) overwrite with no
//! precondition, so a late write silently supersedes a newer one. A
//! [`Commit`] instead names what the writer last saw: nothing at the path
//! ([`Precondition::CreateIfAbsent`]) or a particular version of it
//! ([`Precondition::ReplaceIfVersion`]). The target checks that and the write
//! in one atomic step and refuses the commit with
//! [`CommitError::PreconditionFailed`] when the path has moved on.
//!
//! A [`Fence`] carries a lease's fencing token. The target keeps the highest
//! token it has seen per fence scope and refuses a commit whose token is lower
//! ([`CommitError::StaleFence`]), so a writer whose lease has passed to another
//! cannot land a late write once the new holder has presented its token
//! ([`Backend::advance_fence`](crate::backend::Backend::advance_fence)) or
//! committed with it. The high-water mark is per target: carrying it between
//! targets is the composite backend's job, not this primitive's.
//!
//! A backend that cannot make these checks atomic does not pretend to: the
//! trait's default methods return [`CommitError::Unsupported`].

use std::fmt;
use std::path::{Path, PathBuf};

use crate::content::Content;
use crate::types::FileEntry;

#[cfg(any(
    feature = "native",
    all(feature = "portable", not(target_arch = "wasm32"))
))]
pub mod policy;
#[cfg(any(
    feature = "native",
    all(feature = "portable", not(target_arch = "wasm32"))
))]
pub mod scoped;
pub mod served;

/// An opaque identifier of one committed version of a file, as the backend
/// that holds it reports it. Only equality is meaningful, and only between
/// versions reported by the same backend.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentVersion(String);

impl ContentVersion {
    /// Wrap a backend's version string.
    #[must_use]
    pub fn new(version: impl Into<String>) -> Self {
        Self(version.into())
    }

    /// The backend's version string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ContentVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What must hold at the path for a commit to land.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Precondition {
    /// Nothing is at the path (a deleted file counts as nothing).
    CreateIfAbsent,
    /// The path holds exactly this version.
    ReplaceIfVersion(ContentVersion),
}

/// A lease's fencing token. Tokens of one fence scope are issued in increasing
/// order, so a higher token belongs to a later lease.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FencingToken(pub u64);

impl fmt::Display for FencingToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A fencing token and the scope (the lease's subtree) it fences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fence {
    /// The fenced scope, a backend-relative path prefix with no leading slash.
    pub scope: String,
    /// The token of the lease the writer holds.
    pub token: FencingToken,
}

impl Fence {
    /// Whether `path` lies in this fence's scope: the scope's components are
    /// a prefix of the path's (leading and trailing slashes ignored), so
    /// scope `a/b` covers `a/b` and `a/b/c` but not `a/bc`.
    #[must_use]
    pub fn covers(&self, path: &Path) -> bool {
        let scope = Path::new(self.scope.trim_matches('/'));
        let path = path.strip_prefix("/").unwrap_or(path);
        path.starts_with(scope)
    }

    /// Refuse a commit to `path` under this fence unless the fence covers it,
    /// so writers of one lease always compare tokens under one scope.
    ///
    /// # Errors
    ///
    /// [`CommitError::FenceOutOfScope`].
    pub fn check_covers(&self, path: &Path) -> Result<(), CommitError> {
        if self.covers(path) {
            Ok(())
        } else {
            Err(CommitError::FenceOutOfScope {
                path: path.to_path_buf(),
                scope: self.scope.clone(),
            })
        }
    }
}

/// One conditional write.
#[derive(Debug, Clone)]
pub struct Commit<'a> {
    /// Backend-relative path of the file, with no leading slash.
    pub path: &'a Path,
    /// The file's whole new content.
    pub content: Content<'a>,
    /// What must hold at the path for the commit to land.
    pub precondition: Precondition,
    /// The writer's lease token, for a scope with `writers = lease`.
    pub fence: Option<Fence>,
    /// The block size to split the content into, for a backend that stores
    /// content in blocks. `None` keeps the backend's own default. A backend
    /// that stores whole objects has no blocks to size and ignores it.
    pub block_size: Option<u32>,
}

/// The result of a commit that landed.
#[derive(Debug, Clone)]
pub struct Committed {
    /// The file as now stored.
    pub entry: FileEntry,
    /// The version the commit created, to pass as the precondition of the
    /// next commit on the same path.
    pub version: ContentVersion,
}

/// How a commit under a scope policy ended, short of an error.
#[derive(Debug, Clone)]
pub enum CommitOutcome {
    /// The commit landed at its path.
    Landed(Committed),
    /// The path had moved on and the scope forks conflicts: the commit was
    /// kept as a conflict copy beside the current version, which is unchanged.
    Forked {
        /// The version the path holds (`None` for nothing).
        current: Option<ContentVersion>,
        /// Where the conflict copy landed.
        copy_path: PathBuf,
        /// The conflict copy.
        copy: Committed,
    },
}

/// Why a commit did not land. Backends wrap it in `anyhow::Error`; callers
/// recover it with `downcast_ref::<CommitError>()`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommitError {
    /// The backend cannot perform this operation atomically, so it refuses it
    /// rather than perform an unchecked write.
    #[error("backend {backend} does not support {operation}")]
    Unsupported {
        /// The backend's id.
        backend: String,
        /// What it was asked to do.
        operation: &'static str,
    },
    /// The precondition did not hold: the path holds `actual` (`None` for
    /// nothing).
    #[error("{} changed since it was read: expected {}, found {}", .path.display(), describe(.expected.as_ref()), describe(.actual.as_ref()))]
    PreconditionFailed {
        /// The committed path.
        path: PathBuf,
        /// The version the commit expected (`None` for nothing).
        expected: Option<ContentVersion>,
        /// The version the path holds (`None` for nothing).
        actual: Option<ContentVersion>,
    },
    /// The fencing token is lower than one this target has already seen for
    /// the scope: the writer's lease has passed to another.
    #[error("fencing token {presented} for {scope} is stale: this target has seen {highest}")]
    StaleFence {
        /// The fenced scope.
        scope: String,
        /// The token the commit carried.
        presented: FencingToken,
        /// The highest token the target has seen for the scope.
        highest: FencingToken,
    },
    /// The scope's policy is `conflicts = reject` and the path moved on since
    /// the writer read it; no conflict copy was made.
    #[error("{} conflicts with a newer version ({}) and the scope rejects conflicts", .path.display(), describe(.actual.as_ref()))]
    Rejected {
        /// The committed path.
        path: PathBuf,
        /// The version the path holds (`None` for nothing).
        actual: Option<ContentVersion>,
    },
    /// The commit's fence is for a scope that does not contain its path.
    #[error("{} is outside the fenced scope {scope}", .path.display())]
    FenceOutOfScope {
        /// The committed path.
        path: PathBuf,
        /// The fence's scope.
        scope: String,
    },
    /// The scope's policy is `writers = lease` and the commit carried no
    /// fencing token.
    #[error("{} is in a lease scope and the commit carries no fencing token", .path.display())]
    FenceRequired {
        /// The committed path.
        path: PathBuf,
    },
    /// The scope's policy names a value this build cannot honour.
    #[error("scope policy {key} = {value} is not available: {reason}")]
    PolicyUnavailable {
        /// The policy key.
        key: &'static str,
        /// The value the scope sets.
        value: String,
        /// Why it cannot be honoured.
        reason: &'static str,
    },
}

fn describe(version: Option<&ContentVersion>) -> String {
    version.map_or_else(|| "nothing".to_owned(), ToString::to_string)
}
