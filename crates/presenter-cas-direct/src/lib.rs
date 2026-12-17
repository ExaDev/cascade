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
//! Generic `cas-direct` `StatePresenter` and real `AF_UNIX` `SCM_RIGHTS` FD-passing bridge.
//!
//! Used by out-of-tree `ext.<org>/*` runtime plugins and privileged non-FUSE data planes to
//! receive read-only or pinned CAS content file descriptors directly without translating calls
//! through a FUSE mount.

use std::collections::BTreeMap;
#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::io::Write;
#[cfg(unix)]
use std::io::{IoSlice, IoSliceMut};
#[cfg(unix)]
use std::mem::MaybeUninit;
#[cfg(unix)]
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use async_trait::async_trait;
use fabric_schema::runtime::{ArtifactRoot, StatePresenterKind};
use fabric_traits::{FabricError, FabricResult, PresentedState, StatePresenter};
#[cfg(unix)]
use rustix::net::{
    RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer,
    SendAncillaryMessage, SendFlags, recvmsg, sendmsg,
};

const HEADER_WIRE_LEN: usize = 45;
const HEADER_MAGIC: [u8; 4] = *b"CFDR";

/// Wire header carried alongside `SCM_RIGHTS` file descriptors on a `cas-direct` stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CasDirectTransferHeader {
    pub root_hash: [u8; 32],
    pub size_bytes: u64,
    pub read_only: bool,
}

impl CasDirectTransferHeader {
    /// Construct a new fixed-size `SCM_RIGHTS` metadata header.
    #[must_use]
    pub const fn new(root_hash: [u8; 32], size_bytes: u64, read_only: bool) -> Self {
        Self {
            root_hash,
            size_bytes,
            read_only,
        }
    }

    #[must_use]
    pub fn to_bytes(self) -> [u8; HEADER_WIRE_LEN] {
        let mut out = [0u8; HEADER_WIRE_LEN];
        let mut idx = 0usize;
        for b in HEADER_MAGIC {
            if let Some(slot) = out.get_mut(idx) {
                *slot = b;
            }
            idx += 1;
        }
        for b in self.root_hash {
            if let Some(slot) = out.get_mut(idx) {
                *slot = b;
            }
            idx += 1;
        }
        for b in self.size_bytes.to_le_bytes() {
            if let Some(slot) = out.get_mut(idx) {
                *slot = b;
            }
            idx += 1;
        }
        if let Some(slot) = out.get_mut(idx) {
            *slot = u8::from(self.read_only);
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> FabricResult<Self> {
        let magic = bytes.get(0..4).ok_or_else(|| {
            FabricError::InvalidState("cas-direct header too short for magic".into())
        })?;
        if magic != HEADER_MAGIC {
            return Err(FabricError::InvalidState(
                "cas-direct header magic mismatch".into(),
            ));
        }
        let hash_slice = bytes.get(4..36).ok_or_else(|| {
            FabricError::InvalidState("cas-direct header missing root_hash".into())
        })?;
        let mut root_hash = [0u8; 32];
        root_hash.copy_from_slice(hash_slice);

        let size_slice = bytes.get(36..44).ok_or_else(|| {
            FabricError::InvalidState("cas-direct header missing size_bytes".into())
        })?;
        let mut size_arr = [0u8; 8];
        size_arr.copy_from_slice(size_slice);

        let ro_byte = *bytes
            .get(44)
            .ok_or_else(|| FabricError::InvalidState("cas-direct header missing flags".into()))?;
        if ro_byte > 1 {
            return Err(FabricError::InvalidState(
                "cas-direct header invalid read_only flag".into(),
            ));
        }

        Ok(Self {
            root_hash,
            size_bytes: u64::from_le_bytes(size_arr),
            read_only: ro_byte == 1,
        })
    }
}

/// Metadata for a staged CAS blob backing one `cas-direct` descriptor handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedCasBlob {
    pub root_hash: [u8; 32],
    pub backing_path: PathBuf,
    pub size_bytes: u64,
    pub read_only: bool,
}

/// Sends a slice of borrowed file descriptors over an `AF_UNIX` stream using kernel `SCM_RIGHTS`.
#[cfg(unix)]
pub fn send_fds_over_unix(
    socket: &UnixStream,
    header: CasDirectTransferHeader,
    fds: &[BorrowedFd<'_>],
) -> FabricResult<usize> {
    if fds.is_empty() {
        return Err(FabricError::InvalidState(
            "cas-direct send requires at least one file descriptor".into(),
        ));
    }

    let wire = header.to_bytes();
    let iov = [IoSlice::new(&wire)];
    let mut cmsg_space =
        vec![MaybeUninit::<u8>::uninit(); rustix::cmsg_space!(ScmRights(fds.len()))];
    let mut anc = SendAncillaryBuffer::new(&mut cmsg_space);
    if !anc.push(SendAncillaryMessage::ScmRights(fds)) {
        return Err(FabricError::Transport(
            "failed to encode SCM_RIGHTS ancillary buffer".into(),
        ));
    }

    sendmsg(socket.as_fd(), &iov, &mut anc, SendFlags::empty())
        .map_err(|e| FabricError::Transport(format!("sendmsg SCM_RIGHTS: {e}")))
}

/// Receives kernel-duplicated `OwnedFd` descriptors and header metadata from `AF_UNIX` `SCM_RIGHTS`.
#[cfg(unix)]
pub fn recv_fds_over_unix(
    socket: &UnixStream,
    max_fds: usize,
) -> FabricResult<(CasDirectTransferHeader, Vec<OwnedFd>)> {
    if max_fds == 0 {
        return Err(FabricError::InvalidState(
            "max_fds must be greater than zero".into(),
        ));
    }

    let mut wire = [0u8; HEADER_WIRE_LEN];
    let mut iov = [IoSliceMut::new(&mut wire)];
    let mut cmsg_space = vec![MaybeUninit::<u8>::uninit(); rustix::cmsg_space!(ScmRights(max_fds))];
    let mut anc = RecvAncillaryBuffer::new(&mut cmsg_space);

    let msg = recvmsg(socket.as_fd(), &mut iov, &mut anc, RecvFlags::empty())
        .map_err(|e| FabricError::Transport(format!("recvmsg SCM_RIGHTS: {e}")))?;
    if msg.bytes < HEADER_WIRE_LEN {
        return Err(FabricError::Transport(format!(
            "short read on cas-direct header: {} < {HEADER_WIRE_LEN}",
            msg.bytes
        )));
    }
    if msg
        .flags
        .intersects(rustix::net::ReturnFlags::CTRUNC | rustix::net::ReturnFlags::TRUNC)
    {
        return Err(FabricError::Transport(
            "SCM_RIGHTS ancillary or payload data truncated by kernel".into(),
        ));
    }

    let header = CasDirectTransferHeader::from_bytes(&wire)?;
    let mut received = Vec::new();
    for item in anc.drain() {
        if let RecvAncillaryMessage::ScmRights(fds) = item {
            for fd in fds {
                received.push(fd);
            }
        }
    }

    if received.is_empty() {
        return Err(FabricError::Transport(
            "cas-direct peer did not attach SCM_RIGHTS fds".into(),
        ));
    }

    Ok((header, received))
}

/// Implements `StatePresenter` (`CasDirect`) by materializing immutable CAS descriptors and
/// handing them off directly to peer runtimes over `AF_UNIX` `SCM_RIGHTS`.
#[derive(Debug)]
pub struct CasDirectPresenter {
    cas_root: PathBuf,
    staged: Mutex<BTreeMap<[u8; 32], StagedCasBlob>>,
}

impl CasDirectPresenter {
    pub fn new(cas_root: impl AsRef<Path>) -> FabricResult<Self> {
        let cas_root = cas_root.as_ref().to_path_buf();
        fs::create_dir_all(&cas_root)
            .map_err(|e| FabricError::Transport(format!("create cas_root: {e}")))?;
        Ok(Self {
            cas_root,
            staged: Mutex::new(BTreeMap::new()),
        })
    }

    /// Stage verified CAS content bytes to a content-addressed file ready for FD handoff.
    pub fn stage_verified_blob(
        &self,
        expected_root_hash: [u8; 32],
        bytes: &[u8],
        read_only: bool,
    ) -> FabricResult<StagedCasBlob> {
        let actual = *blake3::hash(bytes).as_bytes();
        if actual != expected_root_hash {
            return Err(FabricError::InvalidState(
                "CAS direct blob digest mismatch".into(),
            ));
        }

        let path = self
            .cas_root
            .join(format!("{}.cas", hex_prefix(&expected_root_hash)));
        if !path.exists() {
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| FabricError::Transport(format!("create CAS blob: {e}")))?;
            f.write_all(bytes)
                .map_err(|e| FabricError::Transport(format!("write CAS blob: {e}")))?;
            f.sync_all()
                .map_err(|e| FabricError::Transport(format!("sync CAS blob: {e}")))?;
        }

        let size_bytes = u64::try_from(bytes.len())
            .map_err(|_| FabricError::InvalidState("CAS blob size overflow".into()))?;
        let blob = StagedCasBlob {
            root_hash: expected_root_hash,
            backing_path: path,
            size_bytes,
            read_only,
        };
        let mut guard = self
            .staged
            .lock()
            .map_err(|_| FabricError::Transport("cas-direct lock poisoned".into()))?;
        guard.insert(expected_root_hash, blob.clone());
        Ok(blob)
    }

    /// Open a kernel descriptor for a staged CAS blob and pass it via `SCM_RIGHTS`.
    #[cfg(unix)]
    pub fn handoff_blob_fd(
        &self,
        socket: &UnixStream,
        root_hash: [u8; 32],
    ) -> FabricResult<CasDirectTransferHeader> {
        let blob = {
            let guard = self
                .staged
                .lock()
                .map_err(|_| FabricError::Transport("cas-direct lock poisoned".into()))?;
            guard
                .get(&root_hash)
                .cloned()
                .ok_or_else(|| FabricError::NotFound("staged CAS blob not found".into()))?
        };

        let file = if blob.read_only {
            File::open(&blob.backing_path)
        } else {
            OpenOptions::new()
                .read(true)
                .write(true)
                .open(&blob.backing_path)
        }
        .map_err(|e| FabricError::Transport(format!("open CAS backing fd: {e}")))?;

        let header = CasDirectTransferHeader::new(blob.root_hash, blob.size_bytes, blob.read_only);
        let fd = file.as_fd();
        send_fds_over_unix(socket, header, &[fd])?;
        Ok(header)
    }
}

#[async_trait]
impl StatePresenter for CasDirectPresenter {
    fn presenter_kind(&self) -> StatePresenterKind {
        StatePresenterKind::CasDirect
    }

    async fn present(
        &self,
        artifact: &ArtifactRoot,
        mode: StatePresenterKind,
        read_only: bool,
    ) -> FabricResult<PresentedState> {
        if mode != StatePresenterKind::CasDirect {
            return Err(FabricError::Unsupported(format!(
                "CasDirectPresenter does not serve {mode:?}"
            )));
        }

        let path = self
            .cas_root
            .join(format!("{}.cas", hex_prefix(&artifact.root_hash)));
        if !path.exists() {
            fs::write(&path, &artifact.manifest_cbor)
                .map_err(|e| FabricError::Transport(format!("materialize CAS manifest fd: {e}")))?;
        }

        let blob = StagedCasBlob {
            root_hash: artifact.root_hash,
            backing_path: path.clone(),
            size_bytes: artifact.size_bytes,
            read_only,
        };
        {
            let mut guard = self
                .staged
                .lock()
                .map_err(|_| FabricError::Transport("cas-direct lock poisoned".into()))?;
            guard.insert(artifact.root_hash, blob);
        }

        Ok(PresentedState {
            presenter_kind: StatePresenterKind::CasDirect,
            mount_or_fd_hint: format!("cas-direct:{}", path.display()),
            passed_fds_count: 1,
            read_only,
        })
    }

    async fn quiesce_mount(&self, session_id: [u8; 16]) -> FabricResult<()> {
        let mut guard = self
            .staged
            .lock()
            .map_err(|_| FabricError::Transport("cas-direct lock poisoned".into()))?;
        guard.retain(|k, _| k.get(0..16) != Some(session_id.as_slice()));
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
    #[cfg(unix)]
    use std::io::Read;

    use fabric_schema::runtime::MediaType;

    use super::*;

    #[cfg(unix)]
    #[test]
    fn scm_rights_passes_live_cas_fd_across_unix_pair() {
        let dir = tempfile::tempdir().unwrap();
        let presenter = CasDirectPresenter::new(dir.path()).unwrap();

        let payload = b"cas-direct-zero-fuse-weights-shard-0".to_vec();
        let digest = *blake3::hash(&payload).as_bytes();
        let blob = presenter
            .stage_verified_blob(digest, &payload, true)
            .unwrap();

        let (tx, rx) = UnixStream::pair().unwrap();
        let sent_header = presenter.handoff_blob_fd(&tx, blob.root_hash).unwrap();
        let (recv_header, mut fds) = recv_fds_over_unix(&rx, 4).unwrap();

        assert_eq!(sent_header, recv_header);
        assert_eq!(recv_header.root_hash, digest);
        assert!(recv_header.read_only);
        assert_eq!(fds.len(), 1);

        let mut received_file = File::from(fds.pop().unwrap());
        let mut recovered = Vec::new();
        received_file.read_to_end(&mut recovered).unwrap();
        assert_eq!(recovered, payload);
    }

    #[tokio::test]
    async fn state_presenter_presents_and_quiesces_cas_direct() {
        let dir = tempfile::tempdir().unwrap();
        let presenter = CasDirectPresenter::new(dir.path()).unwrap();

        let mut root = [0x44u8; 32];
        let session = [0x44u8; 16];
        root[0..16].copy_from_slice(&session);

        let artifact = ArtifactRoot {
            root_hash: root,
            media_type: MediaType("application/vnd.acme.weights.v1+cas".into()),
            size_bytes: 128,
            manifest_cbor: b"\xa1\x61k\x61v".to_vec(),
            boot_payload: None,
            extra: BTreeMap::new(),
        };

        let out_state = presenter
            .present(&artifact, StatePresenterKind::CasDirect, true)
            .await
            .unwrap();
        assert_eq!(out_state.presenter_kind, StatePresenterKind::CasDirect);
        assert_eq!(out_state.passed_fds_count, 1);
        assert!(out_state.read_only);
        assert!(out_state.mount_or_fd_hint.starts_with("cas-direct:"));

        presenter.quiesce_mount(session).await.unwrap();
        #[cfg(unix)]
        {
            let (tx, _rx) = UnixStream::pair().unwrap();
            let missing = presenter.handoff_blob_fd(&tx, root);
            assert!(matches!(missing, Err(FabricError::NotFound(_))));
        }
    }
}
