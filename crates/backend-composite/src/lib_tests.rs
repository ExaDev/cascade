use std::path::Path;
use std::sync::Arc;

use cascade_backend_p2p::{P2pBackend, P2pBackendConfig};
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::backend::Backend;
use cascade_engine::commit::CommitOutcome;
use cascade_engine::commit::policy::{ScopePolicy, commit_with_policy};
use cascade_engine::commit::{Commit, CommitError, Fence, FencingToken, Precondition};
use cascade_engine::content::Content;
use cascade_engine::manage::{DataAccess, DeviceId};
use cascade_engine::replication::Target;
use cascade_engine::types::{Change, FileId};
use tempfile::TempDir;

use super::*;

fn p2p(dir: &TempDir) -> Arc<dyn Backend> {
    Arc::new(p2p_backend(dir))
}

fn p2p_backend(dir: &TempDir) -> P2pBackend {
    P2pBackend::open(P2pBackendConfig {
        instance_id: "mesh".into(),
        folder_id: "shared".into(),
        display_name: "mesh".into(),
        index_path: dir.path().join("index.db"),
        block_store_root: dir.path().join("blocks"),
        identity_dir: dir.path().join("identity"),
        ..Default::default()
    })
    .unwrap()
}

fn local(dir: &TempDir, id: &str) -> Arc<dyn Backend> {
    Arc::from(
        cascade_backend_local::create_backend(&toml::Value::Table(
            toml::toml! { root_path = (dir.path().to_str().unwrap()) id = (id) },
        ))
        .unwrap(),
    )
}

fn store(name: &str) -> Target {
    Target {
        name: name.into(),
        class: TargetClass::Slow,
        role: TargetRole::Store,
        zone: None,
        capacity: None,
        device: None,
    }
}

fn composite(children: Vec<(String, Arc<dyn Backend>)>, durability: &[&str]) -> CompositeBackend {
    let scope = ScopePolicy {
        durability: durability.iter().map(|s| (*s).to_owned()).collect(),
        ..ScopePolicy::default()
    };
    CompositeBackend::new(CompositeConfig {
        id: "all".into(),
        display_name: "All".into(),
        children,
        targets: vec![store("vault")],
        policy: Arc::new(FixedPolicy(ResolvedScope {
            scope,
            ..ResolvedScope::default()
        })),
    })
    .unwrap()
}

fn paths(changes: &[Change]) -> Vec<String> {
    let mut paths: Vec<String> = changes
        .iter()
        .map(|c| match c {
            Change::Created(e)
            | Change::Deleted(e)
            | Change::Updated { new: e, .. }
            | Change::Moved { to: e, .. } => e.id.native_id().to_owned(),
        })
        .collect();
    paths.sort();
    paths
}

/// A store child that cannot answer does not hold back the feed: the
/// authority's changes are reported and the store keeps its cursor, so it is
/// read from there once it answers again.
#[tokio::test]
async fn changes_go_on_without_a_store_child_that_cannot_answer() {
    let mesh_dir = tempfile::tempdir().unwrap();
    let mesh = p2p(&mesh_dir);
    mesh.upload(Path::new("doc.txt"), b"one", &FileId("mesh:root".into()))
        .await
        .unwrap();
    let all = composite(
        vec![
            ("mesh".into(), mesh.clone()),
            ("vault".into(), unreachable("vault")),
        ],
        &[],
    );
    let earlier = Cursor(r#"{"vault":"kept"}"#.into());
    let (changes, cursor) = all.changes(Some(&earlier)).await.unwrap();
    assert_eq!(paths(&changes), ["doc.txt"]);
    let map: std::collections::BTreeMap<String, String> = serde_json::from_str(&cursor.0).unwrap();
    assert_eq!(map.get("vault").map(String::as_str), Some("kept"));
    assert!(map.contains_key("mesh"));
}

/// A path two children hold is reported once, a path only a store child
/// holds is reported from it, every id is in the composite's namespace, and
/// the cursor carries one entry per child.
#[tokio::test]
async fn changes_report_each_path_once_under_one_cursor() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (mesh, vault) = (p2p(&mesh_dir), local(&vault_dir, "vault"));
    mesh.upload(Path::new("both.txt"), b"one", &FileId("mesh:root".into()))
        .await
        .unwrap();
    // Written behind the local backend's back, as another program would, so
    // its change feed reports them (its own uploads are already known to it).
    std::fs::write(vault_dir.path().join("both.txt"), b"one").unwrap();
    std::fs::write(vault_dir.path().join("vault-only.txt"), b"two").unwrap();
    let all = composite(
        vec![
            ("mesh".into(), mesh.clone()),
            ("vault".into(), vault.clone()),
        ],
        &[],
    );
    let (changes, cursor) = all.changes(None).await.unwrap();
    assert_eq!(paths(&changes), ["both.txt", "vault-only.txt"]);
    assert!(changes.iter().all(|c| match c {
        Change::Created(e) => e.id.backend_id() == "all",
        _ => false,
    }));
    let map: std::collections::BTreeMap<String, String> = serde_json::from_str(&cursor.0).unwrap();
    assert_eq!(map.keys().collect::<Vec<_>>(), ["mesh", "vault"]);

    // A replica landing on the vault of a path the mesh holds is not news.
    mesh.upload(Path::new("new.txt"), b"three", &FileId("mesh:root".into()))
        .await
        .unwrap();
    std::fs::write(vault_dir.path().join("new.txt"), b"three").unwrap();
    let (changes, cursor) = all.changes(Some(&cursor)).await.unwrap();
    assert_eq!(paths(&changes), ["new.txt"]);

    // A replica reaching the vault in a later poll than its original is not
    // reported again either.
    mesh.upload(Path::new("later.txt"), b"four", &FileId("mesh:root".into()))
        .await
        .unwrap();
    let (changes, cursor) = all.changes(Some(&cursor)).await.unwrap();
    assert_eq!(paths(&changes), ["later.txt"]);
    std::fs::write(vault_dir.path().join("later.txt"), b"four").unwrap();
    let (changes, cursor) = all.changes(Some(&cursor)).await.unwrap();
    assert!(changes.is_empty(), "{changes:?}");

    // A cursor naming a child that is gone still resumes the others.
    let mesh_only = composite(vec![("mesh".into(), mesh)], &[]);
    let (changes, _) = mesh_only.changes(Some(&cursor)).await.unwrap();
    assert!(changes.is_empty(), "{changes:?}");
}

/// A commit naming the vault in `durability` lands there before it returns,
/// through the vault's own conditional commit, and `commit_with_policy`
/// accepts the composite as able to collect that acknowledgement.
#[tokio::test]
async fn durability_targets_hold_the_commit_before_it_returns() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let vault = local(&vault_dir, "vault");
    let all = composite(
        vec![
            ("mesh".into(), p2p(&mesh_dir)),
            ("vault".into(), vault.clone()),
        ],
        &["vault"],
    );
    let policy = ScopePolicy {
        durability: vec!["vault".into()],
        ..ScopePolicy::default()
    };
    let commit = Commit {
        path: Path::new("log.jsonl"),
        content: Content::Bytes(b"first"),
        precondition: Precondition::CreateIfAbsent,
        fence: None,
        block_size: None,
    };
    let outcome = commit_with_policy(&all, &policy, &commit, "laptop")
        .await
        .unwrap();
    let CommitOutcome::Landed(landed) = outcome else {
        panic!("forked")
    };
    assert!(landed.version.as_str().starts_with("mesh:"));
    let held = vault.metadata(Path::new("log.jsonl")).await.unwrap();
    assert_eq!(vault.download(&held).await.unwrap(), b"first");

    // The next commit against the composite's version replaces both copies.
    let next = Commit {
        content: Content::Bytes(b"second"),
        precondition: Precondition::ReplaceIfVersion(landed.version.clone()),
        ..commit.clone()
    };
    all.commit(&next).await.unwrap();
    let held = vault.metadata(Path::new("log.jsonl")).await.unwrap();
    assert_eq!(vault.download(&held).await.unwrap(), b"second");

    // A stale version is refused with the composite's own version in the error.
    let stale = all
        .commit(&Commit {
            content: Content::Bytes(b"late"),
            ..next
        })
        .await
        .unwrap_err();
    let Some(CommitError::PreconditionFailed {
        actual: Some(actual),
        ..
    }) = stale.downcast_ref::<CommitError>()
    else {
        panic!("{stale:#}")
    };
    assert!(actual.as_str().starts_with("mesh:"));
}

/// A new lease holder raises the fence through the composite, so the old
/// holder's late write, made with the current version and its old token, is
/// refused by the composite and by every child that keeps fences when
/// written to directly, and no copy changes. This is the same-node half of
/// the volume gate's stale-writer check; the cross-peer half is
/// `crates/backend-p2p/tests/stale_writer_across_peers.rs`.
#[tokio::test]
async fn a_stale_writer_is_refused_by_every_fencing_target() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (mesh, vault) = (p2p(&mesh_dir), local(&vault_dir, "vault"));
    let all = composite(
        vec![
            ("mesh".into(), mesh.clone()),
            ("vault".into(), vault.clone()),
        ],
        &["vault"],
    );
    let fence = |token| Fence {
        scope: "db".into(),
        token: FencingToken(token),
    };
    let path = Path::new("db/rows");
    let first = all
        .commit(&Commit {
            path,
            content: Content::Bytes(b"holder one"),
            precondition: Precondition::CreateIfAbsent,
            fence: Some(fence(1)),
            block_size: None,
        })
        .await
        .unwrap();
    all.advance_fence(&fence(2)).await.unwrap();

    let late = |precondition| Commit {
        path,
        content: Content::Bytes(b"late"),
        precondition,
        fence: Some(fence(1)),
        block_size: None,
    };
    let current = |backend: &Arc<dyn Backend>| {
        let backend = Arc::clone(backend);
        async move { backend.committed_version(path).await.unwrap().unwrap() }
    };
    let refusals = [
        (
            "composite",
            all.commit(&late(Precondition::ReplaceIfVersion(first.version.clone())))
                .await,
        ),
        (
            "mesh",
            mesh.commit(&late(Precondition::ReplaceIfVersion(current(&mesh).await)))
                .await,
        ),
        (
            "vault",
            vault
                .commit(&late(Precondition::ReplaceIfVersion(current(&vault).await)))
                .await,
        ),
    ];
    for (target, outcome) in refusals {
        let error = outcome.err().unwrap_or_else(|| panic!("{target} took it"));
        assert!(
            matches!(
                error.downcast_ref::<CommitError>(),
                Some(CommitError::StaleFence { highest, .. }) if *highest == FencingToken(2)
            ),
            "{target}: {error:#}"
        );
    }
    for child in [&mesh, &vault] {
        let held = child.metadata(path).await.unwrap();
        assert_eq!(child.download(&held).await.unwrap(), b"holder one");
    }

    // The new holder's own token still commits, to both copies.
    all.commit(&Commit {
        path,
        content: Content::Bytes(b"holder two"),
        precondition: Precondition::ReplaceIfVersion(first.version),
        fence: Some(fence(2)),
        block_size: None,
    })
    .await
    .unwrap();
    let held = vault.metadata(path).await.unwrap();
    assert_eq!(vault.download(&held).await.unwrap(), b"holder two");
}

/// A fenced commit is admitted by every durability target before anything is
/// written, so a durability target that holds a higher mark than the
/// authority refuses the write and neither copy changes.
#[tokio::test]
async fn a_durability_target_refuses_a_write_under_a_stale_fence() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (mesh, vault) = (p2p(&mesh_dir), local(&vault_dir, "vault"));
    let all = composite(
        vec![
            ("mesh".into(), mesh.clone()),
            ("vault".into(), vault.clone()),
        ],
        &["vault"],
    );
    let fence = |token| Fence {
        scope: "db".into(),
        token: FencingToken(token),
    };
    let path = Path::new("db/rows");
    let first = all
        .commit(&Commit {
            path,
            content: Content::Bytes(b"holder one"),
            precondition: Precondition::CreateIfAbsent,
            fence: Some(fence(1)),
            block_size: None,
        })
        .await
        .unwrap();
    vault.advance_fence(&fence(3)).await.unwrap();

    let error = all
        .commit(&Commit {
            path,
            content: Content::Bytes(b"late"),
            precondition: Precondition::ReplaceIfVersion(first.version),
            fence: Some(fence(2)),
            block_size: None,
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            error.downcast_ref::<CommitError>(),
            Some(CommitError::StaleFence { highest, .. }) if *highest == FencingToken(3)
        ),
        "{error:#}"
    );
    for child in [&mesh, &vault] {
        let held = child.metadata(path).await.unwrap();
        assert_eq!(child.download(&held).await.unwrap(), b"holder one");
    }
}

/// A `durability` naming something that cannot acknowledge is refused before
/// anything is written.
#[tokio::test]
async fn durability_naming_an_unreachable_target_is_refused_before_writing() {
    let mesh_dir = tempfile::tempdir().unwrap();
    let mesh = p2p(&mesh_dir);
    let all = composite(vec![("mesh".into(), mesh.clone())], &["far-away"]);
    let error = all
        .upload(Path::new("x.txt"), b"x", &FileId("all:root".into()))
        .await
        .unwrap_err();
    assert!(matches!(
        error.downcast_ref::<CommitError>(),
        Some(CommitError::PolicyUnavailable {
            key: "durability",
            ..
        })
    ));
    assert!(mesh.metadata(Path::new("x.txt")).await.is_err());
}

#[test]
fn a_store_child_must_be_a_declared_target() {
    let dir = tempfile::tempdir().unwrap();
    let error = CompositeBackend::new(CompositeConfig {
        id: "all".into(),
        display_name: "All".into(),
        children: vec![("stranger".into(), local(&dir, "stranger"))],
        targets: vec![store("vault")],
        policy: Arc::new(FixedPolicy::default()),
    })
    .unwrap_err();
    assert!(error.to_string().contains("no [[target]]"), "{error}");
}

#[tokio::test]
async fn native_ids_name_paths() {
    let dir = tempfile::tempdir().unwrap();
    let all = composite(vec![("mesh".into(), p2p(&dir))], &[]);
    assert_eq!(
        all.path_of_native_id("a/b.txt"),
        Some(PathBuf::from("a/b.txt"))
    );
}

#[tokio::test]
async fn the_root_id_names_the_empty_path() {
    let dir = tempfile::tempdir().unwrap();
    let all = composite(vec![("mesh".into(), p2p(&dir))], &[]);
    for root in ["root", "/", ""] {
        assert_eq!(all.path_of_native_id(root), Some(PathBuf::new()), "{root}");
    }
}

/// A path no child holds is `BackendError::NotFound`, which a policy reader
/// takes as "no file here"; a child that could not answer is not absent, so
/// its error is returned instead.
#[tokio::test]
async fn a_path_no_child_holds_is_not_found_and_an_unanswered_one_is_an_error() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let all = composite(
        vec![
            ("mesh".into(), p2p(&mesh_dir)),
            ("vault".into(), local(&vault_dir, "vault")),
        ],
        &[],
    );
    let error = all.metadata(Path::new(".cascade")).await.unwrap_err();
    assert!(
        matches!(
            error.downcast_ref::<BackendError>(),
            Some(BackendError::NotFound(_))
        ),
        "{error:#}"
    );

    let unanswered = composite(
        vec![
            ("mesh".into(), p2p(&tempfile::tempdir().unwrap())),
            ("vault".into(), unreachable("vault")),
        ],
        &[],
    );
    let error = unanswered
        .metadata(Path::new(".cascade"))
        .await
        .unwrap_err();
    assert!(
        !matches!(
            error.downcast_ref::<BackendError>(),
            Some(BackendError::NotFound(_))
        ),
        "{error:#}"
    );
    assert!(format!("{error:#}").contains("unreachable"), "{error:#}");
}

/// Under `reads = latest` a read is served by the authority, whose version is
/// the one `committed_version` reports, even when a faster-looking store
/// child holds an older copy.
#[tokio::test]
async fn a_latest_read_comes_from_the_authority() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (mesh, vault) = (p2p(&mesh_dir), local(&vault_dir, "vault"));
    let mut fast_vault = store("vault");
    fast_vault.class = TargetClass::Fast;
    let build = |reads| {
        CompositeBackend::new(CompositeConfig {
            id: "all".into(),
            display_name: "All".into(),
            children: vec![
                ("vault".into(), vault.clone()),
                ("mesh".into(), mesh.clone()),
            ],
            targets: vec![fast_vault.clone()],
            policy: Arc::new(FixedPolicy(ResolvedScope {
                scope: ScopePolicy {
                    reads,
                    ..ScopePolicy::default()
                },
                ..ResolvedScope::default()
            })),
        })
        .unwrap()
    };
    mesh.upload(Path::new("s.jsonl"), b"new", &FileId("mesh:root".into()))
        .await
        .unwrap();
    std::fs::write(vault_dir.path().join("s.jsonl"), b"old").unwrap();
    let local_reads = build(Reads::Local);
    let entry = local_reads.metadata(Path::new("s.jsonl")).await.unwrap();
    assert_eq!(local_reads.download(&entry).await.unwrap(), b"old");
    let latest = build(Reads::Latest);
    assert_eq!(latest.download(&entry).await.unwrap(), b"new");
    assert_eq!(latest.read_range(&entry, 0, 3).await.unwrap(), b"new");
}

/// `close` stops the placement loop and closes every child, even after one
/// fails, and reports the failure.
#[tokio::test]
async fn close_reaches_every_child() {
    let first = unreachable("vault");
    let second = unreachable("archive");
    let mut archive = store("archive");
    archive.class = TargetClass::Fast;
    let all = CompositeBackend::new(CompositeConfig {
        id: "all".into(),
        display_name: "All".into(),
        children: vec![
            ("vault".into(), first.clone()),
            ("archive".into(), second.clone()),
        ],
        targets: vec![store("vault"), archive],
        policy: Arc::new(FixedPolicy::default()),
    })
    .unwrap();
    all.start_placement(std::time::Duration::from_hours(1))
        .unwrap();
    let error = all.close().await.unwrap_err();
    assert!(format!("{error:#}").contains("vault"), "{error:#}");
    assert_eq!(first.closed.load(Ordering::Relaxed), 1);
    assert_eq!(second.closed.load(Ordering::Relaxed), 1);
    assert!(all.placement_loop().is_none());
}

/// A child that answers nothing: every call fails as an unreachable store
/// would, and `close` counts its calls.
struct Unreachable {
    id: String,
    closed: AtomicU64,
}

fn unreachable(id: &str) -> Arc<Unreachable> {
    Arc::new(Unreachable {
        id: id.to_owned(),
        closed: AtomicU64::new(0),
    })
}

#[async_trait]
impl Backend for Unreachable {
    fn id(&self) -> &str {
        &self.id
    }
    fn display_name(&self) -> &str {
        &self.id
    }
    async fn quota(&self) -> Result<Option<Quota>> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn changes(&self, _: Option<&Cursor>) -> Result<(Vec<Change>, Cursor)> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn metadata(&self, _: &Path) -> Result<FileEntry> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn download(&self, _: &FileEntry) -> Result<Vec<u8>> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn upload(&self, _: &Path, _: &[u8], _: &FileId) -> Result<FileEntry> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn update(&self, _: &FileId, _: &[u8]) -> Result<FileEntry> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn create_dir(&self, _: &Path) -> Result<FileEntry> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn delete(&self, _: &FileEntry) -> Result<()> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn move_entry(&self, _: &Path, _: &Path) -> Result<FileEntry> {
        anyhow::bail!("{} unreachable", self.id)
    }
    async fn poll_interval(&self) -> Option<std::time::Duration> {
        None
    }
    async fn close(&self) -> Result<()> {
        self.closed.fetch_add(1, Ordering::Relaxed);
        anyhow::bail!("{} unreachable", self.id)
    }
}

/// A `.cascade` file the tree cannot parse fails the resolve: a scope's
/// `writers = lease` must not quietly become the permissive default.
#[test]
fn a_malformed_cascade_file_fails_the_tree_policy() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("sessions")).unwrap();
    std::fs::write(
        root.path().join("sessions/.cascade"),
        ":polcy writers=lease\n",
    )
    .unwrap();
    let tree = TreePolicy::new(root.path().to_path_buf()).unwrap();
    assert!(tree.resolve(Path::new("notes.txt")).is_ok());
    assert!(tree.resolve(Path::new("sessions/a.jsonl")).is_err());
    std::fs::write(root.path().join(".cascade"), ":target name\n").unwrap();
    assert!(TreePolicy::new(root.path().to_path_buf()).is_err());
}

/// A file uploaded under a directory lands at its full path on a P2P
/// authority, which names a new file by its parent id and file name: the
/// composite hands the child the directory's id in the child's namespace,
/// never the child's root.
#[tokio::test]
async fn an_upload_under_a_directory_keeps_its_path_on_a_p2p_authority() {
    let dir = tempfile::tempdir().unwrap();
    let all = composite(vec![("mesh".into(), p2p(&dir))], &[]);
    all.create_dir(Path::new("docs/deep")).await.unwrap();
    all.upload(
        Path::new("docs/deep/a.txt"),
        b"nested",
        &FileId("all:docs/deep".into()),
    )
    .await
    .unwrap();
    let entry = all.metadata(Path::new("docs/deep/a.txt")).await.unwrap();
    assert_eq!(all.download(&entry).await.unwrap(), b"nested");
    assert!(
        all.metadata(Path::new("a.txt")).await.is_err(),
        "the file must not land at the root under its bare name"
    );
}

/// A file placement cannot complete is recorded and skipped: the pass still
/// tries every other file instead of stopping at the first failure.
#[tokio::test]
async fn a_file_that_cannot_be_placed_does_not_stop_the_pass() {
    let dir = tempfile::tempdir().unwrap();
    let all = composite(
        vec![
            ("mesh".into(), p2p(&dir)),
            ("vault".into(), unreachable("vault")),
        ],
        &[],
    );
    for name in ["a.txt", "b.txt"] {
        all.upload(Path::new(name), name.as_bytes(), &FileId("all:root".into()))
            .await
            .unwrap();
    }
    let report = all.reconcile().await.unwrap();
    assert_eq!(report.failed_files, ["a.txt", "b.txt"]);
}

/// A conditional delete is checked at the authority against the composite's version, and then removes every other copy; a stale version deletes nothing anywhere.
#[tokio::test]
async fn a_conditional_delete_removes_every_copy_only_of_the_version_named() {
    let (mesh_dir, vault_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let vault = local(&vault_dir, "vault");
    let all = composite(
        vec![
            ("mesh".into(), p2p(&mesh_dir)),
            ("vault".into(), vault.clone()),
        ],
        &["vault"],
    );
    let commit = Commit {
        path: Path::new("note.md"),
        content: Content::Bytes(b"first"),
        precondition: Precondition::CreateIfAbsent,
        fence: None,
        block_size: None,
    };
    let first = all.commit(&commit).await.unwrap();
    let second = all
        .commit(&Commit {
            content: Content::Bytes(b"second"),
            precondition: Precondition::ReplaceIfVersion(first.version.clone()),
            ..commit.clone()
        })
        .await
        .unwrap();
    let stale = all
        .delete_if_version(Path::new("note.md"), &first.version)
        .await
        .unwrap_err();
    assert!(matches!(
        stale.downcast_ref::<CommitError>(),
        Some(CommitError::PreconditionFailed { .. })
    ));
    assert!(vault.metadata(Path::new("note.md")).await.is_ok());
    // A version that is not the composite's own is never the current one.
    let foreign = all
        .delete_if_version(Path::new("note.md"), &ContentVersion::new("v1"))
        .await
        .unwrap_err();
    assert!(matches!(
        foreign.downcast_ref::<CommitError>(),
        Some(CommitError::PreconditionFailed { .. })
    ));
    all.delete_if_version(Path::new("note.md"), &second.version)
        .await
        .unwrap();
    assert_eq!(
        all.committed_version(Path::new("note.md")).await.unwrap(),
        None
    );
    assert!(vault.metadata(Path::new("note.md")).await.is_err());
}

/// The composite reports its authority's digest of a file, the content every
/// child holds, so a client compares its copy without reading it.
#[tokio::test]
async fn a_content_digest_is_the_authoritys() {
    let mesh_dir = tempfile::tempdir().unwrap();
    let vault_dir = tempfile::tempdir().unwrap();
    let mesh = p2p(&mesh_dir);
    let all = composite(
        vec![
            ("mesh".into(), Arc::clone(&mesh)),
            ("vault".into(), local(&vault_dir, "vault")),
        ],
        &[],
    );
    all.upload(Path::new("a.txt"), b"shared", &FileId("all:root".into()))
        .await
        .unwrap();
    let digest = all.content_digest(Path::new("a.txt")).await.unwrap();
    assert!(digest.is_some());
    assert_eq!(
        digest,
        mesh.content_digest(Path::new("a.txt")).await.unwrap()
    );
    assert_eq!(
        all.content_digest(Path::new("missing.txt")).await.unwrap(),
        None
    );
}

/// A policy source that counts how often it is asked.
#[derive(Default)]
struct CountingPolicy(std::sync::atomic::AtomicUsize);

impl PolicySource for CountingPolicy {
    fn resolve(&self, _path: &Path) -> anyhow::Result<ResolvedScope> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(ResolvedScope::default())
    }
}

/// A placement pass reads the scope policy once for each directory, not once for each file: reading it means reading the `.cascade` files of every level.
#[tokio::test]
async fn a_placement_pass_resolves_policy_once_per_directory() {
    let dir = tempfile::tempdir().unwrap();
    let policy = Arc::new(CountingPolicy::default());
    let composite = CompositeBackend::new(CompositeConfig {
        id: "all".into(),
        display_name: "All".into(),
        children: vec![("mesh".into(), p2p(&dir))],
        targets: Vec::new(),
        policy: policy.clone(),
    })
    .unwrap();
    let mesh = composite.inner.child("mesh").unwrap().backend.clone();
    for name in ["a/1", "a/2", "a/3", "b/1", "b/2"] {
        let (parent, file) = name.split_once('/').unwrap();
        mesh.upload(
            Path::new(file),
            name.as_bytes(),
            &FileId(format!("mesh:{parent}")),
        )
        .await
        .unwrap();
    }

    let report = composite.reconcile().await.unwrap();

    assert_eq!(report.replication.files, 5);
    assert_eq!(policy.0.load(std::sync::atomic::Ordering::Relaxed), 2);
}

/// Refuses every peer everything.
#[derive(Debug)]
struct Refuse;

#[async_trait]
impl DataAuthority for Refuse {
    async fn data_access(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _presented_token: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> Result<DataAccess> {
        Ok(DataAccess {
            read: false,
            write: false,
        })
    }

    async fn quarantine_received(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _path: &str,
        _file_json: &str,
        _observed_at: chrono::DateTime<chrono::Utc>,
    ) -> Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn the_mesh_child_goes_by_the_authority_the_composite_was_given() {
    let dir = TempDir::new().unwrap();
    let mesh = Arc::new(p2p_backend(&dir));
    let child: Arc<dyn Backend> = mesh.clone();
    let composite = composite(vec![("mesh".into(), child)], &[]);
    let access = || mesh.sync().data_access_for_tls_verified("PEER");
    assert!(access().await.read, "no authority: the default is open");

    composite.set_data_authority(Arc::new(Refuse)).await;
    assert_eq!(
        access().await,
        DataAccess {
            read: false,
            write: false
        }
    );
}
