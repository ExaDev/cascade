use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;

use cascade_leasefs::LocalCasLeaseStore;
use cascade_presenter_fuse::tree_presenter::session_of;
use fabric_schema::clock::LeaseTimingPolicy;
use fabric_schema::runtime::{ArtifactRoot, MediaType, StatePresenterKind};
use fabric_traits::StatePresenter;

use super::*;

const CURRENT: MacOsVersion = MacOsVersion {
    major: 26,
    minor: 0,
};

struct Fixture {
    dir: tempfile::TempDir,
    store: Arc<LocalCasLeaseStore>,
    artifact: ArtifactRoot,
}

impl Fixture {
    async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store =
            LocalCasLeaseStore::open(dir.path().join("store"), LeaseTimingPolicy::default());
        let store = Arc::new(store.unwrap());
        let source = dir.path().join("source");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("file"), b"content").unwrap();
        let root = store.ingest_tree(&source).await.unwrap();
        Self {
            dir,
            store,
            artifact: ArtifactRoot {
                root_hash: root.0,
                media_type: MediaType("application/vnd.example.tree".into()),
                size_bytes: 0,
                manifest_cbor: Vec::new(),
                boot_payload: None,
                extra: BTreeMap::new(),
            },
        }
    }

    /// A program that records how it was called.
    fn tool(&self, name: &str) -> PathBuf {
        let path = self.dir.path().join(name);
        let log = self.dir.path().join("calls");
        let script = format!("#!/bin/sh\necho {name} \"$@\" >> '{}'\n", log.display());
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    fn calls(&self) -> Vec<String> {
        fs::read_to_string(self.dir.path().join("calls"))
            .map(|calls| calls.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    fn presenter(&self, version: MacOsVersion, needs: VolumeNeeds) -> FsKitPresenter {
        let mut mounter = FsKitMounter::new(version, needs, self.dir.path().join("mounts"));
        mounter.tools = Tools {
            mount: self.tool("mount"),
            unmount: self.tool("umount"),
        };
        presenter(
            self.store.clone(),
            mounter,
            &self.dir.path().join("presented"),
        )
        .unwrap()
    }

    async fn present(&self, presenter: &FsKitPresenter, read_only: bool) -> FabricError {
        presenter
            .present(&self.artifact, StatePresenterKind::PosixFuse, read_only)
            .await
            .unwrap_err()
    }
}

#[tokio::test]
async fn the_policy_is_applied_before_anything_is_mounted() {
    let old = MacOsVersion {
        major: 15,
        minor: 4,
    };
    let locks = VolumeNeeds {
        advisory_locks: true,
        ..VolumeNeeds::default()
    };
    let coherent = VolumeNeeds {
        coherent_while_open: true,
        ..VolumeNeeds::default()
    };
    for (version, needs) in [
        (old, VolumeNeeds::default()),
        (CURRENT, locks),
        (CURRENT, coherent),
    ] {
        let fixture = Fixture::new().await;
        let presenter = fixture.presenter(version, needs);
        for read_only in [true, false] {
            let refused = fixture.present(&presenter, read_only).await;
            assert!(matches!(refused, FabricError::Denied(_)), "{refused:?}");
        }
        assert_eq!(fixture.calls(), Vec::<String>::new());
    }
}

/// The stand-in for `mount(8)` succeeds without mounting anything, so this also shows that its word is not taken for it.
#[tokio::test]
async fn a_tree_is_mounted_as_what_the_policy_admits() {
    let fixture = Fixture::new().await;
    let presenter = fixture.presenter(CURRENT, VolumeNeeds::default());
    for read_only in [true, false] {
        let failed = fixture.present(&presenter, read_only).await;
        assert!(matches!(failed, FabricError::Transport(_)), "{failed:?}");
    }
    let session = session_of(&fixture.artifact);
    let [read_only, writable] = fixture.calls().try_into().unwrap();
    for (call, kind, options) in [
        (read_only, VolumeKind::Snapshot, "rdonly,nosuid,nodev"),
        (writable, VolumeKind::SingleWriter, "nosuid,nodev"),
    ] {
        let location = TreeLocation { kind, session };
        let mount_point = fixture.dir.path().join("mounts");
        let expected = format!("mount -F -t cascade -o {options} {location} ");
        assert!(call.starts_with(&expected), "{call}");
        assert!(call.contains(mount_point.to_str().unwrap()), "{call}");
        // The extension must find the files where the presenter staged them.
        let content = location.content(&fixture.dir.path().join("presented"));
        let staged = content.parent().unwrap();
        fs::create_dir(staged).unwrap();
        presenter.quiesce_mount(session).await.unwrap();
        assert!(!staged.exists());
    }
}
