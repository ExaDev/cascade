//! The control files of one FUSE connection.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use crate::wire;

/// Ends a FUSE connection.
///
/// It holds the control file open, which stays bound to this connection. A path would come to name another connection once the kernel gives the number to a later mount.
#[derive(Debug)]
pub struct Connection {
    pub number: u32,
    control: File,
}

impl Connection {
    /// The connection of the filesystem mounted on the canonical path `mount_point`.
    ///
    /// # Errors
    /// Fails when nothing is mounted there, or when another user mounted it.
    pub fn of(mount_point: &Path) -> io::Result<Self> {
        let number = number_of(mount_point)?
            .ok_or_else(|| io::Error::other("the mount is not in the mount table"))?;
        let control = format!("/sys/fs/fuse/connections/{number}/abort");
        let control = OpenOptions::new().write(true).open(control)?;
        Ok(Self { number, control })
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        let control = self.control.try_clone()?;
        Ok(Self {
            number: self.number,
            control,
        })
    }

    /// Fail every request of the connection, those that wait now and those that follow.
    pub fn abort(&self) {
        // The control file of a connection that has ended takes no write, and then there is nothing left to abort.
        if let Err(error) = (&self.control).write_all(b"1") {
            tracing::debug!(%error, "the FUSE connection had ended");
        }
    }
}

/// The number of the connection mounted on `mount_point`, or `None` when no FUSE filesystem is.
///
/// # Errors
/// Fails when the mount table cannot be read.
pub fn number_of(mount_point: &Path) -> io::Result<Option<u32>> {
    let mounts = std::fs::read_to_string("/proc/self/mountinfo")?;
    Ok(mount_point
        .to_str()
        .and_then(|path| wire::connection_of(&mounts, path)))
}
