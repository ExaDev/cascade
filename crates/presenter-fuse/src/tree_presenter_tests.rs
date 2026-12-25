use std::sync::Mutex as StdMutex;

use cascade_leasefs::LocalCasLeaseStore;
use fabric_schema::clock::LeaseTimingPolicy;
use fabric_schema::runtime::MediaType;

use super::*;

/// Stands in for a mount: what the workload would write goes to the staging directory directly.
#[derive(Debug, Default)]
struct FakeMounter {
    events: Arc<StdMutex<Vec<&'static str>>>,
    fails: Arc<StdMutex<Option<&'static str>>>,
}

impl FakeMounter {
    fn event(&self, event: &'static str) -> io::Result<()> {
        self.events.lock().unwrap().push(event);
        if *self.fails.lock().unwrap() == Some(event) {
            return Err(io::Error::other(event));
        }
        Ok(())
    }
}

impl TreeMounter for FakeMounter {
    type Mount = PathBuf;

    fn mount(
        &self,
        content: &Path,
        _mount_point: &Path,
        _read_only: bool,
    ) -> FabricResult<PathBuf> {
        self.event("mount").map_err(failed("fake"))?;
        Ok(content.to_path_buf())
    }

    /// The writes of the workload arrive at the last moment, as those from a page cache do.
    fn unmount(&self, content: PathBuf) -> io::Result<()> {
        self.event("unmount")?;
        fs::write(content.join("late"), b"written back")
    }

    fn detach(&self, _mount_point: &Path) -> io::Result<()> {
        self.event("detach")
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    store: Arc<LocalCasLeaseStore>,
    presenter: TreePresenter<FakeMounter>,
    events: Arc<StdMutex<Vec<&'static str>>>,
    fails: Arc<StdMutex<Option<&'static str>>>,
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
        let mounter = FakeMounter::default();
        let (events, fails) = (Arc::clone(&mounter.events), Arc::clone(&mounter.fails));
        let base = dir.path().join("presented");
        let presenter = TreePresenter::with_mounter(store.clone(), mounter, &base).unwrap();
        Self {
            _dir: dir,
            store,
            presenter,
            events,
            fails,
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

    async fn present(&self, read_only: bool) -> FabricResult<PresentedState> {
        self.presenter
            .present(&self.artifact, StatePresenterKind::PosixFuse, read_only)
            .await
    }

    fn fail(&self, event: Option<&'static str>) {
        *self.fails.lock().unwrap() = event;
    }
}

/// A lease moves to another host once the session is quiesced, so the mount must be gone, with everything it wrote, before the tree is taken.
#[tokio::test]
async fn a_tree_is_stored_only_after_its_mount_has_gone() {
    let fixture = Fixture::new().await;
    let session = session_of(&fixture.artifact);
    fixture.present(false).await.unwrap();

    fixture.fail(Some("unmount"));
    let refused = fixture.presenter.quiesce_mount(session).await;
    assert!(
        matches!(refused, Err(FabricError::Transport(_))),
        "{refused:?}"
    );
    assert_eq!(fixture.presenter.committed_root(session).unwrap(), None);
    // The mount may still be there, and then the next try does not store the tree either.
    fixture.fail(Some("detach"));
    fixture.presenter.quiesce_mount(session).await.unwrap_err();
    assert_eq!(fixture.presenter.committed_root(session).unwrap(), None);
    fixture.fail(None);
    fixture.presenter.quiesce_mount(session).await.unwrap();
    fixture.presenter.committed_root(session).unwrap().unwrap();

    fixture.events.lock().unwrap().clear();
    fixture.present(false).await.unwrap();
    assert_eq!(fixture.presenter.committed_root(session).unwrap(), None);
    fixture.presenter.quiesce_mount(session).await.unwrap();
    let root = fixture.presenter.committed_root(session).unwrap().unwrap();
    let target = tempfile::tempdir().unwrap();
    let target = target.path().join("tree");
    fixture.store.materialise_tree(root, &target).await.unwrap();
    assert_eq!(fs::read(target.join("late")).unwrap(), b"written back");
    assert_eq!(fs::read(target.join("file")).unwrap(), b"content");
    let events = fixture.events.lock().unwrap().clone();
    assert_eq!(
        events.iter().take(2).collect::<Vec<_>>(),
        [&"mount", &"unmount"]
    );
}

#[tokio::test]
async fn a_mount_that_fails_leaves_nothing_presented() {
    let fixture = Fixture::new().await;
    let session = session_of(&fixture.artifact);
    fixture.fail(Some("mount"));
    fixture.present(false).await.unwrap_err();
    fixture.fail(None);
    let ended = fixture.presenter.quiesce_mount(session).await;
    assert!(matches!(ended, Err(FabricError::NotFound(_))), "{ended:?}");
    fixture.present(true).await.unwrap();
    fixture.presenter.quiesce_mount(session).await.unwrap();
    assert_eq!(fixture.presenter.committed_root(session).unwrap(), None);
}
