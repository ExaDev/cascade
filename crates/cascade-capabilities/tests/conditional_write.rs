#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! A write that names the version it replaces lands only over that version, on every kind of backend, even when writers race.
//!
//! The backend's commit decides, in the same step as the write, so of any number of writers that read one version exactly one lands and the rest are refused, whichever backend holds the folder.

mod common;

use cascade_capabilities::{LOCAL_OWNER, Ports, id, registry};
use cascade_engine::backend::{Backend, MountedBackend};
use common::node_over;
use herald::{
    Request, Resource, cancellation,
    content::{ContentError, ContentFailure, ContentMeta, Precondition, Upload},
};
use serde_json::json;
use std::sync::Arc;
use tempfile::TempDir;

/// Writers racing on one base version in each round.
const WRITERS: usize = 8;
/// Rounds per backend, each on a fresh file.
const ROUNDS: usize = 20;

struct Served {
    dispatcher: Arc<herald::Dispatcher>,
    /// The folder id the capabilities serve the backend under.
    folder: &'static str,
    _dir: TempDir,
}

impl Served {
    /// A node over one backend of `backend_type` mounted at `shared`, which the engine registers under that type: a peer-to-peer backend is served as folder `p2p-shared`, any other as `shared`.
    fn new(
        backend_type: &str,
        make_backend: impl FnOnce(&std::path::Path) -> Arc<dyn Backend>,
    ) -> Self {
        let folder = if backend_type == "p2p" {
            "p2p-shared"
        } else {
            "shared"
        };
        let dir = TempDir::new().unwrap();
        let backend = make_backend(dir.path());
        let (node, _) = node_over(
            dir.path(),
            vec![MountedBackend::new(
                Some("shared".into()),
                backend_type,
                backend,
            )],
        );
        let dispatcher =
            Arc::new(registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap());
        Self {
            dispatcher,
            folder,
            _dir: dir,
        }
    }

    fn request(&self, path: &str) -> Request {
        Request {
            capability: id("file.write"),
            identity: LOCAL_OWNER.to_owned(),
            input: json!({"folder": self.folder, "path": path}),
            confirmed: true,
            confirmation: None,
            context: None,
            resource: Resource::Unscoped,
        }
    }

    async fn write(
        &self,
        path: &str,
        body: &str,
        replaces: Option<&str>,
    ) -> Result<ContentMeta, ContentError> {
        self.write_when(path, body, replaces.map(str::to_owned), None)
            .await
    }

    /// A write that must create the file: `If-None-Match: *`.
    async fn create(&self, path: &str, body: &str) -> Result<ContentMeta, ContentError> {
        self.write_when(path, body, None, Some("*".to_owned()))
            .await
    }

    async fn write_when(
        &self,
        path: &str,
        body: &str,
        if_match: Option<String>,
        if_none_match: Option<String>,
    ) -> Result<ContentMeta, ContentError> {
        let (sender, chunks) = tokio::sync::mpsc::channel(1);
        sender.send(Ok(body.as_bytes().to_vec())).await.unwrap();
        drop(sender);
        let upload = Upload {
            media_type: "text/plain".to_owned(),
            length: Some(body.len() as u64),
            body: chunks,
        };
        self.dispatcher
            .write_content(
                self.request(path),
                Precondition {
                    if_match,
                    if_none_match,
                },
                upload,
                cancellation().1,
            )
            .await
    }
}

const fn refused(outcome: &Result<ContentMeta, ContentError>) -> bool {
    matches!(
        outcome,
        Err(ContentError::Failed(ContentFailure::PreconditionFailed))
    )
}

/// In every round, `WRITERS` conditional writes on the version the first write returned: exactly one lands and the rest are refused.
async fn exactly_one_conditional_write_wins(folder: &Arc<Served>) {
    for round in 0..ROUNDS {
        let path = format!("race-{round}.txt");
        let created = folder.write(&path, "base", None).await.unwrap();
        let etag = created.etag.unwrap();
        let barrier = Arc::new(tokio::sync::Barrier::new(WRITERS));
        let mut writers = Vec::new();
        for writer in 0..WRITERS {
            let (folder, barrier) = (Arc::clone(folder), Arc::clone(&barrier));
            let (path, etag) = (path.clone(), etag.clone());
            writers.push(tokio::spawn(async move {
                barrier.wait().await;
                folder
                    .write(&path, &format!("writer {writer}"), Some(&etag))
                    .await
            }));
        }
        let mut outcomes = Vec::new();
        for writer in writers {
            outcomes.push(writer.await.unwrap());
        }
        let won = outcomes.iter().filter(|o| o.is_ok()).count();
        let lost = outcomes.iter().filter(|o| refused(o)).count();
        assert_eq!(
            (won, lost),
            (1, WRITERS - 1),
            "round {round}: {} outcomes",
            outcomes.len()
        );
    }
}

/// In every round, `WRITERS` writes that must create the same file: exactly one lands and the rest are refused, so none is told it holds a file that another writer made.
async fn exactly_one_creating_write_wins(folder: &Arc<Served>) {
    for round in 0..ROUNDS {
        let path = format!("claim-{round}.txt");
        let barrier = Arc::new(tokio::sync::Barrier::new(WRITERS));
        let mut writers = Vec::new();
        for writer in 0..WRITERS {
            let (folder, barrier, path) = (Arc::clone(folder), Arc::clone(&barrier), path.clone());
            writers.push(tokio::spawn(async move {
                barrier.wait().await;
                folder.create(&path, &format!("writer {writer}")).await
            }));
        }
        let mut outcomes = Vec::new();
        for writer in writers {
            outcomes.push(writer.await.unwrap());
        }
        let won = outcomes.iter().filter(|o| o.is_ok()).count();
        let lost = outcomes.iter().filter(|o| refused(o)).count();
        assert_eq!((won, lost), (1, WRITERS - 1), "round {round}: {outcomes:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_creating_writes_on_a_local_backend() {
    exactly_one_creating_write_wins(&Arc::new(Served::new("local", local_backend))).await;
}

fn local_backend(dir: &std::path::Path) -> Arc<dyn Backend> {
    let root = dir.join("local");
    std::fs::create_dir_all(&root).unwrap();
    let config: toml::Value = toml::from_str(&format!(
        "root_path = {:?}\nid = \"shared\"",
        root.to_str().unwrap()
    ))
    .unwrap();
    Arc::from(cascade_backend_local::create_backend(&config).unwrap())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_conditional_writes_on_a_local_backend() {
    exactly_one_conditional_write_wins(&Arc::new(Served::new("local", local_backend))).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_conditional_writes_on_a_p2p_backend() {
    let folder = Served::new("p2p", |dir| {
        Arc::new(
            cascade_backend_p2p::P2pBackend::open(cascade_backend_p2p::P2pBackendConfig {
                instance_id: cascade_engine::p2p::folder_id::folder_id_for("shared"),
                folder_id: cascade_engine::p2p::folder_id::folder_id_for("shared"),
                display_name: "shared".into(),
                index_path: dir.join("index.db"),
                block_store_root: dir.join("blocks"),
                identity_dir: dir.join("identity"),
                ..Default::default()
            })
            .unwrap(),
        )
    });
    let folder = Arc::new(folder);
    exactly_one_conditional_write_wins(&folder).await;
    exactly_one_creating_write_wins(&folder).await;
}

/// A write naming a version the file no longer has, or a file that does not exist, is refused and writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_or_absent_version_is_refused() {
    let folder = Served::new("local", local_backend);
    let first = folder.write("doc.txt", "one", None).await.unwrap();
    let stale = first.etag.unwrap();
    let second = folder.write("doc.txt", "two", Some(&stale)).await.unwrap();
    assert_ne!(second.etag.as_deref(), Some(stale.as_str()));
    assert!(refused(
        &folder.write("doc.txt", "late", Some(&stale)).await
    ));
    assert!(refused(
        &folder.write("absent.txt", "x", Some(&stale)).await
    ));
}
