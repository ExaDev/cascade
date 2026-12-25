//! Presents a tree of the content store as a mounted filesystem, for a workload that needs a path rather than a device.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use fabric_schema::lease::Digest32;
use fabric_schema::runtime::{ArtifactRoot, StatePresenterKind};
use fabric_traits::{CasLeaseStore, FabricError, FabricResult, PresentedState, StatePresenter};
use tokio::sync::Mutex;

use crate::held_lock::HeldLock;

/// Names a presentation. A root is presented once at a time, so its hash names it.
type SessionId = [u8; 16];

/// Mounts the files of a presentation.
pub trait TreeMounter: Send + Sync + 'static {
    /// A mounted directory.
    type Mount: Send + 'static;

    /// Mount the directory `content`, which nothing but the mount changes from now on, on the empty directory `mount_point`.
    ///
    /// The mount must refuse to create symbolic links. A store follows a link when it takes a tree in, so one that the workload made could have it take in any file of this host.
    ///
    /// # Errors
    /// [`FabricError::Denied`] when a mount of this kind cannot keep what such a presentation promises, and [`FabricError::Transport`] when the mount fails.
    fn mount(
        &self,
        content: &Path,
        mount_point: &Path,
        read_only: bool,
    ) -> FabricResult<Self::Mount>;

    /// Write back what the kernel holds, and unmount. After an error the mount may still be there.
    ///
    /// # Errors
    /// Fails when either does.
    fn unmount(&self, mount: Self::Mount) -> io::Result<()>;

    /// Take down the mount that a dead process may have left on `mount_point`.
    ///
    /// # Errors
    /// Fails when a mount is still there.
    fn detach(&self, mount_point: &Path) -> io::Result<()>;

    /// Where to mount the presentation `session`, whose files are kept below `staging`.
    fn mount_point(&self, staging: &Path, session: &str) -> PathBuf {
        let _ = session;
        staging.join("mount")
    }
}

/// Presents trees of a [`CasLeaseStore`] as [`StatePresenterKind::PosixFuse`].
///
/// The session of a presentation is the first half of the root hash of its artifact. The path of the mount is the `mount_or_fd_hint` of its [`PresentedState`].
///
/// A writable presentation becomes a new tree in the store when it is quiesced, and [`committed_root`](Self::committed_root) names it. Its files stay in the staging directory until then, even if this process dies: the root cannot be presented again before the session is quiesced, which a later presenter over the same directory does as well.
///
/// A call that has begun runs to its end although its caller stops waiting for it.
pub struct TreePresenter<M: TreeMounter> {
    state: Arc<State<M>>,
}

struct State<M: TreeMounter> {
    store: Arc<dyn CasLeaseStore>,
    mounter: Arc<M>,
    base: PathBuf,
    // Before the lock, so that every mount has ended when another presenter takes the directory.
    mounts: Mutex<BTreeMap<SessionId, M::Mount>>,
    /// Held for as long as this process uses `base`, so what a mount table or a staging directory shows of a session unknown here is what a dead process left.
    _lock: HeldLock,
}

impl<M: TreeMounter> std::fmt::Debug for TreePresenter<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreePresenter")
            .field("base", &self.state.base)
            .finish_non_exhaustive()
    }
}

/// The session that presenting `artifact` begins.
#[must_use]
pub fn session_of(artifact: &ArtifactRoot) -> SessionId {
    let mut session = SessionId::default();
    session
        .iter_mut()
        .zip(artifact.root_hash)
        .for_each(|(to, from)| *to = from);
    session
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

fn failed(what: &str) -> impl Fn(io::Error) -> FabricError + '_ {
    move |error| FabricError::Transport(format!("{what}: {error}"))
}

/// Run `work`, which waits for the disk or for another process, off the threads that serve tasks.
pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> FabricResult<T> + Send + 'static,
) -> FabricResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| FabricError::Transport(format!("a mount task ended: {error}")))?
}

/// Where one session keeps its files.
struct Staging<M> {
    mounter: Arc<M>,
    base: PathBuf,
    name: String,
}

impl<M: TreeMounter> Staging<M> {
    fn dir(&self) -> PathBuf {
        self.base.join(&self.name)
    }

    /// The files that the mount serves.
    fn content(&self) -> PathBuf {
        self.dir().join("content")
    }

    fn mount_point(&self) -> PathBuf {
        self.mounter.mount_point(&self.dir(), &self.name)
    }

    /// Exists while `content` may hold writes that the store lacks.
    fn writable_mark(&self) -> PathBuf {
        self.dir().join("writable")
    }

    /// Holds the root that the session committed.
    fn committed(&self) -> PathBuf {
        self.base.join(format!("{}.root", self.name))
    }

    /// Remove the session, with a mount that a dead process left on it.
    fn clear(&self) -> io::Result<()> {
        if !self.dir().try_exists()? {
            return Ok(());
        }
        let mount_point = self.mount_point();
        self.mounter.detach(&mount_point)?;
        match fs::remove_dir(mount_point) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        unlock(&self.dir())?;
        fs::remove_dir_all(self.dir())
    }

    fn mount(&self, read_only: bool) -> FabricResult<M::Mount> {
        let unusable = failed("prepare a mount");
        fs::create_dir_all(self.mount_point()).map_err(&unusable)?;
        let mount = self
            .mounter
            .mount(&self.content(), &self.mount_point(), read_only)?;
        if !read_only {
            // The workload learns of the mount after this, so no write comes before the mark.
            File::create_new(self.writable_mark())
                .and_then(|mark| mark.sync_all())
                .and_then(|()| File::open(self.dir())?.sync_all())
                .map_err(&unusable)?;
        }
        Ok(mount)
    }

    fn record(&self, root: Digest32) -> io::Result<()> {
        let staged = self.dir().join("root");
        fs::write(&staged, root.0)?;
        File::open(&staged)?.sync_all()?;
        fs::rename(staged, self.committed())?;
        File::open(&self.base)?.sync_all()
    }
}

/// Let this process list, read and remove everything below `dir`. A workload may have taken those permissions from its files.
fn unlock(dir: &Path) -> io::Result<()> {
    let allow = |path: &Path, bits| -> io::Result<()> {
        let mode = fs::symlink_metadata(path)?.permissions().mode();
        if mode & bits == bits {
            return Ok(());
        }
        fs::set_permissions(path, fs::Permissions::from_mode(mode | bits))
    };
    allow(dir, 0o700)?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        // The type of the entry itself, so no link is followed.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            unlock(&entry.path())?;
        } else if kind.is_file() {
            allow(&entry.path(), 0o400)?;
        }
    }
    Ok(())
}

impl<M: TreeMounter> TreePresenter<M> {
    /// Present trees of `store` below the directory `base`, which is made if it is missing.
    ///
    /// # Errors
    /// [`FabricError::InvalidState`] when another presenter uses `base`, and [`FabricError::Transport`] when it cannot be used.
    pub fn with_mounter(
        store: Arc<dyn CasLeaseStore>,
        mounter: M,
        base: &Path,
    ) -> FabricResult<Self> {
        let unusable = failed("the staging directory");
        fs::create_dir_all(base).map_err(&unusable)?;
        // The workload is to reach a tree through its mount only.
        fs::set_permissions(base, fs::Permissions::from_mode(0o700)).map_err(&unusable)?;
        // As the mount table will name it.
        let base = base.canonicalize().map_err(&unusable)?;
        let lock = File::create(base.join("lock")).map_err(&unusable)?;
        let lock = HeldLock::exclusive(lock).map_err(|error| {
            FabricError::InvalidState(format!("{} is in use: {error}", base.display()))
        })?;
        Ok(Self {
            state: Arc::new(State {
                store,
                mounter: Arc::new(mounter),
                base,
                mounts: Mutex::default(),
                _lock: lock,
            }),
        })
    }

    /// The tree that quiescing the last presentation `session_id` stored, or `None` when that presentation was read-only or is not quiesced.
    ///
    /// Presenting the same artifact again forgets it.
    ///
    /// # Errors
    /// [`FabricError::Transport`] when the record cannot be read.
    pub fn committed_root(&self, session_id: SessionId) -> FabricResult<Option<Digest32>> {
        match fs::read(self.state.staging(session_id).committed()) {
            Ok(bytes) => bytes
                .try_into()
                .map(|root| Some(Digest32(root)))
                .map_err(|_| FabricError::Transport("the record of a root is damaged".into())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(failed("read a committed root")(error)),
        }
    }
}

impl<M: TreeMounter> State<M> {
    fn staging(&self, session: SessionId) -> Arc<Staging<M>> {
        Arc::new(Staging {
            mounter: Arc::clone(&self.mounter),
            base: self.base.clone(),
            name: hex(&session),
        })
    }

    async fn present(
        &self,
        root: Digest32,
        session: SessionId,
        read_only: bool,
    ) -> FabricResult<PresentedState> {
        let mut mounts = self.mounts.lock().await;
        let staging = self.staging(session);
        if mounts.contains_key(&session) {
            return Err(FabricError::AlreadyExists(format!(
                "session {} is presented",
                staging.name
            )));
        }
        blocking({
            let staging = Arc::clone(&staging);
            move || {
                let unusable = failed("prepare a presentation");
                if staging.writable_mark().try_exists().map_err(&unusable)? {
                    return Err(FabricError::InvalidState(format!(
                        "session {} holds writes that no one committed; quiesce it first",
                        staging.name
                    )));
                }
                staging.clear().map_err(&unusable)?;
                match fs::remove_file(staging.committed()) {
                    Err(error) if error.kind() != io::ErrorKind::NotFound => {
                        return Err(unusable(error));
                    }
                    _ => {}
                }
                fs::create_dir(staging.dir()).map_err(&unusable)
            }
        })
        .await?;
        let materialised = self.store.materialise_tree(root, &staging.content()).await;
        let mount = blocking({
            let staging = Arc::clone(&staging);
            move || {
                let mounted = materialised.and_then(|()| staging.mount(read_only));
                if mounted.is_err()
                    && let Err(error) = staging.clear()
                {
                    tracing::warn!(%error, session = staging.name, "cannot remove a presentation that failed");
                }
                mounted
            }
        })
        .await?;
        mounts.insert(session, mount);
        Ok(PresentedState {
            presenter_kind: StatePresenterKind::PosixFuse,
            mount_or_fd_hint: staging.mount_point().display().to_string(),
            passed_fds_count: 0,
            read_only,
        })
    }

    async fn quiesce(&self, session: SessionId) -> FabricResult<()> {
        let mut mounts = self.mounts.lock().await;
        let staging = self.staging(session);
        let mount = mounts.remove(&session);
        let writable = blocking({
            let staging = Arc::clone(&staging);
            move || {
                let unusable = failed("end a presentation");
                if !staging.dir().try_exists().map_err(&unusable)? {
                    return Err(FabricError::NotFound(format!(
                        "session {} is not presented",
                        staging.name
                    )));
                }
                mount
                    .map_or_else(
                        || staging.mounter.detach(&staging.mount_point()),
                        |mount| staging.mounter.unmount(mount),
                    )
                    .map_err(&unusable)?;
                unlock(&staging.dir()).map_err(&unusable)?;
                staging.writable_mark().try_exists().map_err(&unusable)
            }
        })
        .await?;
        let committed = if writable {
            Some(self.store.ingest_tree(&staging.content()).await?)
        } else {
            None
        };
        blocking(move || {
            committed
                .map_or(Ok(()), |root| staging.record(root))
                .and_then(|()| staging.clear())
                .map_err(failed("finish a presentation"))
        })
        .await
    }
}

/// Wait for a call that ends even if the wait does not.
async fn detached<T: Send + 'static>(
    call: impl Future<Output = FabricResult<T>> + Send + 'static,
) -> FabricResult<T> {
    tokio::spawn(call)
        .await
        .map_err(|error| FabricError::Transport(format!("a mount task ended: {error}")))?
}

#[async_trait]
impl<M: TreeMounter> StatePresenter for TreePresenter<M> {
    fn presenter_kind(&self) -> StatePresenterKind {
        StatePresenterKind::PosixFuse
    }

    /// Mount the tree `artifact.root_hash`.
    ///
    /// # Errors
    /// [`FabricError::Unsupported`] for a `mode` other than [`StatePresenterKind::PosixFuse`], [`FabricError::AlreadyExists`] when the root is presented already, [`FabricError::InvalidState`] when an earlier presentation of it holds writes that were never committed, and [`FabricError::NotFound`] when the store lacks the tree.
    async fn present(
        &self,
        artifact: &ArtifactRoot,
        mode: StatePresenterKind,
        read_only: bool,
    ) -> FabricResult<PresentedState> {
        if mode != StatePresenterKind::PosixFuse {
            return Err(FabricError::Unsupported(format!(
                "a presenter of mounts cannot present as {mode:?}"
            )));
        }
        let (root, session) = (Digest32(artifact.root_hash), session_of(artifact));
        let state = Arc::clone(&self.state);
        detached(async move { state.present(root, session, read_only).await }).await
    }

    /// End a presentation, and store what a writable one holds.
    ///
    /// # Errors
    /// [`FabricError::NotFound`] when there is no such session. After any other error the files of a writable presentation are still there, and another call tries again to store them.
    async fn quiesce_mount(&self, session_id: SessionId) -> FabricResult<()> {
        let state = Arc::clone(&self.state);
        detached(async move { state.quiesce(session_id).await }).await
    }
}

#[cfg(test)]
#[path = "tree_presenter_tests.rs"]
mod tests;
