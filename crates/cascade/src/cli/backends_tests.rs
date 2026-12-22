//! Tests for the backends the daemon mounts, kept in a sibling file and
//! included from `backends.rs` via
//! `#[cfg(test)] #[path = "backends_tests.rs"] mod tests;`, so it stays a child
//! of the `backends` module and reaches its private items.

#[path = "../../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::ScopedBackend;
use cascade_engine::commit::{Commit, CommitOutcome, Precondition};
use cascade_engine::content::Content;
use p2p_harness::{Node, assert_eventually, cut, link, trust_all};
use tempfile::TempDir;

use super::create_backend;

/// The conflict copy `outcome` made, panicking when the write was not forked.
fn copy_path(outcome: CommitOutcome) -> PathBuf {
    match outcome {
        CommitOutcome::Forked { copy_path, .. } => copy_path,
        CommitOutcome::Landed(_) => panic!("the write landed instead of being forked"),
    }
}

/// A write the daemon's wrapper forks is kept under this device's name, not
/// the backend's: on a backend named `shared` on the device `work-laptop`, the
/// copy is `report (work-laptop <date>).conflict.pdf`.
#[tokio::test]
async fn a_fork_is_labelled_with_the_device_not_the_backend() {
    let root = TempDir::new().unwrap();
    let config: toml::Value =
        toml::from_str(&format!("root_path = {:?}", root.path().to_str().unwrap())).unwrap();
    let backend = create_backend("shared", "local", &config, "work-laptop", None).unwrap();
    let parent = cascade_engine::types::FileId("/".into());
    backend
        .upload(Path::new("report.pdf"), b"theirs", &parent)
        .await
        .unwrap();

    let outcome = backend
        .commit_edit(&Commit {
            path: Path::new("report.pdf"),
            content: Content::Bytes(b"mine"),
            precondition: Precondition::CreateIfAbsent,
            fence: None,
            block_size: None,
        })
        .await
        .unwrap();

    let copy = copy_path(outcome);
    let name = copy.to_str().unwrap();
    assert!(
        name.starts_with("report (work-laptop ") && name.ends_with(").conflict.pdf"),
        "{name}"
    );
    assert!(!name.contains("shared"), "{name}");
    assert_eq!(std::fs::read(root.path().join(&copy)).unwrap(), b"mine");
}

/// Every live file at the folder root whose name starts with `stem`, with its
/// content.
async fn files(node: &Node, stem: &str) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for name in node.names().await {
        if name.starts_with(stem)
            && let Some(content) = node.read(&name).await
        {
            files.insert(name, content);
        }
    }
    files
}

/// An edit of `path` over `seen`, the version the writer last read, through
/// `backend`.
async fn edit(backend: &ScopedBackend, path: &str, data: &str, seen: Precondition) -> PathBuf {
    let outcome = backend
        .commit_edit(&Commit {
            path: Path::new(path),
            content: Content::Bytes(data.as_bytes()),
            precondition: seen,
            fence: None,
            block_size: None,
        })
        .await
        .unwrap();
    copy_path(outcome)
}

/// Two devices that both fork the same file on the same day, each while cut
/// off from the other, keep one conflict copy each under its own device's
/// name. The copies have different paths, so when the devices meet again the
/// P2P merge has no concurrent rows to fork a second time: both nodes hold
/// exactly the file and the two copies.
#[tokio::test]
async fn two_devices_forking_one_file_keep_one_copy_each() {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let first = link(&b, &mut a).await;
    a.put("doc.txt", "base").await;
    assert_eventually("b to read base", || async {
        b.read("doc.txt").await.as_deref() == Some("base")
    })
    .await;

    let inner_a: Arc<dyn Backend> = a.backend.clone();
    let inner_b: Arc<dyn Backend> = b.backend.clone();
    let on_a = ScopedBackend::reading_own_policy(inner_a, "work-laptop");
    let on_b = ScopedBackend::reading_own_policy(inner_b, "home-desktop");
    let seen_on_a = on_a.committed_version(Path::new("doc.txt")).await.unwrap();
    let seen_on_b = on_b.committed_version(Path::new("doc.txt")).await.unwrap();

    a.put("doc.txt", "edit").await;
    assert_eventually("b to read the edit", || async {
        b.read("doc.txt").await.as_deref() == Some("edit")
    })
    .await;
    cut(&a, &b, first).await;

    let copy_a = edit(
        &on_a,
        "doc.txt",
        "save on a",
        Precondition::ReplaceIfVersion(seen_on_a.unwrap()),
    )
    .await;
    let copy_b = edit(
        &on_b,
        "doc.txt",
        "save on b",
        Precondition::ReplaceIfVersion(seen_on_b.unwrap()),
    )
    .await;
    assert_ne!(copy_a, copy_b);

    let _second = link(&b, &mut a).await;
    let mut want = vec!["edit", "save on a", "save on b"];
    want.sort_unstable();
    assert_eventually("both nodes to hold the edit and both saves", || {
        let want = want.clone();
        let (a, b) = (&a, &b);
        async move {
            let (on_a, on_b) = (files(a, "doc").await, files(b, "doc").await);
            let mut held: Vec<&str> = on_a.values().map(String::as_str).collect();
            held.sort_unstable();
            on_a == on_b && held == want
        }
    })
    .await;

    let on_a = files(&a, "doc").await;
    let on_b = files(&b, "doc").await;
    assert_eq!(on_a, on_b);
    let names: Vec<&str> = on_a.keys().map(String::as_str).collect();
    let mut expected = vec![
        "doc.txt",
        copy_a.to_str().unwrap(),
        copy_b.to_str().unwrap(),
    ];
    expected.sort_unstable();
    assert_eq!(
        names, expected,
        "one copy per device and no other: {on_a:?}"
    );
    assert!(copy_a.to_str().unwrap().starts_with("doc (work-laptop "));
    assert!(copy_b.to_str().unwrap().starts_with("doc (home-desktop "));
    assert_eq!(on_a[copy_a.to_str().unwrap()], "save on a");
    assert_eq!(on_a[copy_b.to_str().unwrap()], "save on b");
}
