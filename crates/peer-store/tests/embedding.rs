#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::missing_panics_doc
)]
//! The store inside an application that has an identity, rules and a transport of its own, which are the only way to it.

use async_trait::async_trait;
use cascade_peer_store::{
    Admission, Fault, Hash, Holder, HolderError, Kept, Owner, OwnerError, Peers, Reachable,
    Reference, Refusal, Service, StoreError, content::BLOB_BYTES,
};
use std::{
    collections::{BTreeMap, HashSet},
    num::NonZeroU32,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
};
use tempfile::TempDir;

const OWNER: &str = "OWNER";
const FRIEND: &str = "FRIEND";
const PLENTY: u64 = 1 << 30;
const ONE: NonZeroU32 = NonZeroU32::MIN;

/// Packages that open connections, look for peers or decide who is trusted, by how their names begin. Tokio's sockets are made of `mio` and `socket2`.
const NOT_BUILT_IN: [&str; 8] = [
    "wire-mesh",
    "herald",
    "mio",
    "socket2",
    "rustls",
    "hyper",
    "reqwest",
    "quinn",
];

/// What is not built in cannot be turned on, by a setting or by mistake.
#[test]
fn nothing_the_store_is_built_from_can_open_a_connection_or_decide_who_is_trusted() {
    let tree = Command::new(env!("CARGO"))
        .args(["tree", "--package", env!("CARGO_PKG_NAME")])
        .args(["--edges", "normal,build", "--target", "all"])
        .args(["--prefix", "none", "--format", "{p}"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        tree.status.success(),
        "{}",
        String::from_utf8_lossy(&tree.stderr)
    );
    let tree = String::from_utf8(tree.stdout).unwrap();
    let packages: HashSet<&str> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    // Cascade's grants, groups, relay, discovery and listeners are crates of their own.
    let mut own: Vec<_> = packages
        .iter()
        .filter(|package| package.starts_with("cascade-"))
        .collect();
    own.sort_unstable();
    assert_eq!(own, [&"cascade-peer-store", &"cascade-private-fs"]);
    assert!(packages.contains("tokio"));
    let found: Vec<_> = packages
        .iter()
        .filter(|package| NOT_BUILT_IN.iter().any(|not| package.starts_with(not)))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

/// The application's rules, as a test changes them.
#[derive(Debug, Default)]
struct Rules {
    refused: Mutex<HashSet<String>>,
    removed: Mutex<HashSet<String>>,
}

impl Rules {
    fn refuse(&self, peer: &str) {
        self.refused.lock().unwrap().insert(peer.to_owned());
    }

    fn remove(&self, peer: &str) {
        self.removed.lock().unwrap().insert(peer.to_owned());
    }
}

#[async_trait]
impl Admission for Rules {
    async fn admits(&self, peer: &str) -> bool {
        !self.refused.lock().unwrap().contains(peer) && self.stands(peer).await
    }

    async fn stands(&self, owner: &str) -> bool {
        !self.removed.lock().unwrap().contains(owner)
    }
}

/// A holder in this process, reached as `caller`.
struct InProcess {
    service: Service,
    caller: &'static str,
}

fn answer<T>(result: Result<T, Refusal>) -> Result<T, HolderError> {
    result.map_err(|refusal| match refusal {
        Refusal::Store(StoreError::NotHeld) => HolderError::NotHeld,
        other => HolderError::Refused(other.to_string()),
    })
}

#[async_trait]
impl Holder for InProcess {
    fn id(&self) -> &'static str {
        "HOLDER"
    }

    async fn reach(&self) -> Result<(), HolderError> {
        Ok(())
    }

    async fn begin(&self, root: &[u8]) -> Result<Vec<u64>, HolderError> {
        answer(self.service.begin(self.caller, root.to_vec()).await)
    }

    async fn put(&self, content: Hash, part: u64, bytes: &[u8]) -> Result<(), HolderError> {
        let bytes = bytes.to_vec();
        answer(self.service.put(self.caller, content, part, bytes).await)
    }

    async fn read(&self, content: Hash, part: u64) -> Result<Vec<u8>, HolderError> {
        answer(self.service.read(self.caller, content, part).await)
    }

    async fn share(&self, content: Hash, reader: &str) -> Result<(), HolderError> {
        let reader = reader.to_owned();
        answer(self.service.share(self.caller, content, reader).await).map(drop)
    }

    async fn unshare(&self, content: Hash, reader: &str) -> Result<bool, HolderError> {
        let reader = reader.to_owned();
        answer(self.service.unshare(self.caller, content, reader).await)
    }

    async fn remove(&self, content: Hash) -> Result<bool, HolderError> {
        answer(self.service.remove(self.caller, content).await)
    }
}

/// The application's way to its peers.
struct Known(BTreeMap<&'static str, Arc<dyn Holder>>);

#[async_trait]
impl Peers for Known {
    async fn with_ids(&self, ids: &[String]) -> anyhow::Result<Reachable> {
        let mut reachable = Reachable::default();
        for id in ids {
            match self.0.get(id.as_str()) {
                Some(holder) => reachable.holders.push(Arc::clone(holder)),
                None => reachable.left_out.push(Fault {
                    holder: id.clone(),
                    reason: "the rules leave it out".to_owned(),
                }),
            }
        }
        Ok(reachable)
    }
}

struct Application {
    dir: TempDir,
    rules: Arc<Rules>,
    service: Service,
}

impl Application {
    async fn offering_to_owner() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let rules = Arc::new(Rules::default());
        let service = Service::new(&dir.path().join("store"), rules.clone());
        service.offer(OWNER.to_owned(), PLENTY).await.unwrap();
        Self {
            dir,
            rules,
            service,
        }
    }

    fn owner(&self, caller: &'static str) -> Owner {
        let holder: Arc<dyn Holder> = Arc::new(InProcess {
            service: self.service.clone(),
            caller,
        });
        Owner::new(
            Kept::new(&self.path(&format!("{caller}.db"))),
            Arc::new(Known(BTreeMap::from([("HOLDER", holder)]))),
        )
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn file(&self, name: &str) -> (PathBuf, Vec<u8>) {
        let path = self.path(name);
        let bytes: Vec<u8> = name.bytes().cycle().take(BLOB_BYTES + 5000).collect();
        std::fs::write(&path, &bytes).unwrap();
        (path, bytes)
    }
}

fn on(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|&id| id.to_owned()).collect()
}

#[tokio::test]
async fn a_peer_the_application_refuses_neither_stores_nor_fetches_by_any_method() {
    let application = Application::offering_to_owner().await;
    let service = &application.service;
    let owner = application.owner(OWNER);
    let (path, bytes) = application.file("own");
    let kept = owner
        .keep(path, "own".to_owned(), on(&["HOLDER"]), ONE)
        .await
        .unwrap();
    let content = kept.content;
    let (public, _) = application.file("public");
    let public = service.publish(public).await.unwrap();
    let out = application.path("out");
    owner.fetch(content, vec![], &out).await.unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), bytes);
    std::fs::remove_file(&out).unwrap();

    application.rules.refuse(OWNER);
    let (another, _) = application.file("another");
    let refused = owner
        .keep(another, "another".to_owned(), on(&["HOLDER"]), ONE)
        .await;
    assert!(matches!(refused, Err(OwnerError::NoneTook(_))));
    for content in [content, public] {
        let refused = owner.fetch(content, on(&["HOLDER"]), &out).await;
        assert!(matches!(refused, Err(OwnerError::Fetch(_))));
        assert!(!out.exists());
    }
    let friend = || FRIEND.to_owned();
    let answers = [
        service.begin(OWNER, vec![]).await.map(drop),
        service.put(OWNER, content, 0, vec![]).await,
        service.read(OWNER, content, 0).await.map(drop),
        service.held(OWNER).await.map(drop),
        service.share(OWNER, content, friend()).await.map(drop),
        service.unshare(OWNER, content, friend()).await.map(drop),
        service.remove(OWNER, content).await.map(drop),
    ];
    for answer in answers {
        assert!(matches!(answer, Err(Refusal::NotAdmitted)), "{answer:?}");
    }

    application.rules.refused.lock().unwrap().clear();
    owner.fetch(content, vec![], &out).await.unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), bytes);
}

/// An owner that may ask for nothing now, because it is switched off or out of hours, is not one that was removed.
#[tokio::test]
async fn what_an_owner_shared_is_read_while_it_may_ask_for_nothing_and_not_once_it_is_removed() {
    let application = Application::offering_to_owner().await;
    let owner = application.owner(OWNER);
    let (path, bytes) = application.file("shared");
    let kept = owner
        .keep(path, "shared".to_owned(), on(&["HOLDER"]), ONE)
        .await
        .unwrap();
    let (reference, faults) = owner.share(kept.content, FRIEND).await.unwrap();
    assert_eq!(faults, []);
    let reference = Reference::parse(&reference.to_text().unwrap()).unwrap();
    let friend = application.owner(FRIEND);
    let out = application.path("out");
    let frozen = async || application.service.status().await.unwrap().contents[0].1;

    application.rules.refuse(OWNER);
    friend
        .fetch_shared(reference.clone(), vec![], &out)
        .await
        .unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), bytes);
    assert!(!frozen().await);
    std::fs::remove_file(&out).unwrap();

    application.rules.remove(OWNER);
    let refused = friend.fetch_shared(reference, vec![], &out).await;
    assert!(matches!(refused, Err(OwnerError::Fetch(_))));
    assert!(!out.exists());
    assert!(frozen().await);
}

#[tokio::test]
async fn a_holder_the_application_leaves_out_is_named_and_its_copy_is_not_taken_for_gone() {
    let application = Application::offering_to_owner().await;
    let owner = application.owner(OWNER);
    let (path, _) = application.file("content");
    let two = NonZeroU32::new(2).unwrap();
    let kept = owner
        .keep(path, "content".to_owned(), on(&["LEFT", "HOLDER"]), two)
        .await
        .unwrap();
    assert!(!kept.is_enough());
    assert_eq!(kept.placement.on, ["HOLDER"]);
    assert_eq!(kept.placement.faults[0].holder, "LEFT");

    // As if the rules had let it have a copy once.
    let record = Kept::new(&application.path("OWNER.db"));
    let mut recorded = record.get(kept.content).unwrap().unwrap();
    recorded.holders.push("LEFT".to_owned());
    record.record(&recorded).unwrap();
    let refused = owner.forget(kept.content, false).await;
    assert!(matches!(refused, Err(OwnerError::StillHeld { left, .. }) if left == ["LEFT"]));
    assert_eq!(owner.list().await.unwrap().len(), 1);
    owner.forget(kept.content, true).await.unwrap();
    assert_eq!(owner.list().await.unwrap(), []);
}

#[test]
fn a_text_that_is_not_a_reference_is_not_repeated() {
    for text in ["", "{}", r#"{"content":"x","key":"secret","holders":[]}"#] {
        let error = Reference::parse(text).unwrap_err();
        assert!(!error.to_string().contains("secret"));
    }
}
