#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! Generic `vm-attach` `StatePresenter` exposing CAS artifacts (`initrd`, `virtio-blk`,
//! `virtio-fs`, `virtio-9p`) and producing live host driver plans for Linux `/dev/kvm`
//! (`CloudHypervisor` / `QEMU`) and macOS (`Virtualization.framework` / `Hypervisor.framework`).

pub mod cas_stage;
pub mod kvm_binding;
pub mod vz_binding;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use async_trait::async_trait;
use fabric_schema::runtime::{ArtifactRoot, BootPayloadSpec, StatePresenterKind};
use fabric_traits::{FabricError, FabricResult, PresentedState, StatePresenter};

pub use cas_stage::{
    DiskStagingInput, KernelImageFormat, PmemPackInput, StageVmBundleSpec, StagedDiskAttachment,
    StagedPmemPack, StagedVirtioFsShare, StagedVmBundle, VirtioFsDirSpec, stage_bundle_into_slot,
    stage_bundle_into_slot_with_sync,
};
pub use kvm_binding::{KvmAttachmentPlan, VirtiofsdLaunchSpec, build_kvm_attachment_plan};
pub use vz_binding::{
    VzAttachmentPlan, VzDiskAttachmentSpec, VzVirtioFsShareSpec, build_vz_attachment_plan,
};

/// Supported block/boot attachment transport presented to `core.kvm` Level 0-2 and `core.vz` guests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmAttachTransport {
    Initrd,
    VirtioBlk,
    VirtioFs,
    Virtio9p,
}

impl VmAttachTransport {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Initrd => "initrd",
            Self::VirtioBlk => "virtio-blk",
            Self::VirtioFs => "virtio-fs",
            Self::Virtio9p => "virtio-9p",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedVmAttachment {
    pub slot_dir: PathBuf,
    pub transport: VmAttachTransport,
    pub boot_payload: Option<BootPayloadSpec>,
}

/// Implements `StatePresenter` (`VmAttach`) for zero-FUSE microVM and unikernel attachments.
#[derive(Debug)]
pub struct VmAttachPresenter {
    staging_root: PathBuf,
    default_transport: VmAttachTransport,
    active_slots: Mutex<BTreeMap<[u8; 32], StagedVmAttachment>>,
}

impl VmAttachPresenter {
    pub fn new(
        staging_root: impl AsRef<Path>,
        default_transport: VmAttachTransport,
    ) -> FabricResult<Self> {
        let staging_root = staging_root.as_ref().to_path_buf();
        fs::create_dir_all(&staging_root)
            .map_err(|e| FabricError::Transport(format!("create staging_root: {e}")))?;
        Ok(Self {
            staging_root,
            default_transport,
            active_slots: Mutex::new(BTreeMap::new()),
        })
    }

    /// Validate an optional kernel payload and pre-stage a Level 0 attachment slot cleanly.
    pub fn stage_boot_payload(
        &self,
        artifact: &ArtifactRoot,
        raw_kernel_bytes: Option<&[u8]>,
        transport: VmAttachTransport,
    ) -> FabricResult<StagedVmAttachment> {
        let spec = StageVmBundleSpec {
            kernel_bytes: raw_kernel_bytes.map(<[u8]>::to_vec),
            ..StageVmBundleSpec::default()
        };
        let slot_dir = self.slot_dir_for(artifact, transport);
        let bundle = stage_bundle_into_slot_with_sync(&slot_dir, artifact, &spec, false)?;
        let staged = StagedVmAttachment {
            slot_dir: bundle.slot_dir,
            transport,
            boot_payload: artifact.boot_payload.clone(),
        };
        self.record_slot(artifact.root_hash, staged.clone())?;
        Ok(staged)
    }

    /// Stage a full multi-device VM attachment bundle (kernel, initrd, disks, virtiofs, pmem DAX).
    pub fn stage_vm_bundle(
        &self,
        artifact: &ArtifactRoot,
        spec: &StageVmBundleSpec,
        transport: VmAttachTransport,
    ) -> FabricResult<StagedVmBundle> {
        let slot_dir = self.slot_dir_for(artifact, transport);
        let bundle = stage_bundle_into_slot_with_sync(&slot_dir, artifact, spec, true)?;
        self.record_slot(
            artifact.root_hash,
            StagedVmAttachment {
                slot_dir: bundle.slot_dir.clone(),
                transport,
                boot_payload: bundle.boot_payload.clone(),
            },
        )?;
        Ok(bundle)
    }

    /// Generate a live Linux `/dev/kvm` (`CloudHypervisor` + `QEMU` + `virtiofsd`) attachment plan.
    pub fn build_kvm_plan(
        &self,
        bundle: &StagedVmBundle,
        runtime_socket_dir: &Path,
        transport: VmAttachTransport,
    ) -> FabricResult<KvmAttachmentPlan> {
        build_kvm_attachment_plan(bundle, runtime_socket_dir, transport)
    }

    /// Generate a live macOS `Virtualization.framework` (`core.vz`) / `Hypervisor.framework` plan.
    pub fn build_vz_plan(
        &self,
        bundle: &StagedVmBundle,
        enable_rosetta: bool,
        read_only_rootfs: bool,
    ) -> FabricResult<VzAttachmentPlan> {
        build_vz_attachment_plan(bundle, enable_rosetta, read_only_rootfs)
    }

    fn slot_dir_for(&self, artifact: &ArtifactRoot, transport: VmAttachTransport) -> PathBuf {
        let slot_name = hex_prefix(&artifact.root_hash);
        self.staging_root
            .join(format!("{}-{slot_name}", transport.label()))
    }

    fn record_slot(&self, root_hash: [u8; 32], staged: StagedVmAttachment) -> FabricResult<()> {
        let mut slots = self
            .active_slots
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        slots.insert(root_hash, staged);
        Ok(())
    }
}

#[async_trait]
impl StatePresenter for VmAttachPresenter {
    fn presenter_kind(&self) -> StatePresenterKind {
        StatePresenterKind::VmAttach
    }

    async fn present(
        &self,
        artifact: &ArtifactRoot,
        mode: StatePresenterKind,
        read_only: bool,
    ) -> FabricResult<PresentedState> {
        if mode != StatePresenterKind::VmAttach {
            return Err(FabricError::Unsupported(format!(
                "VmAttachPresenter does not serve {mode:?}"
            )));
        }
        let staged = self.stage_boot_payload(artifact, None, self.default_transport)?;
        Ok(PresentedState {
            presenter_kind: StatePresenterKind::VmAttach,
            mount_or_fd_hint: format!("{}:{}", staged.transport.label(), staged.slot_dir.display()),
            passed_fds_count: 0,
            read_only,
        })
    }

    async fn quiesce_mount(&self, session_id: [u8; 16]) -> FabricResult<()> {
        let mut slots = self
            .active_slots
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        slots.retain(|k, _| k.get(0..16) != Some(session_id.as_slice()));
        Ok(())
    }
}

fn hex_prefix(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(16);
    for &b in bytes.get(0..8).unwrap_or(&[]) {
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
    use std::time::Instant;

    use fabric_schema::runtime::MediaType;

    use super::*;

    fn test_artifact(kernel: &[u8], initrd: Option<&[u8]>) -> ArtifactRoot {
        let digest = *blake3::hash(kernel).as_bytes();
        let initrd_digest = initrd.map(|b| *blake3::hash(b).as_bytes());
        ArtifactRoot {
            root_hash: [0x12u8; 32],
            media_type: MediaType(MediaType::UNIKRAFT_KERNEL_ELF.into()),
            size_bytes: u64::try_from(kernel.len()).unwrap(),
            manifest_cbor: vec![0xa0],
            boot_payload: Some(BootPayloadSpec {
                payload_kind: "linux".into(),
                kernel_digest: digest,
                initrd_digest,
                cmdline: vec!["console=hvc0".into(), "netdev.ip=10.0.0.2/24".into()],
                extra: BTreeMap::new(),
            }),
            extra: BTreeMap::new(),
        }
    }

    #[tokio::test]
    async fn declarative_unikraft_boot_payload_stages_under_10ms() {
        let dir = tempfile::tempdir().unwrap();
        let presenter = VmAttachPresenter::new(dir.path(), VmAttachTransport::VirtioBlk).unwrap();

        let elf_kernel = b"\x7fELF\x02\x01\x01\x00unikraft-test-kernel".to_vec();
        let artifact = test_artifact(&elf_kernel, None);

        let start = Instant::now();
        let staged = presenter
            .stage_boot_payload(&artifact, Some(&elf_kernel), VmAttachTransport::Initrd)
            .unwrap();
        assert!(start.elapsed().as_millis() < 10);
        assert!(staged.slot_dir.join("kernel.elf").exists());

        for transport in [
            VmAttachTransport::Initrd,
            VmAttachTransport::VirtioBlk,
            VmAttachTransport::VirtioFs,
            VmAttachTransport::Virtio9p,
        ] {
            let s = presenter
                .stage_boot_payload(&artifact, None, transport)
                .unwrap();
            assert_eq!(s.transport, transport);
        }

        let out_state = presenter
            .present(&artifact, StatePresenterKind::VmAttach, true)
            .await
            .unwrap();
        assert!(out_state.read_only);
        assert!(out_state.mount_or_fd_hint.starts_with("virtio-blk:"));

        assert!(
            presenter
                .stage_boot_payload(&artifact, Some(b"NOT_ELF"), VmAttachTransport::Initrd)
                .is_err()
        );

        presenter.quiesce_mount([0x12u8; 16]).await.unwrap();
    }

    #[test]
    fn kernel_formats_kvm_and_vz_plans_build_cleanly() {
        let mut arm64 = vec![0u8; 64];
        arm64[0x38..0x3c].copy_from_slice(b"ARM\x64");
        assert_eq!(
            KernelImageFormat::detect(&arm64).unwrap(),
            KernelImageFormat::Arm64Image
        );

        let gzip = vec![0x1f, 0x8b, 0x08, 0x00, 0x01, 0x02];
        assert_eq!(
            KernelImageFormat::detect(&gzip).unwrap(),
            KernelImageFormat::Gzip
        );

        let mut bz = vec![0u8; 520];
        bz[0x202..0x206].copy_from_slice(b"HdrS");
        assert_eq!(
            KernelImageFormat::detect(&bz).unwrap(),
            KernelImageFormat::X86BzImage
        );
        assert!(KernelImageFormat::detect(b"bad").is_err());

        let root = tempfile::tempdir().unwrap();
        let share_dir = root.path().join("shared");
        fs::create_dir_all(&share_dir).unwrap();
        let initrd = b"070701cpio-initrd".to_vec();
        let artifact = test_artifact(&arm64, Some(&initrd));

        let presenter =
            VmAttachPresenter::new(root.path().join("stage"), VmAttachTransport::VirtioFs).unwrap();
        let bundle = presenter
            .stage_vm_bundle(
                &artifact,
                &StageVmBundleSpec {
                    kernel_bytes: Some(arm64),
                    initrd_bytes: Some(initrd),
                    disk_images: vec![DiskStagingInput {
                        label: "rootfs".into(),
                        bytes: vec![0xaa; 4096],
                        read_only: true,
                    }],
                    virtiofs_dirs: vec![VirtioFsDirSpec {
                        tag: "casroot".into(),
                        host_path: share_dir,
                        read_only: false,
                    }],
                    pmem_dax_packs: vec![PmemPackInput {
                        label: "layer0".into(),
                        bytes: vec![0x55; 2048],
                    }],
                },
                VmAttachTransport::VirtioFs,
            )
            .unwrap();

        let kvm_plan = presenter
            .build_kvm_plan(
                &bundle,
                &root.path().join("socks"),
                VmAttachTransport::VirtioFs,
            )
            .unwrap();
        assert!(
            kvm_plan.cloud_hypervisor_payload["kernel"]
                .as_str()
                .unwrap()
                .ends_with("kernel.img")
        );
        assert!(
            kvm_plan.cloud_hypervisor_payload["initramfs"]
                .as_str()
                .unwrap()
                .ends_with("initrd.cpio")
        );
        assert_eq!(kvm_plan.cloud_hypervisor_disks.len(), 1);
        assert_eq!(kvm_plan.cloud_hypervisor_fs.len(), 1);
        assert_eq!(kvm_plan.cloud_hypervisor_pmem.len(), 1);
        assert_eq!(kvm_plan.virtiofsd_daemons.len(), 1);
        assert!(
            kvm_plan.qemu_args.contains(
                &"vhost-user-fs-pci,queue-size=1024,chardev=chr0,tag=casroot".to_string()
            )
        );

        let vz_plan = presenter.build_vz_plan(&bundle, true, false).unwrap();
        assert!(vz_plan.kernel_path.ends_with("kernel.img"));
        assert_eq!(vz_plan.block_attachments.len(), 1);
        assert_eq!(vz_plan.virtiofs_shares.len(), 1);
        assert!(vz_plan.enable_rosetta);
        assert_eq!(vz_plan.rosetta_tag, "rosetta");
    }
}
