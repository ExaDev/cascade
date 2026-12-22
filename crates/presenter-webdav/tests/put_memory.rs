#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A `PUT` body is stored as it arrives: what the server holds of it while storing it does not grow with its length (cascade issue 227).
//!
//! The bytes held are counted by this binary's allocator, so this file has one test: another running beside it would be counted too.

#[path = "../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use cascade_backend_composite::{CompositeBackend, CompositeConfig, FixedPolicy, ResolvedScope};
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::ScopedBackend;
use cascade_engine::digest::{ContentDigest, DigestHasher, DigestKind, HEADER};
use cascade_engine::replication::{ReplicationPolicy, Target};
use cascade_presenter_webdav::server::WebDavServer;
use p2p_harness::Node;
use peak_alloc::PeakAlloc;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

const MIB: usize = 1024 * 1024;

/// The length of every body stored here.
const BODY: usize = 64 * MIB;

/// The most the server may hold while storing a body: its write buffer, one block and the copies the file system calls make of each, with room to spare, and a quarter of the body.
const HELD: usize = 16 * MIB;

/// The pieces the client sends a body in.
const PIECE: usize = 64 * 1024;

/// The bytes of the body's `index`th piece, different from every other piece so that no block is stored once and counted for two.
fn fill(piece: &mut [u8], index: usize) {
    piece.fill(u8::try_from(index % 251).unwrap());
    piece[..8].copy_from_slice(&u64::try_from(index).unwrap().to_le_bytes());
}

/// `PUT` a body of [`BODY`] bytes over a bare connection, which holds one piece at a time, and return the status line.
async fn put_streamed(port: u16, path: &str) -> String {
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    let head = format!(
        "PUT {path} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {BODY}\r\nIf-None-Match: *\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    let mut piece = vec![0; PIECE];
    for index in 0..BODY / PIECE {
        fill(&mut piece, index);
        stream.write_all(&piece).await.unwrap();
    }
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response.lines().next().unwrap_or_default().to_owned()
}

/// The digest, in the form `kind`, of the body [`put_streamed`] sends.
fn expected_digest(kind: DigestKind) -> ContentDigest {
    let mut hasher = DigestHasher::new(kind);
    let mut piece = vec![0; PIECE];
    for index in 0..BODY / PIECE {
        fill(&mut piece, index);
        hasher.update(&piece);
    }
    hasher.finish()
}

fn local(root: &tempfile::TempDir, id: &str) -> Arc<dyn Backend> {
    Arc::from(
        cascade_backend_local::create_backend(&toml::Value::Table(
            toml::toml! { root_path = (root.path().to_str().unwrap()) id = id },
        ))
        .unwrap(),
    )
}

/// A composite of a P2P node and a local store that must acknowledge every write.
fn composite(node: &Node, vault: Arc<dyn Backend>) -> Arc<dyn Backend> {
    let target = |name: &str, class, device| Target {
        name: name.into(),
        class,
        role: TargetRole::Store,
        zone: None,
        capacity: None,
        device,
    };
    let mut scope = ResolvedScope {
        replication: ReplicationPolicy {
            min_copies: 1,
            max_copies: None,
            must_hold: Vec::new(),
        },
        ..ResolvedScope::default()
    };
    scope.scope.durability = vec!["vault".into()];
    let children: Vec<(String, Arc<dyn Backend>)> = vec![
        ("mesh".into(), node.backend.clone()),
        ("vault".into(), vault),
    ];
    Arc::new(
        CompositeBackend::new(CompositeConfig {
            id: "store".into(),
            display_name: "Store".into(),
            children,
            targets: vec![
                target("mesh", TargetClass::Fast, Some(node.id())),
                target("vault", TargetClass::Slow, None),
            ],
            policy: Arc::new(FixedPolicy(scope)),
        })
        .unwrap(),
    )
}

#[tokio::test]
async fn a_put_holds_a_small_part_of_its_body_however_it_is_stored() {
    let (local_root, vault_root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (alone, member) = (Node::new("alone"), Node::new("member"));
    let stores: [(&str, Arc<dyn Backend>); 3] = [
        ("local", local(&local_root, "local")),
        ("p2p", alone.backend.clone()),
        ("composite", composite(&member, local(&vault_root, "vault"))),
    ];
    for (name, store) in stores {
        let backend: Arc<dyn Backend> = Arc::new(ScopedBackend::reading_own_policy(store, name));
        let cache = tempfile::tempdir().unwrap();
        let server = WebDavServer::start_with_max_put_body(
            "127.0.0.1:0",
            Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            cache.path().to_path_buf(),
            Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(&backend)])),
            Arc::new(tokio::sync::RwLock::new(vec![(
                PathBuf::from("shared"),
                backend,
            )])),
            None,
            BODY,
        )
        .await
        .unwrap();

        ALLOCATOR.reset_peak_usage();
        let before = ALLOCATOR.current_usage();
        let status = put_streamed(server.port(), "/shared/large.bin").await;
        let held = ALLOCATOR.peak_usage().saturating_sub(before);

        assert_eq!(status, "HTTP/1.1 201 Created", "{name}");
        assert!(
            held < HELD,
            "{name}: held {held} bytes while storing a {BODY} byte body"
        );

        let response = reqwest::Client::new()
            .head(format!(
                "http://127.0.0.1:{}/shared/large.bin",
                server.port()
            ))
            .send()
            .await
            .unwrap();
        let digest: ContentDigest = response.headers()[HEADER]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(digest, expected_digest(digest.kind()), "{name}");

        // The body became the cache entry: nothing else is left beside it.
        let entries: Vec<_> = std::fs::read_dir(cache.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries.len(), 1, "{name}: {entries:?}");
        server.stop().await.unwrap();
    }
}
