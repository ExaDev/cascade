//! A store in a temporary directory, and volumes and leases for it.

use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

use cascade_leasefs::LocalCasLeaseStore;
use cascade_presenter_nfs::cas::presenter::{NfsStatePresenter, VolumeTerms};
use cascade_presenter_nfs::host_adoption::SharedAccess;
use fabric_schema::clock::{BootTime, LeaseTimingPolicy};
use fabric_schema::identity::HostId;
use fabric_schema::lease::{Digest32, FencingToken, LeaseRecord, TargetKind};
use fabric_schema::runtime::{ArtifactRoot, MediaType, StatePresenterKind};
use fabric_traits::CasLeaseStore;
use tempfile::TempDir;
use tokio::runtime::Runtime;

/// The longest lease that the store of a test takes, in milliseconds. No test runs for as long.
pub const LEASE_MS: u64 = 3_600_000;

/// A lease that holds for `ttl_ms` from now.
pub fn lease(id: u8, ttl_ms: u64) -> LeaseRecord {
    let now = BootTime::now();
    let deadline = now.saturating_add_ms(ttl_ms);
    LeaseRecord {
        lease_id: [id; 16],
        target_kind: TargetKind::Volume,
        owner_host_id: HostId([1; 32]),
        membership_epoch: 1,
        lease_ttl_ms: LEASE_MS,
        fencing_token: FencingToken::new(1, 1),
        issued_at_boot: now,
        deadline_boot: deadline,
        local_epoch_e_expiry_ms: deadline.as_millis(),
        extra: BTreeMap::new(),
    }
}

pub fn held(id: u8) -> LeaseRecord {
    lease(id, LEASE_MS)
}

pub struct Fixture {
    pub directory: TempDir,
    pub runtime: Runtime,
    pub store: Arc<LocalCasLeaseStore>,
}

impl Fixture {
    pub fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let policy = LeaseTimingPolicy {
            t_max_ms: LEASE_MS,
            ..LeaseTimingPolicy::default()
        };
        let store = LocalCasLeaseStore::open(directory.path().join("store"), policy).unwrap();
        Self {
            directory,
            runtime: Runtime::new().unwrap(),
            store: Arc::new(store),
        }
    }

    /// The root of a snapshot that has `files`, whose names are paths below the root.
    pub fn snapshot(&self, files: &[(&str, &[u8])]) -> Digest32 {
        let source = tempfile::tempdir().unwrap();
        for (path, content) in files {
            let path = source.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        self.runtime
            .block_on(self.store.ingest_tree(source.path()))
            .unwrap()
    }

    /// `lease` with a fence above those that the store has seen, as whoever grants the lease gives it.
    pub fn renewed(&self, mut lease: LeaseRecord) -> LeaseRecord {
        lease.fencing_token = FencingToken::new(2 + self.epoch(), 1);
        lease
    }

    pub fn epoch(&self) -> u64 {
        self.runtime
            .block_on(self.store.latest_fsync_epoch())
            .unwrap()
    }
}

pub fn artifact(root: Digest32, media_type: &str) -> ArtifactRoot {
    ArtifactRoot {
        root_hash: root.0,
        media_type: MediaType(media_type.into()),
        size_bytes: 0,
        manifest_cbor: Vec::new(),
        boot_payload: None,
        extra: BTreeMap::new(),
    }
}

pub fn terms(lease: Option<LeaseRecord>) -> VolumeTerms {
    VolumeTerms {
        access: SharedAccess::default(),
        lease,
        mount_point: None,
    }
}

pub fn presenter(fixture: &Fixture) -> NfsStatePresenter {
    NfsStatePresenter::new(fixture.store.clone(), fixture.directory.path().join("nfs"))
}

pub const MODE: StatePresenterKind = StatePresenterKind::PosixFuse;
