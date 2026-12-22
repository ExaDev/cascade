//! The mount a killed FUSE daemon leaves behind: still in the mount table, with nothing serving it, so that every request on it fails with "transport endpoint is not connected" and nothing can be mounted on the path until it is taken down.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context as _, Result};

/// The source Cascade's FUSE presenter names its mounts with (`FSName`).
const FS_NAME: &str = "cascade";

/// Take down a disconnected Cascade FUSE mount at `mount_point`. A mount that answers, one that is not Cascade's and a path with no mount are left as they are.
///
/// The mount table is read first, so no request is made of anything but a Cascade mount. The request that tells whether it is served is a directory read, which the kernel cannot answer from the attributes it caches for a moment after the daemon dies.
///
/// # Errors
///
/// Returns an error when the mount table cannot be read or `fusermount3` cannot take the mount down.
pub(super) fn evict_disconnected_fuse_mount(mount_point: &Path) -> Result<()> {
    let table = std::fs::read_to_string("/proc/self/mountinfo")
        .context("failed to read the mount table")?;
    let absolute = absolute_mount_point(mount_point);
    if !is_cascade_mount(&table, &absolute) {
        return Ok(());
    }
    match std::fs::read_dir(&absolute) {
        Err(error) if error.raw_os_error() == Some(nix::errno::Errno::ENOTCONN as i32) => {}
        _ => return Ok(()),
    }
    tracing::warn!(path = %absolute.display(), "unmounting a mount a stopped daemon left behind");
    // Lazy, since a process still holding a file open on a dead mount must not keep it there.
    let output = Command::new("fusermount3")
        .args(["-u", "-z", "--"])
        .arg(&absolute)
        .output()
        .context("failed to run fusermount3")?;
    anyhow::ensure!(
        output.status.success(),
        "could not unmount the disconnected mount at {}: {}",
        absolute.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}

/// `mount_point` as the mount table names it, resolving its parent only: resolving the mount point itself would ask the dead mount.
fn absolute_mount_point(mount_point: &Path) -> PathBuf {
    let parent = mount_point
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    match (parent.canonicalize(), mount_point.file_name()) {
        (Ok(parent), Some(name)) => parent.join(name),
        _ => mount_point.to_path_buf(),
    }
}

/// Whether `table` (the text of `/proc/self/mountinfo`) lists a Cascade FUSE mount at `mount_point`.
fn is_cascade_mount(table: &str, mount_point: &Path) -> bool {
    table.lines().any(|line| {
        let Some((mount, filesystem)) = line.split_once(" - ") else {
            return false;
        };
        let at = mount.split(' ').nth(4).map(unescape);
        let mut filesystem = filesystem.split(' ');
        let kind = filesystem.next().unwrap_or_default();
        let source = filesystem.next().unwrap_or_default();
        kind.starts_with("fuse")
            && source == FS_NAME
            && at.is_some_and(|at| Path::new(&at) == mount_point)
    })
}

/// A mount table field with its `\ooo` escapes (space, tab, newline, backslash) undone.
fn unescape(field: &str) -> String {
    let mut parts = field.split('\\');
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let code = part
            .get(..3)
            .and_then(|octal| u8::from_str_radix(octal, 8).ok());
        if let (Some(code), Some(rest)) = (code, part.get(3..)) {
            text.push(char::from(code));
            text.push_str(rest);
        } else {
            text.push('\\');
            text.push_str(part);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only a FUSE mount that Cascade named, at exactly this path, is one to take down.
    #[test]
    fn only_a_cascade_fuse_mount_at_the_path_matches() {
        let table = "\
36 25 0:31 / /home/u/My\\040Cloud ro,nosuid shared:1 - fuse cascade ro,user_id=1000
37 25 0:32 / /home/u/other ro - fuse.sshfs host:/ rw
38 25 0:33 / /home/u/disk rw - ext4 cascade rw
";
        assert!(is_cascade_mount(table, Path::new("/home/u/My Cloud")));
        for other in ["/home/u/My", "/home/u/other", "/home/u/disk", "/home/u"] {
            assert!(!is_cascade_mount(table, Path::new(other)), "{other}");
        }
    }
}
