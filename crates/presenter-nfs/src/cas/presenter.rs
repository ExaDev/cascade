//! `NFSv4` as a fabric [`StatePresenter`].

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use fabric_schema::lease::{Digest32, LeaseRecord, TargetKind};
use fabric_schema::runtime::{ArtifactRoot, MediaType, StatePresenterKind};
use fabric_traits::{CasLeaseStore, FabricError, FabricResult, PresentedState, StatePresenter};
use tokio::sync::Mutex;

use super::volume::CasVolume;
use crate::host_adoption::SharedAccess;
use crate::host_mount;
use crate::nfs::directory_volume::DirectoryVolume;
use crate::nfs::server::NfsServer;
use crate::nfs::volume::Volume;

/// The first bytes of an artifact's root, by which [`StatePresenter::quiesce_mount`] names what was presented.
pub type SessionId = [u8; 16];

/// What [`StatePresenter::present`] needs to know of a volume and does not take as an argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeTerms {
    pub access: SharedAccess,
    /// The right to write to the volume, which also tells it from other volumes that start as the same artifact. A read-only volume needs none.
    pub lease: Option<LeaseRecord>,
    /// Where to mount the volume on this host. Without it, the caller mounts the server that [`PresentedState::mount_or_fd_hint`] names.
    pub mount_point: Option<PathBuf>,
}

/// Shows the snapshots of a [`CasLeaseStore`] to the host as `NFSv4` volumes.
///
/// `fsync(2)` on a writable volume returns once the store has committed the file under the volume's lease, as [`CasVolume`] describes.
pub struct NfsStatePresenter {
    store: Arc<dyn CasLeaseStore>,
    /// Holds a directory for each volume.
    state: PathBuf,
    terms: Mutex<HashMap<SessionId, VolumeTerms>>,
    presented: Mutex<HashMap<SessionId, Presented>>,
}

struct Presented {
    server: NfsServer,
    mount_point: Option<PathBuf>,
    /// `None` for a read-only volume.
    volume: Option<Arc<CasVolume>>,
}

impl std::fmt::Debug for NfsStatePresenter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NfsStatePresenter")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

fn session_of(artifact: &ArtifactRoot) -> SessionId {
    let mut session = [0; 16];
    for (to, from) in session.iter_mut().zip(artifact.root_hash) {
        *to = from;
    }
    session
}

/// Runs what blocks the thread away from the threads of the runtime, one of which may have to serve it.
async fn blocking<T: Send + 'static>(
    action: impl FnOnce() -> FabricResult<T> + Send + 'static,
) -> FabricResult<T> {
    tokio::task::spawn_blocking(action)
        .await
        .map_err(|e| FabricError::Transport(format!("NFS presenter: {e}")))?
}

impl NfsStatePresenter {
    /// `state` is a directory for the presenter alone. It must outlive the process, because it says where each writable volume goes on after a crash.
    #[must_use]
    pub fn new(store: Arc<dyn CasLeaseStore>, state: impl Into<PathBuf>) -> Self {
        Self {
            store,
            state: state.into(),
            terms: Mutex::default(),
            presented: Mutex::default(),
        }
    }

    /// Sets the terms on which `artifact` may be presented. Without them it is not.
    ///
    /// # Errors
    ///
    /// [`FabricError::Unsupported`] when the programs rely on what the host's NFS client does not have.
    pub async fn admit(&self, artifact: &ArtifactRoot, terms: VolumeTerms) -> FabricResult<()> {
        terms
            .access
            .check_host_adoption()
            .map_err(|refusal| FabricError::Unsupported(refusal.to_string()))?;
        self.terms.lock().await.insert(session_of(artifact), terms);
        Ok(())
    }

    /// Goes on with a presented volume under a renewed lease.
    ///
    /// # Errors
    ///
    /// [`FabricError::NotFound`] when no writable volume of that session is presented, and [`FabricError::Denied`] for the lease of another volume.
    pub async fn renew_lease(&self, session: SessionId, lease: LeaseRecord) -> FabricResult<()> {
        let volume = self
            .presented
            .lock()
            .await
            .get(&session)
            .and_then(|presented| presented.volume.clone())
            .ok_or_else(|| {
                FabricError::NotFound(format!(
                    "writable volume of session {}",
                    hex::encode(session)
                ))
            })?;
        // A commit in progress holds the volume.
        blocking(move || volume.renew(lease)).await
    }

    /// Ends a session as [`StatePresenter::quiesce_mount`] does, and returns the root of a writable volume's last snapshot.
    ///
    /// # Errors
    ///
    /// Fails when a program still uses the mount, or when the volume cannot be committed. The session then goes on.
    pub async fn quiesce(&self, session: SessionId) -> FabricResult<Option<Digest32>> {
        let mut sessions = self.presented.lock().await;
        let presented = sessions
            .get_mut(&session)
            .ok_or_else(|| FabricError::NotFound(format!("session {}", hex::encode(session))))?;
        if let Some(mount_point) = presented.mount_point.clone() {
            blocking(move || {
                host_mount::unmount(&mount_point).map_err(|e| {
                    FabricError::InvalidState(format!("unmount {}: {e}", mount_point.display()))
                })
            })
            .await?;
            presented.mount_point = None;
        }
        let root = match presented.volume.clone() {
            Some(volume) => Some(blocking(move || volume.snapshot()).await?),
            None => None,
        };
        if let Some(presented) = sessions.remove(&session) {
            presented
                .server
                .stop()
                .await
                .map_err(|e| FabricError::Transport(e.to_string()))?;
        }
        self.terms.lock().await.remove(&session);
        Ok(root)
    }

    /// The volume to serve, and the writable one among them.
    async fn open(
        &self,
        artifact: &ArtifactRoot,
        lease: Option<LeaseRecord>,
        read_only: bool,
    ) -> FabricResult<(Arc<dyn Volume>, Option<Arc<CasVolume>>)> {
        let root = Digest32(artifact.root_hash);
        if read_only {
            let directory = self
                .state
                .join("read-only")
                .join(hex::encode(artifact.root_hash));
            create_parent(&directory)?;
            self.store.materialise_tree(root, &directory).await?;
            return Ok((Arc::new(DirectoryVolume::new(directory, false)), None));
        }
        let lease = lease
            .filter(|lease| lease.target_kind == TargetKind::Volume)
            .ok_or_else(|| {
                FabricError::Denied("a writable volume needs the lease of a volume".into())
            })?;
        let directory = self.state.join("volumes").join(hex::encode(lease.lease_id));
        let volume =
            Arc::new(CasVolume::open(Arc::clone(&self.store), root, lease, &directory).await?);
        Ok((volume.clone(), Some(volume)))
    }
}

fn create_parent(directory: &Path) -> FabricResult<()> {
    directory.parent().map_or(Ok(()), |parent| {
        std::fs::create_dir_all(parent)
            .map_err(|e| FabricError::Transport(format!("create {}: {e}", parent.display())))
    })
}

#[async_trait]
impl StatePresenter for NfsStatePresenter {
    /// The host sees the volume as a POSIX file system, as it does one of FUSE.
    fn presenter_kind(&self) -> StatePresenterKind {
        StatePresenterKind::PosixFuse
    }

    async fn present(
        &self,
        artifact: &ArtifactRoot,
        mode: StatePresenterKind,
        read_only: bool,
    ) -> FabricResult<PresentedState> {
        if mode != self.presenter_kind() {
            return Err(FabricError::Unsupported(format!(
                "the NFS presenter does not serve {mode:?}"
            )));
        }
        if artifact.media_type.0 != MediaType::RAW_CAS_DIR {
            return Err(FabricError::Unsupported(format!(
                "the NFS presenter shows directories, not {}",
                artifact.media_type.0
            )));
        }
        let session = session_of(artifact);
        let terms = self
            .terms
            .lock()
            .await
            .get(&session)
            .cloned()
            .ok_or_else(|| {
                FabricError::Denied(format!(
                    "session {} was not admitted, so nothing says how its programs share the volume",
                    hex::encode(session)
                ))
            })?;
        let mut sessions = self.presented.lock().await;
        if sessions.contains_key(&session) {
            return Err(FabricError::AlreadyExists(format!(
                "session {} is presented",
                hex::encode(session)
            )));
        }
        let (shown, volume) = self.open(artifact, terms.lease, read_only).await?;
        let server = NfsServer::start_volume(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)), shown)
            .await
            .map_err(|e| FabricError::Transport(format!("start the NFS server: {e}")))?;
        let address = server.local_addr;
        let hint = if let Some(mount_point) = terms.mount_point.clone() {
            let hint = mount_point.display().to_string();
            // The server stops when it is dropped, so a failure leaves nothing behind.
            blocking(move || {
                host_mount::MountCommand::new(address, &mount_point)
                    .run()
                    .map_err(|e| FabricError::Transport(format!("mount over NFSv4: {e}")))
            })
            .await?;
            hint
        } else {
            format!("nfs4://{address}/")
        };
        sessions.insert(
            session,
            Presented {
                server,
                mount_point: terms.mount_point,
                volume,
            },
        );
        Ok(PresentedState {
            presenter_kind: self.presenter_kind(),
            mount_or_fd_hint: hint,
            passed_fds_count: 0,
            read_only,
        })
    }

    async fn quiesce_mount(&self, session_id: [u8; 16]) -> FabricResult<()> {
        self.quiesce(session_id).await.map(drop)
    }
}
