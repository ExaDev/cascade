//! A shared tree held in memory, for tests: versions are a counter, every call is counted, and a test can edit, delete, list stale or refuse conditional deletes as another device or a backend would.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use cascade_config::Conflicts;
use cascade_engine::commit::{CommitError, ContentVersion, Precondition};

use crate::tree::{Fetched, Listed, SharedTree};

#[derive(Debug, Default)]
pub struct Calls {
    pub list: AtomicU64,
    pub version: AtomicU64,
    pub read: AtomicU64,
    pub commit: AtomicU64,
    pub delete: AtomicU64,
}

impl Calls {
    pub fn total(&self) -> u64 {
        [
            &self.list,
            &self.version,
            &self.read,
            &self.commit,
            &self.delete,
        ]
        .iter()
        .map(|count| count.load(Ordering::Relaxed))
        .sum()
    }

    pub fn get(count: &AtomicU64) -> u64 {
        count.load(Ordering::Relaxed)
    }
}

type Hook = Box<dyn FnOnce() + Send>;

pub struct MemoryTree {
    pub files: Mutex<BTreeMap<String, (Vec<u8>, u64)>>,
    pub next: AtomicU64,
    pub stale_listing: Mutex<Option<Vec<Listed>>>,
    pub during_commit: Mutex<Option<Hook>>,
    pub during_read: Mutex<Option<Hook>>,
    pub calls: Calls,
    pub deletes_supported: bool,
    pub conflicts: Conflicts,
}

impl std::fmt::Debug for MemoryTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemoryTree").finish_non_exhaustive()
    }
}

impl Default for MemoryTree {
    fn default() -> Self {
        Self {
            files: Mutex::new(BTreeMap::new()),
            next: AtomicU64::new(1),
            stale_listing: Mutex::new(None),
            during_commit: Mutex::new(None),
            during_read: Mutex::new(None),
            calls: Calls::default(),
            deletes_supported: true,
            conflicts: Conflicts::Fork,
        }
    }
}

fn version(number: u64) -> ContentVersion {
    ContentVersion::new(format!("v{number}"))
}

fn fingerprint(data: &[u8], number: u64) -> String {
    format!("{}:{number}", data.len())
}

impl MemoryTree {
    /// Another device writes `data` at `path`.
    pub fn put(&self, path: &str, data: &[u8]) {
        let number = self.next.fetch_add(1, Ordering::Relaxed);
        self.files
            .lock()
            .unwrap()
            .insert(path.to_owned(), (data.to_vec(), number));
    }

    /// Another device deletes `path`.
    pub fn remove(&self, path: &str) {
        self.files.lock().unwrap().remove(path);
    }

    pub fn get(&self, path: &str) -> Option<Vec<u8>> {
        self.files
            .lock()
            .unwrap()
            .get(path)
            .map(|(data, _)| data.clone())
    }

    /// Every path and its bytes.
    pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        self.files
            .lock()
            .unwrap()
            .iter()
            .map(|(path, (data, _))| (path.clone(), data.clone()))
            .collect()
    }

    /// The next listing returns what the tree held now, whatever happens before it is asked for: a listing that lags behind the tree.
    pub fn freeze_next_listing(&self) {
        let listing = self.listing();
        *self.stale_listing.lock().unwrap() = Some(listing);
    }

    /// Run `hook` inside the next commit, before it lands: something else acting while the pass commits.
    pub fn during_next_commit(&self, hook: impl FnOnce() + Send + 'static) {
        *self.during_commit.lock().unwrap() = Some(Box::new(hook));
    }

    /// Run `hook` inside the next read, after the content is taken.
    pub fn during_next_read(&self, hook: impl FnOnce() + Send + 'static) {
        *self.during_read.lock().unwrap() = Some(Box::new(hook));
    }

    fn listing(&self) -> Vec<Listed> {
        self.files
            .lock()
            .unwrap()
            .iter()
            .map(|(path, (data, number))| Listed {
                path: path.clone(),
                fingerprint: fingerprint(data, *number),
            })
            .collect()
    }
}

#[async_trait::async_trait]
impl SharedTree for MemoryTree {
    async fn list(&self) -> anyhow::Result<Vec<Listed>> {
        self.calls.list.fetch_add(1, Ordering::Relaxed);
        let stale = self.stale_listing.lock().unwrap().take();
        if let Some(stale) = stale {
            return Ok(stale);
        }
        Ok(self.listing())
    }

    async fn version(&self, path: &str) -> anyhow::Result<Option<ContentVersion>> {
        self.calls.version.fetch_add(1, Ordering::Relaxed);
        Ok(self
            .files
            .lock()
            .unwrap()
            .get(path)
            .map(|(_, number)| version(*number)))
    }

    async fn read(&self, path: &str) -> anyhow::Result<Option<Fetched>> {
        self.calls.read.fetch_add(1, Ordering::Relaxed);
        let fetched = self
            .files
            .lock()
            .unwrap()
            .get(path)
            .map(|(data, number)| Fetched {
                data: data.clone(),
                version: version(*number),
            });
        let hook = self.during_read.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        Ok(fetched)
    }

    async fn commit(
        &self,
        path: &str,
        data: &[u8],
        precondition: Precondition,
    ) -> anyhow::Result<ContentVersion> {
        self.calls.commit.fetch_add(1, Ordering::Relaxed);
        let hook = self.during_commit.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        let mut files = self.files.lock().unwrap();
        let actual = files.get(path).map(|(_, number)| version(*number));
        let holds = match &precondition {
            Precondition::CreateIfAbsent => actual.is_none(),
            Precondition::ReplaceIfVersion(expected) => actual.as_ref() == Some(expected),
        };
        if !holds {
            return Err(CommitError::PreconditionFailed {
                path: path.into(),
                expected: match precondition {
                    Precondition::CreateIfAbsent => None,
                    Precondition::ReplaceIfVersion(expected) => Some(expected),
                },
                actual,
            }
            .into());
        }
        let number = self.next.fetch_add(1, Ordering::Relaxed);
        files.insert(path.to_owned(), (data.to_vec(), number));
        Ok(version(number))
    }

    async fn delete(&self, path: &str, expected: &ContentVersion) -> anyhow::Result<()> {
        self.calls.delete.fetch_add(1, Ordering::Relaxed);
        if !self.deletes_supported {
            return Err(CommitError::Unsupported {
                backend: "memory".to_owned(),
                operation: "conditional delete",
            }
            .into());
        }
        let mut files = self.files.lock().unwrap();
        let actual = files.get(path).map(|(_, number)| version(*number));
        if actual.as_ref() != Some(expected) {
            return Err(CommitError::PreconditionFailed {
                path: path.into(),
                expected: Some(expected.clone()),
                actual,
            }
            .into());
        }
        files.remove(path);
        Ok(())
    }

    async fn conflicts(&self, _path: &str) -> anyhow::Result<Conflicts> {
        Ok(self.conflicts)
    }
}
