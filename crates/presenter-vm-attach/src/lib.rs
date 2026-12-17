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
//! `virtio-fs`, `virtio-9p`) and validating declarative `BootPayloadSpec`s (e.g. Unikraft)
//! without hardcoded runtime enums or kernel-image assumptions.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use async_trait::async_trait;
use fabric_schema::runtime::{ArtifactRoot, BootPayloadSpec, StatePresenterKind};
use fabric_traits::{FabricError, FabricResult, PresentedState, StatePresenter};

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

/// Supported block/boot attachment transport presented to `core.kvm` Level 0–2 guests.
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

/// Implements `StatePresenter` (`VmAttach`) for zero-FUSE Level 0 microVM/unikernel attachments.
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

    /// Validate an optional ELF kernel payload and pre-stage a Level 0 attachment slot cleanly.
    pub fn stage_boot_payload(
        &self,
        artifact: &ArtifactRoot,
        raw_kernel_bytes: Option<&[u8]>,
        transport: VmAttachTransport,
    ) -> FabricResult<StagedVmAttachment> {
        if let Some(bytes) = raw_kernel_bytes {
            let magic = bytes
                .get(0..4)
                .ok_or_else(|| FabricError::InvalidState("kernel image shorter than 4-byte ELF header".into()))?;
            if magic != ELF_MAGIC {
                return Err(FabricError::InvalidState(
                    "boot payload bytes missing \\x7fELF header".into(),
                ));
            }
            if let Some(boot) = &artifact.boot_payload {
                let actual = *blake3::hash(bytes).as_bytes();
                if actual != boot.kernel_digest {
                    return Err(FabricError::InvalidState(
                        "kernel digest mismatches BootPayloadSpec::kernel_digest".into(),
                    ));
                }
            }
        }

        let slot_name = hex_prefix(&artifact.root_hash);
        let slot_dir = self.staging_root.join(format!("{}-{slot_name}", transport.label()));
        fs::create_dir_all(&slot_dir)
            .map_err(|e| FabricError::Transport(format!("create slot dir: {e}")))?;

        if let Some(bytes) = raw_kernel_bytes {
            fs::write(slot_dir.join("kernel.elf"), bytes)
                .map_err(|e| FabricError::Transport(format!("write staged kernel.elf: {e}")))?;
        }

        let staged = StagedVmAttachment {
            slot_dir,
            transport,
            boot_payload: artifact.boot_payload.clone(),
        };
        let mut slots = self
            .active_slots
            .lock()
            .map_err(|_| FabricError::Transport("lock poisoned".into()))?;
        slots.insert(artifact.root_hash, staged.clone());
        Ok(staged)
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
            mount_or_fd_hint: format!(
                "{}:{}",
                staged.transport.label(),
                staged.slot_dir.display()
            ),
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

    #[tokio::test]
    async fn declarative_unikraft_boot_payload_stages_under_10ms() {
        let dir = tempfile::tempdir().unwrap();
        let presenter = VmAttachPresenter::new(dir.path(), VmAttachTransport::VirtioBlk).unwrap();

        let elf_kernel = b"\x7fELF\x02\x01\x01\x00unikraft-test-kernel".to_vec();
        let digest = *blake3::hash(&elf_kernel).as_bytes();
        let artifact = ArtifactRoot {
            root_hash: [0x12u8; 32],
            media_type: MediaType(MediaType::UNIKRAFT_KERNEL_ELF.into()),
            size_bytes: u64::try_from(elf_kernel.len()).unwrap(),
            manifest_cbor: vec![0xa0],
            boot_payload: Some(BootPayloadSpec {
                payload_kind: "unikraft".into(),
                kernel_digest: digest,
                initrd_digest: None,
                cmdline: vec!["netdev.ip=10.0.0.2/24".into()],
                extra: BTreeMap::new(),
            }),
            extra: BTreeMap::new(),
        };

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

        // Invalid ELF rejected cleanly.
        assert!(
            presenter
                .stage_boot_payload(&artifact, Some(b"NOT_ELF"), VmAttachTransport::Initrd)
                .is_err()
        );

        presenter.quiesce_mount([0x12u8; 16]).await.unwrap();
    }
}
