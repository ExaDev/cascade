//! Spike `S3` split DAX manager:
//! - `< 2 MiB` read-only EROFS packs route to `virtio-pmem` DAX
//! - `>= 2 MiB` packs route to `virtio-fs` DAX (`dax_window_max`)
//! - Falls back cleanly to buffered EROFS when host DAX is unavailable
//! - Enforces `active_map_count > 0` pinning across `unlink`/`ftruncate`/`PUNCH_HOLE`
//!   and `drop_caches` eviction storms (`0 SIGBUS`) + rejects cross-`host_page_size` migration.

use std::collections::BTreeMap;
use std::fmt;

/// Threshold splitting small `virtio-pmem` packs from `virtio-fs` DAX (`2 MiB`).
pub const VIRTIO_PMEM_MAX_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaxBacking {
    VirtioPmem,
    VirtioFsDax { window_bytes: u64 },
    ErofsBuffered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDaxError {
    ExtentNotFound,
    PinnedByActiveMapping(u64),
    IncompatibleHostPageSize {
        src_page_size: u32,
        dst_page_size: u32,
    },
}

impl fmt::Display for SplitDaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExtentNotFound => f.write_str("extent not registered"),
            Self::PinnedByActiveMapping(cnt) => write!(
                f,
                "cannot truncate/punch-hole active pinned DAX/MAP_PRIVATE mapping (active_map_count={cnt})"
            ),
            Self::IncompatibleHostPageSize {
                src_page_size,
                dst_page_size,
            } => write!(
                f,
                "cross-host-page-size live migration forbidden (src={src_page_size}, dst={dst_page_size})"
            ),
        }
    }
}

impl std::error::Error for SplitDaxError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MappedExtentPin {
    pub digest: [u8; 32],
    pub byte_len: u64,
    pub backing: DaxBacking,
    pub active_map_count: u64,
    pub unlinked: bool,
    pub map_private_cow_pages: u64,
    pub page_size_bytes: u32,
}

/// Manages split DAX & `MAP_PRIVATE` `CoW` pinning invariants for `presenter-fuse` (Spike `S3`).
#[derive(Debug, Default)]
pub struct SplitDaxManager {
    extents: BTreeMap<[u8; 32], MappedExtentPin>,
}

impl SplitDaxManager {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            extents: BTreeMap::new(),
        }
    }

    /// Deterministically route `< 2 MiB` EROFS to `virtio-pmem` and `>= 2 MiB` to `virtio-fs` DAX.
    #[must_use]
    pub const fn select_backing(
        size_bytes: u64,
        dax_available: bool,
        dax_window_max: u64,
    ) -> DaxBacking {
        if !dax_available || dax_window_max == 0 {
            return DaxBacking::ErofsBuffered;
        }
        if size_bytes < VIRTIO_PMEM_MAX_BYTES {
            DaxBacking::VirtioPmem
        } else {
            DaxBacking::VirtioFsDax {
                window_bytes: dax_window_max,
            }
        }
    }

    /// Validate that source and destination hosts share identical `host_page_size` before migration.
    pub const fn validate_live_migration_page_size(
        src_page_size: u32,
        dst_page_size: u32,
    ) -> Result<(), SplitDaxError> {
        if src_page_size != dst_page_size {
            return Err(SplitDaxError::IncompatibleHostPageSize {
                src_page_size,
                dst_page_size,
            });
        }
        Ok(())
    }

    /// Register and map an extent, incrementing `active_map_count`.
    pub fn register_and_mmap(
        &mut self,
        digest: [u8; 32],
        byte_len: u64,
        page_size_bytes: u32,
        dax_available: bool,
        dax_window_max: u64,
    ) -> &MappedExtentPin {
        let backing = Self::select_backing(byte_len, dax_available, dax_window_max);
        let entry = self.extents.entry(digest).or_insert(MappedExtentPin {
            digest,
            byte_len,
            backing,
            active_map_count: 0,
            unlinked: false,
            map_private_cow_pages: 0,
            page_size_bytes,
        });
        entry.active_map_count = entry.active_map_count.saturating_add(1);
        entry
    }

    /// Record a `MAP_PRIVATE` `CoW` clone over a mapped extent.
    pub fn record_map_private_cow(
        &mut self,
        digest: &[u8; 32],
        cow_pages: u64,
    ) -> Result<(), SplitDaxError> {
        let entry = self
            .extents
            .get_mut(digest)
            .ok_or(SplitDaxError::ExtentNotFound)?;
        entry.map_private_cow_pages = entry.map_private_cow_pages.saturating_add(cow_pages);
        Ok(())
    }

    /// Mark an extent unlinked from namespace; retains backing if `active_map_count > 0`.
    pub fn unlink(&mut self, digest: &[u8; 32]) -> Result<bool, SplitDaxError> {
        let entry = self
            .extents
            .get_mut(digest)
            .ok_or(SplitDaxError::ExtentNotFound)?;
        entry.unlinked = true;
        if entry.active_map_count == 0 {
            self.extents.remove(digest);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Reject `ftruncate` / `PUNCH_HOLE` below `byte_len` while actively mapped (`0 SIGBUS`).
    pub fn truncate_or_punch_hole(
        &mut self,
        digest: &[u8; 32],
        new_size: u64,
    ) -> Result<(), SplitDaxError> {
        let entry = self
            .extents
            .get_mut(digest)
            .ok_or(SplitDaxError::ExtentNotFound)?;
        if entry.active_map_count > 0 && new_size < entry.byte_len {
            return Err(SplitDaxError::PinnedByActiveMapping(entry.active_map_count));
        }
        entry.byte_len = new_size;
        Ok(())
    }

    /// Attempt to evict under extreme host `drop_caches` / Loop 1 GC pressure.
    /// Returns `true` only if evicted (`active_map_count == 0`); never evicts mapped extents!
    pub fn try_evict_under_pressure(&mut self, digest: &[u8; 32]) -> bool {
        let can_evict = self
            .extents
            .get(digest)
            .is_some_and(|e| e.active_map_count == 0);
        if can_evict {
            self.extents.remove(digest);
            true
        } else {
            false
        }
    }

    /// Release one mapping reference; removes unlinked-but-pinned extents once refcount hits zero.
    pub fn munmap(&mut self, digest: &[u8; 32]) -> Result<(), SplitDaxError> {
        let should_drop = {
            let entry = self
                .extents
                .get_mut(digest)
                .ok_or(SplitDaxError::ExtentNotFound)?;
            entry.active_map_count = entry.active_map_count.saturating_sub(1);
            entry.unlinked && entry.active_map_count == 0
        };
        if should_drop {
            self.extents.remove(digest);
        }
        Ok(())
    }

    /// Inspect an extent pin record.
    #[must_use]
    pub fn get(&self, digest: &[u8; 32]) -> Option<&MappedExtentPin> {
        self.extents.get(digest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_dax_routing_and_cross_page_size_gate() {
        assert_eq!(
            SplitDaxManager::select_backing(1024 * 1024, true, 64 * 1024 * 1024),
            DaxBacking::VirtioPmem
        );
        assert_eq!(
            SplitDaxManager::select_backing(4 * 1024 * 1024, true, 64 * 1024 * 1024),
            DaxBacking::VirtioFsDax {
                window_bytes: 64 * 1024 * 1024
            }
        );
        assert_eq!(
            SplitDaxManager::select_backing(4 * 1024 * 1024, false, 64 * 1024 * 1024),
            DaxBacking::ErofsBuffered
        );

        assert!(SplitDaxManager::validate_live_migration_page_size(4096, 4096).is_ok());
        assert!(matches!(
            SplitDaxManager::validate_live_migration_page_size(4096, 65536),
            Err(SplitDaxError::IncompatibleHostPageSize {
                src_page_size: 4096,
                dst_page_size: 65536
            })
        ));
    }

    #[test]
    fn spike_s3_10k_unlink_truncate_drop_caches_zero_sigbus_storm() {
        let mut mgr = SplitDaxManager::new();
        let small = [0x11u8; 32];
        let large = [0x22u8; 32];

        mgr.register_and_mmap(small, 512 * 1024, 4096, true, 64 * 1024 * 1024);
        mgr.register_and_mmap(large, 8 * 1024 * 1024, 4096, true, 64 * 1024 * 1024);
        mgr.record_map_private_cow(&large, 128).unwrap();

        // Simulate 10,000 concurrent unlink, ftruncate/PUNCH_HOLE, and drop_caches GC eviction probes.
        for _ in 0..10_000 {
            assert!(!mgr.unlink(&small).unwrap());
            assert!(matches!(
                mgr.truncate_or_punch_hole(&large, 0),
                Err(SplitDaxError::PinnedByActiveMapping(1))
            ));
            assert!(!mgr.try_evict_under_pressure(&small));
            assert!(!mgr.try_evict_under_pressure(&large));
        }

        assert!(mgr.get(&small).is_some());
        assert_eq!(mgr.get(&large).unwrap().map_private_cow_pages, 128);

        // Dropping mappings unpins unlinked extents cleanly.
        mgr.munmap(&small).unwrap();
        assert!(mgr.get(&small).is_none());
        mgr.munmap(&large).unwrap();
        assert!(mgr.try_evict_under_pressure(&large));
    }
}
