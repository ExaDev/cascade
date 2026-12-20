//! Test module for `adopt_remote.rs`, declared from there so it stays a child module.
//!
//! The server below is the smallest `WebDAV` peer that answers the way the Cascade server does for the five requests an adoption makes: `PUT` with `If-None-Match: *`, `MKCOL`, `HEAD` and `GET`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;

#[derive(Default)]
struct Tree {
    files: BTreeMap<String, Vec<u8>>,
    dirs: BTreeSet<String>,
    requests: Vec<String>,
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
                let (status, payload) = {
                    let mut tree = tree.lock().unwrap();
                    tree.requests.push(format!("{method} {path}"));
                    let parent_exists = parent.is_empty() || tree.dirs.contains(&parent);
                    match method.as_str() {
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
                        "HEAD" | "GET" => tree
                            .files
                            .get(&path)
                            .map_or_else(|| (404, Vec::new()), |data| (200, data.clone())),
                        _ => (501, Vec::new()),
                    }
                };
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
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
}
