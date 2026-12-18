//! CAS artifact validation and atomic staging for `vm-attach`.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use fabric_schema::runtime::{ArtifactRoot, BootPayloadSpec};
use fabric_traits::{FabricError, FabricResult};

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];
const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
const ARM64_IMAGE_MAGIC_OFFSET: usize = 0x38;
const ARM64_IMAGE_MAGIC: [u8; 4] = *b"ARM\x64";
const X86_BZIMAGE_MAGIC_OFFSET: usize = 0x202;
const X86_BZIMAGE_MAGIC: [u8; 4] = *b"HdrS";

/// Supported kernel payload encodings for Level 0 to 2 microVMs and unikernels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelImageFormat {
    Elf,
    Arm64Image,
    Gzip,
    X86BzImage,
}

impl KernelImageFormat {
    /// Detect supported kernel header magic without indexing panics.
    pub fn detect(bytes: &[u8]) -> FabricResult<Self> {
        if bytes.get(0..4) == Some(ELF_MAGIC.as_slice()) {
            return Ok(Self::Elf);
        }
        if bytes.get(ARM64_IMAGE_MAGIC_OFFSET..ARM64_IMAGE_MAGIC_OFFSET + 4)
            == Some(ARM64_IMAGE_MAGIC.as_slice())
        {
            return Ok(Self::Arm64Image);
        }
        if bytes.get(0..2) == Some(GZIP_MAGIC.as_slice()) {
            return Ok(Self::Gzip);
        }
        if bytes.get(X86_BZIMAGE_MAGIC_OFFSET..X86_BZIMAGE_MAGIC_OFFSET + 4)
            == Some(X86_BZIMAGE_MAGIC.as_slice())
        {
            return Ok(Self::X86BzImage);
        }
        Err(FabricError::InvalidState(
            "boot payload missing ELF, ARM64 Image, gzip, or x86 bzImage header".into(),
        ))
    }

    #[must_use]
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Elf => "kernel.elf",
            Self::Arm64Image | Self::Gzip | Self::X86BzImage => "kernel.img",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskStagingInput {
    pub label: String,
    pub bytes: Vec<u8>,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtioFsDirSpec {
    pub tag: String,
    pub host_path: PathBuf,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PmemPackInput {
    pub label: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StageVmBundleSpec {
    pub kernel_bytes: Option<Vec<u8>>,
    pub initrd_bytes: Option<Vec<u8>>,
    pub disk_images: Vec<DiskStagingInput>,
    pub virtiofs_dirs: Vec<VirtioFsDirSpec>,
    pub pmem_dax_packs: Vec<PmemPackInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedDiskAttachment {
    pub label: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub read_only: bool,
    pub digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedVirtioFsShare {
    pub tag: String,
    pub host_dir: PathBuf,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedPmemPack {
    pub label: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedVmBundle {
    pub slot_dir: PathBuf,
    pub kernel_path: Option<PathBuf>,
    pub kernel_format: Option<KernelImageFormat>,
    pub initrd_path: Option<PathBuf>,
    pub disks: Vec<StagedDiskAttachment>,
    pub virtiofs_shares: Vec<StagedVirtioFsShare>,
    pub pmem_images: Vec<StagedPmemPack>,
    pub boot_payload: Option<BootPayloadSpec>,
}

pub fn sanitize_label(raw: &str) -> FabricResult<String> {
    if raw.is_empty() {
        return Err(FabricError::InvalidState(
            "attachment label must not be empty".into(),
        ));
    }
    if !raw
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
    {
        return Err(FabricError::InvalidState(format!(
            "attachment label contains invalid characters: {raw}"
        )));
    }
    if raw == "." || raw == ".." || raw.contains("..") {
        return Err(FabricError::InvalidState(format!(
            "attachment label attempts path traversal: {raw}"
        )));
    }
    Ok(raw.to_string())
}

pub fn write_atomic_durable(dest: &Path, bytes: &[u8]) -> FabricResult<[u8; 32]> {
    write_atomic(dest, bytes, true)
}

pub fn write_atomic(dest: &Path, bytes: &[u8], durable_sync: bool) -> FabricResult<[u8; 32]> {
    let parent = dest
        .parent()
        .ok_or_else(|| FabricError::InvalidState("destination path lacks parent".into()))?;
    fs::create_dir_all(parent)
        .map_err(|e| FabricError::Transport(format!("create staging parent: {e}")))?;

    let tmp_name = format!(
        ".{}.tmp.{}",
        dest.file_name().and_then(|s| s.to_str()).unwrap_or("blob"),
        std::process::id()
    );
    let tmp_path = parent.join(tmp_name);
    let mut file = File::create(&tmp_path)
        .map_err(|e| FabricError::Transport(format!("create temp file: {e}")))?;
    file.write_all(bytes)
        .map_err(|e| FabricError::Transport(format!("write temp file: {e}")))?;
    if durable_sync {
        file.sync_all()
            .map_err(|e| FabricError::Transport(format!("sync temp file: {e}")))?;
    }
    drop(file);
    fs::rename(&tmp_path, dest)
        .map_err(|e| FabricError::Transport(format!("rename staged file: {e}")))?;
    Ok(*blake3::hash(bytes).as_bytes())
}

pub fn stage_bundle_into_slot(
    slot_dir: &Path,
    artifact: &ArtifactRoot,
    spec: &StageVmBundleSpec,
) -> FabricResult<StagedVmBundle> {
    stage_bundle_into_slot_with_sync(slot_dir, artifact, spec, true)
}

pub fn stage_bundle_into_slot_with_sync(
    slot_dir: &Path,
    artifact: &ArtifactRoot,
    spec: &StageVmBundleSpec,
    durable_sync: bool,
) -> FabricResult<StagedVmBundle> {
    fs::create_dir_all(slot_dir)
        .map_err(|e| FabricError::Transport(format!("create slot dir: {e}")))?;

    let (kernel_path, kernel_format) = match spec.kernel_bytes.as_deref() {
        Some(bytes) => {
            let fmt = KernelImageFormat::detect(bytes)?;
            let digest = *blake3::hash(bytes).as_bytes();
            if let Some(boot) = &artifact.boot_payload
                && digest != boot.kernel_digest
            {
                return Err(FabricError::InvalidState(
                    "kernel digest mismatches BootPayloadSpec::kernel_digest".into(),
                ));
            }
            let kp = slot_dir.join(fmt.file_name());
            write_atomic(&kp, bytes, durable_sync)?;
            (Some(kp), Some(fmt))
        }
        None => (None, None),
    };

    let initrd_path = match spec.initrd_bytes.as_deref() {
        Some(bytes) => {
            let digest = *blake3::hash(bytes).as_bytes();
            if let Some(expected) = artifact.boot_payload.as_ref().and_then(|b| b.initrd_digest)
                && digest != expected
            {
                return Err(FabricError::InvalidState(
                    "initrd digest mismatches BootPayloadSpec::initrd_digest".into(),
                ));
            }
            let ip = slot_dir.join("initrd.cpio");
            write_atomic(&ip, bytes, durable_sync)?;
            Some(ip)
        }
        None => None,
    };

    let mut disks = Vec::with_capacity(spec.disk_images.len());
    for disk in &spec.disk_images {
        let safe = sanitize_label(&disk.label)?;
        let path = slot_dir.join("disks").join(format!("{safe}.img"));
        let digest = write_atomic(&path, &disk.bytes, durable_sync)?;
        let size_bytes = u64::try_from(disk.bytes.len()).unwrap_or(u64::MAX);
        disks.push(StagedDiskAttachment {
            label: safe,
            path,
            size_bytes,
            read_only: disk.read_only,
            digest,
        });
    }

    let mut virtiofs_shares = Vec::with_capacity(spec.virtiofs_dirs.len());
    for share in &spec.virtiofs_dirs {
        let tag = sanitize_label(&share.tag)?;
        if !share.host_path.is_dir() {
            return Err(FabricError::NotFound(format!(
                "virtiofs host directory missing: {}",
                share.host_path.display()
            )));
        }
        virtiofs_shares.push(StagedVirtioFsShare {
            tag,
            host_dir: share.host_path.clone(),
            read_only: share.read_only,
        });
    }

    let mut pmem_images = Vec::with_capacity(spec.pmem_dax_packs.len());
    for pmem in &spec.pmem_dax_packs {
        let safe = sanitize_label(&pmem.label)?;
        let path = slot_dir.join("pmem").join(format!("{safe}.dax"));
        let digest = write_atomic(&path, &pmem.bytes, durable_sync)?;
        let size_bytes = u64::try_from(pmem.bytes.len()).unwrap_or(u64::MAX);
        pmem_images.push(StagedPmemPack {
            label: safe,
            path,
            size_bytes,
            digest,
        });
    }

    Ok(StagedVmBundle {
        slot_dir: slot_dir.to_path_buf(),
        kernel_path,
        kernel_format,
        initrd_path,
        disks,
        virtiofs_shares,
        pmem_images,
        boot_payload: artifact.boot_payload.clone(),
    })
}
