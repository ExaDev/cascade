//! Live `/dev/kvm` (`CloudHypervisor` + `QEMU`) attachment plan builders.

use std::path::{Path, PathBuf};

use fabric_traits::{FabricError, FabricResult};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::VmAttachTransport;
use crate::cas_stage::StagedVmBundle;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtiofsdLaunchSpec {
    pub tag: String,
    pub socket_path: PathBuf,
    pub shared_dir: PathBuf,
    pub read_only: bool,
    pub args: Vec<String>,
}

/// Complete host attachment descriptor consumed by `CloudHypervisorDriver` or `QEMU` on Linux KVM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvmAttachmentPlan {
    pub transport: String,
    pub cloud_hypervisor_payload: Value,
    pub cloud_hypervisor_disks: Vec<Value>,
    pub cloud_hypervisor_fs: Vec<Value>,
    pub cloud_hypervisor_pmem: Vec<Value>,
    pub virtiofsd_daemons: Vec<VirtiofsdLaunchSpec>,
    pub qemu_args: Vec<String>,
}

/// Build `/api/v1/vm.create` payload/disks/fs/pmem fragments and `virtiofsd` + `qemu-system` flags.
pub fn build_kvm_attachment_plan(
    bundle: &StagedVmBundle,
    runtime_socket_dir: &Path,
    transport: VmAttachTransport,
) -> FabricResult<KvmAttachmentPlan> {
    let kernel_path = bundle
        .kernel_path
        .as_ref()
        .ok_or_else(|| FabricError::InvalidState("KVM plan requires staged kernel_path".into()))?;

    let cmdline = bundle
        .boot_payload
        .as_ref()
        .filter(|b| !b.cmdline.is_empty())
        .map_or_else(|| "quiet".to_string(), |b| b.cmdline.join(" "));

    let initrd_str = bundle.initrd_path.as_ref().map(|p| p.display().to_string());

    let cloud_hypervisor_payload = initrd_str.as_deref().map_or_else(
        || {
            json!({
                "kernel": kernel_path.display().to_string(),
                "cmdline": cmdline,
            })
        },
        |initrd| {
            json!({
                "kernel": kernel_path.display().to_string(),
                "initramfs": initrd,
                "cmdline": cmdline,
            })
        },
    );

    let mut qemu_args = vec![
        "-kernel".to_string(),
        kernel_path.display().to_string(),
        "-append".to_string(),
        cmdline,
    ];
    if let Some(initrd) = &initrd_str {
        qemu_args.push("-initrd".to_string());
        qemu_args.push(initrd.clone());
    }

    let mut cloud_hypervisor_disks = Vec::with_capacity(bundle.disks.len());
    for (idx, disk) in bundle.disks.iter().enumerate() {
        cloud_hypervisor_disks.push(json!({
            "path": disk.path.display().to_string(),
            "readonly": disk.read_only,
        }));
        qemu_args.push("-drive".to_string());
        qemu_args.push(format!(
            "file={},if=virtio,format=raw,readonly={},id=vd{idx}",
            disk.path.display(),
            if disk.read_only { "on" } else { "off" }
        ));
    }

    let mut cloud_hypervisor_fs = Vec::with_capacity(bundle.virtiofs_shares.len());
    let mut virtiofsd_daemons = Vec::with_capacity(bundle.virtiofs_shares.len());
    for (idx, share) in bundle.virtiofs_shares.iter().enumerate() {
        let sock = runtime_socket_dir.join(format!("virtiofs-{}.sock", share.tag));
        let mut daemon_args = vec![
            format!("--socket-path={}", sock.display()),
            format!("--shared-dir={}", share.host_dir.display()),
            "--cache=auto".to_string(),
            "--sandbox=none".to_string(),
        ];
        if share.read_only {
            daemon_args.push("--readonly".to_string());
        }
        virtiofsd_daemons.push(VirtiofsdLaunchSpec {
            tag: share.tag.clone(),
            socket_path: sock.clone(),
            shared_dir: share.host_dir.clone(),
            read_only: share.read_only,
            args: daemon_args,
        });

        cloud_hypervisor_fs.push(json!({
            "tag": share.tag,
            "socket": sock.display().to_string(),
            "num_queues": 1,
            "queue_size": 1024,
        }));

        if transport == VmAttachTransport::Virtio9p {
            let ro_opt = if share.read_only { ",readonly=on" } else { "" };
            qemu_args.push("-fsdev".to_string());
            qemu_args.push(format!(
                "local,id=fsdev{idx},path={},security_model=mapped-xattr{ro_opt}",
                share.host_dir.display()
            ));
            qemu_args.push("-device".to_string());
            qemu_args.push(format!(
                "virtio-9p-pci,fsdev=fsdev{idx},mount_tag={}",
                share.tag
            ));
        } else {
            qemu_args.push("-chardev".to_string());
            qemu_args.push(format!("socket,id=chr{idx},path={}", sock.display()));
            qemu_args.push("-device".to_string());
            qemu_args.push(format!(
                "vhost-user-fs-pci,queue-size=1024,chardev=chr{idx},tag={}",
                share.tag
            ));
        }
    }

    let mut cloud_hypervisor_pmem = Vec::with_capacity(bundle.pmem_images.len());
    for pmem in &bundle.pmem_images {
        cloud_hypervisor_pmem.push(json!({
            "file": pmem.path.display().to_string(),
            "discard_writes": true,
        }));
    }

    Ok(KvmAttachmentPlan {
        transport: transport.label().to_string(),
        cloud_hypervisor_payload,
        cloud_hypervisor_disks,
        cloud_hypervisor_fs,
        cloud_hypervisor_pmem,
        virtiofsd_daemons,
        qemu_args,
    })
}
