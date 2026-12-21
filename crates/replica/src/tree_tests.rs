use super::*;
use cascade_engine::commit::CommitError;

fn local_tree(root: &Path, folder: &str) -> BackendTree {
    let mut config = toml::map::Map::new();
    config.insert(
        "root_path".to_owned(),
        toml::Value::String(root.to_string_lossy().into_owned()),
    );
    let backend = cascade_backend_local::create_backend(&toml::Value::Table(config)).unwrap();
    BackendTree::new(Arc::from(backend), folder)
}

fn write(root: &Path, path: &str, body: &[u8]) {
    let abs = crate::name::disk_path(root, path);
    std::fs::create_dir_all(abs.parent().unwrap()).unwrap();
    std::fs::write(abs, body).unwrap();
}

#[tokio::test]
async fn a_backend_folder_lists_reads_commits_and_deletes_by_version_below_itself() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "notes/a.md", b"a");
    write(root.path(), "notes/deep/b.md", b"b");
    write(root.path(), "elsewhere/c.md", b"c");
    let tree = local_tree(root.path(), "/notes/");

    let listed: Vec<String> = tree
        .list()
        .await
        .unwrap()
        .into_iter()
        .map(|l| l.path)
        .collect();
    assert_eq!(listed, ["a.md", "deep/b.md"]);

    let fetched = tree.read("deep/b.md").await.unwrap().unwrap();
    assert_eq!(fetched.data, b"b");
    assert_eq!(
        tree.version("deep/b.md").await.unwrap(),
        Some(fetched.version.clone())
    );
    assert_eq!(tree.read("missing.md").await.unwrap(), None);

    let created = tree
        .commit("new.md", b"new", Precondition::CreateIfAbsent)
        .await
        .unwrap();
    assert_eq!(
        std::fs::read(root.path().join("notes").join("new.md")).unwrap(),
        b"new"
    );
    let refused = tree
        .commit("new.md", b"again", Precondition::CreateIfAbsent)
        .await
        .unwrap_err();
    assert!(matches!(
        refused.downcast_ref::<CommitError>(),
        Some(CommitError::PreconditionFailed { .. })
    ));

    let stale = tree.delete("deep/b.md", &created).await.unwrap_err();
    assert!(matches!(
        stale.downcast_ref::<CommitError>(),
        Some(CommitError::PreconditionFailed { .. })
    ));
    tree.delete("deep/b.md", &fetched.version).await.unwrap();
    assert!(!root.path().join("notes").join("deep").join("b.md").exists());
}

#[tokio::test]
async fn a_folder_s_cascade_policy_sets_its_conflicts() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "notes/open/a.md", b"a");
    write(
        root.path(),
        "notes/strict/.cascade",
        b":policy conflicts=reject\n",
    );
    let tree = local_tree(root.path(), "notes");
    assert_eq!(tree.conflicts("open/a.md").await.unwrap(), Conflicts::Fork);
    assert_eq!(
        tree.conflicts("strict/a.md").await.unwrap(),
        Conflicts::Reject
    );
}
