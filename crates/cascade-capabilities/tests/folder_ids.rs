#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! The file capabilities serve every backend the engine mounts, by the type the engine registers it under: a peer-to-peer backend as `p2p-<name>`, any other backend as its name, each resolved to the prefix it is mounted at.

mod common;

use cascade_capabilities::{LOCAL_OWNER, Ports, id, registry};
use cascade_engine::backend::{Backend, MountedBackend};
use common::node_over;
use herald::{
    Request, Resource, cancellation,
    content::{ContentError, ContentFailure, Download, Precondition, Upload},
};
use serde_json::json;
use std::sync::Arc;
use tempfile::TempDir;

fn local_backend(dir: &std::path::Path, id: &str) -> Arc<dyn Backend> {
    let root = dir.join(id);
    std::fs::create_dir_all(&root).unwrap();
    let config: toml::Value = toml::from_str(&format!(
        "root_path = {:?}\nid = {id:?}",
        root.to_str().unwrap()
    ))
    .unwrap();
    Arc::from(cascade_backend_local::create_backend(&config).unwrap())
}

fn p2p_backend(dir: &std::path::Path, name: &str) -> Arc<dyn Backend> {
    Arc::new(
        cascade_backend_p2p::P2pBackend::open(cascade_backend_p2p::P2pBackendConfig {
            instance_id: cascade_p2p::folder_id::folder_id_for(name),
            folder_id: cascade_p2p::folder_id::folder_id_for(name),
            display_name: name.into(),
            index_path: dir.join("index.db"),
            block_store_root: dir.join("blocks"),
            identity_dir: dir.join("identity"),
            ..Default::default()
        })
        .unwrap(),
    )
}

struct Served {
    dispatcher: herald::Dispatcher,
    engine: Arc<cascade_engine::engine::NativeEngine>,
    dir: TempDir,
}

impl Served {
    fn new(mounts: impl FnOnce(&std::path::Path) -> Vec<MountedBackend>) -> Self {
        let dir = TempDir::new().unwrap();
        let (node, engine) = node_over(dir.path(), mounts(dir.path()));
        let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
        Self {
            dispatcher,
            engine,
            dir,
        }
    }

    fn request(name: &str, folder: &str, path: &str) -> Request {
        Request {
            capability: id(name),
            identity: LOCAL_OWNER.to_owned(),
            input: json!({"folder": folder, "path": path}),
            confirmed: true,
            confirmation: None,
            context: None,
            resource: Resource::Unscoped,
        }
    }

    async fn write(&self, folder: &str, path: &str, body: &str) -> Result<(), ContentError> {
        let (sender, chunks) = tokio::sync::mpsc::channel(1);
        sender.send(Ok(body.as_bytes().to_vec())).await.unwrap();
        drop(sender);
        self.dispatcher
            .write_content(
                Self::request("file.write", folder, path),
                Precondition::default(),
                Upload {
                    media_type: "text/plain".to_owned(),
                    length: Some(body.len() as u64),
                    body: chunks,
                },
                cancellation().1,
            )
            .await
            .map(|_| ())
    }

    async fn read(&self, folder: &str, path: &str) -> Result<Vec<u8>, ContentError> {
        let download = self
            .dispatcher
            .read_content(
                Self::request("file.read", folder, path),
                Precondition::default(),
                cancellation().1,
            )
            .await?;
        let Download::Body { mut body, .. } = download else {
            panic!("expected a body");
        };
        let mut bytes = Vec::new();
        while let Some(chunk) = body.recv().await {
            bytes.extend(chunk.unwrap());
        }
        Ok(bytes)
    }
}

const fn not_found<T>(outcome: &Result<T, ContentError>) -> bool {
    matches!(
        outcome,
        Err(ContentError::Failed(ContentFailure::NotFound))
    )
}

/// A non-P2P backend is served under its own name: a file is written into a directory and read back.
#[tokio::test]
async fn a_non_p2p_backend_is_served_under_its_name() {
    let served = Served::new(|dir| {
        vec![MountedBackend::at_default(
            "local",
            local_backend(dir, "vault"),
        )]
    });
    std::fs::create_dir_all(served.dir.path().join("vault").join("docs")).unwrap();
    served.write("vault", "docs/a.txt", "held").await.unwrap();
    assert_eq!(served.read("vault", "docs/a.txt").await.unwrap(), b"held");
    assert!(
        not_found(&served.read("p2p-vault", "docs/a.txt").await),
        "a non-P2P backend has no p2p- id"
    );
}

/// The engine records the type each mount was configured with, which is what the capabilities read; a re-start does not overwrite it.
#[tokio::test]
async fn the_engine_registers_each_backend_under_its_configured_type() {
    let served = Served::new(|dir| {
        vec![
            MountedBackend::at_default("local", local_backend(dir, "vault")),
            MountedBackend::at_default("composite", local_backend(dir, "all")),
        ]
    });
    let mut types: Vec<(String, String)> = served
        .engine
        .db()
        .list_backends()
        .unwrap()
        .into_iter()
        .map(|record| (record.id, record.backend_type))
        .collect();
    types.sort();
    assert_eq!(
        types,
        [
            ("all".to_owned(), "composite".to_owned()),
            ("vault".to_owned(), "local".to_owned())
        ]
    );
}

/// A folder resolves to the prefix its backend is mounted at, not to its name: a backend `vault` mounted at `work/vault` is read there.
#[tokio::test]
async fn a_folder_resolves_to_its_mount_prefix() {
    let served = Served::new(|dir| {
        vec![
            MountedBackend::new(
                Some("work/vault".to_owned()),
                "local",
                local_backend(dir, "vault"),
            ),
            MountedBackend::at_default("local", local_backend(dir, "work")),
        ]
    });
    served.write("vault", "a.txt", "in vault").await.unwrap();
    assert_eq!(served.read("vault", "a.txt").await.unwrap(), b"in vault");
}

/// A P2P backend keeps its canonical BEP id, and a non-P2P backend whose name starts with `p2p-` is served under that name and its own mount.
#[tokio::test]
async fn p2p_ids_stay_canonical_and_a_p2p_prefixed_name_is_its_own_folder() {
    let served = Served::new(|dir| {
        vec![
            MountedBackend::at_default("p2p", p2p_backend(dir, "shared")),
            MountedBackend::at_default("local", local_backend(dir, "p2p-notes")),
        ]
    });
    served.write("p2p-shared", "a.txt", "mesh").await.unwrap();
    assert!(
        not_found(&served.read("shared", "a.txt").await),
        "a P2P backend is served only as p2p-<name>"
    );
    served.write("p2p-notes", "b.txt", "notes").await.unwrap();
    assert_eq!(served.read("p2p-notes", "b.txt").await.unwrap(), b"notes");
}

/// An id no mounted backend has is not found.
#[tokio::test]
async fn an_unknown_folder_is_not_found() {
    let served = Served::new(|dir| {
        vec![MountedBackend::at_default(
            "local",
            local_backend(dir, "vault"),
        )]
    });
    assert!(not_found(&served.read("elsewhere", "a.txt").await));
}
