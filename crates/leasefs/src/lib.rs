#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! Fenced local `CasLeaseStore` engine (`cascade-leasefs`):
//! - Content-addressed `4 KB` BLAKE3 chunk store (`chunks/`)
//! - `fsync()`-anchored `persisted_gen` + `1+m` durable WAL (`wal/`)
//! - `CLOCK_BOOTTIME` lease validation (`LeaseTimingPolicy`)
//! - `P1` volume positional fenced commit guard & Merkle overlay reconciliation

pub mod distributed;
pub mod durability;
pub mod mesh_replication;
mod swap;
mod trees;

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use async_trait::async_trait;
use fabric_schema::clock::{BootTime, LeaseTimingPolicy};
use fabric_schema::lease::{Digest32, FencingToken, LeaseRecord};
use fabric_schema::runtime::ArtifactRoot;
use fabric_schema::tree::{CAS_CHUNK_BYTES, TreeDiff};
use fabric_traits::{
    CasLeaseStore, ExtentCommitResult, FabricError, FabricResult, ReconcileReport,
};
use minicbor::{Decode, Encode};
use serde::{Deserialize, Serialize};
use swap::SwapPages;

/// Content-addressed chunk granularity (`4 KiB`).
pub const CAS_CHUNK_SIZE: usize = CAS_CHUNK_BYTES;

/// Extension of the files that hold a chunk.
const CHUNK_EXTENSION: &str = "blk";

/// Makes the name of every temporary file of this process unique.
static TEMPORARY_FILES: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Encode, Decode)]
#[cbor(map)]
struct ExtentRef {
    #[n(1)]
    offset: u64,
    #[n(2)]
    chunk_digest: Digest32,
    #[n(3)]
    len: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Encode, Decode)]
#[cbor(map)]
struct VolumeManifest {
    #[n(1)]
    total_len: u64,
    #[n(2)]
    extents: Vec<ExtentRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Encode, Decode)]
#[cbor(map)]
struct PersistedFenceState {
    #[n(1)]
    persisted_gen: u64,
    #[n(2)]
    last_fences: BTreeMap<[u8; 16], FencingToken>,
    #[n(3)]
    pinned: BTreeMap<[u8; 32], BootTime>,
    #[n(4)]
    latest_root: Digest32,
    /// Absent from a file that was written before the store had one.
    #[cbor(n(5), default)]
    fsync_epoch: u64,
}

impl PersistedFenceState {
    fn next_fsync_epoch(&mut self) -> FabricResult<u64> {
        self.fsync_epoch = self
            .fsync_epoch
            .checked_add(1)
            .ok_or_else(|| FabricError::InvalidState("fsync epoch overflow".into()))?;
        Ok(self.fsync_epoch)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct WalShardIndexRecord {
    #[cbor(n(1), with = "minicbor::bytes")]
    stripe_id: [u8; 16],
    #[n(2)]
    shard_idx: u32,
    #[n(3)]
    digest: Digest32,
}

/// Durable single-host `CasLeaseStore` backed by `4 KB` BLAKE3 chunks and durable WAL.
#[derive(Debug)]
pub struct LocalCasLeaseStore {
    root_dir: PathBuf,
    policy: LeaseTimingPolicy,
    state: Mutex<PersistedFenceState>,
    swap: Mutex<SwapPages>,
}

impl LocalCasLeaseStore {
    /// Open or initialize a `LocalCasLeaseStore` under `root_dir`, bumping `persisted_gen` across restart boundaries.
    pub fn open(root_dir: impl AsRef<Path>, policy: LeaseTimingPolicy) -> FabricResult<Self> {
        let root_dir = root_dir.as_ref().to_path_buf();
        for sub in ["chunks", "manifests", "trees", "wal"] {
            fs::create_dir_all(root_dir.join(sub))
                .map_err(|e| FabricError::Transport(format!("mkdir {sub}: {e}")))?;
        }

        let fence_path = root_dir.join("wal/fence.cbor");
        let state = if fence_path.exists() {
            let bytes = fs::read(&fence_path)
                .map_err(|e| FabricError::Transport(format!("read fence wal: {e}")))?;
            let mut decoded: PersistedFenceState = minicbor::decode(&bytes)
                .map_err(|e| FabricError::Transport(format!("decode fence wal: {e}")))?;
            decoded.persisted_gen = decoded.persisted_gen.saturating_add(1);
            decoded
        } else {
            PersistedFenceState {
                persisted_gen: 1,
                last_fences: BTreeMap::new(),
                pinned: BTreeMap::new(),
                latest_root: Digest32([0u8; 32]),
                fsync_epoch: 0,
            }
        };

        let store = Self {
            root_dir,
            policy,
            state: Mutex::new(state),
            swap: Mutex::default(),
        };
        store.update_state(|_| Ok(()))?;
        Ok(store)
    }

    /// Return the active host durability backend (`APFS` `F_FULLFSYNC` on macOS, `fsync()` on POSIX).
    #[must_use]
    pub const fn durability_backend(&self) -> durability::DurabilityBackend {
        durability::host_durability_backend()
    }

    /// Return the current monotonic host persistence generation anchored across durable flush.
    pub fn persisted_gen(&self) -> FabricResult<u64> {
        let guard = self
            .state
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        Ok(guard.persisted_gen)
    }

    /// Apply `change` to the state and make the result durable before anyone sees it. On an error the state stays as it was, in memory and on disk.
    fn update_state<T>(
        &self,
        change: impl FnOnce(&mut PersistedFenceState) -> FabricResult<T>,
    ) -> FabricResult<T> {
        // Held across the write, so that the file always holds the newest state.
        let mut guard = self
            .state
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        let mut next = guard.clone();
        let out = change(&mut next)?;
        let bytes = minicbor::to_vec(&next)
            .map_err(|e| FabricError::Transport(format!("encode fence wal: {e}")))?;
        write_file_durable(&self.root_dir.join("wal"), "fence.cbor", &bytes)?;
        *guard = next;
        Ok(out)
    }

    fn swap(&self) -> FabricResult<MutexGuard<'_, SwapPages>> {
        self.swap
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))
    }

    fn write_chunk(&self, data: &[u8]) -> FabricResult<Digest32> {
        let digest = Digest32(*blake3::hash(data).as_bytes());
        if !self.chunk_path(digest).exists() {
            let name = format!("{}.{CHUNK_EXTENSION}", encode_hex(&digest.0));
            write_file_durable(&self.root_dir.join("chunks"), &name, data)?;
        }
        Ok(digest)
    }

    /// Store a chunk after verifying its `BLAKE3` digest matches `expected`.
    pub fn put_chunk_verified(&self, expected: Digest32, data: &[u8]) -> FabricResult<Digest32> {
        let actual = Digest32(*blake3::hash(data).as_bytes());
        if actual != expected {
            return Err(FabricError::Denied(
                "incoming chunk digest mismatch against BLAKE3".into(),
            ));
        }
        self.write_chunk(data)
    }

    /// Store raw chunk bytes and return their content-addressed `BLAKE3` digest.
    pub fn put_chunk_raw(&self, data: &[u8]) -> FabricResult<Digest32> {
        self.write_chunk(data)
    }

    /// Read a chunk and verify its on-disk `BLAKE3` digest before returning.
    pub fn get_chunk_verified(&self, digest: Digest32) -> FabricResult<Vec<u8>> {
        let bytes = self.read_chunk(digest)?;
        let actual = Digest32(*blake3::hash(&bytes).as_bytes());
        if actual != digest {
            return Err(FabricError::Denied(
                "stored chunk failed BLAKE3 integrity verification".into(),
            ));
        }
        Ok(bytes)
    }

    /// Durably persist one erasure-coded `WAL` stripe shard plus its atomic `CBOR` index entry.
    pub fn store_wal_shard(
        &self,
        stripe_id: [u8; 16],
        shard_idx: usize,
        expected: Digest32,
        data: &[u8],
    ) -> FabricResult<Digest32> {
        let idx_u32 = u32::try_from(shard_idx)
            .map_err(|_| FabricError::InvalidState("wal shard_idx overflows u32".into()))?;
        let stored = self.put_chunk_verified(expected, data)?;
        let rec = WalShardIndexRecord {
            stripe_id,
            shard_idx: idx_u32,
            digest: stored,
        };
        let encoded = minicbor::to_vec(rec)
            .map_err(|e| FabricError::InvalidState(format!("encode wal shard index: {e}")))?;

        let name = format!("stripe_{}_{idx_u32}.cbor", encode_hex(&stripe_id));
        write_file_durable(&self.root_dir.join("wal"), &name, &encoded)?;
        Ok(stored)
    }

    /// Load and verify one persisted `WAL` stripe shard by stripe identifier and expected digest.
    pub fn load_wal_shard(
        &self,
        stripe_id: [u8; 16],
        shard_idx: usize,
        expected: Digest32,
    ) -> FabricResult<Vec<u8>> {
        let idx_u32 = u32::try_from(shard_idx)
            .map_err(|_| FabricError::InvalidState("wal shard_idx overflows u32".into()))?;
        let path = self
            .root_dir
            .join("wal")
            .join(format!("stripe_{}_{idx_u32}.cbor", encode_hex(&stripe_id)));
        let raw = fs::read(&path)
            .map_err(|e| FabricError::NotFound(format!("wal shard index missing: {e}")))?;
        let rec: WalShardIndexRecord = minicbor::decode(&raw)
            .map_err(|e| FabricError::InvalidState(format!("decode wal shard index: {e}")))?;
        if rec.stripe_id != stripe_id || rec.shard_idx != idx_u32 || rec.digest != expected {
            return Err(FabricError::Denied(
                "wal shard index record mismatch".into(),
            ));
        }
        self.get_chunk_verified(expected)
    }

    fn read_chunk(&self, digest: Digest32) -> FabricResult<Vec<u8>> {
        fs::read(self.chunk_path(digest))
            .map_err(|e| FabricError::NotFound(format!("chunk missing: {e}")))
    }

    fn chunk_path(&self, digest: Digest32) -> PathBuf {
        self.root_dir
            .join("chunks")
            .join(format!("{}.{CHUNK_EXTENSION}", encode_hex(&digest.0)))
    }

    fn manifest_path(&self, root: Digest32) -> PathBuf {
        self.root_dir
            .join("manifests")
            .join(format!("{}.cbor", encode_hex(&root.0)))
    }

    fn store_manifest(&self, manifest: &VolumeManifest) -> FabricResult<Digest32> {
        let bytes = minicbor::to_vec(manifest)
            .map_err(|e| FabricError::Transport(format!("encode manifest: {e}")))?;
        let digest = Digest32(*blake3::hash(&bytes).as_bytes());
        if !self.manifest_path(digest).exists() {
            let name = format!("{}.cbor", encode_hex(&digest.0));
            write_file_durable(&self.root_dir.join("manifests"), &name, &bytes)?;
        }
        Ok(digest)
    }

    fn load_manifest(&self, root: Digest32) -> FabricResult<VolumeManifest> {
        let path = self.manifest_path(root);
        if !path.exists() {
            return Ok(VolumeManifest {
                total_len: 0,
                extents: Vec::new(),
            });
        }
        let bytes =
            fs::read(&path).map_err(|e| FabricError::NotFound(format!("read manifest: {e}")))?;
        minicbor::decode(&bytes)
            .map_err(|e| FabricError::Transport(format!("decode manifest: {e}")))
    }

    /// Count distinct `4 KB` chunks stored on disk for deduplication metrics.
    pub fn stored_chunk_count(&self) -> FabricResult<usize> {
        let mut count = 0usize;
        let entries = fs::read_dir(self.root_dir.join("chunks"))
            .map_err(|e| FabricError::Transport(format!("read chunks dir: {e}")))?;
        for entry in entries {
            let entry = entry.map_err(|e| FabricError::Transport(e.to_string()))?;
            // A write in progress has a temporary file of another extension here.
            if entry
                .path()
                .extension()
                .is_some_and(|e| e == CHUNK_EXTENSION)
            {
                count = count.saturating_add(1);
            }
        }
        Ok(count)
    }
}

/// Durably create or replace the file `name` in `dir`. A reader, or a restart after a crash, finds the old content or all of the new.
fn write_file_durable(dir: &Path, name: &str, bytes: &[u8]) -> FabricResult<()> {
    let sequence = TEMPORARY_FILES.fetch_add(1, Ordering::Relaxed);
    let temporary = dir.join(format!("{name}.{}.{sequence}.tmp", std::process::id()));
    let written = File::create(&temporary)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            durability::sync_file_durable(&file)
        })
        .and_then(|()| fs::rename(&temporary, dir.join(name)))
        .and_then(|()| durability::sync_dir_durable(dir));
    written.map_err(|e| {
        // Gone already when only the last step failed.
        let _ = fs::remove_file(&temporary);
        FabricError::Transport(format!("write {name}: {e}"))
    })
}

/// Fenced positional block guard for `P1` volume scopes (replaces `volume_class_disabled()` under lease fences).
#[derive(Debug)]
pub struct VolumeFencedGuard {
    backing_file: File,
    min_fence: FencingToken,
}

impl VolumeFencedGuard {
    /// Open or create a positional volume file guarded by `min_fence`.
    pub fn open(path: impl AsRef<Path>, min_fence: FencingToken) -> FabricResult<Self> {
        let backing_file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| FabricError::Transport(format!("open volume: {e}")))?;
        Ok(Self {
            backing_file,
            min_fence,
        })
    }

    /// Perform fenced positional write and durable `fsync()`, rejecting stale fences.
    pub fn write_block_fenced(
        &mut self,
        incoming_fence: FencingToken,
        offset: u64,
        data: &[u8],
    ) -> FabricResult<()> {
        if incoming_fence < self.min_fence {
            return Err(FabricError::StaleFence {
                have: self.min_fence,
                incoming: incoming_fence,
            });
        }
        self.backing_file
            .seek(SeekFrom::Start(offset))
            .and_then(|_| self.backing_file.write_all(data))
            .and_then(|()| durability::sync_file_durable(&self.backing_file))
            .map_err(|e| FabricError::Transport(format!("positional write failed: {e}")))?;
        self.min_fence = incoming_fence;
        Ok(())
    }

    /// Read positional range cleanly.
    pub fn read_block(&mut self, offset: u64, len: usize) -> FabricResult<Vec<u8>> {
        let mut buf = vec![0u8; len];
        self.backing_file
            .seek(SeekFrom::Start(offset))
            .and_then(|_| self.backing_file.read_exact(&mut buf))
            .map_err(|e| FabricError::Transport(format!("positional read failed: {e}")))?;
        Ok(buf)
    }
}

#[async_trait]
impl CasLeaseStore for LocalCasLeaseStore {
    async fn fetch_range(
        &self,
        cas_root: Digest32,
        offset: u64,
        len: u64,
    ) -> FabricResult<Vec<u8>> {
        let out_len =
            usize::try_from(len).map_err(|_| FabricError::InvalidState("len overflow".into()))?;
        let mut out = vec![0u8; out_len];
        let manifest = self.load_manifest(cas_root)?;
        let req_end = offset.saturating_add(len);

        for ext in &manifest.extents {
            let ext_end = ext.offset.saturating_add(u64::from(ext.len));
            if ext.offset >= req_end || ext_end <= offset {
                continue;
            }
            let chunk = self.read_chunk(ext.chunk_digest)?;
            let overlap_start = offset.max(ext.offset);
            let overlap_end = req_end.min(ext_end);
            let src_off = usize::try_from(overlap_start.saturating_sub(ext.offset))
                .map_err(|_| FabricError::InvalidState("offset overflow".into()))?;
            let dst_off = usize::try_from(overlap_start.saturating_sub(offset))
                .map_err(|_| FabricError::InvalidState("offset overflow".into()))?;
            let copy_len = usize::try_from(overlap_end.saturating_sub(overlap_start))
                .map_err(|_| FabricError::InvalidState("copy len overflow".into()))?;

            if let (Some(src_slice), Some(dst_slice)) = (
                chunk.get(src_off..src_off.saturating_add(copy_len)),
                out.get_mut(dst_off..dst_off.saturating_add(copy_len)),
            ) {
                dst_slice.copy_from_slice(src_slice);
            }
        }
        Ok(out)
    }

    async fn commit_extents_fenced(
        &self,
        lease: &LeaseRecord,
        writes: &[(u64, Vec<u8>)],
    ) -> FabricResult<ExtentCommitResult> {
        lease.validate(&self.policy)?;
        let now = BootTime::now();
        if !lease.is_active_at(now) {
            return Err(FabricError::Denied(
                "lease expired per CLOCK_BOOTTIME".into(),
            ));
        }

        self.update_state(|state| {
            if let Some(&prev) = state.last_fences.get(&lease.lease_id)
                && lease.fencing_token < prev
            {
                return Err(FabricError::StaleFence {
                    have: prev,
                    incoming: lease.fencing_token,
                });
            }
            let applied_fence = lease.fencing_token.next_seq()?;
            state.last_fences.insert(lease.lease_id, applied_fence);

            let mut manifest = self.load_manifest(state.latest_root)?;
            for (write_off, payload) in writes {
                let mut chunk_off = *write_off;
                for slice in payload.chunks(CAS_CHUNK_SIZE) {
                    let digest = self.write_chunk(slice)?;
                    let len_u32 = u32::try_from(slice.len()).unwrap_or(u32::MAX);
                    manifest.extents.push(ExtentRef {
                        offset: chunk_off,
                        chunk_digest: digest,
                        len: len_u32,
                    });
                    chunk_off = chunk_off.saturating_add(u64::from(len_u32));
                    manifest.total_len = manifest.total_len.max(chunk_off);
                }
            }
            state.latest_root = self.store_manifest(&manifest)?;
            state.next_fsync_epoch()?;

            Ok(ExtentCommitResult {
                applied_fence,
                new_cas_root: state.latest_root,
                active_rolled_c1_signed: true,
            })
        })
    }

    async fn advance_fence(
        &self,
        lease_id: [u8; 16],
        next: FencingToken,
    ) -> FabricResult<FencingToken> {
        self.update_state(|state| {
            if let Some(&prev) = state.last_fences.get(&lease_id)
                && next <= prev
            {
                return Err(FabricError::StaleFence {
                    have: prev,
                    incoming: next,
                });
            }
            state.last_fences.insert(lease_id, next);
            Ok(next)
        })
    }

    async fn snapshot_cow(&self, source_root: Digest32) -> FabricResult<Digest32> {
        let manifest = self.load_manifest(source_root)?;
        self.store_manifest(&manifest)
    }

    async fn reconcile_merkle(
        &self,
        base_root: Digest32,
        overlay_root: Digest32,
        include_globs: &[String],
        exclude_globs: &[String],
    ) -> FabricResult<ReconcileReport> {
        if self.has_tree(base_root)? || self.has_tree(overlay_root)? {
            return self.reconcile_trees(base_root, overlay_root, include_globs, exclude_globs);
        }
        let mut base = self.load_manifest(base_root)?;
        let overlay = self.load_manifest(overlay_root)?;
        let mut merged_files = 0u64;
        for ext in overlay.extents {
            let tag = encode_hex(&ext.chunk_digest.0);
            if matches_filter(&tag, include_globs, exclude_globs) {
                base.extents.push(ext);
                merged_files = merged_files.saturating_add(1);
            }
        }
        base.total_len = base.total_len.max(overlay.total_len);
        let new_cas_root = self.store_manifest(&base)?;
        Ok(ReconcileReport {
            merged_files,
            conflicts_resolved: 0,
            new_cas_root,
        })
    }

    async fn pin_cas_pack(&self, root: &ArtifactRoot, ttl_ms: u64) -> FabricResult<Digest32> {
        let deadline = BootTime::now().checked_add_ms(ttl_ms)?;
        let digest = Digest32(root.root_hash);
        self.update_state(|state| {
            state.pinned.insert(digest.0, deadline);
            Ok(digest)
        })
    }

    async fn put_chunk(&self, data: &[u8]) -> FabricResult<Digest32> {
        if data.len() > CAS_CHUNK_BYTES {
            return Err(FabricError::InvalidState(format!(
                "a chunk of {} bytes exceeds {CAS_CHUNK_BYTES}",
                data.len()
            )));
        }
        self.write_chunk(data)
    }

    async fn get_chunk(&self, digest: Digest32) -> FabricResult<Vec<u8>> {
        self.get_chunk_verified(digest)
    }

    async fn has_chunk(&self, digest: Digest32) -> FabricResult<bool> {
        self.chunk_path(digest)
            .try_exists()
            .map_err(|e| FabricError::Transport(format!("look for chunk: {e}")))
    }

    async fn ingest_tree(&self, source: &Path) -> FabricResult<Digest32> {
        self.ingest_directory(source)
    }

    async fn materialise_tree(&self, root: Digest32, target: &Path) -> FabricResult<()> {
        self.materialise(root, target)
    }

    async fn diff_trees(&self, base: Digest32, next: Digest32) -> FabricResult<TreeDiff> {
        Ok(self.load_tree(base)?.diff(&self.load_tree(next)?))
    }

    async fn latest_fsync_epoch(&self) -> FabricResult<u64> {
        let state = self
            .state
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        Ok(state.fsync_epoch)
    }

    async fn advance_fsync_epoch(&self) -> FabricResult<u64> {
        self.update_state(PersistedFenceState::next_fsync_epoch)
    }

    async fn write_swap_extent(
        &self,
        swap_id: [u8; 16],
        offset: u64,
        data: &[u8],
    ) -> FabricResult<()> {
        self.swap()?.write(swap_id, offset, data)
    }

    async fn read_swap_extent(
        &self,
        swap_id: [u8; 16],
        offset: u64,
        len: u64,
    ) -> FabricResult<Vec<u8>> {
        self.swap()?.read(swap_id, offset, len)
    }

    async fn discard_swap_extent(
        &self,
        swap_id: [u8; 16],
        offset: u64,
        len: u64,
    ) -> FabricResult<()> {
        self.swap()?.discard(swap_id, offset, len)
    }
}

fn matches_filter(path_or_id: &str, includes: &[String], excludes: &[String]) -> bool {
    if excludes.iter().any(|g| glob_match(g, path_or_id)) {
        return false;
    }
    if includes.is_empty() {
        return true;
    }
    includes.iter().any(|g| glob_match(g, path_or_id))
}

fn glob_match(pattern: &str, candidate: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix('*') {
        return candidate.starts_with(prefix);
    }
    if let Some(suffix) = pattern.strip_prefix('*') {
        return candidate.ends_with(suffix);
    }
    pattern == candidate
}

pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for &b in bytes {
        let hi = usize::from((b >> 4) & 0x0f);
        let lo = usize::from(b & 0x0f);
        if let (Some(&c1), Some(&c2)) = (HEX.get(hi), HEX.get(lo)) {
            out.push(char::from(c1));
            out.push(char::from(c2));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use fabric_schema::lease::TargetKind;
    use fabric_schema::runtime::{MediaType, RuntimeId};

    use super::*;

    fn test_lease(id: u8, fence: FencingToken) -> LeaseRecord {
        let now = BootTime::now();
        LeaseRecord {
            lease_id: [id; 16],
            target_kind: TargetKind::Volume,
            owner_host_id: fabric_schema::identity::HostId([1u8; 32]),
            membership_epoch: 1,
            lease_ttl_ms: 10_000,
            fencing_token: fence,
            issued_at_boot: now,
            deadline_boot: now.saturating_add_ms(10_000),
            local_epoch_e_expiry_ms: now.saturating_add_ms(10_000).as_millis(),
            extra: BTreeMap::new(),
        }
    }

    #[tokio::test]
    async fn local_cas_4kb_dedup_fencing_and_wal_restart() {
        let dir = tempfile::tempdir().unwrap();
        let store = LocalCasLeaseStore::open(dir.path(), LeaseTimingPolicy::default()).unwrap();
        assert_eq!(store.persisted_gen().unwrap(), 1);

        // Two identical 4 KB blocks + 1 distinct 4 KB block -> only 2 unique chunks on disk!
        let block_a = vec![0x41u8; CAS_CHUNK_SIZE];
        let block_b = vec![0x42u8; CAS_CHUNK_SIZE];
        let mut payload = block_a.clone();
        payload.extend_from_slice(&block_a);
        payload.extend_from_slice(&block_b);

        let lease1 = test_lease(9, FencingToken::new(1, 1));
        let commit1 = store
            .commit_extents_fenced(&lease1, &[(0, payload)])
            .await
            .unwrap();
        assert_eq!(store.stored_chunk_count().unwrap(), 2);

        let fetched = store
            .fetch_range(commit1.new_cas_root, 0, 8192)
            .await
            .unwrap();
        assert_eq!(fetched.len(), 8192);
        assert!(fetched.iter().all(|&b| b == 0x41));

        // Stale fencing token fails closed.
        let stale = test_lease(9, FencingToken::new(1, 0));
        assert!(matches!(
            store.commit_extents_fenced(&stale, &[(0, vec![1])]).await,
            Err(FabricError::StaleFence { .. })
        ));

        // Re-opening bumps persisted_gen via fsync WAL.
        drop(store);
        let reopened = LocalCasLeaseStore::open(dir.path(), LeaseTimingPolicy::default()).unwrap();
        assert_eq!(reopened.persisted_gen().unwrap(), 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn concurrent_commits_all_reach_the_newest_root() {
        const WRITERS: u8 = 8;
        let dir = tempfile::tempdir().unwrap();
        let open = || LocalCasLeaseStore::open(dir.path(), LeaseTimingPolicy::default()).unwrap();
        let store = std::sync::Arc::new(open());
        let block = |writer: u8| vec![writer + 1; CAS_CHUNK_SIZE];
        let offset = |writer: u8| u64::from(writer) * CAS_CHUNK_SIZE as u64;

        let mut commits = tokio::task::JoinSet::new();
        for writer in 0..WRITERS {
            let store = std::sync::Arc::clone(&store);
            let write = (offset(writer), block(writer));
            commits.spawn(async move {
                let lease = test_lease(writer, FencingToken::new(1, 1));
                store.commit_extents_fenced(&lease, &[write]).await.unwrap();
            });
        }
        commits.join_all().await;

        let reopened = open();
        let root = reopened.state.lock().unwrap().latest_root;
        for writer in 0..WRITERS {
            let read = reopened
                .fetch_range(root, offset(writer), CAS_CHUNK_SIZE as u64)
                .await
                .unwrap();
            assert!(
                read == block(writer),
                "the commit of writer {writer} is lost"
            );
        }
    }

    /// What [`PersistedFenceState`] was before it had an fsync epoch.
    #[derive(Encode)]
    #[cbor(map)]
    struct FenceStateWithoutEpoch {
        #[n(1)]
        persisted_gen: u64,
        #[n(2)]
        last_fences: BTreeMap<[u8; 16], FencingToken>,
        #[n(3)]
        pinned: BTreeMap<[u8; 32], BootTime>,
        #[n(4)]
        latest_root: Digest32,
    }

    #[test]
    fn a_store_from_before_the_fsync_epoch_opens() {
        let dir = tempfile::tempdir().unwrap();
        let before = FenceStateWithoutEpoch {
            persisted_gen: 7,
            last_fences: BTreeMap::from([([9; 16], FencingToken::new(3, 4))]),
            pinned: BTreeMap::new(),
            latest_root: Digest32([8; 32]),
        };
        fs::create_dir(dir.path().join("wal")).unwrap();
        let fence = dir.path().join("wal/fence.cbor");
        fs::write(fence, minicbor::to_vec(&before).unwrap()).unwrap();

        let store = LocalCasLeaseStore::open(dir.path(), LeaseTimingPolicy::default()).unwrap();
        let state = store.state.lock().unwrap();
        assert_eq!(state.persisted_gen, 8);
        assert_eq!(state.last_fences, before.last_fences);
        assert_eq!(state.latest_root, before.latest_root);
        assert_eq!(state.fsync_epoch, 0);
    }

    #[tokio::test]
    async fn volume_fenced_guard_and_pin_cas_pack() {
        let dir = tempfile::tempdir().unwrap();
        let mut guard =
            VolumeFencedGuard::open(dir.path().join("vol.img"), FencingToken::new(1, 5)).unwrap();
        guard
            .write_block_fenced(FencingToken::new(1, 5), 0, b"durable-p1-block")
            .unwrap();
        assert!(matches!(
            guard.write_block_fenced(FencingToken::new(1, 4), 0, b"stale"),
            Err(FabricError::StaleFence { .. })
        ));
        assert_eq!(guard.read_block(0, 16).unwrap(), b"durable-p1-block");

        let store =
            LocalCasLeaseStore::open(dir.path().join("cas"), LeaseTimingPolicy::default()).unwrap();
        let root = ArtifactRoot {
            root_hash: [0x55u8; 32],
            media_type: MediaType(MediaType::UNIKRAFT_KERNEL_ELF.into()),
            size_bytes: 512,
            manifest_cbor: vec![1, 2],
            boot_payload: None,
            extra: BTreeMap::new(),
        };
        let pinned = store.pin_cas_pack(&root, 5_000).await.unwrap();
        assert_eq!(pinned.0, root.root_hash);

        let cow = store.snapshot_cow(pinned).await.unwrap();
        let report = store
            .reconcile_merkle(pinned, cow, &[], &["dead*".to_owned()])
            .await
            .unwrap();
        assert_eq!(report.conflicts_resolved, 0);
        let _ = RuntimeId::CORE_KVM;
    }
}
