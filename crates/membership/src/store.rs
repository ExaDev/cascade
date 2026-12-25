//! The group records and revocations on disk, shared by every process of the node.

use std::collections::HashMap;
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::Mutex;
use wire_mesh_group::{Accepted, Freshness, GroupId, GroupStore, Record, StoreError};
use wire_mesh_kernel::adapters::NodeIdentity;
use wire_mesh_kernel::domain::RevocationStore;
use wire_mesh_kernel::ports::{Clock, Identity, KeyValueStorage};
use wire_mesh_kernel::wire::management::RevocationEntry;
use wire_mesh_kernel::wire::tokens::CoseSign1;
use wire_mesh_tokio::adapters::FsStorage;

use crate::{Import, MembershipError, NotTaken};

/// A group read from disk, with the revocations beside it.
#[derive(Clone)]
pub struct Held {
    pub freshness: Arc<Freshness>,
    pub revocations: Arc<RevocationStore>,
}

/// What was read from disk at one revision of the store.
#[derive(Default)]
struct Copy {
    revision: Vec<u8>,
    groups: HashMap<GroupId, Held>,
}

/// The store in one directory: `lock`, `revision` and the records under `store`.
pub struct Store {
    dir: PathBuf,
    clock: Arc<dyn Clock>,
    /// Lends its signature check. It signs nothing, so its key names nobody.
    verifier: Arc<dyn Identity>,
    copy: Mutex<Copy>,
}

fn failed(error: impl std::fmt::Display) -> MembershipError {
    MembershipError::Storage(error.to_string())
}

/// How a process holds the store's lock. It is released when the file is closed, also by a crash.
#[derive(Clone, Copy)]
enum Hold {
    /// To write. Creates the store's directory if it is missing.
    Alone,
    /// To read, beside other readers.
    Shared,
}

impl Store {
    pub fn new(dir: PathBuf, clock: Arc<dyn Clock>) -> Self {
        Self {
            dir,
            clock,
            verifier: Arc::new(NodeIdentity::generate_es256()),
            copy: Mutex::default(),
        }
    }

    pub fn verifier(&self) -> &dyn Identity {
        &*self.verifier
    }

    async fn lock(&self, hold: Hold) -> Result<File, MembershipError> {
        let dir = self.dir.clone();
        tokio::task::spawn_blocking(move || {
            let path = dir.join("lock");
            if matches!(hold, Hold::Alone) {
                cascade_private_fs::create_private_dir_all(&dir)?;
                cascade_private_fs::ensure_private_file(&path)?;
            }
            let file = File::options().read(true).write(true).open(path)?;
            match hold {
                Hold::Alone => file.lock()?,
                Hold::Shared => file.lock_shared()?,
            }
            Ok::<_, std::io::Error>(file)
        })
        .await
        .map_err(failed)?
        .map_err(failed)
    }

    /// The store's revision, or `None` when nothing was ever imported.
    async fn revision(&self) -> Result<Option<Vec<u8>>, MembershipError> {
        match tokio::fs::read(self.dir.join("revision")).await {
            Ok(revision) => Ok(Some(revision)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    /// Changes the revision, so that every process reads the store again. The caller holds the lock alone.
    async fn change_revision(&self) -> Result<(), MembershipError> {
        let last = self.revision().await?;
        // A revision that a crash left unreadable starts the count again at a value no reader has: readers compare revisions and never order them.
        let next = last
            .as_deref()
            .and_then(|text| std::str::from_utf8(text).ok()?.parse::<u128>().ok())
            .map_or_else(|| u128::from(self.clock.now_unix_ms()) << 64, |n| n + 1);
        let path = self.dir.join("revision");
        tokio::task::spawn_blocking(move || {
            cascade_private_fs::write_private_file(&path, next.to_string().as_bytes())
        })
        .await
        .map_err(failed)?
        .map_err(failed)
    }

    fn storage(&self) -> Arc<dyn KeyValueStorage> {
        Arc::new(FsStorage::new(self.dir.join("store")))
    }

    async fn open(&self, id: GroupId) -> Result<Option<Held>, MembershipError> {
        let Some(group) = GroupStore::open(self.storage(), Arc::clone(&self.verifier), id)
            .await
            .map_err(failed)?
        else {
            return Ok(None);
        };
        self.held(group).await.map(Some)
    }

    async fn held(&self, group: GroupStore) -> Result<Held, MembershipError> {
        Ok(Held {
            freshness: Arc::new(
                Freshness::open(Arc::new(group), Arc::clone(&self.clock))
                    .await
                    .map_err(failed)?,
            ),
            revocations: Arc::new(
                RevocationStore::load(self.storage(), &*self.verifier)
                    .await
                    .map_err(failed)?,
            ),
        })
    }

    /// The group as it is on disk now, or `None` when it was never imported.
    pub async fn group(&self, id: GroupId) -> Result<Option<Held>, MembershipError> {
        let mut copy = self.copy.lock().await;
        let Some(revision) = self.revision().await? else {
            return Ok(None);
        };
        if copy.revision == revision
            && let Some(held) = copy.groups.get(&id)
        {
            return Ok(Some(held.clone()));
        }
        let _shared = self.lock(Hold::Shared).await?;
        // An import may have finished while this waited for the lock.
        let revision = self.revision().await?.unwrap_or_default();
        if copy.revision != revision {
            *copy = Copy {
                revision,
                groups: HashMap::new(),
            };
        }
        let held = self.open(id).await?;
        if let Some(held) = &held {
            copy.groups.insert(id, held.clone());
        }
        Ok(held)
    }

    /// Takes what `import` holds into the group `id`, and returns how many entries were new and which were not taken.
    pub async fn import(
        &self,
        id: GroupId,
        import: &Import,
    ) -> Result<(usize, Vec<NotTaken>), MembershipError> {
        let _alone = self.lock(Hold::Alone).await?;
        // Before the first write, so that a crash in between leaves no reader with a copy it takes for the present one.
        self.change_revision().await?;
        let held = match self.open(id).await? {
            Some(held) => held,
            None => self.found(id, import).await?,
        };
        let mut new = 0;
        let mut not_taken = Vec::new();
        let mut settle = |list, index, outcome: Result<bool, String>| match outcome {
            Ok(was_new) => new += usize::from(was_new),
            Err(reason) => not_taken.push(NotTaken {
                list,
                index,
                reason,
            }),
        };
        let changed = |accepted: Accepted| accepted != Accepted::Known;
        let store = held.freshness.store();
        let outcomes = store.accept_all(&import.records).await.map_err(failed)?;
        for (index, outcome) in outcomes.into_iter().enumerate() {
            settle(
                "records",
                index,
                outcome.map(changed).map_err(|error| error.to_string()),
            );
        }
        for (index, encoded) in import.signer_records.iter().enumerate() {
            let outcome = held.freshness.accept(encoded).await;
            settle(
                "signer_records",
                index,
                outcome.map(changed).map_err(|error| error.to_string()),
            );
        }
        for (index, encoded) in import.revocations.iter().enumerate() {
            let outcome = match CoseSign1::decode_bytes(encoded).map(RevocationEntry) {
                Ok(entry) if held.revocations.entries().await.contains(&entry) => Ok(false),
                Ok(entry) => held
                    .revocations
                    .admit_and_persist(&*self.verifier, entry)
                    .await
                    .map(|()| true)
                    .map_err(|error| error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            settle("revocations", index, outcome);
        }
        Ok((new, not_taken))
    }

    async fn found(&self, id: GroupId, import: &Import) -> Result<Held, MembershipError> {
        // A group is named by the hash of its founding record.
        let founding = import
            .records
            .iter()
            .filter_map(|encoded| Record::decode(encoded).ok())
            .find(|record| record.hash().0 == id.0)
            .ok_or_else(|| MembershipError::Unfounded(id.to_string()))?;
        let group = GroupStore::found(self.storage(), Arc::clone(&self.verifier), id, founding)
            .await
            .map_err(|error| match error {
                StoreError::Refused(refusal) => MembershipError::Founding(refusal.to_string()),
                other => failed(other),
            })?;
        self.held(group).await
    }
}
