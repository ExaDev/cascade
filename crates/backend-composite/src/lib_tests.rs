use std::path::Path;
use std::sync::Arc;

use cascade_backend_p2p::{P2pBackend, P2pBackendConfig};
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::backend::Backend;
use cascade_engine::commit::policy::{CommitOutcome, ScopePolicy, commit_with_policy};
use cascade_engine::commit::{Commit, CommitError, Precondition};
use cascade_engine::replication::Target;
use cascade_engine::types::{Change, FileId};
use tempfile::TempDir;

use super::*;

fn p2p(dir: &TempDir) -> Arc<dyn Backend> {
    Arc::new(
        P2pBackend::open(P2pBackendConfig {
            instance_id: "mesh".into(),
            folder_id: "shared".into(),
            display_name: "mesh".into(),
            index_path: dir.path().join("index.db"),
            block_store_root: dir.path().join("blocks"),
            identity_dir: dir.path().join("identity"),
            ..Default::default()
        })
        .unwrap(),
    )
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
        data: b"first",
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
        data: b"second",
        precondition: Precondition::ReplaceIfVersion(landed.version.clone()),
        ..commit.clone()
    };
    all.commit(&next).await.unwrap();
    let held = vault.metadata(Path::new("log.jsonl")).await.unwrap();
    assert_eq!(vault.download(&held).await.unwrap(), b"second");

    // A stale version is refused with the composite's own version in the error.
    let stale = all
        .commit(&Commit {
            data: b"late",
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

#[test]
fn native_ids_name_paths() {
    let dir = tempfile::tempdir().unwrap();
    let all = composite(vec![("mesh".into(), p2p(&dir))], &[]);
    assert_eq!(
        all.path_of_native_id("a/b.txt"),
        Some(PathBuf::from("a/b.txt"))
    );
}
