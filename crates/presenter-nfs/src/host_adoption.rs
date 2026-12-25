//! Which volumes the host may use through its own NFS client.

/// What the programs that share a volume rely on, beyond what every volume has.
///
/// Every volume has close-to-open consistency (an open sees what the last close wrote) and advisory locks between all its clients.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SharedAccess {
    /// A program that keeps a file open sees the bytes that another host writes meanwhile.
    pub coherent_open_files: bool,
    /// Programs on several hosts write to `MAP_SHARED` mappings of one file and see each other's changes.
    pub coherent_shared_mappings: bool,
}

/// Why a volume must not be mounted on the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AdoptionRefusal {
    #[error(
        "the host's NFS client caches the bytes of an open file, so it does not show what another host writes to it: run the workload in a guest instead"
    )]
    OpenFiles,
    #[error(
        "the host's NFS client does not share the pages of a MAP_SHARED mapping with other hosts: run the workload in a guest instead"
    )]
    SharedMappings,
}

impl SharedAccess {
    /// Whether the host's NFS client can give the programs what they rely on.
    ///
    /// The answer is the same on every version of macOS, and does not depend on one: the client is the one of the system, `NFSv4.0` makes it look for changes only when a file is opened or locked, and nothing in the protocol takes a page back from it.
    ///
    /// # Errors
    ///
    /// Returns the reason why not.
    pub const fn check_host_adoption(self) -> Result<(), AdoptionRefusal> {
        if self.coherent_shared_mappings {
            Err(AdoptionRefusal::SharedMappings)
        } else if self.coherent_open_files {
            Err(AdoptionRefusal::OpenFiles)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_close_to_open_access_may_use_the_client_of_the_host() {
        let access = |coherent_open_files, coherent_shared_mappings| {
            SharedAccess {
                coherent_open_files,
                coherent_shared_mappings,
            }
            .check_host_adoption()
        };
        assert_eq!(access(false, false), Ok(()));
        assert_eq!(access(true, false), Err(AdoptionRefusal::OpenFiles));
        assert_eq!(access(false, true), Err(AdoptionRefusal::SharedMappings));
        assert_eq!(access(true, true), Err(AdoptionRefusal::SharedMappings));
    }
}
