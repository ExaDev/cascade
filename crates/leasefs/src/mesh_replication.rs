//! Multi-peer `CasLeaseStore` chunk and `WAL` replication over `wire-mesh-tokio`.
//!
//! Uses mutually authenticated `Ed25519`-signed `ClusterRpcNode` channels to replicate
//! `BLAKE3`-verified `4 KB` chunks and systematic Cauchy Reed-Solomon `WAL` stripes
//! across peer nodes with fastest-`k` hedged reconstruction.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use ed25519_dalek::{SigningKey, VerifyingKey};
use fabric_schema::clock::LeaseTimingPolicy;
use fabric_schema::identity::HostId;
use fabric_schema::lease::{Digest32, FencingToken};
use fabric_traits::{FabricError, FabricResult};
use minicbor::{Decode, Encode};
use wire_mesh_tokio::cluster_rpc::{
    ClusterRpcEnvelope, ClusterRpcHandler, ClusterRpcNode, ClusterRpcOp,
};

use crate::LocalCasLeaseStore;
use crate::distributed::{WalStripeCommit, encode_cauchy_rs, reconstruct_cauchy_rs};

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct ChunkPutPayload {
    #[n(1)]
    digest: Digest32,
    #[cbor(n(2), with = "minicbor::bytes")]
    data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct ChunkGetPayload {
    #[n(1)]
    digest: Digest32,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct WalShardPutPayload {
    #[cbor(n(1), with = "minicbor::bytes")]
    stripe_id: [u8; 16],
    #[n(2)]
    shard_idx: u32,
    #[n(3)]
    expected_digest: Digest32,
    #[cbor(n(4), with = "minicbor::bytes")]
    data: Vec<u8>,
}

/// RPC handler binding incoming `wire-mesh-tokio` chunk/`WAL` frames to a [`LocalCasLeaseStore`].
#[derive(Debug)]
struct CasReplicationHandler {
    store: Arc<LocalCasLeaseStore>,
}

#[async_trait]
impl ClusterRpcHandler for CasReplicationHandler {
    async fn handle_rpc(&self, env: ClusterRpcEnvelope) -> FabricResult<(ClusterRpcOp, Vec<u8>)> {
        match env.op {
            ClusterRpcOp::CasPutChunk => {
                let req: ChunkPutPayload = minicbor::decode(&env.payload).map_err(|e| {
                    FabricError::InvalidState(format!("decode CasPutChunk payload: {e}"))
                })?;
                let stored = self.store.put_chunk_verified(req.digest, &req.data)?;
                Ok((ClusterRpcOp::CasPutChunk, stored.0.to_vec()))
            }
            ClusterRpcOp::CasGetChunk => {
                let req: ChunkGetPayload = minicbor::decode(&env.payload).map_err(|e| {
                    FabricError::InvalidState(format!("decode CasGetChunk payload: {e}"))
                })?;
                let bytes = self.store.get_chunk_verified(req.digest)?;
                Ok((ClusterRpcOp::CasGetChunk, bytes))
            }
            ClusterRpcOp::CasWalReplicate => {
                let req: WalShardPutPayload = minicbor::decode(&env.payload).map_err(|e| {
                    FabricError::InvalidState(format!("decode CasWalReplicate payload: {e}"))
                })?;
                let shard_idx = usize::try_from(req.shard_idx).map_err(|_| {
                    FabricError::InvalidState("wal shard index conversion overflow".into())
                })?;
                let stored = self.store.store_wal_shard(
                    req.stripe_id,
                    shard_idx,
                    req.expected_digest,
                    &req.data,
                )?;
                Ok((ClusterRpcOp::CasWalReplicate, stored.0.to_vec()))
            }
            other => Err(FabricError::Unsupported(format!(
                "unsupported CAS replication op: {other:?}"
            ))),
        }
    }
}

/// Live peer-mesh `CAS` and `WAL` replication node over `wire-mesh-tokio`.
#[derive(Debug)]
pub struct MeshCasPeerNode {
    store: Arc<LocalCasLeaseStore>,
    rpc: ClusterRpcNode,
}

impl MeshCasPeerNode {
    /// Start an authenticated `ClusterRpcNode` and bind its replication handler to a [`LocalCasLeaseStore`].
    pub async fn start(
        cas_dir: impl AsRef<Path>,
        wal_rpc_dir: impl AsRef<Path>,
        signing_key: SigningKey,
        local_host_id: HostId,
        tcp_bind: SocketAddr,
        policy: LeaseTimingPolicy,
    ) -> FabricResult<Self> {
        let store = Arc::new(LocalCasLeaseStore::open(cas_dir, policy)?);
        let handler: Arc<dyn ClusterRpcHandler> = Arc::new(CasReplicationHandler {
            store: Arc::clone(&store),
        });
        let rpc = ClusterRpcNode::bind(
            wal_rpc_dir,
            signing_key,
            local_host_id,
            tcp_bind,
            None,
            Some(handler),
        )
        .await?;
        Ok(Self { store, rpc })
    }

    /// Return this node's [`HostId`].
    #[must_use]
    pub fn host_id(&self) -> HostId {
        self.rpc.local_host_id()
    }

    /// Return this node's `Ed25519` verifying key.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        self.rpc.verifying_key()
    }

    /// Return the bound peer `TCP` socket address.
    #[must_use]
    pub fn tcp_addr(&self) -> SocketAddr {
        self.rpc.tcp_addr()
    }

    /// Access the underlying local `CAS` lease store.
    #[must_use]
    pub const fn store(&self) -> &Arc<LocalCasLeaseStore> {
        &self.store
    }

    /// Access the underlying `wire-mesh-tokio` `ClusterRpcNode`.
    #[must_use]
    pub const fn rpc(&self) -> &ClusterRpcNode {
        &self.rpc
    }

    /// Register a trusted peer identity and address without yet initiating the handshake.
    pub async fn register_peer(&self, peer_id: HostId, vk: VerifyingKey, addr: SocketAddr) {
        self.rpc.register_peer(peer_id, vk, addr).await;
    }

    /// Perform mutual challenge-response authentication against an already registered peer.
    pub async fn authenticate_peer(&self, peer_id: HostId) -> FabricResult<()> {
        self.rpc.authenticate_peer(peer_id).await
    }

    /// Register a trusted peer identity and complete mutual challenge-response authentication.
    pub async fn register_and_auth_peer(
        &self,
        peer_id: HostId,
        vk: VerifyingKey,
        addr: SocketAddr,
    ) -> FabricResult<()> {
        self.rpc.register_peer(peer_id, vk, addr).await;
        self.rpc.authenticate_peer(peer_id).await
    }

    /// Stop background `TCP` accept loops for this replication node.
    pub fn shutdown(&self) {
        self.rpc.shutdown();
    }

    /// Persist a verified chunk locally and replicate across `peers`, enforcing `min_acks`.
    pub async fn replicate_chunk(
        &self,
        data: &[u8],
        peers: &[HostId],
        min_acks: usize,
    ) -> FabricResult<Digest32> {
        let digest = self.store.put_chunk_raw(data)?;
        let req = ChunkPutPayload {
            digest,
            data: data.to_vec(),
        };
        let payload = minicbor::to_vec(&req)
            .map_err(|e| FabricError::InvalidState(format!("encode CasPutChunk: {e}")))?;

        let mut acks: usize = 1;
        for &peer_id in peers {
            if let Ok(resp) = self
                .rpc
                .call_peer(peer_id, ClusterRpcOp::CasPutChunk, payload.clone())
                .await
                && resp.payload.as_slice() == digest.0.as_slice()
            {
                acks = acks.saturating_add(1);
            }
        }
        if acks < min_acks {
            return Err(FabricError::Transport(format!(
                "chunk replication quorum unmet: acks={acks} < min_acks={min_acks}"
            )));
        }
        Ok(digest)
    }

    /// Fetch a chunk locally or from the first responsive peer whose bytes pass `BLAKE3` verification.
    pub async fn fetch_chunk_hedged(
        &self,
        digest: Digest32,
        peers: &[HostId],
    ) -> FabricResult<Vec<u8>> {
        if let Ok(local) = self.store.get_chunk_verified(digest) {
            return Ok(local);
        }
        let payload = minicbor::to_vec(ChunkGetPayload { digest })
            .map_err(|e| FabricError::InvalidState(format!("encode CasGetChunk: {e}")))?;
        for &peer_id in peers {
            if let Ok(resp) = self
                .rpc
                .call_peer(peer_id, ClusterRpcOp::CasGetChunk, payload.clone())
                .await
                && *blake3::hash(&resp.payload).as_bytes() == digest.0
            {
                return Ok(resp.payload);
            }
        }
        Err(FabricError::NotFound(format!(
            "chunk {} unavailable or corrupted across all peers",
            crate::encode_hex(&digest.0)
        )))
    }

    /// Erase-code `data` into `(k, m)` Cauchy `RS` shards and commit across `self + peers` with `1+m` durability.
    pub async fn replicate_wal_stripe(
        &self,
        stripe_id: [u8; 16],
        data: &[u8],
        k: usize,
        m: usize,
        peers: &[HostId],
        fence: FencingToken,
    ) -> FabricResult<WalStripeCommit> {
        let total = k.saturating_add(m);
        let mut placement = Vec::with_capacity(peers.len().saturating_add(1));
        placement.push(self.host_id());
        for &p in peers {
            if p != self.host_id() && !placement.contains(&p) {
                placement.push(p);
            }
        }
        if placement.len() < total {
            return Err(FabricError::Denied(format!(
                "insufficient peers {} for Cauchy RS ({k}, {m})",
                placement.len()
            )));
        }
        placement.truncate(total);

        let shards = encode_cauchy_rs(data, k, m)?;
        let shard_digests: Vec<Digest32> = shards
            .iter()
            .map(|s| Digest32(*blake3::hash(s).as_bytes()))
            .collect();

        let local_id = self.host_id();
        let mut acks: usize = 0;
        for (idx, ((&host_id, shard_bytes), &expected_digest)) in placement
            .iter()
            .zip(shards)
            .zip(shard_digests.iter())
            .enumerate()
        {
            if host_id == local_id {
                self.store
                    .store_wal_shard(stripe_id, idx, expected_digest, &shard_bytes)?;
                acks = acks.saturating_add(1);
            } else {
                let idx_u32 = u32::try_from(idx)
                    .map_err(|_| FabricError::InvalidState("wal shard_idx overflows u32".into()))?;
                let req = WalShardPutPayload {
                    stripe_id,
                    shard_idx: idx_u32,
                    expected_digest,
                    data: shard_bytes,
                };
                let payload = minicbor::to_vec(&req).map_err(|e| {
                    FabricError::InvalidState(format!("encode CasWalReplicate: {e}"))
                })?;
                if let Ok(resp) = self
                    .rpc
                    .call_peer(host_id, ClusterRpcOp::CasWalReplicate, payload)
                    .await
                    && resp.payload.as_slice() == expected_digest.0.as_slice()
                {
                    acks = acks.saturating_add(1);
                }
            }
        }

        let wal_quorum = m.saturating_add(1);
        if acks < wal_quorum {
            return Err(FabricError::Transport(format!(
                "1+m WAL stripe quorum unmet: acks={acks} < required={wal_quorum}"
            )));
        }

        let stripe_summary = blake3::hash(data).as_bytes().to_vec();
        let _ = self
            .rpc
            .append_quorum_entry(
                format!("wal:stripe:{}", crate::encode_hex(&stripe_id)),
                stripe_summary,
            )
            .await;

        Ok(WalStripeCommit {
            stripe_id,
            k,
            m,
            orig_len: data.len(),
            placement,
            shard_digests,
            fencing_token: fence,
        })
    }

    /// Fetch at least `k` `BLAKE3`-verified shards across `commit.placement` and reconstruct exact bytes.
    pub async fn fetch_wal_stripe_hedged(&self, commit: &WalStripeCommit) -> FabricResult<Vec<u8>> {
        let total = commit.k.saturating_add(commit.m);
        let mut gathered: Vec<Option<Vec<u8>>> = vec![None; total];
        let mut valid_count: usize = 0;
        let local_id = self.host_id();

        for (idx, (&host_id, &expected_digest)) in commit
            .placement
            .iter()
            .zip(commit.shard_digests.iter())
            .enumerate()
        {
            if valid_count >= commit.k {
                break;
            }
            let fetched = if host_id == local_id {
                self.store.get_chunk_verified(expected_digest).ok()
            } else {
                let req = minicbor::to_vec(ChunkGetPayload {
                    digest: expected_digest,
                })
                .map_err(|e| FabricError::InvalidState(format!("encode CasGetChunk: {e}")))?;
                match self
                    .rpc
                    .call_peer(host_id, ClusterRpcOp::CasGetChunk, req)
                    .await
                {
                    Ok(resp) if *blake3::hash(&resp.payload).as_bytes() == expected_digest.0 => {
                        Some(resp.payload)
                    }
                    _ => None,
                }
            };
            if let Some(bytes) = fetched
                && let Some(slot) = gathered.get_mut(idx)
            {
                *slot = Some(bytes);
                valid_count = valid_count.saturating_add(1);
            }
        }

        reconstruct_cauchy_rs(&gathered, commit.k, commit.m, commit.orig_len)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
mod tests {
    use std::fs;
    use std::net::{IpAddr, Ipv4Addr};

    use super::*;
    use crate::durability::DurabilityBackend;

    fn make_host_and_key(seed: u8) -> (HostId, SigningKey) {
        let sk = SigningKey::from_bytes(&[seed; 32]);
        let pk = sk.verifying_key().to_bytes();
        let host = HostId(*blake3::hash(&pk).as_bytes());
        (host, sk)
    }

    async fn spin_three_nodes(tmp: &Path) -> (MeshCasPeerNode, MeshCasPeerNode, MeshCasPeerNode) {
        let (h1, sk1) = make_host_and_key(0x11);
        let (h2, sk2) = make_host_and_key(0x22);
        let (h3, sk3) = make_host_and_key(0x33);
        let bind = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
        let policy = LeaseTimingPolicy::default();

        let n1 = MeshCasPeerNode::start(
            tmp.join("n1/cas"),
            tmp.join("n1/rpc"),
            sk1,
            h1,
            bind,
            policy,
        )
        .await
        .unwrap();
        let n2 = MeshCasPeerNode::start(
            tmp.join("n2/cas"),
            tmp.join("n2/rpc"),
            sk2,
            h2,
            bind,
            policy,
        )
        .await
        .unwrap();
        let n3 = MeshCasPeerNode::start(
            tmp.join("n3/cas"),
            tmp.join("n3/rpc"),
            sk3,
            h3,
            bind,
            policy,
        )
        .await
        .unwrap();

        let all = [
            (n1.host_id(), n1.verifying_key(), n1.tcp_addr()),
            (n2.host_id(), n2.verifying_key(), n2.tcp_addr()),
            (n3.host_id(), n3.verifying_key(), n3.tcp_addr()),
        ];
        for (pid, vk, addr) in all {
            if pid != n1.host_id() {
                n1.register_peer(pid, vk, addr).await;
            }
            if pid != n2.host_id() {
                n2.register_peer(pid, vk, addr).await;
            }
            if pid != n3.host_id() {
                n3.register_peer(pid, vk, addr).await;
            }
        }
        for (pid, _, _) in all {
            if pid != n1.host_id() {
                n1.authenticate_peer(pid).await.unwrap();
            }
            if pid != n2.host_id() {
                n2.authenticate_peer(pid).await.unwrap();
            }
            if pid != n3.host_id() {
                n3.authenticate_peer(pid).await.unwrap();
            }
        }
        (n1, n2, n3)
    }

    #[tokio::test]
    async fn mesh_three_peer_chunk_replication_recovery_and_tamper_rejection() {
        let dir = tempfile::tempdir().unwrap();
        let (n1, n2, n3) = spin_three_nodes(dir.path()).await;

        #[cfg(target_os = "macos")]
        assert_eq!(
            n1.store().durability_backend(),
            DurabilityBackend::ApfsFullFsync
        );
        #[cfg(all(unix, not(target_os = "macos")))]
        assert_eq!(
            n1.store().durability_backend(),
            DurabilityBackend::PosixFsync
        );
        #[cfg(not(unix))]
        assert_eq!(
            n1.store().durability_backend(),
            DurabilityBackend::StandardSyncAll
        );

        let data = vec![0x5Au8; 4096];
        let peers = [n2.host_id(), n3.host_id()];
        let digest = n1.replicate_chunk(&data, &peers, 3).await.unwrap();

        assert_eq!(n2.store().get_chunk_verified(digest).unwrap(), data);
        assert_eq!(n3.store().get_chunk_verified(digest).unwrap(), data);

        // Delete local chunk on n1 and recover seamlessly over authenticated peer RPC.
        let chunk_file = dir
            .path()
            .join("n1/cas/chunks")
            .join(format!("{}.blk", crate::encode_hex(&digest.0)));
        fs::remove_file(&chunk_file).unwrap();
        let recovered = n1.fetch_chunk_hedged(digest, &peers).await.unwrap();
        assert_eq!(recovered, data);

        // Sending mismatched digest/payload on CasPutChunk fails closed with FabricError::Denied.
        let bad_payload = minicbor::to_vec(&ChunkPutPayload {
            digest,
            data: vec![0xFFu8; 64],
        })
        .unwrap();
        let err = n1
            .rpc()
            .call_peer(n2.host_id(), ClusterRpcOp::CasPutChunk, bad_payload)
            .await
            .unwrap_err();
        assert!(matches!(err, FabricError::Denied(_)));

        n1.shutdown();
        n2.shutdown();
        n3.shutdown();
    }

    #[tokio::test]
    async fn mesh_three_peer_cauchy_wal_stripe_degraded_recovery_and_quorum_gate() {
        let dir = tempfile::tempdir().unwrap();
        let (n1, n2, n3) = spin_three_nodes(dir.path()).await;

        let payload: Vec<u8> = (0..10_240usize)
            .map(|i| u8::try_from(i % 251).unwrap())
            .collect();
        let stripe_id = [0xA7u8; 16];
        let peers = [n2.host_id(), n3.host_id()];

        let commit = n1
            .replicate_wal_stripe(stripe_id, &payload, 2, 1, &peers, FencingToken::new(1, 1))
            .await
            .unwrap();
        assert_eq!(commit.placement.len(), 3);
        assert!(
            !n1.store()
                .load_wal_shard(stripe_id, 0, commit.shard_digests[0])
                .unwrap()
                .is_empty()
        );
        assert!(
            !n2.store()
                .load_wal_shard(stripe_id, 1, commit.shard_digests[1])
                .unwrap()
                .is_empty()
        );
        assert!(
            !n3.store()
                .load_wal_shard(stripe_id, 2, commit.shard_digests[2])
                .unwrap()
                .is_empty()
        );

        // Shut down n3 and prove hedged k=2 Cauchy RS reconstruction succeeds from n1 + n2.
        n3.shutdown();
        let reconstructed = n1.fetch_wal_stripe_hedged(&commit).await.unwrap();
        assert_eq!(reconstructed, payload);

        // Shut down n2 as well -> only 1 node up < 1+m (2) fails closed.
        n2.shutdown();
        let err = n1
            .replicate_wal_stripe(
                [0xB8u8; 16],
                &payload,
                2,
                1,
                &peers,
                FencingToken::new(1, 2),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FabricError::Transport(_)));

        n1.shutdown();
    }
}
