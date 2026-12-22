#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! The commit primitive on the local backend: preconditions against the file
//! on disk, fencing tokens against the root's record, and racing commits from
//! two backend instances on one root (as two processes would hold it).

use std::path::Path;
use std::sync::Arc;

use cascade_engine::backend::Backend;
use cascade_engine::commit::{Commit, CommitError, Fence, FencingToken, Precondition};
use cascade_engine::content::Content;
use tokio::sync::Barrier;

fn backend(root: &Path) -> Arc<dyn Backend> {
    let config: toml::Value = toml::from_str(&format!(
        "root_path = {:?}\nid = \"local\"",
        root.to_str().unwrap()
    ))
    .unwrap();
    Arc::from(cascade_backend_local::create_backend(&config).unwrap())
}

fn commit<'a>(path: &'a str, data: &'a [u8], precondition: Precondition) -> Commit<'a> {
    Commit {
        path: Path::new(path),
        content: Content::Bytes(data),
        precondition,
        fence: None,
        block_size: None,
    }
}

fn fenced<'a>(path: &'a str, data: &'a [u8], precondition: Precondition, token: u64) -> Commit<'a> {
    Commit {
        fence: Some(Fence {
            scope: path.to_owned(),
            token: FencingToken(token),
        }),
        ..commit(path, data, precondition)
    }
}

fn commit_error(error: &anyhow::Error) -> &CommitError {
    error
        .downcast_ref::<CommitError>()
        .unwrap_or_else(|| panic!("not a commit error: {error:#}"))
}

#[tokio::test]
async fn create_if_absent_refuses_an_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let local = backend(dir.path());
    std::fs::write(dir.path().join("doc.txt"), b"theirs").unwrap();
    let error = local
        .commit(&commit("doc.txt", b"mine", Precondition::CreateIfAbsent))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PreconditionFailed {
            expected: None,
            actual: Some(_),
            ..
        }
    ));
    assert_eq!(
        std::fs::read(dir.path().join("doc.txt")).unwrap(),
        b"theirs"
    );

    let landed = local
        .commit(&commit(
            "sub/new.txt",
            b"mine",
            Precondition::CreateIfAbsent,
        ))
        .await
        .unwrap();
    assert_eq!(
        std::fs::read(dir.path().join("sub/new.txt")).unwrap(),
        b"mine"
    );
    assert_eq!(
        local
            .committed_version(Path::new("sub/new.txt"))
            .await
            .unwrap(),
        Some(landed.version)
    );
}

#[tokio::test]
async fn replace_if_version_refuses_a_file_changed_since_it_was_read() {
    let dir = tempfile::tempdir().unwrap();
    let local = backend(dir.path());
    let first = local
        .commit(&commit("doc.txt", b"one", Precondition::CreateIfAbsent))
        .await
        .unwrap();
    // Another program rewrites the file with the same bytes: still a change.
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(dir.path().join("doc.txt"), b"one").unwrap();
    let error = local
        .commit(&commit(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(first.version),
        ))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PreconditionFailed { .. }
    ));
    let current = local
        .committed_version(Path::new("doc.txt"))
        .await
        .unwrap()
        .unwrap();
    local
        .commit(&commit(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(current),
        ))
        .await
        .unwrap();
    assert_eq!(std::fs::read(dir.path().join("doc.txt")).unwrap(), b"two");
    assert!(
        std::fs::read_dir(dir.path().join(".cascade-cache/commit-tmp"))
            .unwrap()
            .next()
            .is_none(),
        "no temporary left behind"
    );
}

#[tokio::test]
async fn a_stale_fencing_token_is_refused_across_instances() {
    let dir = tempfile::tempdir().unwrap();
    let old_holder = backend(dir.path());
    let new_holder = backend(dir.path());
    let first = old_holder
        .commit(&fenced("doc.txt", b"one", Precondition::CreateIfAbsent, 1))
        .await
        .unwrap();
    new_holder
        .advance_fence(&Fence {
            scope: "doc.txt".into(),
            token: FencingToken(2),
        })
        .await
        .unwrap();
    let error = old_holder
        .commit(&fenced(
            "doc.txt",
            b"late",
            Precondition::ReplaceIfVersion(first.version.clone()),
            1,
        ))
        .await
        .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::StaleFence {
            scope: "doc.txt".into(),
            presented: FencingToken(1),
            highest: FencingToken(2),
        }
    );
    assert_eq!(std::fs::read(dir.path().join("doc.txt")).unwrap(), b"one");
    new_holder
        .commit(&fenced(
            "doc.txt",
            b"two",
            Precondition::ReplaceIfVersion(first.version),
            2,
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_fence_for_another_scope_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let local = backend(dir.path());
    let error = local
        .commit(&Commit {
            fence: Some(Fence {
                scope: "elsewhere".into(),
                token: FencingToken(1),
            }),
            ..commit("doc.txt", b"one", Precondition::CreateIfAbsent)
        })
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceOutOfScope { .. }
    ));
    assert!(!dir.path().join("doc.txt").exists());
}

/// Two backend instances on one root race to replace the same version,
/// released together by a barrier on a multi-threaded runtime. Exactly one
/// lands every time.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn exactly_one_of_two_racing_commits_lands() {
    const RACES: usize = 100;
    let dir = tempfile::tempdir().unwrap();
    let writers = [backend(dir.path()), backend(dir.path())];
    for race in 0..RACES {
        let path = format!("race-{race}.txt");
        let base = writers[0]
            .commit(&commit(&path, b"base", Precondition::CreateIfAbsent))
            .await
            .unwrap()
            .version;
        let barrier = Arc::new(Barrier::new(2));
        let tasks: Vec<_> = writers
            .iter()
            .enumerate()
            .map(|(writer, local)| {
                let (local, barrier, path, base) = (
                    Arc::clone(local),
                    Arc::clone(&barrier),
                    path.clone(),
                    base.clone(),
                );
                tokio::spawn(async move {
                    let body = format!("writer {writer}");
                    barrier.wait().await;
                    local
                        .commit(&commit(
                            &path,
                            body.as_bytes(),
                            Precondition::ReplaceIfVersion(base),
                        ))
                        .await
                })
            })
            .collect();
        let mut landed = 0;
        for task in tasks {
            match task.await.unwrap() {
                Ok(_) => landed += 1,
                Err(error) => assert!(
                    matches!(commit_error(&error), CommitError::PreconditionFailed { .. }),
                    "race {race}: {error:#}"
                ),
            }
        }
        assert_eq!(landed, 1, "race {race}");
    }
}

/// The local backend reports the SHA-256 of the file's bytes as read now, so
/// a client computes the same value from its copy; nothing at the path has
/// none.
#[tokio::test]
async fn a_content_digest_is_the_sha256_of_the_file_on_disk() {
    use cascade_engine::digest::{ContentDigest, DigestKind};
    use sha2::{Digest, Sha256};

    let root = tempfile::tempdir().unwrap();
    let backend = backend(root.path());
    std::fs::write(root.path().join("a.txt"), b"first").unwrap();
    let expected = |data: &[u8]| {
        Some(ContentDigest::new(
            DigestKind::Sha256,
            Sha256::digest(data).into(),
        ))
    };
    assert_eq!(
        backend.content_digest(Path::new("a.txt")).await.unwrap(),
        expected(b"first")
    );
    std::fs::write(root.path().join("a.txt"), b"second").unwrap();
    assert_eq!(
        backend.content_digest(Path::new("a.txt")).await.unwrap(),
        expected(b"second"),
        "the digest is of the bytes on disk now, not of an earlier listing"
    );
    assert_eq!(
        backend
            .content_digest(Path::new("missing.txt"))
            .await
            .unwrap(),
        None
    );
}

/// A directory has no content, so it has no digest rather than an error.
#[tokio::test]
async fn a_directory_has_no_content_digest() {
    let root = tempfile::tempdir().unwrap();
    let backend = backend(root.path());
    std::fs::create_dir(root.path().join("dir")).unwrap();
    assert_eq!(
        backend.content_digest(Path::new("dir")).await.unwrap(),
        None
    );
}
