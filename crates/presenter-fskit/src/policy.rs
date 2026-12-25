//! Which volumes a mount through `FSKit` can present without breaking what they promise.
//!
//! `FSKit` forwards no advisory lock on any version. Before macOS 27.0 a file system can neither flush nor invalidate what the kernel cached, so a mount stays correct only while nothing else changes the volume, and only until the lease on it moves. macOS 27.0 lets a file system agree with the kernel on how it caches each item, but on nothing smaller than an item.

use std::fmt;

/// A version of macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MacOsVersion {
    pub major: u32,
    pub minor: u32,
}

/// The first version that hands a file system a URL rather than a block device.
pub const GENERIC_URL_SINCE: MacOsVersion = MacOsVersion {
    major: 26,
    minor: 0,
};

/// The first version in which a file system has a say in the data cache of the kernel.
pub const CACHE_COHERENCY_SINCE: MacOsVersion = MacOsVersion {
    major: 27,
    minor: 0,
};

impl fmt::Display for MacOsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// Who changes a volume while it is mounted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writers {
    /// Nobody, for as long as the volume exists.
    None,
    /// Only the mount itself.
    ThisMount,
    /// The mount and others.
    Shared,
}

/// What the workload relies on beyond reading and writing files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VolumeNeeds {
    /// Advisory locks (`fcntl(2)` and `flock(2)`) that hold against holders outside the mount.
    pub advisory_locks: bool,
    /// Writers outside the mount that see one another's changes to an open or mapped file.
    pub coherent_while_open: bool,
}

/// A volume that a mount may present.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeKind {
    /// Never changes, so the mount is read-only.
    Snapshot,
    /// Changed by the mount alone.
    SingleWriter,
}

/// What keeps the kernel's cache of an admitted volume correct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coherency {
    /// Nothing but the end of the mount: it has to be unmounted before the lease on the volume moves.
    UnmountBeforeTransfer,
    /// The file system grants the kernel a cache mode for each item, and can take it back.
    WholeItem,
}

/// Why a volume may not be presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The version offers block devices only, or no `FSKit` at all.
    NoGenericUrls(MacOsVersion),
    AdvisoryLocks,
    SharedWriters,
    CoherentWhileOpen,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoGenericUrls(version) => write!(
                f,
                "macOS {version} cannot mount a URL through FSKit, which needs {GENERIC_URL_SINCE}"
            ),
            Self::AdvisoryLocks => {
                f.write_str("FSKit forwards no advisory lock; mount the volume over NFSv4 instead")
            }
            Self::SharedWriters => f.write_str(
                "FSKit cannot present a volume that others change; mount it over NFSv4 instead",
            ),
            Self::CoherentWhileOpen => f.write_str(
                "no mount of this host keeps an open or mapped file coherent with other writers; run the workload in a Linux microVM",
            ),
        }
    }
}

impl std::error::Error for Refusal {}

/// Decide whether a mount on `version` may present a volume that `writers` change to a workload with these `needs`.
///
/// # Errors
/// The reason that no such mount can be correct.
pub fn admit(
    version: MacOsVersion,
    writers: Writers,
    needs: VolumeNeeds,
) -> Result<(VolumeKind, Coherency), Refusal> {
    if needs.coherent_while_open {
        return Err(Refusal::CoherentWhileOpen);
    }
    if needs.advisory_locks {
        return Err(Refusal::AdvisoryLocks);
    }
    let kind = match writers {
        Writers::None => VolumeKind::Snapshot,
        Writers::ThisMount => VolumeKind::SingleWriter,
        Writers::Shared => return Err(Refusal::SharedWriters),
    };
    coherency_on(version).map(|coherency| (kind, coherency))
}

/// What keeps a cache correct on `version`.
///
/// # Errors
/// [`Refusal::NoGenericUrls`] when the version cannot mount a volume of this crate.
pub fn coherency_on(version: MacOsVersion) -> Result<Coherency, Refusal> {
    if version < GENERIC_URL_SINCE {
        Err(Refusal::NoGenericUrls(version))
    } else if version < CACHE_COHERENCY_SINCE {
        Ok(Coherency::UnmountBeforeTransfer)
    } else {
        Ok(Coherency::WholeItem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn version(major: u32, minor: u32) -> MacOsVersion {
        MacOsVersion { major, minor }
    }

    const SUPPORTED: [MacOsVersion; 4] = [
        version(26, 0),
        version(26, 7),
        version(27, 0),
        version(28, 1),
    ];

    #[test]
    fn a_version_without_generic_urls_presents_nothing() {
        for old in [version(14, 0), version(15, 4), version(25, 9)] {
            for writers in [Writers::None, Writers::ThisMount] {
                assert_eq!(
                    admit(old, writers, VolumeNeeds::default()),
                    Err(Refusal::NoGenericUrls(old))
                );
            }
        }
    }

    #[test]
    fn only_a_volume_that_nobody_else_changes_is_presented() {
        for version in SUPPORTED {
            let admitted =
                |writers| admit(version, writers, VolumeNeeds::default()).map(|(kind, _)| kind);
            assert_eq!(admitted(Writers::None), Ok(VolumeKind::Snapshot));
            assert_eq!(admitted(Writers::ThisMount), Ok(VolumeKind::SingleWriter));
            assert_eq!(admitted(Writers::Shared), Err(Refusal::SharedWriters));
        }
    }

    #[test]
    fn a_version_without_cache_coherency_must_unmount_before_a_transfer() {
        for writers in [Writers::None, Writers::ThisMount] {
            let coherency =
                |version| admit(version, writers, VolumeNeeds::default()).map(|(_, how)| how);
            for old in [version(26, 0), version(26, 7)] {
                assert_eq!(coherency(old), Ok(Coherency::UnmountBeforeTransfer));
            }
            for new in [version(27, 0), version(28, 1)] {
                assert_eq!(coherency(new), Ok(Coherency::WholeItem));
            }
        }
    }

    #[test]
    fn no_version_presents_a_volume_that_needs_locks_or_coherent_open_files() {
        for version in SUPPORTED {
            for writers in [Writers::None, Writers::ThisMount, Writers::Shared] {
                let refused = |advisory_locks, coherent_while_open| {
                    let needs = VolumeNeeds {
                        advisory_locks,
                        coherent_while_open,
                    };
                    admit(version, writers, needs).unwrap_err()
                };
                assert_eq!(refused(true, false), Refusal::AdvisoryLocks);
                assert_eq!(refused(false, true), Refusal::CoherentWhileOpen);
                assert_eq!(refused(true, true), Refusal::CoherentWhileOpen);
            }
        }
    }
}
