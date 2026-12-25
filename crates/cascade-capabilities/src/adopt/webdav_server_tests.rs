//! Test module for `webdav.rs` against the Cascade `WebDAV` server itself, over a P2P store wrapped the way the daemon mounts it, declared from there so it stays a child module.
//!
//! The mock in `webdav_tests.rs` checks the adopter against itself; these tests check that the digest the real server sends for a stored file is the one the adopter computes from the same bytes, including a file of several 128 KiB blocks whose last block is partial and an empty file.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::path::PathBuf;
use std::sync::Arc;

use cascade_backend_p2p::{P2pBackend, P2pBackendConfig};
use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::ScopedBackend;
use cascade_engine::digest::{ContentDigest, DigestKind, HEADER};
use cascade_presenter_webdav::server::WebDavServer;

use super::super::run::{RunReport, run_adoption};
use super::*;

/// The Cascade `WebDAV` server over one scoped P2P store mounted at its root, and the base URL it answers on.
async fn server(store: &tempfile::TempDir, cache: &tempfile::TempDir) -> (WebDavServer, String) {
    let p2p = P2pBackend::open(P2pBackendConfig {
        instance_id: "shared".into(),
        folder_id: "shared".into(),
        display_name: "shared".into(),
        index_path: store.path().join("index.db"),
        block_store_root: store.path().join("blocks"),
        identity_dir: store.path().join("identity"),
        ..Default::default()
    })
    .unwrap();
    let scoped: Arc<dyn Backend> =
        Arc::new(ScopedBackend::reading_own_policy(Arc::new(p2p), "laptop"));
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(tokio::sync::RwLock::new(Default::default())),
        cache.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(&scoped)])),
        Arc::new(tokio::sync::RwLock::new(vec![(PathBuf::new(), scoped)])),
        None,
    )
    .await
    .unwrap();
    let base = format!("http://127.0.0.1:{}/", server.port());
    (server, base)
}

/// The size-adaptive block size of a small file, 128 KiB.
fn block_size() -> u32 {
    cascade_engine::p2p::block::block_size_for_file(0)
}

/// A file of several blocks with a partial last one, an empty file, and two small files, one nested.
fn source() -> (tempfile::TempDir, Vec<(&'static str, Vec<u8>)>) {
    let big: Vec<u8> = (0..3 * block_size() as usize + 17)
        .map(|i| u8::try_from(i % 251).unwrap())
        .collect();
    let files = vec![
        ("big.bin", big),
        ("empty", Vec::new()),
        ("small.txt", b"small".to_vec()),
        ("d/nested.txt", b"nested".to_vec()),
    ];
    let dir = tempfile::tempdir().unwrap();
    for (rel, data) in &files {
        std::fs::create_dir_all(dir.path().join(rel).parent().unwrap()).unwrap();
        std::fs::write(dir.path().join(rel), data).unwrap();
    }
    (dir, files)
}

async fn adopt(base: &str, dir: &tempfile::TempDir) -> RunReport {
    let remote: Arc<dyn Remote> = Arc::new(WebDavRemote::new(base).unwrap());
    run_adoption(
        remote,
        "alpha",
        dir.path(),
        &[],
        2,
        true,
        super::super::run::tests::unwatched(),
        &herald::cancellation().1,
    )
    .await
    .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_servers_digest_is_the_one_the_adopter_computes_from_the_same_bytes() {
    let store = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (server, base) = server(&store, &cache).await;
    let (dir, files) = source();
    let first = adopt(&base, &dir).await;
    assert_eq!(first.added, 4, "{first:?}");

    let client = reqwest::Client::new();
    for (rel, _) in &files {
        let head = client.head(format!("{base}{rel}")).send().await.unwrap();
        assert!(head.status().is_success(), "HEAD {rel}: {}", head.status());
        let stored: ContentDigest = head
            .headers()
            .get(HEADER)
            .unwrap_or_else(|| panic!("HEAD {rel} sent no digest"))
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(
            stored.kind(),
            DigestKind::BlockSha256 {
                block_size: std::num::NonZeroU32::new(block_size()).unwrap()
            },
            "{rel}"
        );
        assert_eq!(
            digest_file(&dir.path().join(rel), stored.kind())
                .await
                .unwrap(),
            stored,
            "{rel}"
        );
    }
    server.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rerun_finds_every_file_already_stored() {
    let store = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (server, base) = server(&store, &cache).await;
    let (dir, _) = source();
    adopt(&base, &dir).await;
    let rerun = adopt(&base, &dir).await;
    assert_eq!(
        (rerun.added, rerun.identical, rerun.variants),
        (0, 4, 0),
        "{rerun:?}"
    );
    assert!(rerun.failed.is_empty(), "{:?}", rerun.failed);
    server.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_local_file_that_cannot_fill_the_body_fails_alone_and_by_name() {
    let store = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (server, base) = server(&store, &cache).await;
    let (dir, _) = source();
    let remote = WebDavRemote::new(&base).unwrap();
    // A file shorter than the size the walk recorded, and one that cannot be read at all.
    for (rel, path, size) in [
        ("shrank.txt", dir.path().join("small.txt"), 737),
        ("unreadable", dir.path().join("d"), 1),
    ] {
        let error = remote.put_new(rel, &path, size).await.unwrap_err();
        assert!(!error.is::<Unreachable>(), "{error:#}");
        assert!(format!("{error:#}").contains(rel), "{error:#}");
    }
    server.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_that_grew_leaves_nothing_stored_so_a_later_run_stores_it() {
    let store = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (server, base) = server(&store, &cache).await;
    let (dir, _) = source();
    let remote = WebDavRemote::new(&base).unwrap();
    let client = reqwest::Client::new();
    // The sizes a walk would have recorded before each file grew: several blocks, a few bytes and none.
    for (rel, walked) in [
        ("big.bin", 2 * u64::from(block_size())),
        ("small.txt", 3),
        ("d/nested.txt", 0),
    ] {
        let path = dir.path().join(rel);
        let error = remote.put_new(rel, &path, walked).await.unwrap_err();
        assert!(!error.is::<Unreachable>(), "{error:#}");
        assert!(error.to_string().contains("changed size"), "{error:#}");
        let head = client.head(format!("{base}{rel}")).send().await.unwrap();
        assert_eq!(head.status(), StatusCode::NOT_FOUND, "{rel}");
    }
    let rerun = adopt(&base, &dir).await;
    assert_eq!((rerun.added, rerun.variants), (4, 0), "{rerun:?}");
    server.stop().await.unwrap();
}
