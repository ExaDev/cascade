//! Presents a tree of the content store as a FUSE mount.

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use fabric_traits::{CasLeaseStore, FabricError, FabricResult};

use crate::host_tree::{HostTree, HostTreeOptions};
use crate::mount::{Audience, FuseMount, MountPlan, detach};
use crate::tree_presenter::{TreeMounter, TreePresenter};

/// How long the kernel may reuse what it learned of a presentation, which nothing but the mount changes.
const TIME_TO_LIVE: Duration = Duration::from_hours(1);

/// Mounts presentations through `io_uring` where the kernel offers it. The kernel reads the files of a read-only one by itself where this process may ask for that.
#[derive(Debug, Clone, Copy)]
pub struct FuseMounter;

impl TreeMounter for FuseMounter {
    type Mount = FuseMount;

    fn mount(
        &self,
        content: &Path,
        mount_point: &Path,
        read_only: bool,
    ) -> FabricResult<FuseMount> {
        let options = HostTreeOptions {
            time_to_live: TIME_TO_LIVE,
            symlinks: false,
        };
        let plan = MountPlan {
            mount_point: mount_point.to_path_buf(),
            name: "cascade".to_owned(),
            read_only,
            audience: Audience::OwnUser,
            io_uring: true,
            passthrough: read_only,
        };
        HostTree::open(content, options)
            .and_then(|tree| FuseMount::new(&plan, Arc::new(tree)))
            .map_err(|error| FabricError::Transport(format!("mount a tree: {error}")))
    }

    fn unmount(&self, mount: FuseMount) -> io::Result<()> {
        mount.unmount()
    }

    fn detach(&self, mount_point: &Path) -> io::Result<()> {
        detach(mount_point)
    }
}

/// Presents trees as FUSE mounts.
pub type PosixFusePresenter = TreePresenter<FuseMounter>;

impl PosixFusePresenter {
    /// Present trees of `store` below the directory `base`, which is made if it is missing.
    ///
    /// # Errors
    /// As [`TreePresenter::with_mounter`].
    pub fn new(store: Arc<dyn CasLeaseStore>, base: &Path) -> FabricResult<Self> {
        Self::with_mounter(store, FuseMounter, base)
    }
}
