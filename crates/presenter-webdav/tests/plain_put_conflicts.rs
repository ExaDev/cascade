#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A plain `PUT` (no `If-Match`) through the `WebDAV` presenter on two P2P
//! nodes, with the peer's write landing on the writing node between the
//! client's read and its write (cascade issue 169).
//!
//! The client edited the version the presenter served it, so a peer row that
//! arrived since is a concurrent edit: under `conflicts = fork` both writes
//! survive (one at the path, one as a conflict copy) on both nodes, under
//! `conflicts = reject` the write is refused and the peer's edit stands, and a
//! write over the version the client did see makes no conflict copy.

#[path = "../../backend-p2p/tests/p2p_harness/mod.rs"]
mod p2p_harness;

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use cascade_engine::backend::Backend;
use cascade_engine::commit::scoped::ScopedBackend;
use cascade_presenter_webdav::server::WebDavServer;
use p2p_harness::{Node, assert_eventually, link, trust_all};
use reqwest::{Method, StatusCode};

/// One node's `WebDAV` presenter, serving the node's backend at `/shared`
/// through the scope-policy layer the daemon puts in front of every backend.
struct Dav {
    server: WebDavServer,
    client: reqwest::Client,
    _cache: tempfile::TempDir,
}

impl Dav {
    async fn serve(node: &Node, label: &str) -> Self {
        let p2p: Arc<dyn Backend> = node.backend.clone();
        let backend: Arc<dyn Backend> = Arc::new(ScopedBackend::reading_own_policy(p2p, label));
        let cache = tempfile::tempdir().unwrap();
        let server = WebDavServer::start(
            "127.0.0.1:0",
            Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            cache.path().to_path_buf(),
            Arc::new(tokio::sync::RwLock::new(vec![Arc::clone(&backend)])),
            Arc::new(tokio::sync::RwLock::new(vec![(
                PathBuf::from("shared"),
                backend,
            )])),
            None,
        )
        .await
        .unwrap();
        Self {
            server,
            client: reqwest::Client::new(),
            _cache: cache,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}/shared/{path}", self.server.port())
    }

    /// List the folder, as a client does before it opens a file in it.
    async fn list(&self) {
        let status = self
            .client
            .request(Method::from_bytes(b"PROPFIND").unwrap(), self.url(""))
            .header("Depth", "1")
            .send()
            .await
            .unwrap()
            .status();
        assert_eq!(status.as_u16(), 207, "PROPFIND /shared/");
    }

    async fn get(&self, path: &str) -> String {
        let response = self.client.get(self.url(path)).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "GET {path}");
        response.text().await.unwrap()
    }

    async fn put(&self, path: &str, body: &str) -> StatusCode {
        self.client
            .put(self.url(path))
            .body(body.to_owned())
            .send()
            .await
            .unwrap()
            .status()
    }
}

/// Every live file at the folder root whose name starts with `stem`, with its
/// content.
async fn files(node: &Node, stem: &str) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for name in node.names().await {
        if name.starts_with(stem)
            && let Some(content) = node.read(&name).await
        {
            files.insert(name, content);
        }
    }
    files
}

/// Wait until both nodes hold the same files under `stem` with exactly the
/// contents `want`, and return them.
async fn converge_on(a: &Node, b: &Node, stem: &str, want: &[&str]) -> BTreeMap<String, String> {
    let mut want: Vec<String> = want.iter().map(|s| (*s).to_owned()).collect();
    want.sort();
    let what = format!("both nodes to hold exactly {want:?} under {stem}");
    assert_eventually(&what, || {
        let want = want.clone();
        async move {
            let (on_a, on_b) = (files(a, stem).await, files(b, stem).await);
            let mut held: Vec<String> = on_a.values().cloned().collect();
            held.sort();
            on_a == on_b && held == want
        }
    })
    .await;
    files(a, stem).await
}

/// Two linked nodes, each with its own presenter, and `doc.txt` holding
/// `base` on both, read by B's client through B's presenter. `cascade`, when
/// given, is the folder's `.cascade` file, written before B reads anything so
/// B's policy cache starts from it.
async fn two_nodes_with_base_read_on_b(
    cascade: Option<&str>,
) -> (Node, Node, p2p_harness::Link, Dav) {
    let mut a = Node::new("a");
    let b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let link = link(&b, &mut a).await;
    if let Some(cascade) = cascade {
        a.put(".cascade", cascade).await;
        assert_eventually("b to hold the policy", || async {
            b.read(".cascade").await.as_deref() == Some(cascade)
        })
        .await;
    }
    a.put("doc.txt", "base").await;
    assert_eventually("b to read base", || async {
        b.read("doc.txt").await.as_deref() == Some("base")
    })
    .await;
    let dav_b = Dav::serve(&b, "b").await;
    dav_b.list().await;
    assert_eq!(dav_b.get("doc.txt").await, "base");
    (a, b, link, dav_b)
}

/// The issue 169 interleaving: B's client reads `base`, A's edit reaches B,
/// then B's client writes. Both edits survive on both nodes.
#[tokio::test]
async fn a_plain_put_over_a_peer_edit_it_never_saw_is_forked() {
    let (a, b, _link, dav_b) = two_nodes_with_base_read_on_b(None).await;
    a.put("doc.txt", "edit on a").await;
    assert_eventually("b to hold a's edit", || async {
        b.read("doc.txt").await.as_deref() == Some("edit on a")
    })
    .await;

    assert!(dav_b.put("doc.txt", "edit on b").await.is_success());

    let held = converge_on(&a, &b, "doc", &["edit on a", "edit on b"]).await;
    assert_eq!(
        held.len(),
        2,
        "one file at the path and one conflict copy: {held:?}"
    );
    assert!(held.contains_key("doc.txt"), "{held:?}");
}

/// The same interleaving under `conflicts = reject`: the write is refused
/// with `409`, nothing is copied and A's edit stands on both nodes.
#[tokio::test]
async fn a_plain_put_over_a_peer_edit_is_rejected_in_a_reject_scope() {
    let (a, b, _link, dav_b) =
        two_nodes_with_base_read_on_b(Some(":policy conflicts=reject\n")).await;
    a.put("doc.txt", "edit on a").await;
    assert_eventually("b to hold a's edit", || async {
        b.read("doc.txt").await.as_deref() == Some("edit on a")
    })
    .await;

    assert_eq!(
        dav_b.put("doc.txt", "edit on b").await,
        StatusCode::CONFLICT
    );

    let held = converge_on(&a, &b, "doc", &["edit on a"]).await;
    assert_eq!(held.keys().collect::<Vec<_>>(), ["doc.txt"]);
}

/// A new file the client's listing did not hold, created on A in the
/// meantime: B's client's create is a concurrent edit too, so both survive.
#[tokio::test]
async fn a_plain_put_creating_a_file_a_peer_created_meanwhile_is_forked() {
    let (a, b, _link, dav_b) = two_nodes_with_base_read_on_b(None).await;
    a.put("new.txt", "new on a").await;
    assert_eventually("b to hold a's new file", || async {
        b.read("new.txt").await.as_deref() == Some("new on a")
    })
    .await;

    assert!(dav_b.put("new.txt", "new on b").await.is_success());

    let held = converge_on(&a, &b, "new", &["new on a", "new on b"]).await;
    assert_eq!(held.len(), 2, "{held:?}");
}

/// Sequential edits make no conflict copy: two plain writes in a row with no
/// read between them, then a write after reading A's later edit.
#[tokio::test]
async fn sequential_plain_puts_make_no_conflict_copy() {
    let (a, b, _link, dav_b) = two_nodes_with_base_read_on_b(None).await;

    assert!(dav_b.put("doc.txt", "second").await.is_success());
    assert!(dav_b.put("doc.txt", "third").await.is_success());
    // The writer reads its own write at once (cascade issue 170).
    assert_eq!(dav_b.get("doc.txt").await, "third");
    converge_on(&a, &b, "doc", &["third"]).await;

    a.put("doc.txt", "fourth on a").await;
    assert_eventually("b to hold a's edit", || async {
        b.read("doc.txt").await.as_deref() == Some("fourth on a")
    })
    .await;
    assert_eq!(dav_b.get("doc.txt").await, "fourth on a");
    assert!(dav_b.put("doc.txt", "fifth on b").await.is_success());

    let held = converge_on(&a, &b, "doc", &["fifth on b"]).await;
    assert_eq!(held.keys().collect::<Vec<_>>(), ["doc.txt"]);
}
