//! Mounts presented trees through the file system extension.
//!
//! The mounts belong to the system, not to this process, so they go on when it ends. What ends one is `umount(8)`, which has the kernel write back what it holds.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use cascade_presenter_fuse::tree_presenter::{TreeMounter, TreePresenter};
use fabric_traits::{CasLeaseStore, FabricError, FabricResult};

use crate::bundle::SHORT_NAME;
use crate::location::{TreeLocation, session_from_hex};
use crate::policy::{MacOsVersion, VolumeKind, VolumeNeeds, Writers, admit};

/// The programs that change the mount table.
#[derive(Debug, Clone)]
struct Tools {
    mount: PathBuf,
    unmount: PathBuf,
}

/// Mounts presentations for a workload with known needs.
#[derive(Debug, Clone)]
pub struct FsKitMounter {
    version: MacOsVersion,
    needs: VolumeNeeds,
    mount_points: PathBuf,
    tools: Tools,
}

impl FsKitMounter {
    /// Mount below the directory `mount_points` for workloads that need `needs`, on the `version` of macOS that this host runs.
    #[must_use]
    pub fn new(version: MacOsVersion, needs: VolumeNeeds, mount_points: PathBuf) -> Self {
        Self {
            version,
            needs,
            mount_points,
            tools: Tools {
                mount: "/sbin/mount".into(),
                unmount: "/sbin/umount".into(),
            },
        }
    }
}

/// Whether another file system covers `dir`.
fn is_mount_point(dir: &Path) -> io::Result<bool> {
    let parent = dir
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    match fs::symlink_metadata(dir) {
        Ok(found) => Ok(found.dev() != fs::symlink_metadata(parent)?.dev()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn run(command: &mut Command) -> io::Result<()> {
    let output = command.output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "{}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}

impl TreeMounter for FsKitMounter {
    type Mount = PathBuf;

    /// Mount a presentation whose files are the directory `<session>/content` of the container that this process shares with the extension.
    fn mount(&self, content: &Path, mount_point: &Path, read_only: bool) -> FabricResult<PathBuf> {
        let writers = if read_only {
            Writers::None
        } else {
            Writers::ThisMount
        };
        let (kind, _) = admit(self.version, writers, self.needs)
            .map_err(|refusal| FabricError::Denied(refusal.to_string()))?;
        let session = content
            .parent()
            .and_then(|staging| staging.file_name()?.to_str())
            .and_then(session_from_hex)
            .ok_or_else(|| {
                FabricError::InvalidState(format!("{} is not a presentation", content.display()))
            })?;
        let failed = |error| FabricError::Transport(format!("mount a tree: {error}"));
        let mut command = Command::new(&self.tools.mount);
        command.args(["-F", "-t", SHORT_NAME]);
        // The extension creates no device file and gives no program another identity, and neither may the mount.
        command.args(match kind {
            VolumeKind::Snapshot => ["-o", "rdonly,nosuid,nodev"],
            VolumeKind::SingleWriter => ["-o", "nosuid,nodev"],
        });
        command.arg(TreeLocation { kind, session }.to_string());
        run(command.arg(mount_point)).map_err(failed)?;
        if is_mount_point(mount_point).map_err(failed)? {
            Ok(mount_point.to_path_buf())
        } else {
            Err(failed(io::Error::other("nothing was mounted")))
        }
    }

    fn unmount(&self, mount_point: PathBuf) -> io::Result<()> {
        self.detach(&mount_point)
    }

    fn detach(&self, mount_point: &Path) -> io::Result<()> {
        if !is_mount_point(mount_point)? {
            return Ok(());
        }
        // Never by force, which would drop the writes that the kernel still holds.
        run(Command::new(&self.tools.unmount).arg(mount_point))?;
        if is_mount_point(mount_point)? {
            return Err(io::Error::other(format!(
                "{} is still mounted",
                mount_point.display()
            )));
        }
        Ok(())
    }

    fn mount_point(&self, _staging: &Path, session: &str) -> PathBuf {
        self.mount_points.join(session)
    }
}

/// Presents trees as `FSKit` mounts.
///
/// Quiescing a session unmounts it before its tree is stored, so no lease can move while the kernel still holds pages of the volume.
pub type FsKitPresenter = TreePresenter<FsKitMounter>;

/// Present trees of `store` from `presentations`, the directory [`PRESENTATIONS_DIR`](crate::location::PRESENTATIONS_DIR) of the container that this process shares with the extension.
///
/// # Errors
/// As [`TreePresenter::with_mounter`].
pub fn presenter(
    store: Arc<dyn CasLeaseStore>,
    mounter: FsKitMounter,
    presentations: &Path,
) -> FabricResult<FsKitPresenter> {
    TreePresenter::with_mounter(store, mounter, presentations)
}

#[cfg(test)]
#[path = "mounter_tests.rs"]
mod tests;
