//! Mounts a directory that a [`HostAdoptionBridge`] adopted from the owner of this host.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use fabric_schema::lease::Digest32;
use fabric_traits::{
    AdoptionPosture, FabricError, FabricResult, HostAdoptionBridge, PreemptReason,
};

use crate::host_tree::{HostTree, HostTreeOptions};
use crate::mount::{Audience, FuseMount, MountPlan};
use crate::tree_presenter::blocking;

/// A mount in lockstep with a directory of the host: a change that either side makes is what the other side reads next.
///
/// The bridge decides whether the directory may be mounted and tells of changes that did not come through the mount, and its owner may take the directory back at any time. Something must therefore call [`poll`](Self::poll) while the mount lives, which [`supervise`](Self::supervise) does.
pub struct AdoptedMount {
    bridge: Arc<dyn HostAdoptionBridge>,
    host_path: String,
    adopted_root: Digest32,
    tree: Arc<HostTree>,
    mount: Arc<FuseMount>,
}

impl std::fmt::Debug for AdoptedMount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdoptedMount")
            .field("host_path", &self.host_path)
            .field("mount", &self.mount)
            .finish_non_exhaustive()
    }
}

fn failed(error: std::io::Error) -> FabricError {
    FabricError::Transport(format!("an adopted mount: {error}"))
}

impl AdoptedMount {
    /// Adopt `host_path` with `posture`, and mount it on `mount_point`.
    ///
    /// # Errors
    /// Whatever the bridge refuses with, in which case nothing is mounted; [`FabricError::Unsupported`] when the kernel does not serve the mount through `io_uring`; and [`FabricError::Transport`] when the mount fails.
    pub async fn open(
        bridge: Arc<dyn HostAdoptionBridge>,
        host_path: &str,
        mount_point: &str,
        posture: AdoptionPosture,
    ) -> FabricResult<Self> {
        let adopted_root = bridge.adopt_path(host_path, posture).await?;
        bridge
            .mount_io_uring_lockstep(host_path, mount_point)
            .await?;
        let plan = MountPlan {
            mount_point: mount_point.into(),
            name: "cascade".to_owned(),
            read_only: false,
            audience: Audience::OwnUser,
            io_uring: true,
            passthrough: false,
        };
        let source = host_path.to_owned();
        let (tree, mount) = blocking(move || {
            let options = HostTreeOptions {
                // The owner changes the directory too.
                time_to_live: Duration::ZERO,
                symlinks: true,
            };
            let tree = Arc::new(HostTree::open(Path::new(&source), options).map_err(failed)?);
            let mount = FuseMount::new(&plan, tree.clone()).map_err(failed)?;
            if !mount.negotiated().io_uring {
                return Err(FabricError::Unsupported(
                    "the kernel offers no FUSE over io_uring, which lockstep needs".into(),
                ));
            }
            Ok((tree, Arc::new(mount)))
        })
        .await?;
        Ok(Self {
            bridge,
            host_path: host_path.to_owned(),
            adopted_root,
            tree,
            mount,
        })
    }

    /// The tree that the bridge found when it adopted the directory.
    #[must_use]
    pub const fn adopted_root(&self) -> Digest32 {
        self.adopted_root
    }

    #[must_use]
    pub fn mount(&self) -> &FuseMount {
        &self.mount
    }

    /// Ask the bridge once. Changes that the owner made are dropped from the caches of the kernel.
    ///
    /// Returns the reason for which the owner takes the directory back, if there is one. The mount must then end.
    ///
    /// # Errors
    /// Fails when the bridge does, or when the mount has gone.
    pub async fn poll(&self) -> FabricResult<Option<PreemptReason>> {
        if let Some(reason) = self.bridge.poll_owner_preempt_signals().await? {
            return Ok(Some(reason));
        }
        let changed = self
            .bridge
            .watch_external_mutations(&self.host_path)
            .await?;
        // A path that the kernel never asked for is in none of its caches.
        let nodes: Vec<u64> = changed
            .iter()
            .filter_map(|path| self.tree.node_at(Path::new(path)))
            .collect();
        let mount = Arc::clone(&self.mount);
        blocking(move || {
            nodes
                .into_iter()
                .try_for_each(|node| mount.invalidate(node))
                .map_err(failed)
        })
        .await?;
        Ok(None)
    }

    /// Ask the bridge `every` so often until the owner takes the directory back, and then unmount it.
    ///
    /// # Errors
    /// Fails when a [`poll`](Self::poll) or the unmount does. The directory is unmounted then too, since nobody would hear of the owner again.
    pub async fn supervise(self, every: Duration) -> FabricResult<PreemptReason> {
        let ended = loop {
            match self.poll().await {
                Ok(None) => tokio::time::sleep(every).await,
                Ok(Some(reason)) => break Ok(reason),
                Err(error) => break Err(error),
            }
        };
        let unmounted = self.unmount().await;
        let reason = ended?;
        unmounted.map(|()| reason)
    }

    /// Unmount the directory.
    ///
    /// # Errors
    /// As [`FuseMount::unmount`].
    pub async fn unmount(self) -> FabricResult<()> {
        let mount = self.mount;
        blocking(move || {
            // A poll whose caller stopped waiting may still hold the mount, which then unmounts when that poll ends.
            Arc::into_inner(mount).map_or(Ok(()), |mount| mount.unmount().map_err(failed))
        })
        .await
    }
}
