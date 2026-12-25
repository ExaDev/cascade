//! A wire-mesh group of one admin, who is also its one freshness signer, on a clock the test moves. It hands over what it signed as the bytes a node imports.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use cascade_membership::Import;
use wire_mesh_group::{
    Admin, AdminClaims, Claims, Freshness, GroupStore, Record, Signer, SignerRecord, Terms,
};
use wire_mesh_kernel::adapters::{MemoryStorage, NodeIdentity};
use wire_mesh_kernel::domain::device_id_from_hex;
use wire_mesh_kernel::ports::{Clock, Identity};

/// How long a statement lasts.
pub const WINDOW: Duration = Duration::from_hours(1);

/// A clock that stands still until a test moves it.
pub struct ManualClock(AtomicU64);

impl ManualClock {
    pub fn new() -> Arc<Self> {
        let now = chrono::Utc::now().timestamp_millis();
        Arc::new(Self(AtomicU64::new(u64::try_from(now).unwrap())))
    }

    pub fn advance(&self, by: Duration) {
        let by = u64::try_from(by.as_millis()).unwrap();
        self.0.fetch_add(by, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_unix_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

pub struct Pool {
    admin: Admin,
    signer: Signer,
    store: Arc<GroupStore>,
    freshness: Arc<Freshness>,
}

fn records(records: &[&Record]) -> Import {
    Import {
        records: records.iter().map(|record| record.encode()).collect(),
        ..Import::default()
    }
}

impl Pool {
    pub async fn new(clock: Arc<ManualClock>) -> Self {
        let key: Arc<dyn Identity> = Arc::new(NodeIdentity::generate_ed25519());
        let terms = Terms::new([key.identity_key().clone()], 1, [*key.device_id()]);
        let founding = Record::sign(&*key, Claims::Admin(AdminClaims::founding([3; 16], terms)))
            .await
            .unwrap();
        let store = Arc::new(
            GroupStore::found(
                Arc::new(MemoryStorage::new()),
                Arc::clone(&key),
                founding.group(),
                founding,
            )
            .await
            .unwrap(),
        );
        let freshness = Arc::new(Freshness::open(Arc::clone(&store), clock).await.unwrap());
        Self {
            admin: Admin::new(Arc::clone(&key), Arc::clone(&store)),
            signer: Signer::new(key, Arc::clone(&freshness), WINDOW),
            store,
            freshness,
        }
    }

    /// The group's id as a node is given it.
    pub async fn id(&self) -> String {
        self.store.group().await.id().to_string()
    }

    /// Every record there is, with no statement about them.
    pub async fn records(&self) -> Import {
        records(&self.store.group().await.records())
    }

    /// Admits the member with this wire-mesh id, undoing every removal of it. The record alone says nothing of being the last.
    pub async fn admit(&self, member: &str) -> Import {
        let member = device_id_from_hex(member).unwrap();
        let removals = self.store.group().await.removals_of(&member);
        records(&[&self.admin.admit(member, &removals).await.unwrap()])
    }

    /// Removes the member with this wire-mesh id.
    pub async fn remove(&self, member: &str) -> Import {
        let member = device_id_from_hex(member).unwrap();
        records(&[&self.admin.remove(member).await.unwrap()])
    }

    /// A new statement that the records there are now are the last.
    pub async fn statement(&self) -> Import {
        let claims = self.signer.propose().await.unwrap();
        let statement: SignerRecord = self.signer.sign(&claims).await.unwrap();
        Import {
            signer_records: vec![statement.encode()],
            ..Import::default()
        }
    }
}
