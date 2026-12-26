use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use cascade_config::{BlockSize, PolicyConfig};

use super::*;
use crate::commit::{Committed, ContentVersion, Fence, FencingToken};
use crate::content::Content;
use crate::types::{Change, Cursor, FileId, ItemId, Quota};

/// A backend that commits into a map, checking preconditions the way a real
/// target must, and records the block size each commit asked for.
#[derive(Default)]
struct MemBackend {
    files: Mutex<HashMap<PathBuf, u64>>,
    block_sizes: Mutex<Vec<Option<u32>>>,
}

impl MemBackend {
    fn with(path: &str, version: u64) -> Self {
        let backend = Self::default();
        backend
            .files
            .lock()
            .unwrap()
            .insert(PathBuf::from(path), version);
        backend
    }

    fn version(&self, path: &str) -> Option<u64> {
        self.files.lock().unwrap().get(Path::new(path)).copied()
    }
}

fn v(n: u64) -> ContentVersion {
    ContentVersion::new(n.to_string())
}

#[async_trait]
impl Backend for MemBackend {
    fn id(&self) -> &'static str {
        "mem"
    }
    fn display_name(&self) -> &'static str {
        "mem"
    }
    async fn quota(&self) -> anyhow::Result<Option<Quota>> {
        Ok(None)
    }
    async fn changes(&self, _: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
        anyhow::bail!("unused")
    }
    async fn metadata(&self, _: &Path) -> anyhow::Result<crate::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn download(&self, _: &crate::types::FileEntry) -> anyhow::Result<Vec<u8>> {
        anyhow::bail!("unused")
    }
    async fn upload(
        &self,
        _: &Path,
        _: &[u8],
        _: &FileId,
    ) -> anyhow::Result<crate::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn update(&self, _: &FileId, _: &[u8]) -> anyhow::Result<crate::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn create_dir(&self, _: &Path) -> anyhow::Result<crate::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn delete(&self, _: &crate::types::FileEntry) -> anyhow::Result<()> {
        anyhow::bail!("unused")
    }
    async fn move_entry(&self, _: &Path, _: &Path) -> anyhow::Result<crate::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn poll_interval(&self) -> Option<Duration> {
        None
    }
    async fn commit(&self, commit: &Commit<'_>) -> anyhow::Result<Committed> {
        self.block_sizes.lock().unwrap().push(commit.block_size);
        let mut files = self.files.lock().unwrap();
        let actual = files.get(commit.path).copied();
        let holds = match &commit.precondition {
            Precondition::CreateIfAbsent => actual.is_none(),
            Precondition::ReplaceIfVersion(expected) => actual.map(v).as_ref() == Some(expected),
        };
        if !holds {
            return Err(CommitError::PreconditionFailed {
                path: commit.path.to_path_buf(),
                expected: match &commit.precondition {
                    Precondition::CreateIfAbsent => None,
                    Precondition::ReplaceIfVersion(expected) => Some(expected.clone()),
                },
                actual: actual.map(v),
            }
            .into());
        }
        let next = actual.map_or(1, |n| n + 1);
        files.insert(commit.path.to_path_buf(), next);
        Ok(Committed {
            entry: crate::types::FileEntry::file(
                ItemId::new("mem", "x"),
                ItemId::new("mem", "root"),
                "x".into(),
            ),
            version: v(next),
        })
    }
}

fn policy(directive: &str) -> ScopePolicy {
    ScopePolicy::resolve(Some(&PolicyConfig::parse_directive(directive).unwrap()))
}

fn commit_to(path: &Path, expected: u64, fence: Option<u64>) -> Commit<'_> {
    Commit {
        path,
        content: Content::Bytes(b"new"),
        precondition: Precondition::ReplaceIfVersion(v(expected)),
        fence: fence.map(|token| Fence {
            scope: String::new(),
            token: FencingToken(token),
        }),
        block_size: None,
    }
}

fn commit_error(error: &anyhow::Error) -> &CommitError {
    error.downcast_ref::<CommitError>().unwrap()
}

#[test]
fn defaults_follow_the_writers_key() {
    let any = ScopePolicy::default();
    assert_eq!(any.writers, Writers::Any);
    assert_eq!(any.conflicts, Conflicts::Fork);
    assert_eq!(any.reads, Reads::Local);
    assert_eq!(any.class, ScopeClass::Sync);
    assert!(any.durability.is_empty());
    assert_eq!(any.block_size, None);
    assert_eq!(policy("writers=lease").conflicts, Conflicts::Reject);
    assert_eq!(
        policy("writers=lease conflicts=fork").conflicts,
        Conflicts::Fork
    );
    assert_eq!(
        policy("block_size=64KiB").block_size,
        BlockSize::new(65536).ok().map(BlockSize::as_bytes)
    );
}

#[tokio::test]
async fn reject_refuses_a_stale_commit_and_makes_no_copy() {
    let backend = MemBackend::with("doc.txt", 2);
    let path = Path::new("doc.txt");
    let error = commit_with_policy(
        &backend,
        &policy("conflicts=reject"),
        &commit_to(path, 1, None),
        "laptop",
    )
    .await
    .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::Rejected {
            path: path.to_path_buf(),
            actual: Some(v(2)),
        }
    );
    assert_eq!(backend.files.lock().unwrap().len(), 1, "no conflict copy");
    assert_eq!(backend.version("doc.txt"), Some(2));
}

#[tokio::test]
async fn fork_keeps_a_stale_commit_as_a_conflict_copy() {
    let backend = MemBackend::with("dir/doc.txt", 2);
    let path = Path::new("dir/doc.txt");
    let outcome = commit_with_policy(
        &backend,
        &policy("conflicts=fork"),
        &commit_to(path, 1, None),
        "laptop",
    )
    .await
    .unwrap();
    let CommitOutcome::Forked {
        current, copy_path, ..
    } = outcome
    else {
        panic!("expected a fork, got {outcome:?}");
    };
    assert_eq!(current, Some(v(2)));
    let copy = copy_path.to_str().unwrap();
    assert!(copy.starts_with("dir/doc (laptop "), "{copy}");
    assert!(copy.ends_with(").conflict.txt"), "{copy}");
    assert_eq!(
        backend.version("dir/doc.txt"),
        Some(2),
        "original unchanged"
    );
    assert_eq!(backend.version(copy), Some(1));
}

#[tokio::test]
async fn a_current_commit_lands() {
    let backend = MemBackend::with("doc.txt", 2);
    let outcome = commit_with_policy(
        &backend,
        &policy("conflicts=reject"),
        &commit_to(Path::new("doc.txt"), 2, None),
        "laptop",
    )
    .await
    .unwrap();
    assert!(matches!(outcome, CommitOutcome::Landed(ref c) if c.version == v(3)));
}

#[tokio::test]
async fn a_lease_scope_refuses_a_commit_without_a_fence() {
    let backend = MemBackend::with("doc.txt", 1);
    let path = Path::new("doc.txt");
    let error = commit_with_policy(
        &backend,
        &policy("writers=lease"),
        &commit_to(path, 1, None),
        "laptop",
    )
    .await
    .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::FenceRequired {
            path: path.to_path_buf()
        }
    );
    assert_eq!(backend.version("doc.txt"), Some(1));
    commit_with_policy(
        &backend,
        &policy("writers=lease"),
        &commit_to(path, 1, Some(1)),
        "laptop",
    )
    .await
    .unwrap();
    assert_eq!(backend.version("doc.txt"), Some(2));
}

#[tokio::test]
async fn the_policy_block_size_reaches_the_backend() {
    let backend = MemBackend::with("doc.txt", 1);
    commit_with_policy(
        &backend,
        &policy("block_size=64KiB"),
        &commit_to(Path::new("doc.txt"), 1, None),
        "laptop",
    )
    .await
    .unwrap();
    assert_eq!(*backend.block_sizes.lock().unwrap(), vec![Some(65536)]);
}

#[tokio::test]
async fn volume_class_and_foreign_durability_are_refused_before_writing() {
    let backend = MemBackend::with("doc.txt", 1);
    let path = Path::new("doc.txt");
    for (directive, key) in [
        ("class=volume", "class"),
        ("durability=node-a,node-b", "durability"),
        ("durability=mem,node-b", "durability"),
    ] {
        let error = commit_with_policy(
            &backend,
            &policy(directive),
            &commit_to(path, 1, None),
            "laptop",
        )
        .await
        .unwrap_err();
        assert!(
            matches!(commit_error(&error), CommitError::PolicyUnavailable { key: k, .. } if *k == key),
            "{directive}: {error}"
        );
        if key == "class" {
            assert!(
                error.to_string().contains("volume class is disabled"),
                "{error}"
            );
        }
    }
    assert!(
        backend.block_sizes.lock().unwrap().is_empty(),
        "nothing reached the backend"
    );
    // Durability naming only the serving backend is what a single commit gives.
    commit_with_policy(
        &backend,
        &policy("durability=mem"),
        &commit_to(path, 1, None),
        "laptop",
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn the_default_commit_is_refused_as_unsupported() {
    let backend = crate::backend::NullBackend::new("null");
    let error = backend
        .commit(&commit_to(Path::new("doc.txt"), 1, None))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::Unsupported { backend, .. } if backend == "null"
    ));
    let error = backend
        .committed_version(Path::new("doc.txt"))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::Unsupported { .. }
    ));
    let error = backend
        .advance_fence(&Fence {
            scope: String::new(),
            token: FencingToken(1),
        })
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::Unsupported { .. }
    ));
}

#[tokio::test]
async fn a_second_fork_on_the_same_day_is_kept_beside_the_first() {
    let backend = MemBackend::with("doc.txt", 3);
    let path = Path::new("doc.txt");
    let mut copies = Vec::new();
    for _ in 0..3 {
        let outcome = commit_with_policy(
            &backend,
            &policy("conflicts=fork"),
            &commit_to(path, 1, None),
            "laptop",
        )
        .await
        .unwrap();
        let CommitOutcome::Forked { copy_path, .. } = outcome else {
            panic!("expected a fork, got {outcome:?}");
        };
        copies.push(copy_path);
    }
    copies.sort();
    copies.dedup();
    assert_eq!(copies.len(), 3, "{copies:?}");
    assert_eq!(backend.files.lock().unwrap().len(), 4);
}

#[test]
fn a_fence_covers_its_scope_component_wise() {
    let fence = |scope: &str| Fence {
        scope: scope.to_owned(),
        token: FencingToken(1),
    };
    assert!(fence("").covers(Path::new("a/b.txt")));
    assert!(fence("a").covers(Path::new("a/b.txt")));
    assert!(fence("a/b.txt").covers(Path::new("a/b.txt")));
    assert!(fence("/a/").covers(Path::new("/a/b.txt")));
    assert!(!fence("a/b").covers(Path::new("a/bc.txt")));
    assert!(!fence("x").covers(Path::new("a/b.txt")));
}

#[tokio::test]
async fn a_fence_for_another_scope_is_refused() {
    let backend = MemBackend::with("a/doc.txt", 1);
    let mut commit = commit_to(Path::new("a/doc.txt"), 1, Some(1));
    commit.fence = Some(Fence {
        scope: "b".into(),
        token: FencingToken(1),
    });
    let error = commit_with_policy(&backend, &policy("writers=lease"), &commit, "laptop")
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceOutOfScope { .. }
    ));
    assert!(backend.block_sizes.lock().unwrap().is_empty());
}
