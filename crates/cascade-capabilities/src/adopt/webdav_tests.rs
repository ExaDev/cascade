//! Test module for `webdav.rs`, declared from there so it stays a child module.
//!
//! The server below is the smallest `WebDAV` peer that answers the way the Cascade server does for the five requests an adoption makes: `PUT` with `If-None-Match: *`, `MKCOL`, `HEAD` (with the content digest header when the tree is given a digest form, as a store that derives one sends it) and `GET`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use cascade_engine::digest::{DigestHasher, DigestKind, HEADER};

use super::*;

#[derive(Default)]
struct Tree {
    files: BTreeMap<String, Vec<u8>>,
    dirs: BTreeSet<String>,
    requests: Vec<String>,
    /// The form of the digest a `HEAD` reports, `None` for a store that derives none.
    digest: Option<DigestKind>,
    /// A digest header value sent in place of the one derived, to test a malformed one.
    digest_override: Option<String>,
    /// Content bytes sent in `GET` bodies.
    get_body_bytes: u64,
}

impl Tree {
    /// The digest header a `HEAD` of `path` carries, if any.
    fn digest_header(&self, path: &str) -> Option<String> {
        if let Some(text) = &self.digest_override {
            return Some(text.clone());
        }
        let kind = self.digest?;
        let data = self.files.get(path)?;
        let mut hasher = DigestHasher::new(kind);
        hasher.update(data);
        Some(hasher.finish().to_string())
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        let escaped = (byte == b'%')
            .then(|| {
                text.get(at + 1..at + 3)
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            })
            .flatten();
        out.push(escaped.unwrap_or(byte));
        at += if escaped.is_some() { 3 } else { 1 };
    }
    String::from_utf8(out).unwrap()
}

/// Read one request: method, decoded path without the leading slash, headers (lower case) and body.
async fn read_request(
    stream: &mut tokio::net::TcpStream,
) -> (String, String, BTreeMap<String, String>, Vec<u8>) {
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 8192];
    let split = loop {
        let read = stream.read(&mut chunk).await.unwrap();
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
    };
    let head = String::from_utf8(buffer[..split].to_vec()).unwrap();
    let mut lines = head.lines();
    let mut first = lines.next().unwrap().split(' ');
    let method = first.next().unwrap().to_string();
    let path = percent_decode(first.next().unwrap().trim_start_matches('/'));
    let headers: BTreeMap<String, String> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(k, v)| (k.to_ascii_lowercase(), v.to_string()))
        .collect();
    let length: usize = headers
        .get("content-length")
        .map_or(0, |v| v.parse().unwrap());
    let mut body = buffer[split + 4..].to_vec();
    while body.len() < length {
        let read = stream.read(&mut chunk).await.unwrap();
        body.extend_from_slice(&chunk[..read]);
    }
    (method, path, headers, body)
}

async fn serve(tree: Arc<std::sync::Mutex<Tree>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let tree = Arc::clone(&tree);
            tokio::spawn(async move {
                let (method, path, headers, body) = read_request(&mut stream).await;
                let path = path.trim_end_matches('/').to_string();
                let parent = path
                    .rsplit_once('/')
                    .map_or("", |(parent, _)| parent)
                    .to_string();
                let (status, payload, digest) = {
                    let mut tree = tree.lock().unwrap();
                    tree.requests.push(format!("{method} {path}"));
                    let digest = if method == "HEAD" {
                        tree.digest_header(&path)
                    } else {
                        None
                    };
                    let parent_exists = parent.is_empty() || tree.dirs.contains(&parent);
                    let (status, payload) = match method.as_str() {
                        "OPTIONS" if path.starts_with("denied") => (401, Vec::new()),
                        "OPTIONS" => (200, Vec::new()),
                        "MKCOL" if tree.dirs.contains(&path) => (405, Vec::new()),
                        "MKCOL" | "PUT" if !parent_exists => (409, Vec::new()),
                        "MKCOL" => {
                            tree.dirs.insert(path);
                            (201, Vec::new())
                        }
                        "PUT"
                            if headers.get("if-none-match").map(String::as_str) == Some("*")
                                && tree.files.contains_key(&path) =>
                        {
                            (412, Vec::new())
                        }
                        "PUT" => {
                            tree.files.insert(path, body);
                            (201, Vec::new())
                        }
                        "HEAD" | "GET" => {
                            let found = tree
                                .files
                                .get(&path)
                                .map_or_else(|| (404, Vec::new()), |data| (200, data.clone()));
                            if method == "GET" {
                                tree.get_body_bytes += found.1.len() as u64;
                            }
                            found
                        }
                        _ => (501, Vec::new()),
                    };
                    (status, payload, digest)
                };
                let digest =
                    digest.map_or_else(String::new, |value| format!("{HEADER}: {value}\r\n"));
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{digest}Connection: close\r\n\r\n",
                    payload.len()
                );
                stream.write_all(head.as_bytes()).await.unwrap();
                if method != "HEAD" {
                    stream.write_all(&payload).await.unwrap();
                }
                stream.shutdown().await.unwrap();
            });
        }
    });
    format!("http://{address}/shared/")
}

fn local(data: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f");
    std::fs::write(&path, data).unwrap();
    (dir, path)
}

#[tokio::test]
async fn a_file_is_stored_with_its_parent_collections_and_never_replaced() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    // The server serves from its root, so the base path's `shared` collection exists.
    tree.lock().unwrap().dirs.insert("shared".to_string());
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_dir, path) = local(b"first");

    assert_eq!(
        remote.put_new("a/b c/f.txt", &path, 5).await.unwrap(),
        Put::Created
    );
    assert_eq!(tree.lock().unwrap().files["shared/a/b c/f.txt"], b"first");

    let (_other, replacement) = local(b"other");
    assert_eq!(
        remote
            .put_new("a/b c/f.txt", &replacement, 5)
            .await
            .unwrap(),
        Put::Exists
    );
    assert_eq!(tree.lock().unwrap().files["shared/a/b c/f.txt"], b"first");
}

#[tokio::test]
async fn each_parent_collection_is_made_once() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    tree.lock().unwrap().dirs.insert("shared".to_string());
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_dir, path) = local(b"x");
    remote.put_new("d/one", &path, 1).await.unwrap();
    remote.put_new("d/two", &path, 1).await.unwrap();
    let mkcols = tree
        .lock()
        .unwrap()
        .requests
        .iter()
        .filter(|r| r.starts_with("MKCOL"))
        .count();
    assert_eq!(mkcols, 1);
}

#[tokio::test]
async fn an_existing_collection_is_not_an_error() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    {
        let mut tree = tree.lock().unwrap();
        tree.dirs.insert("shared".to_string());
        tree.dirs.insert("shared/d".to_string());
    }
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_dir, path) = local(b"x");
    assert_eq!(
        remote.put_new("d/one", &path, 1).await.unwrap(),
        Put::Created
    );
}

#[tokio::test]
async fn probe_tells_absent_same_and_different_bytes_apart() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    tree.lock()
        .unwrap()
        .files
        .insert("shared/f".to_string(), b"abcd".to_vec());
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();

    let (_a, same) = local(b"abcd");
    let (_b, shorter) = local(b"abc");
    let (_c, equal_length) = local(b"abce");
    assert_eq!(
        remote.probe("missing", &same, 4).await.unwrap(),
        Probe::Absent
    );
    assert_eq!(remote.probe("f", &same, 4).await.unwrap(), Probe::Same);
    assert_eq!(
        remote.probe("f", &shorter, 3).await.unwrap(),
        Probe::Different
    );
    assert_eq!(
        remote.probe("f", &equal_length, 4).await.unwrap(),
        Probe::Different
    );
}

#[tokio::test]
async fn a_failed_make_collection_is_reported() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    // No `shared` collection, so the server answers 409 to the first MKCOL.
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_dir, path) = local(b"x");
    let error = remote.put_new("d/one", &path, 1).await.unwrap_err();
    assert!(error.to_string().contains("409"), "{error:#}");
}

#[test]
fn only_http_urls_are_accepted() {
    assert!(WebDavRemote::new("ftp://example.invalid/").is_err());
    assert!(WebDavRemote::new("not a url").is_err());
    assert!(WebDavRemote::new("mailto:someone@example.invalid").is_err());
    assert!(WebDavRemote::new("http://localhost:8080/shared/").is_ok());
}

#[tokio::test]
async fn an_endpoint_nothing_listens_on_is_reported_with_its_address() {
    let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = free.local_addr().unwrap();
    drop(free);
    let remote = WebDavRemote::new(&format!("http://{address}/shared/")).unwrap();
    let error = remote.ready().await.unwrap_err();
    assert!(
        error.to_string().contains(&address.to_string()),
        "{error:#}"
    );
}

#[tokio::test]
async fn a_listening_endpoint_is_ready() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    let remote = WebDavRemote::new(&serve(tree).await).unwrap();
    remote.ready().await.unwrap();
}

#[tokio::test]
async fn an_endpoint_that_refuses_access_is_not_ready() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    let base = serve(tree).await.replace("/shared/", "/denied/");
    let error = WebDavRemote::new(&base).unwrap().ready().await.unwrap_err();
    assert!(error.to_string().contains("401"), "{error:#}");
}

#[tokio::test]
async fn credentials_in_the_url_are_never_shown_in_an_error() {
    let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = free.local_addr().unwrap();
    drop(free);
    let remote = WebDavRemote::new(&format!("http://user:hunter2@{address}/shared/")).unwrap();
    let error = format!("{:#}", remote.ready().await.unwrap_err());
    assert!(
        !error.contains("hunter2") && !error.contains("user:"),
        "{error}"
    );
    let parse_error = WebDavRemote::new("http://user:hunter2@bad host/").unwrap_err();
    assert!(!format!("{parse_error:#}").contains("hunter2"));
}

#[tokio::test]
async fn a_file_that_grew_since_the_walk_is_reported_not_stored_as_whole() {
    let tree = Arc::new(std::sync::Mutex::new(Tree::default()));
    tree.lock().unwrap().dirs.insert("shared".to_string());
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_dir, path) = local(b"0123456789");
    let error = remote.put_new("f", &path, 4).await.unwrap_err();
    assert!(error.to_string().contains("changed size"), "{error:#}");
    assert!(!tree.lock().unwrap().files.contains_key("shared/f"));
}

fn tree_with(files: &[(&str, &[u8])], digest: Option<DigestKind>) -> Arc<std::sync::Mutex<Tree>> {
    let mut tree = Tree {
        digest,
        ..Tree::default()
    };
    tree.dirs.insert("shared".to_string());
    for (rel, data) in files {
        tree.files.insert(format!("shared/{rel}"), data.to_vec());
    }
    Arc::new(std::sync::Mutex::new(tree))
}

fn gets(tree: &std::sync::Mutex<Tree>) -> usize {
    tree.lock()
        .unwrap()
        .requests
        .iter()
        .filter(|r| r.starts_with("GET"))
        .count()
}

/// A digest form with blocks small enough that the test files span several, the last one partial.
fn small_blocks() -> DigestKind {
    DigestKind::BlockSha256 {
        block_size: std::num::NonZeroU32::new(3).unwrap(),
    }
}

/// With the store's digest on `HEAD`, the probe compares it with the local file's digest in the same form and reads none of the stored content, for the same bytes and for other bytes of the same size.
#[tokio::test]
async fn a_stored_digest_settles_the_probe_without_a_get() {
    for kind in [DigestKind::Sha256, small_blocks()] {
        let tree = tree_with(&[("f", b"abcdefgh")], Some(kind));
        let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
        let (_a, same) = local(b"abcdefgh");
        let (_b, other) = local(b"abcdefgX");
        assert_eq!(remote.probe("f", &same, 8).await.unwrap(), Probe::Same);
        assert_eq!(
            remote.probe("f", &other, 8).await.unwrap(),
            Probe::Different
        );
        assert_eq!(gets(&tree), 0, "{kind:?}");
    }
}

/// A store that derives no digest is still probed by reading its content.
#[tokio::test]
async fn without_a_digest_the_probe_reads_the_stored_content() {
    let tree = tree_with(&[("f", b"abcd")], None);
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_a, same) = local(b"abcd");
    assert_eq!(remote.probe("f", &same, 4).await.unwrap(), Probe::Same);
    assert_eq!(gets(&tree), 1);
}

/// A digest header that is not a digest is reported, never taken as a mismatch or a match.
#[tokio::test]
async fn a_malformed_digest_is_an_error() {
    let tree = tree_with(&[("f", b"abcd")], None);
    tree.lock().unwrap().digest_override = Some("md5=abc".to_string());
    let remote = WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap();
    let (_a, same) = local(b"abcd");
    let error = remote.probe("f", &same, 4).await.unwrap_err();
    assert!(format!("{error:#}").contains("md5=abc"), "{error:#}");
}

/// The work bound of a rerun: adopting a tree whose files are all stored already, some with the same bytes at their own path and one as a variant, sends no `PUT` and reads no stored content.
#[tokio::test]
async fn a_rerun_over_stored_data_reads_no_stored_content() {
    let tree = tree_with(&[], Some(small_blocks()));
    let remote: Arc<dyn Remote> =
        Arc::new(WebDavRemote::new(&serve(Arc::clone(&tree)).await).unwrap());
    let dir = tempfile::tempdir().unwrap();
    for (rel, data) in [
        ("a.txt", b"first file".as_slice()),
        ("d/b.txt", b"second".as_slice()),
        ("d/e/c.bin", &[7_u8; 1000]),
        ("empty", b"".as_slice()),
    ] {
        std::fs::create_dir_all(dir.path().join(rel).parent().unwrap()).unwrap();
        std::fs::write(dir.path().join(rel), data).unwrap();
    }
    // Another host's bytes at one path, so this host's copy is stored as a variant.
    tree.lock()
        .unwrap()
        .files
        .insert("shared/a.txt".to_string(), b"other host".to_vec());
    let (_stop, cancel) = herald::cancellation();
    let adopt = || {
        super::super::run::run_adoption(
            Arc::clone(&remote),
            "alpha",
            dir.path(),
            &[],
            2,
            true,
            super::super::run::tests::unwatched(),
            &cancel,
        )
    };
    let first = adopt().await.unwrap();
    assert_eq!((first.added, first.variants), (3, 1), "{first:?}");
    let requests_before = tree.lock().unwrap().requests.len();
    let get_bytes_before = tree.lock().unwrap().get_body_bytes;

    let rerun = adopt().await.unwrap();
    assert_eq!(
        (rerun.added, rerun.identical, rerun.variants),
        (0, 4, 0),
        "{rerun:?}"
    );
    let tree = tree.lock().unwrap();
    let rerun_requests = &tree.requests[requests_before..];
    assert_eq!(
        tree.get_body_bytes - get_bytes_before,
        0,
        "{rerun_requests:?}"
    );
    assert!(
        rerun_requests
            .iter()
            .all(|r| r.starts_with("HEAD") || r.starts_with("OPTIONS")),
        "{rerun_requests:?}"
    );
}
