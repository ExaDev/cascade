//! Mounts a server of this host with the NFS client of the system.
//!
//! The version is always `NFSv4.0`, which alone has the locks and the close-to-open consistency that a shared volume needs. A mount that cannot have it fails: nothing here tries another version.

use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::Path;
use std::process::{Command, Output};

/// The program that mounts a server, and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountCommand {
    pub program: &'static str,
    pub arguments: Vec<OsString>,
}

impl MountCommand {
    #[must_use]
    pub fn new(server: SocketAddr, mount_point: &Path) -> Self {
        let port = server.port();
        let source = format!("{}:/", server.ip());
        #[cfg(target_os = "macos")]
        let (program, options) = ("/sbin/mount_nfs", format!("vers=4,resvport,port={port}"));
        #[cfg(target_os = "macos")]
        let kind: [OsString; 0] = [];
        #[cfg(target_os = "linux")]
        let (program, options) = ("mount", format!("vers=4.0,proto=tcp,port={port}"));
        #[cfg(target_os = "linux")]
        let kind: [OsString; 2] = ["-t".into(), "nfs4".into()];
        Self {
            program,
            arguments: kind
                .into_iter()
                .chain([
                    "-o".into(),
                    options.into(),
                    source.into(),
                    mount_point.into(),
                ])
                .collect(),
        }
    }

    /// Runs the command.
    ///
    /// # Errors
    ///
    /// Fails when the program cannot be started or does not mount the server.
    pub fn run(&self) -> std::io::Result<()> {
        succeeded(
            self.program,
            &Command::new(self.program).args(&self.arguments).output()?,
        )
    }
}

/// Unmounts `mount_point`, for which the client first sends what it has not written yet.
///
/// # Errors
///
/// Fails when the client could not write everything, or when a program still uses the mount.
pub fn unmount(mount_point: &Path) -> std::io::Result<()> {
    let program = if cfg!(target_os = "macos") {
        "/sbin/umount"
    } else {
        "umount"
    };
    succeeded(program, &Command::new(program).arg(mount_point).output()?)
}

fn succeeded(program: &str, output: &Output) -> std::io::Result<()> {
    if output.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr);
        Err(std::io::Error::other(format!(
            "{program}: {}",
            message.trim()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_is_told_to_use_version_4_and_nothing_else() {
        let command = MountCommand::new("127.0.0.1:2049".parse().unwrap(), Path::new("/mnt/v"));
        let arguments: Vec<&str> = command
            .arguments
            .iter()
            .map(|argument| argument.to_str().unwrap())
            .collect();
        let options = arguments[arguments.iter().position(|a| *a == "-o").unwrap() + 1];
        let versions: Vec<&str> = options
            .split(',')
            .filter(|option| option.contains("vers"))
            .collect();
        assert_eq!(versions.len(), 1, "{options}");
        assert!(versions[0].starts_with("vers=4"), "{options}");
        assert!(options.split(',').any(|option| option == "port=2049"));
        assert_eq!(arguments[arguments.len() - 2..], ["127.0.0.1:/", "/mnt/v"]);
    }
}
