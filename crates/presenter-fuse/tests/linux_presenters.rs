#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Presents trees of a real store through real mounts.
//!
//! The tests need what `linux_dataplane.rs` needs, and the same CI job runs them.

mod common;

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use cascade_leasefs::LocalCasLeaseStore;
use cascade_presenter_fuse::posix_presenter::PosixFusePresenter;
use cascade_presenter_fuse::tree_presenter::session_of;
use common::{is_mounted, run};
use fabric_schema::clock::LeaseTimingPolicy;
use fabric_schema::lease::Digest32;
use fabric_schema::runtime::{ArtifactRoot, MediaType, StatePresenterKind};
use fabric_traits::{CasLeaseStore, FabricError, StatePresenter};

/// Names the directory of a [`Fixture`] to the process that is to die with its mount.
const DYING: &str = "CASCADE_TEST_DYING_PRESENTER";

struct Fixture {
    store: Arc<LocalCasLeaseStore>,
    base: PathBuf,
}

impl Fixture {
    fn at(dir: &Path) -> Self {
        let store = LocalCasLeaseStore::open(dir.join("store"), LeaseTimingPolicy::default());
        Self {
            store: Arc::new(store.unwrap()),
            base: dir.join("presented"),
        }
    }

    fn presenter(&self) -> Result<PosixFusePresenter, FabricError> {
        PosixFusePresenter::new(self.store.clone(), &self.base)
    }

    /// Store a tree with a file, a nested one and an executable one.
    async fn artifact(&self) -> ArtifactRoot {
        let source = tempfile::tempdir().unwrap();
        fs::create_dir(source.path().join("nested")).unwrap();
        fs::write(source.path().join("file"), b"content").unwrap();
        fs::write(source.path().join("nested/inner"), vec![7; 300_000]).unwrap();
        let tool = source.path().join("tool");
        fs::write(&tool, b"#!/bin/sh\necho ran\n").unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        artifact(self.store.ingest_tree(source.path()).await.unwrap())
    }

    /// Everything that the tree `root` holds.
    async fn files_of(&self, root: Digest32) -> BTreeMap<PathBuf, Vec<u8>> {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("tree");
        self.store.materialise_tree(root, &target).await.unwrap();
        let (mut files, mut dirs) = (BTreeMap::new(), vec![target.clone()]);
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    let name = path.strip_prefix(&target).unwrap().to_path_buf();
                    files.insert(name, fs::read(path).unwrap());
                }
            }
        }
        files
    }

    /// The sessions that have a staging directory.
    fn staged(&self) -> usize {
        fs::read_dir(&self.base)
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().path().is_dir())
            .count()
    }
}

fn artifact(root: Digest32) -> ArtifactRoot {
    ArtifactRoot {
        root_hash: root.0,
        media_type: MediaType("application/vnd.example.tree".into()),
        size_bytes: 0,
        manifest_cbor: Vec::new(),
        boot_payload: None,
        extra: BTreeMap::new(),
    }
}

async fn check_a_read_only_presentation() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = Fixture::at(dir.path());
    let presenter = fixture.presenter().unwrap();
    let artifact = fixture.artifact().await;
    let present = || presenter.present(&artifact, StatePresenterKind::PosixFuse, true);

    let state = present().await.unwrap();
    assert_eq!(state.presenter_kind, StatePresenterKind::PosixFuse);
    assert!(state.read_only);
    let mount = PathBuf::from(&state.mount_or_fd_hint);
    assert!(is_mounted(&mount));
    assert_eq!(fs::read(mount.join("file")).unwrap(), b"content");
    assert!(fs::read(mount.join("nested/inner")).unwrap() == vec![7; 300_000]);
    let ran = Command::new(mount.join("tool")).output().unwrap();
    assert_eq!(ran.stdout, b"ran\n");
    let refused = fs::write(mount.join("file"), b"changed").unwrap_err();
    assert_eq!(refused.raw_os_error(), Some(libc::EROFS));
    let again = present().await;
    assert!(
        matches!(again, Err(FabricError::AlreadyExists(_))),
        "{again:?}"
    );

    let session = session_of(&artifact);
    presenter.quiesce_mount(session).await.unwrap();
    assert!(!is_mounted(&mount));
    assert_eq!(fixture.staged(), 0);
    assert_eq!(presenter.committed_root(session).unwrap(), None);
    let ended = presenter.quiesce_mount(session).await;
    assert!(matches!(ended, Err(FabricError::NotFound(_))), "{ended:?}");
    // The session may begin again.
    present().await.unwrap();
    presenter.quiesce_mount(session).await.unwrap();
}

#[test]
#[ignore = "mounts FUSE; see the module documentation"]
fn a_read_only_presentation_shows_the_tree() {
    run(check_a_read_only_presentation());
}

#[test]
#[ignore = "needs CAP_SYS_ADMIN; see the module documentation"]
fn privileged_a_read_only_presentation_shows_the_tree() {
    run(check_a_read_only_presentation());
}

#[test]
#[ignore = "mounts FUSE; see the module documentation"]
fn a_writable_presentation_becomes_a_new_tree() {
    run(async {
        let dir = tempfile::tempdir().unwrap();
        let fixture = Fixture::at(dir.path());
        let presenter = fixture.presenter().unwrap();
        let artifact = fixture.artifact().await;
        let session = session_of(&artifact);
        let state = presenter
            .present(&artifact, StatePresenterKind::PosixFuse, false)
            .await
            .unwrap();
        assert!(!state.read_only);
        let mount = PathBuf::from(state.mount_or_fd_hint);

        fs::write(mount.join("file"), b"changed").unwrap();
        fs::remove_file(mount.join("tool")).unwrap();
        fs::create_dir_all(mount.join("new/deep")).unwrap();
        fs::write(mount.join("new/deep/file"), b"new").unwrap();
        fs::rename(mount.join("nested/inner"), mount.join("new/moved")).unwrap();
        // A workload may take away permissions that storing and removing its files needs.
        for (path, mode) in [("new/deep/file", 0), ("new/deep", 0o500), ("new", 0)] {
            fs::set_permissions(mount.join(path), fs::Permissions::from_mode(mode)).unwrap();
        }
        // The store would follow a link out of the tree.
        let link = std::os::unix::fs::symlink("/etc/hostname", mount.join("link"));
        assert_eq!(link.unwrap_err().raw_os_error(), Some(libc::EPERM));
        // A file that is still open does not hold up the end.
        let _open = File::open(mount.join("file")).unwrap();

        assert_eq!(presenter.committed_root(session).unwrap(), None);
        presenter.quiesce_mount(session).await.unwrap();
        assert!(!is_mounted(&mount));
        assert_eq!(fixture.staged(), 0);
        let root = presenter.committed_root(session).unwrap().unwrap();
        let expected = BTreeMap::from([
            (PathBuf::from("file"), b"changed".to_vec()),
            (PathBuf::from("new/deep/file"), b"new".to_vec()),
            (PathBuf::from("new/moved"), vec![7; 300_000]),
        ]);
        assert!(fixture.files_of(root).await == expected);
        // The tree that was presented is as it was.
        let before = fixture.files_of(Digest32(artifact.root_hash)).await;
        assert_eq!(before.get(Path::new("file")).unwrap(), b"content");
    });
}

/// Present a tree, change it, and die. It does nothing unless the test below starts it.
#[test]
#[ignore = "mounts FUSE; see the module documentation"]
fn a_dying_process_leaves_its_mount() {
    let Ok(dir) = std::env::var(DYING) else {
        return;
    };
    run(async {
        let fixture = Fixture::at(Path::new(&dir));
        let presenter = fixture.presenter().unwrap();
        let artifact = fixture.artifact().await;
        let state = presenter
            .present(&artifact, StatePresenterKind::PosixFuse, false)
            .await
            .unwrap();
        let mount = PathBuf::from(state.mount_or_fd_hint);
        fs::write(mount.join("file"), b"precious").unwrap();
        // No destructor runs.
        std::process::abort();
    });
}

#[test]
#[ignore = "mounts FUSE; see the module documentation"]
fn the_writes_of_a_dead_process_are_committed_and_never_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let died = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "a_dying_process_leaves_its_mount"])
        .env(DYING, dir.path())
        .output()
        .unwrap();
    assert_eq!(died.status.signal(), Some(libc::SIGABRT), "{died:?}");
    run(async {
        let fixture = Fixture::at(dir.path());
        let presenter = fixture.presenter().unwrap();
        let artifact = fixture.artifact().await;
        let session = session_of(&artifact);
        let name = session.map(|byte| format!("{byte:02x}")).concat();
        let mount = fixture
            .base
            .canonicalize()
            .unwrap()
            .join(name)
            .join("mount");
        assert!(is_mounted(&mount), "the dead process left no mount");

        for read_only in [true, false] {
            let again = presenter
                .present(&artifact, StatePresenterKind::PosixFuse, read_only)
                .await;
            assert!(
                matches!(again, Err(FabricError::InvalidState(_))),
                "{again:?}"
            );
        }
        presenter.quiesce_mount(session).await.unwrap();
        assert!(!is_mounted(&mount));
        let root = presenter.committed_root(session).unwrap().unwrap();
        let files = fixture.files_of(root).await;
        assert_eq!(files.get(Path::new("file")).unwrap(), b"precious");
    });
}

#[test]
#[ignore = "mounts FUSE; see the module documentation"]
fn what_cannot_be_presented_is_refused() {
    run(async {
        let dir = tempfile::tempdir().unwrap();
        let fixture = Fixture::at(dir.path());
        let presenter = fixture.presenter().unwrap();
        assert_eq!(presenter.presenter_kind(), StatePresenterKind::PosixFuse);
        let second = fixture.presenter();
        assert!(
            matches!(second, Err(FabricError::InvalidState(_))),
            "{second:?}"
        );

        let known = fixture.artifact().await;
        let other = presenter
            .present(&known, StatePresenterKind::CasDirect, true)
            .await;
        assert!(
            matches!(other, Err(FabricError::Unsupported(_))),
            "{other:?}"
        );
        let unknown = presenter
            .present(
                &artifact(Digest32([9; 32])),
                StatePresenterKind::PosixFuse,
                true,
            )
            .await;
        assert!(
            matches!(unknown, Err(FabricError::NotFound(_))),
            "{unknown:?}"
        );
        assert_eq!(fixture.staged(), 0);

        // The directory is free once the presenter has gone.
        drop(presenter);
        fixture.presenter().unwrap();
    });
}
