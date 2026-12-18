//! macOS `Virtualization.framework` (`core.vz`) and `Hypervisor.framework` (`core.hvf`)
//! attachment plan builders.

use std::path::{Path, PathBuf};

use fabric_traits::{FabricError, FabricResult};
use serde::{Deserialize, Serialize};

use crate::cas_stage::StagedVmBundle;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VzDiskAttachmentSpec {
    pub label: String,
    pub image_path: PathBuf,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VzVirtioFsShareSpec {
    pub tag: String,
    pub host_dir: PathBuf,
    pub read_only: bool,
}

/// Pure-Rust descriptor consumed by `AppleVirtualizationDriver` (`core.vz`) / `AppleHypervisorDriver`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VzAttachmentPlan {
    pub kernel_path: PathBuf,
    pub initrd_path: Option<PathBuf>,
    pub cmdline: String,
    pub block_attachments: Vec<VzDiskAttachmentSpec>,
    pub virtiofs_shares: Vec<VzVirtioFsShareSpec>,
    pub enable_rosetta: bool,
    pub rosetta_tag: String,
    pub read_only_rootfs: bool,
}

fn validate_absolute_or_canonical(path: &Path) -> FabricResult<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(FabricError::InvalidState("attachment path is empty".into()));
    }
    if path.exists() {
        path.canonicalize()
            .map_err(|e| FabricError::Transport(format!("canonicalize {}: {e}", path.display())))
    } else if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Err(FabricError::InvalidState(format!(
            "missing non-absolute attachment path: {}",
            path.display()
        )))
    }
}

/// Construct a validated `VzAttachmentPlan` with optional Rosetta 2 (`x86_64`) sharing on Apple Silicon.
pub fn build_vz_attachment_plan(
    bundle: &StagedVmBundle,
    enable_rosetta: bool,
    read_only_rootfs: bool,
) -> FabricResult<VzAttachmentPlan> {
    let raw_kernel = bundle
        .kernel_path
        .as_ref()
        .ok_or_else(|| FabricError::InvalidState("VZ plan requires staged kernel_path".into()))?;
    let kernel_path = validate_absolute_or_canonical(raw_kernel)?;

    let initrd_path = match bundle.initrd_path.as_ref() {
        Some(p) => Some(validate_absolute_or_canonical(p)?),
        None => None,
    };

    let cmdline = bundle
        .boot_payload
        .as_ref()
        .filter(|b| !b.cmdline.is_empty())
        .map_or_else(|| "console=hvc0".to_string(), |b| b.cmdline.join(" "));

    let mut block_attachments = Vec::with_capacity(bundle.disks.len());
    for disk in &bundle.disks {
        block_attachments.push(VzDiskAttachmentSpec {
            label: disk.label.clone(),
            image_path: validate_absolute_or_canonical(&disk.path)?,
            read_only: disk.read_only || read_only_rootfs,
        });
    }

    let mut virtiofs_shares = Vec::with_capacity(bundle.virtiofs_shares.len());
    for share in &bundle.virtiofs_shares {
        virtiofs_shares.push(VzVirtioFsShareSpec {
            tag: share.tag.clone(),
            host_dir: validate_absolute_or_canonical(&share.host_dir)?,
            read_only: share.read_only || read_only_rootfs,
        });
    }

    Ok(VzAttachmentPlan {
        kernel_path,
        initrd_path,
        cmdline,
        block_attachments,
        virtiofs_shares,
        enable_rosetta,
        rosetta_tag: "rosetta".to_string(),
        read_only_rootfs,
    })
}
