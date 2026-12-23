//! Test module for `server.rs`, split out to keep the
//! parent file under the source-length cap. Declared from there via
//! `#[cfg(test)] #[path = "server_tests.rs"] mod tests;`, so it stays a child
//! module with full access to the parent's private items.

use super::*;
use cascade_engine::types::{CacheState, ItemId};
use std::collections::HashMap;
use std::sync::atomic::Ordering;

#[test]
fn parse_range_full_form() {
    assert_eq!(parse_range("bytes=0-99", 1000), Ok((0, 99)));
    assert_eq!(parse_range("bytes=500-999", 1000), Ok((500, 999)));
}

#[test]
fn parse_range_open_ended() {
    assert_eq!(parse_range("bytes=500-", 1000), Ok((500, 999)));
    assert_eq!(parse_range("bytes=0-", 1000), Ok((0, 999)));
}

#[test]
fn parse_range_suffix() {
    assert_eq!(parse_range("bytes=-100", 1000), Ok((900, 999)));
    // Suffix larger than total clamps to whole file.
    assert_eq!(parse_range("bytes=-2000", 1000), Ok((0, 999)));
}

#[test]
fn parse_range_end_clamps_to_size() {
    assert_eq!(parse_range("bytes=0-9999", 1000), Ok((0, 999)));
}

#[test]
fn parse_range_rejects_invalid() {
    assert!(parse_range("bytes=", 1000).is_err());
    assert!(parse_range("bytes=-", 1000).is_err());
    assert!(parse_range("bytes=abc", 1000).is_err());
    assert!(parse_range("range=0-99", 1000).is_err());
    // start past end of file
    assert!(parse_range("bytes=1000-", 1000).is_err());
    // start > end
    assert!(parse_range("bytes=500-100", 1000).is_err());
    // multi-range not supported
    assert!(parse_range("bytes=0-99,200-299", 1000).is_err());
    // zero-byte file
    assert!(parse_range("bytes=0-", 0).is_err());
}

fn make_item(name: &str, is_dir: bool) -> VfsItem {
    VfsItem {
        id: ItemId::new("gdrive", name),
        parent_id: ItemId::new("gdrive", ""),
        // In tests the mount is "gdrive", so the path is "gdrive/<name>".
        path: format!("gdrive/{name}"),
        name: name.to_string(),
        is_dir,
        size: None,
        mod_time: None,
        cache_state: CacheState::Online,
        mime_type: None,
    }
}

#[test]
fn propfind_xml_root_collection() {
    let empty = ItemStore::default();
    let xml = build_propfind_response("/", None, &[], &empty);
    assert!(xml.contains("<?xml version=\"1.0\""));
    assert!(xml.contains("DAV:"));
    assert!(xml.contains("<D:collection/>"));
    assert!(xml.contains("HTTP/1.1 200 OK"));
}

#[test]
fn propfind_xml_with_file() {
    let item = make_item("test.txt", false);
    let empty = ItemStore::default();
    let xml = build_propfind_response("/gdrive/test.txt", Some(&item), &[], &empty);
    // Item has size=None, so no content-length element.
    assert!(!xml.contains("<D:collection/>"));
    assert!(xml.contains("/gdrive/test.txt"));
}

#[test]
fn propfind_xml_with_file_with_size() {
    let mut item = make_item("test.txt", false);
    item.size = Some(1024);
    let empty = ItemStore::default();
    let xml = build_propfind_response("/gdrive/test.txt", Some(&item), &[], &empty);
    assert!(xml.contains("<D:getcontentlength>1024</D:getcontentlength>"));
    assert!(!xml.contains("<D:collection/>"));
    assert!(xml.contains("/gdrive/test.txt"));
}

#[test]
fn propfind_xml_with_directory() {
    let item = make_item("Documents", true);
    let empty = ItemStore::default();
    let xml = build_propfind_response("/gdrive/Documents", Some(&item), &[], &empty);
    assert!(xml.contains("<D:collection/>"));
    assert!(xml.contains("/gdrive/Documents"));
}

#[test]
fn propfind_xml_with_children() {
    let parent = make_item("Documents", true);
    let child = make_item("readme.txt", false);
    let empty = ItemStore::default();
    let xml = build_propfind_response("/gdrive/Documents", Some(&parent), &[&child], &empty);
    assert!(xml.contains("<D:collection/>"));
    assert!(xml.contains("readme.txt"));
    // Two responses — parent + child.
    assert_eq!(xml.matches("<D:response>").count(), 2);
}

#[test]
fn xml_escape_handles_special_chars() {
    assert_eq!(xml_escape("a&b<c>d"), "a&amp;b&lt;c&gt;d");
}

#[test]
fn normalise_path_removes_trailing_slash() {
    assert_eq!(normalise_path("/foo/bar/"), "/foo/bar");
}

#[test]
fn normalise_path_empty_is_root() {
    assert_eq!(normalise_path(""), "/");
}

#[test]
fn normalise_path_strips_absolute_uri() {
    assert_eq!(
        normalise_path("http://localhost:50217/gdrive-personal/a/b.txt"),
        "/gdrive-personal/a/b.txt"
    );
}

#[test]
fn item_path_from_vfs_item() {
    let item = make_item("test.txt", false);
    assert_eq!(item_path(&item), "/gdrive/test.txt");
}

#[tokio::test]
async fn server_starts_and_stops() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items,
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    assert!(server.port() > 0);
    server.stop().await.unwrap();
}

#[tokio::test]
async fn server_propfind_returns_multistatus() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items.clone(),
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let resp = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/"),
        )
        .header("Depth", "0")
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), reqwest::StatusCode::MULTI_STATUS);
    let body = resp.text().await.unwrap();
    assert!(body.contains("multistatus"));
    assert!(body.contains("DAV:"));

    server.stop().await.unwrap();
}

#[tokio::test]
async fn server_get_returns_not_found_for_missing() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items,
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let resp = client
        .get(format!("http://127.0.0.1:{port}/nonexistent"))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), reqwest::StatusCode::NOT_FOUND);
    server.stop().await.unwrap();
}

#[tokio::test]
#[ignore = "requires a registered backend to route write operations"]
async fn server_put_and_get_roundtrip() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items,
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();

    // PUT a file.
    let resp = client
        .put(format!("http://127.0.0.1:{port}/test.txt"))
        .body(b"hello world".to_vec())
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::CREATED);

    // GET it back.
    let resp = client
        .get(format!("http://127.0.0.1:{port}/test.txt"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
    let body = resp.bytes().await.unwrap();
    assert_eq!(&*body, b"hello world");

    server.stop().await.unwrap();
}

#[tokio::test]
#[ignore = "requires a registered backend to route write operations"]
async fn server_mkcol_creates_directory() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items.clone(),
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let resp = client
        .request(
            reqwest::Method::from_bytes(b"MKCOL").unwrap(),
            format!("http://127.0.0.1:{port}/newdir"),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::CREATED);

    // Verify it appears in items.
    let items_guard = items.read().await;
    assert!(
        items_guard
            .at_path("newdir")
            .is_some_and(|item| item.is_dir)
    );

    server.stop().await.unwrap();
}

#[tokio::test]
#[ignore = "requires a registered backend to route write operations"]
async fn server_delete_removes_item() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items.clone(),
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();

    // PUT a file first.
    client
        .put(format!("http://127.0.0.1:{port}/todelete.txt"))
        .body(b"data".to_vec())
        .send()
        .await
        .unwrap();

    // DELETE it.
    let resp = client
        .delete(format!("http://127.0.0.1:{port}/todelete.txt"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::NO_CONTENT);

    server.stop().await.unwrap();
}

#[tokio::test]
async fn server_options_returns_dav_header() {
    let items = Arc::new(RwLock::new(ItemStore::default()));
    let cache_dir = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items,
        cache_dir.path().to_path_buf(),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        Arc::new(tokio::sync::RwLock::new(Vec::new())),
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let resp = client
        .request(
            reqwest::Method::OPTIONS,
            format!("http://127.0.0.1:{port}/"),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::NO_CONTENT);
    let dav_header = resp.headers().get("dav").unwrap();
    assert_eq!(dav_header, "1, 2");

    server.stop().await.unwrap();
}

// ── Mount-table routing ────────────────────────────────────────────────

use cascade_engine::backend::Backend;
use cascade_engine::types::{Change, Cursor, FileEntry, FileId, Quota};
use std::sync::Mutex as StdMutex;
use std::time::Duration;

/// Backend that records the paths it was asked to upload, so a test can
/// assert which backend a write routed to. `upload` succeeds and returns a
/// file entry under the backend's own root.
///
/// `children` maps a parent native id to the entries `list_children` should
/// return, so a test can drive the presenter's on-demand expansion
/// (`expand_root`/`expand_directory`) and assert the resulting item paths.
/// `download` returns fixed bytes so a `GET` against an expanded file fully
/// succeeds rather than erroring, proving the path resolved.
#[derive(Debug)]
struct RecordingBackend {
    id: String,
    uploads: Arc<StdMutex<Vec<String>>>,
    /// Native id of the parent each `upload` was routed to, so a test can
    /// assert parent resolution (e.g. a nested file lands under its directory,
    /// not the backend root).
    upload_parents: Arc<StdMutex<Vec<String>>>,
    /// Content of every `upload` and `update` call, in call order, so a test can
    /// assert exactly which bytes reached the backend.
    writes: Arc<StdMutex<Vec<Vec<u8>>>>,
    children: HashMap<String, Vec<FileEntry>>,
    /// When set, every `upload` and `update` records its content, signals
    /// `entered` and then waits for `release` before returning, so a test can
    /// act while the backend holds the write.
    gate: Option<Gate>,
    /// When set, `download` writes `content` to `path` (another writer
    /// completing that cache entry while the download runs) and then fails.
    download_races: Option<(PathBuf, Vec<u8>)>,
    /// When set, the backend is unreachable for downloads and refuses every
    /// `upload` and `update` with a conflict, writing nothing.
    refuses: bool,
}

/// Lets a test hold a backend write open: see [`RecordingBackend::gate`].
#[derive(Debug, Clone, Default)]
struct Gate {
    entered: Arc<tokio::sync::Notify>,
    release: Arc<tokio::sync::Notify>,
}

impl Gate {
    async fn pass(&self) {
        self.entered.notify_one();
        self.release.notified().await;
    }
}

impl RecordingBackend {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            uploads: Arc::new(StdMutex::new(Vec::new())),
            upload_parents: Arc::new(StdMutex::new(Vec::new())),
            writes: Arc::new(StdMutex::new(Vec::new())),
            children: HashMap::new(),
            gate: None,
            download_races: None,
            refuses: false,
        }
    }

    /// Register the children `list_children(parent_native_id)` returns.
    fn with_children(mut self, parent_native_id: &str, entries: Vec<FileEntry>) -> Self {
        self.children.insert(parent_native_id.to_string(), entries);
        self
    }
}

#[async_trait::async_trait]
impl Backend for RecordingBackend {
    fn id(&self) -> &str {
        &self.id
    }
    fn display_name(&self) -> &'static str {
        "Recording"
    }
    async fn quota(&self) -> anyhow::Result<Option<Quota>> {
        Ok(None)
    }
    async fn changes(&self, _cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
        Ok((vec![], Cursor("rec".to_string())))
    }
    /// The recorded writes are not stored, so the backend holds no path.
    async fn metadata(&self, path: &Path) -> anyhow::Result<FileEntry> {
        Err(BackendError::NotFound(path.display().to_string()).into())
    }
    async fn download(&self, _file: &FileEntry) -> anyhow::Result<Vec<u8>> {
        if self.refuses {
            anyhow::bail!("backend unreachable");
        }
        if let Some((path, content)) = &self.download_races {
            std::fs::write(path, content)?;
            anyhow::bail!("download failed");
        }
        Ok(b"recording-backend-contents".to_vec())
    }
    async fn list_children(&self, parent_native_id: &str) -> anyhow::Result<Vec<FileEntry>> {
        Ok(self
            .children
            .get(parent_native_id)
            .cloned()
            .unwrap_or_default())
    }
    async fn upload(
        &self,
        path: &Path,
        data: &[u8],
        parent_id: &FileId,
    ) -> anyhow::Result<FileEntry> {
        if self.refuses {
            return Err(BackendError::Conflict("refused".to_string()).into());
        }
        self.writes.lock().unwrap().push(data.to_vec());
        if let Some(gate) = &self.gate {
            gate.pass().await;
        }
        self.uploads
            .lock()
            .unwrap()
            .push(path.to_string_lossy().into_owned());
        self.upload_parents
            .lock()
            .unwrap()
            .push(parent_id.0.clone());
        let name = path
            .file_name()
            .map_or_else(|| "file".to_string(), |n| n.to_string_lossy().into_owned());
        Ok(FileEntry::file(
            ItemId::new(&self.id, "uploaded"),
            ItemId(parent_id.0.clone()),
            name,
        ))
    }
    async fn update(&self, file_id: &FileId, data: &[u8]) -> anyhow::Result<FileEntry> {
        if self.refuses {
            return Err(BackendError::Conflict("refused".to_string()).into());
        }
        self.writes.lock().unwrap().push(data.to_vec());
        if let Some(gate) = &self.gate {
            gate.pass().await;
        }
        Ok(FileEntry::file(
            ItemId(file_id.0.clone()),
            ItemId::new(&self.id, "root"),
            "updated".to_string(),
        ))
    }
    async fn create_dir(&self, _path: &Path) -> anyhow::Result<FileEntry> {
        anyhow::bail!("no create_dir")
    }
    async fn delete(&self, _file: &FileEntry) -> anyhow::Result<()> {
        anyhow::bail!("no delete")
    }
    async fn move_entry(&self, _src: &Path, _dst: &Path) -> anyhow::Result<FileEntry> {
        anyhow::bail!("no move")
    }
    async fn poll_interval(&self) -> Option<Duration> {
        None
    }
}

/// Wrap a mount table in the shared-state shape `WebDavServer::start` wants.
fn mount_table(
    pairs: Vec<(PathBuf, Arc<dyn Backend>)>,
) -> Arc<tokio::sync::RwLock<Vec<(PathBuf, Arc<dyn Backend>)>>> {
    Arc::new(tokio::sync::RwLock::new(pairs))
}

fn backend_list(
    backends: Vec<Arc<dyn Backend>>,
) -> Arc<tokio::sync::RwLock<Vec<Arc<dyn Backend>>>> {
    Arc::new(tokio::sync::RwLock::new(backends))
}

fn empty_state(
    mounts: Arc<tokio::sync::RwLock<Vec<(PathBuf, Arc<dyn Backend>)>>>,
    backends: Arc<tokio::sync::RwLock<Vec<Arc<dyn Backend>>>>,
) -> AppState {
    AppState {
        items: Arc::new(RwLock::new(ItemStore::default())),
        cache_dir: PathBuf::from("/tmp/cascade-test-cache"),
        backends,
        mounts,
        db: None,
        expanded: Arc::new(RwLock::new(std::collections::HashSet::new())),
        expand_sem: Arc::new(tokio::sync::Semaphore::new(4)),
        max_body_bytes: DEFAULT_MAX_PUT_BODY_BYTES,
        served: Arc::new(ServedVersions::new()),
    }
}

#[tokio::test]
async fn backend_for_path_routes_custom_named_mount() {
    // Backend id differs from its mount name: id `gdrive-personal` mounted
    // at `personal`. A path under `personal/...` must route to it, not be
    // looked up by the literal first segment as a backend id.
    let backend: Arc<dyn Backend> = Arc::new(RecordingBackend::new("gdrive-personal"));
    let mounts = mount_table(vec![(PathBuf::from("personal"), backend.clone())]);
    let state = empty_state(mounts, backend_list(vec![backend.clone()]));

    let (routed, rest) = backend_for_path(&state, "personal/Documents/report.txt").await;
    assert_eq!(routed.unwrap().id(), "gdrive-personal");
    assert_eq!(rest, "Documents/report.txt");
}

#[tokio::test]
async fn backend_for_path_routes_at_root_backend() {
    // A backend mounted at "/" (empty prefix) owns every path, and the
    // backend-relative path is the whole VFS path unchanged.
    let backend: Arc<dyn Backend> = Arc::new(RecordingBackend::new("gdrive"));
    let mounts = mount_table(vec![(PathBuf::new(), backend.clone())]);
    let state = empty_state(mounts, backend_list(vec![backend.clone()]));

    let (routed, rest) = backend_for_path(&state, "Documents/report.txt").await;
    assert_eq!(routed.unwrap().id(), "gdrive");
    assert_eq!(rest, "Documents/report.txt");
}

#[tokio::test]
async fn backend_for_path_nested_mount_resolves_deepest() {
    // `work` mounted under the at-root backend; `work/repo` must reach the
    // deeper backend, while a sibling path stays with the at-root one.
    let root: Arc<dyn Backend> = Arc::new(RecordingBackend::new("rootb"));
    let work: Arc<dyn Backend> = Arc::new(RecordingBackend::new("workb"));
    // Longest-prefix first, matching VfsTree ordering.
    let mounts = mount_table(vec![
        (PathBuf::from("work"), work.clone()),
        (PathBuf::new(), root.clone()),
    ]);
    let state = empty_state(mounts, backend_list(vec![work.clone(), root.clone()]));

    let (routed, rest) = backend_for_path(&state, "work/repo/main.rs").await;
    assert_eq!(routed.unwrap().id(), "workb");
    assert_eq!(rest, "repo/main.rs");

    let (routed, rest) = backend_for_path(&state, "Personal/notes.txt").await;
    assert_eq!(routed.unwrap().id(), "rootb");
    assert_eq!(rest, "Personal/notes.txt");
}

#[tokio::test]
async fn propfind_root_lists_custom_mount_directory() {
    let backend: Arc<dyn Backend> = Arc::new(RecordingBackend::new("gdrive-personal"));
    let mounts = mount_table(vec![(PathBuf::from("personal"), backend.clone())]);
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let body = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    // The mount NAME is listed, not the backend id.
    assert!(body.contains("/personal/"), "body: {body}");
    assert!(!body.contains("gdrive-personal"), "body: {body}");
    server.stop().await.unwrap();
}

/// A backend mounted deep (`a/b/c`) with no backend at the intermediate paths
/// produces pure-synthetic ancestor directories. Navigating the deeper one
/// (`/a/b`) must list its child mount (`c`) rather than 404 — the
/// pure-intermediate case at depth > 1.
#[tokio::test]
async fn propfind_lists_pure_intermediate_mount_ancestor() {
    let leaf: Arc<dyn Backend> = Arc::new(RecordingBackend::new("leaf-be"));
    let mounts = mount_table(vec![(PathBuf::from("a/b/c"), leaf.clone())]);
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![leaf.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();
    let client = reqwest::Client::new();

    let body_ab = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/a/b"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        body_ab.contains("/a/b/c"),
        "deep intermediate /a/b must list child mount 'c', not 404; body: {body_ab}"
    );

    // And the shallower intermediate /a lists its child segment 'b'.
    let body_a = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/a"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        body_a.contains("/a/b"),
        "intermediate /a must list 'b'; body: {body_a}"
    );
    server.stop().await.unwrap();
}

/// A backend mounted *inside* another backend's subtree (e.g. `work/projects`)
/// must appear when listing the parent directory (`/work`) — the nested-mount
/// shadowing the design promises, now wired through the `WebDAV` `PROPFIND`
/// path (previously only `NFS` injected child mount dirs).
#[tokio::test]
async fn propfind_lists_nested_mount_in_parent_directory() {
    let root_be: Arc<dyn Backend> = Arc::new(RecordingBackend::new("root-be"));
    let proj_be: Arc<dyn Backend> = Arc::new(RecordingBackend::new("proj-be"));
    let mounts = mount_table(vec![
        (PathBuf::from("work/projects"), proj_be.clone()),
        (PathBuf::new(), root_be.clone()),
    ]);

    // Seed the at-root backend's "work" directory at its VFS path so PROPFIND
    // /work finds a real target whose listing the mount dir is injected into.
    let work = VfsItem {
        id: ItemId::new("root-be", "work"),
        parent_id: ItemId::new("root-be", "root"),
        name: "work".to_string(),
        path: "work".to_string(),
        is_dir: true,
        size: None,
        mod_time: None,
        cache_state: CacheState::Online,
        mime_type: None,
    };
    let mut seed = ItemStore::default();
    seed.insert(work.id.0.clone(), work);

    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(seed)),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![root_be.clone(), proj_be.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let body = reqwest::Client::new()
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/work"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    assert!(
        body.contains("/work/projects"),
        "nested mount 'projects' must appear under /work; body: {body}"
    );
    server.stop().await.unwrap();
}

#[tokio::test]
async fn propfind_root_lists_at_root_children_inline() {
    // An at-root backend's root children appear directly under "/", with no
    // synthetic mount directory.
    let backend: Arc<dyn Backend> = Arc::new(RecordingBackend::new("gdrive"));
    let mounts = mount_table(vec![(PathBuf::new(), backend.clone())]);
    let items = Arc::new(RwLock::new(ItemStore::default()));
    {
        // Seed a root-level item as the sync runner would: parent is the
        // backend's `:root` alias, path has no mount prefix.
        let mut guard = items.write().await;
        let mut item = make_item("Documents", true);
        item.id = ItemId::new("gdrive", "doc1");
        item.parent_id = ItemId::new("gdrive", "root");
        item.path = "Documents".to_string();
        guard.insert(item.id.0.clone(), item);
    }
    let server = WebDavServer::start(
        "127.0.0.1:0",
        items,
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let body = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    // The root item is listed directly under "/", not as a "gdrive" dir.
    assert!(body.contains("/Documents/"), "body: {body}");
    assert!(!body.contains("/gdrive/"), "body: {body}");
    server.stop().await.unwrap();
}

#[tokio::test]
async fn put_routes_to_custom_mount_backend() {
    let backend = Arc::new(RecordingBackend::new("gdrive-personal"));
    let uploads = backend.uploads.clone();
    let backend_dyn: Arc<dyn Backend> = backend;
    let mounts = mount_table(vec![(PathBuf::from("personal"), backend_dyn.clone())]);
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let resp = reqwest::Client::new()
        .put(format!("http://127.0.0.1:{port}/personal/report.txt"))
        .body(b"hello".to_vec())
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::CREATED);

    // The upload reached the custom-mount backend with the mount prefix
    // stripped (backend-relative path).
    let recorded = uploads.lock().unwrap().clone();
    assert_eq!(recorded, vec!["report.txt".to_string()]);
    server.stop().await.unwrap();
}

/// A PUT into a nested directory under a custom-named mount must resolve the
/// parent from the mount-prefixed item path, not by reconstructing
/// `/{backend_id}/...`. With the backend id (`gdrive-personal`) differing from
/// the mount name (`personal`), the old reconstruction missed the seeded
/// directory item and fell back to the backend root; this pins it to the
/// directory.
#[tokio::test]
async fn put_nested_under_custom_mount_resolves_parent_not_root() {
    let backend = Arc::new(RecordingBackend::new("gdrive-personal"));
    let parents = backend.upload_parents.clone();
    let backend_dyn: Arc<dyn Backend> = backend;
    let mounts = mount_table(vec![(PathBuf::from("personal"), backend_dyn.clone())]);

    // Seed a Documents directory at its full mount-prefixed VFS path.
    let docs = VfsItem {
        id: ItemId::new("gdrive-personal", "docs"),
        parent_id: ItemId::new("gdrive-personal", "root"),
        name: "Documents".to_string(),
        path: "personal/Documents".to_string(),
        is_dir: true,
        size: None,
        mod_time: None,
        cache_state: CacheState::Online,
        mime_type: None,
    };
    let mut seed = ItemStore::default();
    seed.insert(docs.id.0.clone(), docs);

    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(seed)),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let resp = reqwest::Client::new()
        .put(format!(
            "http://127.0.0.1:{port}/personal/Documents/report.txt"
        ))
        .body(b"hi".to_vec())
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::CREATED);

    let recorded = parents.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec!["gdrive-personal:docs".to_string()],
        "nested PUT must be parented to the Documents dir, not the backend root"
    );
    server.stop().await.unwrap();
}

#[tokio::test]
async fn put_routes_to_at_root_backend() {
    let backend = Arc::new(RecordingBackend::new("gdrive"));
    let uploads = backend.uploads.clone();
    let backend_dyn: Arc<dyn Backend> = backend;
    let mounts = mount_table(vec![(PathBuf::new(), backend_dyn.clone())]);
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let resp = reqwest::Client::new()
        .put(format!("http://127.0.0.1:{port}/report.txt"))
        .body(b"hello".to_vec())
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::CREATED);

    // The at-root backend receives the path verbatim (no prefix to strip).
    let recorded = uploads.lock().unwrap().clone();
    assert_eq!(recorded, vec!["report.txt".to_string()]);
    server.stop().await.unwrap();
}

// ── Lazy expansion under a non-root mount ───────────────────────────────

#[tokio::test]
async fn expand_root_under_non_root_mount_prefixes_child_paths() {
    // The whole point of the multi-backend refactor: a backend whose
    // `changes()` returns nothing (like Google Drive on initial sync) has
    // its real content loaded on demand via `list_children`. Under a
    // non-root mount, those expanded children must carry the mount-prefixed
    // VFS path, or PROPFIND/GET 404 because the rendered href omits the
    // mount segment the client requested.
    //
    // Mount `gdrive-personal` at `personal`. `list_children("root")`
    // returns one file `report.txt`. PROPFIND /personal must render the
    // child href as /personal/report.txt, and a GET on that path must
    // resolve and return the file body (not 404).
    let backend = Arc::new(RecordingBackend::new("gdrive-personal").with_children(
        "root",
        vec![FileEntry::file(
            ItemId::new("gdrive-personal", "f1"),
            ItemId::new("gdrive-personal", "root"),
            "report.txt".to_string(),
        )],
    ));
    let backend_dyn: Arc<dyn Backend> = backend;
    let mounts = mount_table(vec![(PathBuf::from("personal"), backend_dyn.clone())]);
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    let body = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/personal"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    // The child href carries the mount prefix; the bare-basename form must
    // not appear as a top-level href.
    assert!(
        body.contains("/personal/report.txt"),
        "expanded child must render under the mount prefix; body: {body}"
    );

    // The expanded file is GET-reachable at the prefixed path.
    let resp = client
        .get(format!("http://127.0.0.1:{port}/personal/report.txt"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        reqwest::StatusCode::OK,
        "GET under a non-root mount must resolve, not 404"
    );
    let bytes = resp.bytes().await.unwrap();
    assert_eq!(bytes.as_ref(), b"recording-backend-contents");

    server.stop().await.unwrap();
}

#[tokio::test]
async fn expand_root_at_root_mount_yields_unprefixed_child_paths() {
    // A backend mounted at "/" (empty prefix) must keep the pre-refactor
    // single-backend path shape: expanded children carry the bare basename
    // with no mount segment, so the href and GET path are byte-identical to
    // today.
    let backend = Arc::new(RecordingBackend::new("gdrive").with_children(
        "root",
        vec![FileEntry::file(
            ItemId::new("gdrive", "f1"),
            ItemId::new("gdrive", "root"),
            "report.txt".to_string(),
        )],
    ));
    let backend_dyn: Arc<dyn Backend> = backend;
    let mounts = mount_table(vec![(PathBuf::new(), backend_dyn.clone())]);
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        tempfile::tempdir().unwrap().path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mounts,
        None,
    )
    .await
    .unwrap();
    let port = server.port();

    let client = reqwest::Client::new();
    // PROPFIND "/" drives `expand_root` for the at-root backend, listing
    // its children inline under the root.
    let body = client
        .request(
            reqwest::Method::from_bytes(b"PROPFIND").unwrap(),
            format!("http://127.0.0.1:{port}/"),
        )
        .header("Depth", "1")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    // Unprefixed href — no synthetic mount segment.
    assert!(
        body.contains("/report.txt"),
        "at-root child must render unprefixed; body: {body}"
    );

    let resp = client
        .get(format!("http://127.0.0.1:{port}/report.txt"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        reqwest::StatusCode::OK,
        "at-root expanded child must resolve at the unprefixed path"
    );
    let bytes = resp.bytes().await.unwrap();
    assert_eq!(bytes.as_ref(), b"recording-backend-contents");

    server.stop().await.unwrap();
}

/// A request body source whose connection fails: every read is an error.
#[derive(Debug, Clone, Copy)]
struct FailingReader;

impl tokio::io::AsyncRead for FailingReader {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        _buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Err(std::io::Error::other("connection lost")))
    }
}

/// A body that yields `prefix` and then fails.
fn failing_body(prefix: &'static [u8]) -> Body {
    let reader = tokio::io::AsyncReadExt::chain(prefix, FailingReader);
    Body::from_stream(tokio_util::io::ReaderStream::new(reader))
}

/// Drive one `PUT /drive/big.bin` and return the status and what the backend was
/// given. With `existing`, the path is already known so the write goes through
/// `Backend::update` rather than `Backend::upload`.
async fn put_once(body: Body, existing: bool) -> (StatusCode, Vec<Vec<u8>>) {
    put_with_limit(body, existing, DEFAULT_MAX_PUT_BODY_BYTES).await
}

/// [`put_once`] against a server that accepts at most `limit` bytes.
async fn put_with_limit(body: Body, existing: bool, limit: usize) -> (StatusCode, Vec<Vec<u8>>) {
    let backend = Arc::new(RecordingBackend::new("drive"));
    let writes = backend.writes.clone();
    let (state, _cache) = put_state(backend, existing, limit).await;
    let status = handle_put(&state, "/drive/big.bin", put_request(body))
        .await
        .status();
    let writes = writes.lock().unwrap().clone();
    (status, writes)
}

/// Server state with `backend` mounted at `drive`, a fresh cache directory (kept
/// alive by the returned guard) and a body limit of `limit`. With `existing`,
/// `/drive/big.bin` is already known as `drive:big`, so a `PUT` to it goes
/// through `Backend::update`.
async fn put_state(
    backend: Arc<RecordingBackend>,
    existing: bool,
    limit: usize,
) -> (AppState, tempfile::TempDir) {
    let backend_dyn: Arc<dyn Backend> = backend;
    let cache = tempfile::tempdir().unwrap();
    let mut state = empty_state(
        mount_table(vec![(PathBuf::from("drive"), backend_dyn.clone())]),
        backend_list(vec![backend_dyn]),
    );
    state.cache_dir = cache.path().to_path_buf();
    state.max_body_bytes = limit;
    if existing {
        let mut item = make_item("big.bin", false);
        item.id = ItemId::new("drive", "big");
        item.parent_id = ItemId::new("drive", "root");
        item.path = "drive/big.bin".to_string();
        state.items.write().await.insert(item.id.0.clone(), item);
    }
    (state, cache)
}

/// A `PUT /drive/big.bin` request carrying `body`.
fn put_request(body: Body) -> Request {
    Request::builder()
        .method(Method::PUT)
        .uri("/drive/big.bin")
        .body(body)
        .unwrap()
}

/// The server accepts a `PUT` body of up to 10 MiB, and refuses a larger one
/// with `413` without writing anything, whether or not it declares its length.
#[tokio::test]
async fn server_put_limit_is_ten_mebibytes() {
    const TEN_MEBIBYTES: usize = 10 * 1024 * 1024;
    let backend = Arc::new(RecordingBackend::new("drive"));
    let writes = backend.writes.clone();
    let backend_dyn: Arc<dyn Backend> = backend;
    let cache = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        cache.path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mount_table(vec![(PathBuf::from("drive"), backend_dyn)]),
        None,
    )
    .await
    .unwrap();
    let url = format!("http://127.0.0.1:{}/drive/big.bin", server.port());
    let client = reqwest::Client::new();

    let whole = vec![b'x'; TEN_MEBIBYTES];
    let status = client
        .put(&url)
        .body(whole.clone())
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, reqwest::StatusCode::CREATED);
    assert_eq!(*writes.lock().unwrap(), [whole]);
    writes.lock().unwrap().clear();

    let over = vec![b'x'; TEN_MEBIBYTES + 1];
    let streamed = unsized_body(over.clone());
    for body in [reqwest::Body::from(over), streamed] {
        let status = client.put(&url).body(body).send().await.unwrap().status();
        assert_eq!(status, reqwest::StatusCode::PAYLOAD_TOO_LARGE);
        assert!(writes.lock().unwrap().is_empty());
    }
    server.stop().await.unwrap();
}

/// `content` as a request body without a declared length.
fn unsized_body(content: Vec<u8>) -> reqwest::Body {
    reqwest::Body::wrap_stream(tokio_util::io::ReaderStream::new(std::io::Cursor::new(
        content,
    )))
}

#[tokio::test]
async fn put_whose_body_fails_part_way_writes_nothing() {
    let mut violations = Vec::new();
    for existing in [false, true] {
        let (status, writes) = put_once(failing_body(b"partial"), existing).await;
        if !status.is_client_error() || !writes.is_empty() {
            let lengths: Vec<usize> = writes.iter().map(Vec::len).collect();
            violations.push(format!(
                "existing={existing}: {status}, backend got lengths {lengths:?}"
            ));
        }
    }
    assert!(violations.is_empty(), "{violations:#?}");
}

/// The limit is inclusive, and a body over it is refused whether or not it
/// declares its length.
#[tokio::test]
async fn put_over_the_limit_is_refused_without_writing() {
    const LIMIT: usize = 8;
    for existing in [false, true] {
        let (status, writes) = put_with_limit(Body::from("12345678"), existing, LIMIT).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(writes, [b"12345678".to_vec()]);

        let declared = Body::from("123456789");
        let undeclared = Body::from_stream(tokio_util::io::ReaderStream::new(&b"123456789"[..]));
        for body in [declared, undeclared] {
            let (status, writes) = put_with_limit(body, existing, LIMIT).await;
            assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
            assert!(writes.is_empty(), "backend was given {writes:?}");
        }
    }
}

/// The same failure over a real connection: the client declares more bytes than
/// it sends, then closes its side.
#[tokio::test]
async fn put_cut_short_on_the_wire_writes_nothing() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let backend = Arc::new(RecordingBackend::new("drive"));
    let writes = backend.writes.clone();
    let backend_dyn: Arc<dyn Backend> = backend;
    let cache = tempfile::tempdir().unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        cache.path().to_path_buf(),
        backend_list(vec![backend_dyn.clone()]),
        mount_table(vec![(PathBuf::from("drive"), backend_dyn)]),
        None,
    )
    .await
    .unwrap();

    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", server.port()))
        .await
        .unwrap();
    stream
        .write_all(
            b"PUT /drive/cut.bin HTTP/1.1\r\nHost: localhost\r\nContent-Length: 1000\r\n\r\npartial",
        )
        .await
        .unwrap();
    stream.shutdown().await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();

    let lengths: Vec<usize> = writes.lock().unwrap().iter().map(Vec::len).collect();
    assert!(
        response.starts_with("HTTP/1.1 400") && lengths.is_empty(),
        "response: {response:?}, backend got lengths {lengths:?}"
    );
    server.stop().await.unwrap();
}

/// A failed cache write leaves the entry it was replacing as it was: that entry
/// may be another writer's whole content, and a stale entry is removed by the
/// `PUT` whose backend may have stored new content.
#[cfg(unix)]
#[tokio::test]
async fn failed_cache_write_keeps_the_entry_it_was_replacing() {
    use std::os::unix::fs::PermissionsExt as _;

    let cache = tempfile::tempdir().unwrap();
    let entry = cache.path().join("drive_big");
    write_cache_file(&entry, b"previous").await.unwrap();
    // A directory no file can be created in makes the write fail.
    std::fs::set_permissions(cache.path(), std::fs::Permissions::from_mode(0o555)).unwrap();

    let written = write_cache_file(&entry, b"new").await;

    std::fs::set_permissions(cache.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    written.unwrap_err();
    assert_eq!(file_names(cache.path()), ["drive_big"]);
    assert_eq!(std::fs::read(&entry).unwrap(), b"previous");
}

/// A `GET` whose download fails leaves alone the entry another writer cached
/// while it ran.
#[tokio::test]
async fn failed_download_keeps_an_entry_another_writer_cached() {
    let cache = tempfile::tempdir().unwrap();
    let entry = cache.path().join("drive_big");
    let mut backend = RecordingBackend::new("drive");
    backend.download_races = Some((entry.clone(), b"other writer".to_vec()));
    let (mut state, _unused_cache) =
        put_state(Arc::new(backend), true, DEFAULT_MAX_PUT_BODY_BYTES).await;
    state.cache_dir = cache.path().to_path_buf();

    let status = handle_get(&state, "/drive/big.bin", &HeaderMap::new())
        .await
        .status();

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(std::fs::read(&entry).unwrap(), b"other writer");
}

/// A `PUT` carrying `Content-Range` asks for part of the file to be replaced,
/// which the backends cannot do; storing the fragment as the whole file would
/// lose the rest of it.
#[tokio::test]
async fn put_with_content_range_is_refused_without_writing() {
    for existing in [false, true] {
        let backend = Arc::new(RecordingBackend::new("drive"));
        let writes = backend.writes.clone();
        let (state, _cache) = put_state(backend, existing, DEFAULT_MAX_PUT_BODY_BYTES).await;
        let mut request = put_request(Body::from("5678"));
        request.headers_mut().insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 4-7/8"),
        );
        let status = handle_put(&state, "/drive/big.bin", request).await.status();
        let writes = writes.lock().unwrap().clone();
        assert_eq!(
            (status, writes),
            (StatusCode::BAD_REQUEST, vec![]),
            "existing={existing}"
        );
    }
}

/// Names of the files in `dir`, sorted.
fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|found| found.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Once a `PUT` has handed new content to the backend, the old cache entry is
/// gone even if the request is dropped before it finishes, so a later `GET`
/// cannot serve the content the backend has replaced.
#[tokio::test]
async fn put_dropped_during_the_backend_write_leaves_no_old_entry() {
    let mut backend = RecordingBackend::new("drive");
    let gate = Gate::default();
    backend.gate = Some(gate.clone());
    let (state, cache) = put_state(Arc::new(backend), true, DEFAULT_MAX_PUT_BODY_BYTES).await;
    let entry = cache.path().join("drive_big");
    std::fs::write(&entry, b"previous").unwrap();

    tokio::select! {
        response = handle_put(&state, "/drive/big.bin", put_request(Body::from("new"))) => {
            panic!("the gated backend write returned {}", response.status());
        }
        () = gate.entered.notified() => {}
    }

    assert_eq!(file_names(cache.path()), Vec::<String>::new());
}

/// Start a server on `cache_dir` and stop it again, returning what is left in
/// the directory once it has started.
async fn cache_files_after_start(cache_dir: &Path) -> Vec<String> {
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        cache_dir.to_path_buf(),
        backend_list(vec![]),
        mount_table(vec![]),
        None,
    )
    .await
    .unwrap();
    let left = file_names(cache_dir);
    server.stop().await.unwrap();
    left
}

/// Temporary files of a process that is still running (another instance
/// sharing the cache directory) are left alone when a server starts, as are
/// names it does not recognise and finished entries.
#[tokio::test]
async fn server_start_keeps_temporary_files_of_a_running_process() {
    let cache = tempfile::tempdir().unwrap();
    let running = format!(".partial-{}-0", std::process::id());
    std::fs::write(cache.path().join(&running), b"half").unwrap();
    std::fs::write(cache.path().join(".partial-unknown"), b"half").unwrap();
    std::fs::write(cache.path().join("drive_big"), b"whole").unwrap();

    let left = cache_files_after_start(cache.path()).await;

    assert_eq!(left, [running.as_str(), ".partial-unknown", "drive_big"]);
}

/// Temporary files a process left behind when it ended are removed when a
/// server starts.
#[cfg(unix)]
#[tokio::test]
async fn server_start_removes_temporary_files_of_an_ended_process() {
    let mut ended = std::process::Command::new("true").spawn().unwrap();
    let ended_pid = ended.id();
    ended.wait().unwrap();
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(
        cache.path().join(format!(".partial-{ended_pid}-0")),
        b"half",
    )
    .unwrap();
    std::fs::write(cache.path().join("drive_big"), b"whole").unwrap();

    let left = cache_files_after_start(cache.path()).await;

    assert_eq!(left, ["drive_big"]);
}

/// A backend write that outlasts its timeout is answered `504 Gateway Timeout`.
#[tokio::test(start_paused = true)]
async fn put_whose_backend_write_times_out_is_a_gateway_timeout() {
    for existing in [false, true] {
        let mut backend = RecordingBackend::new("drive");
        backend.gate = Some(Gate::default());
        let (state, _cache) =
            put_state(Arc::new(backend), existing, DEFAULT_MAX_PUT_BODY_BYTES).await;
        let status = handle_put(
            &state,
            "/drive/big.bin",
            put_request(Body::from("never stored")),
        )
        .await
        .status();
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "existing={existing}");
    }
}

/// A body without a declared length that arrives in many small frames is
/// spooled whole, and the spool file goes when the body does.
#[tokio::test]
async fn put_body_in_many_small_frames_is_spooled_whole() {
    let sent: Vec<u8> = (0..=u8::MAX).cycle().take(4096).collect();
    let frames = Body::from_stream(tokio_util::io::ReaderStream::with_capacity(
        std::io::Cursor::new(sent.clone()),
        1,
    ));
    let cache = tempfile::tempdir().unwrap();
    let body = crate::spool::spool_put_body(frames, sent.len(), cache.path())
        .await
        .unwrap();
    let content = Content::Source(&body).to_bytes().await.unwrap();
    assert_eq!(content.as_ref(), sent.as_slice());
    drop(body);
    assert_eq!(file_names(cache.path()), Vec::<String>::new());
}

/// A save the backend refuses leaves the cached copy as it was, readable even
/// while the backend is unreachable.
#[tokio::test]
async fn put_the_backend_refuses_keeps_the_cached_copy() {
    let mut backend = RecordingBackend::new("drive");
    backend.refuses = true;
    let (state, cache) = put_state(Arc::new(backend), true, DEFAULT_MAX_PUT_BODY_BYTES).await;
    std::fs::write(cache.path().join("drive_big"), b"previous").unwrap();

    let status = handle_put(&state, "/drive/big.bin", put_request(Body::from("new")))
        .await
        .status();
    assert_eq!(status, StatusCode::CONFLICT);

    let response = handle_get(&state, "/drive/big.bin", &HeaderMap::new()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let served = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(served.as_ref(), b"previous");
}

/// A backend write that times out may still have stored the new content, so
/// the cached copy of the old content is removed.
#[tokio::test(start_paused = true)]
async fn put_whose_backend_write_times_out_removes_the_cached_copy() {
    let mut backend = RecordingBackend::new("drive");
    backend.gate = Some(Gate::default());
    let (state, cache) = put_state(Arc::new(backend), true, DEFAULT_MAX_PUT_BODY_BYTES).await;
    std::fs::write(cache.path().join("drive_big"), b"previous").unwrap();

    let status = handle_put(&state, "/drive/big.bin", put_request(Body::from("new")))
        .await
        .status();

    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(file_names(cache.path()), Vec::<String>::new());
}

/// A cache write dropped part way (its request dropped when the client
/// disconnects), even while its temporary file is still being created, leaves
/// no temporary file behind.
#[test]
fn cache_write_dropped_while_creating_its_file_leaves_nothing() {
    // One blocking thread, held busy, so any file operation the write hands to
    // the blocking pool is still queued when the write is dropped.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let cache = tempfile::tempdir().unwrap();
    let entry = cache.path().join("drive_big");
    runtime.block_on(async {
        let (release, held) = std::sync::mpsc::channel::<()>();
        let busy = tokio::task::spawn_blocking(move || held.recv());
        // A zero timeout polls the write once and then drops it.
        tokio::time::timeout(Duration::ZERO, write_cache_file(&entry, b"content"))
            .await
            .unwrap_err();
        release.send(()).unwrap();
        busy.await.unwrap().unwrap();
        // Runs after anything the write queued, on the one blocking thread.
        tokio::task::spawn_blocking(|| ()).await.unwrap();
    });
    assert_eq!(file_names(cache.path()), Vec::<String>::new());
}

/// A request body source that counts the bytes read from it.
#[derive(Debug)]
struct CountingReader {
    remaining: usize,
    read: Arc<std::sync::atomic::AtomicUsize>,
}

impl tokio::io::AsyncRead for CountingReader {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let n = buf.remaining().min(self.remaining);
        buf.put_slice(&vec![b'x'; n]);
        self.remaining -= n;
        self.read.fetch_add(n, Ordering::Relaxed);
        std::task::Poll::Ready(Ok(()))
    }
}

/// Send a body of `len` bytes without a declared length to a server that
/// accepts `limit`, returning the status and how many bytes the server read.
async fn put_counting(len: usize, limit: usize) -> (StatusCode, usize) {
    let read = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let reader = CountingReader {
        remaining: len,
        read: Arc::clone(&read),
    };
    let body = Body::from_stream(tokio_util::io::ReaderStream::with_capacity(reader, 1));
    let (state, _cache) = put_state(Arc::new(RecordingBackend::new("drive")), false, limit).await;
    let status = handle_put(&state, "/drive/big.bin", put_request(body))
        .await
        .status();
    (status, read.load(Ordering::Relaxed))
}

/// A body refused as too large is still read to its end when it is at most
/// twice the limit, so the client has finished sending and receives the `413`
/// rather than a reset connection. A larger one is read no further than that.
#[tokio::test]
async fn put_refused_as_too_large_is_read_through_up_to_twice_the_limit() {
    const LIMIT: usize = 8;
    assert_eq!(
        put_counting(2 * LIMIT, LIMIT).await,
        (StatusCode::PAYLOAD_TOO_LARGE, 2 * LIMIT)
    );
    assert_eq!(
        put_counting(10 * LIMIT, LIMIT).await,
        (StatusCode::PAYLOAD_TOO_LARGE, 2 * LIMIT + 1)
    );
}

/// A cache write never truncates or replaces a temporary file that already
/// exists, such as one another process with the same process id (in another
/// pid namespace) is writing into a shared cache directory.
#[tokio::test]
async fn cache_write_never_reuses_an_existing_temporary_file() {
    const CANDIDATES: u64 = 10_000;
    let cache = tempfile::tempdir().unwrap();
    for n in 0..CANDIDATES {
        let name = format!(".partial-{}-{n}", std::process::id());
        std::fs::write(cache.path().join(name), b"other").unwrap();
    }
    write_cache_file(&cache.path().join("drive_big"), b"whole")
        .await
        .unwrap();
    let untouched = (0..CANDIDATES)
        .filter(|n| {
            let name = format!(".partial-{}-{n}", std::process::id());
            std::fs::read(cache.path().join(name)).is_ok_and(|content| content == b"other")
        })
        .count();
    assert_eq!(untouched, usize::try_from(CANDIDATES).unwrap());
    assert_eq!(
        std::fs::read(cache.path().join("drive_big")).unwrap(),
        b"whole"
    );
}

/// A cache directory that cannot be swept (here, a path that is a file) does
/// not stop the server starting.
#[tokio::test]
async fn server_starts_when_the_cache_directory_cannot_be_swept() {
    let parent = tempfile::tempdir().unwrap();
    let not_a_directory = parent.path().join("cache");
    std::fs::write(&not_a_directory, b"").unwrap();
    let server = WebDavServer::start(
        "127.0.0.1:0",
        Arc::new(RwLock::new(ItemStore::default())),
        not_a_directory,
        backend_list(vec![]),
        mount_table(vec![]),
        None,
    )
    .await
    .unwrap();
    server.stop().await.unwrap();
}

/// A backend whose every file is, or is not, in a `reads = latest` scope.
struct LatestBackend {
    latest: bool,
}

#[async_trait::async_trait]
impl Backend for LatestBackend {
    fn id(&self) -> &'static str {
        "mem"
    }
    fn display_name(&self) -> &'static str {
        "mem"
    }
    async fn quota(&self) -> anyhow::Result<Option<cascade_engine::types::Quota>> {
        Ok(None)
    }
    async fn changes(
        &self,
        _: Option<&cascade_engine::types::Cursor>,
    ) -> anyhow::Result<(
        Vec<cascade_engine::types::Change>,
        cascade_engine::types::Cursor,
    )> {
        anyhow::bail!("unused")
    }
    async fn metadata(&self, _: &Path) -> anyhow::Result<cascade_engine::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn download(&self, _: &cascade_engine::types::FileEntry) -> anyhow::Result<Vec<u8>> {
        Ok(b"fresh".to_vec())
    }
    async fn upload(
        &self,
        _: &Path,
        _: &[u8],
        _: &cascade_engine::types::FileId,
    ) -> anyhow::Result<cascade_engine::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn update(
        &self,
        _: &cascade_engine::types::FileId,
        _: &[u8],
    ) -> anyhow::Result<cascade_engine::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn create_dir(&self, _: &Path) -> anyhow::Result<cascade_engine::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn delete(&self, _: &cascade_engine::types::FileEntry) -> anyhow::Result<()> {
        anyhow::bail!("unused")
    }
    async fn move_entry(
        &self,
        _: &Path,
        _: &Path,
    ) -> anyhow::Result<cascade_engine::types::FileEntry> {
        anyhow::bail!("unused")
    }
    async fn poll_interval(&self) -> Option<std::time::Duration> {
        None
    }
    async fn reads_latest(&self, _: &cascade_engine::types::FileEntry) -> anyhow::Result<bool> {
        Ok(self.latest)
    }
}

/// A GET of a file whose scope reads `latest` drops the cached copy first, so
/// the content is fetched from the backend; a `local` scope keeps it.
#[tokio::test]
async fn a_latest_scope_drops_the_cached_copy_before_a_get() {
    for latest in [true, false] {
        let backend: Arc<dyn Backend> = Arc::new(LatestBackend { latest });
        let mut state = empty_state(mount_table(Vec::new()), backend_list(vec![backend]));
        let cache = tempfile::tempdir().unwrap();
        state.cache_dir = cache.path().to_path_buf();
        let entry = cascade_engine::types::FileEntry::file(
            ItemId::new("mem", "doc.txt"),
            ItemId::new("mem", ""),
            "doc.txt".into(),
        );
        state
            .items
            .write()
            .await
            .insert("mem:doc.txt".into(), VfsItem::from(entry));
        let cache_path = state.cache_dir.join(safe_filename("mem:doc.txt"));
        std::fs::write(&cache_path, b"stale").unwrap();
        drop_cache_if_latest(&state, "mem:doc.txt", "mem", &cache_path)
            .await
            .unwrap();
        assert_eq!(cache_path.exists(), !latest, "latest = {latest}");
    }
}

/// Each scope-policy refusal reaches a `WebDAV` client as a specific status,
/// never a bare 500.
#[test]
fn scope_policy_refusals_map_to_specific_statuses() {
    use cascade_engine::commit::{CommitError, ContentVersion, FencingToken};
    let cases = [
        (
            CommitError::FenceRequired { path: "a".into() },
            StatusCode::LOCKED,
        ),
        (
            CommitError::StaleFence {
                scope: "a".into(),
                presented: FencingToken(1),
                highest: FencingToken(2),
            },
            StatusCode::LOCKED,
        ),
        (
            CommitError::FenceOutOfScope {
                path: "a".into(),
                scope: "b".into(),
            },
            StatusCode::LOCKED,
        ),
        (
            CommitError::Rejected {
                path: "a".into(),
                actual: Some(ContentVersion::new("1")),
            },
            StatusCode::CONFLICT,
        ),
        (
            CommitError::PreconditionFailed {
                path: "a".into(),
                expected: None,
                actual: None,
            },
            StatusCode::PRECONDITION_FAILED,
        ),
        (
            CommitError::PolicyUnavailable {
                key: "class",
                value: "volume".into(),
                reason: "test",
            },
            StatusCode::FORBIDDEN,
        ),
        (
            CommitError::Unsupported {
                backend: "mem".into(),
                operation: "test",
            },
            StatusCode::NOT_IMPLEMENTED,
        ),
    ];
    for (refusal, status) in cases {
        let error = anyhow::Error::from(refusal.clone());
        assert_eq!(backend_error_status(&error), status, "{refusal}");
    }
}

/// State serving one local backend mounted at the root, with a cache
/// directory of its own.
fn local_state(root: &Path, cache: &Path) -> (AppState, Arc<dyn Backend>) {
    let config: toml::Value =
        toml::from_str(&format!("root_path = {:?}", root.to_str().unwrap())).unwrap();
    let backend: Arc<dyn Backend> =
        Arc::from(cascade_backend_local::create_backend(&config).unwrap());
    let mut state = empty_state(
        mount_table(vec![(PathBuf::new(), backend.clone())]),
        backend_list(vec![backend.clone()]),
    );
    state.cache_dir = cache.to_path_buf();
    (state, backend)
}

fn conditional_put(body: &str, conditions: &[(header::HeaderName, String)]) -> Request {
    let mut builder = axum::http::Request::builder().method("PUT").uri("/doc.txt");
    for (name, value) in conditions {
        builder = builder.header(name, value);
    }
    builder.body(Body::from(body.to_owned())).unwrap()
}

/// Several `WebDAV` `PUT`s naming the same `If-Match` version, racing: exactly
/// one lands and the rest get `412`, in every round.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_conditional_puts_have_one_winner() {
    const WRITERS: usize = 8;
    const ROUNDS: usize = 20;
    for round in 0..ROUNDS {
        let root = tempfile::tempdir().unwrap();
        let cache = tempfile::tempdir().unwrap();
        let (state, backend) = local_state(root.path(), cache.path());
        std::fs::write(root.path().join("doc.txt"), b"base").unwrap();
        let version = backend
            .committed_version(Path::new("doc.txt"))
            .await
            .unwrap()
            .unwrap();
        let etag = format!("\"{}\"", version.as_str());
        let barrier = Arc::new(tokio::sync::Barrier::new(WRITERS));
        let mut writers = Vec::new();
        for writer in 0..WRITERS {
            let (state, barrier) = (state.clone(), Arc::clone(&barrier));
            let req = conditional_put(
                &format!("writer {writer}"),
                &[(header::IF_MATCH, etag.clone())],
            );
            writers.push(tokio::spawn(async move {
                barrier.wait().await;
                handle_put(&state, "/doc.txt", req).await.status()
            }));
        }
        let mut statuses = Vec::new();
        for writer in writers {
            statuses.push(writer.await.unwrap());
        }
        let won = statuses.iter().filter(|s| s.is_success()).count();
        let refused = statuses
            .iter()
            .filter(|s| **s == StatusCode::PRECONDITION_FAILED)
            .count();
        assert_eq!(
            (won, refused),
            (1, WRITERS - 1),
            "round {round}: {statuses:?}"
        );
    }
}

/// `If-Match` on a missing resource is `412`; `If-None-Match: *` creates only
/// when absent; a stale `If-Match` writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conditional_puts_follow_rfc_9110() {
    let root = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (state, _) = local_state(root.path(), cache.path());
    let missing = handle_put(
        &state,
        "/doc.txt",
        conditional_put("x", &[(header::IF_MATCH, "\"nope\"".to_owned())]),
    )
    .await;
    assert_eq!(missing.status(), StatusCode::PRECONDITION_FAILED);
    assert!(!root.path().join("doc.txt").exists());
    let create = |body: &str| conditional_put(body, &[(header::IF_NONE_MATCH, "*".to_owned())]);
    assert!(
        handle_put(&state, "/doc.txt", create("one"))
            .await
            .status()
            .is_success()
    );
    assert_eq!(
        handle_put(&state, "/doc.txt", create("two")).await.status(),
        StatusCode::PRECONDITION_FAILED
    );
    assert_eq!(std::fs::read(root.path().join("doc.txt")).unwrap(), b"one");
}

/// A `GET` of a file on a backend with committed versions carries that
/// version as its `ETag`, the value a later `If-Match` names.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_get_sends_the_committed_version_as_etag() {
    let root = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (state, backend) = local_state(root.path(), cache.path());
    assert!(
        handle_put(&state, "/doc.txt", conditional_put("one", &[]))
            .await
            .status()
            .is_success()
    );
    let version = backend
        .committed_version(Path::new("doc.txt"))
        .await
        .unwrap()
        .unwrap();
    let expected = format!("\"{}\"", version.as_str());
    let get = handle_get(&state, "/doc.txt", &HeaderMap::new()).await;
    assert_eq!(get.status(), StatusCode::OK);
    assert_eq!(get.headers().get(header::ETAG).unwrap(), expected.as_str());
    let head = handle_head(&state, "/doc.txt").await;
    assert_eq!(head.headers().get(header::ETAG).unwrap(), expected.as_str());
    let current = handle_put(
        &state,
        "/doc.txt",
        conditional_put("two", &[(header::IF_MATCH, expected.clone())]),
    )
    .await;
    assert!(current.status().is_success());
    let late = handle_put(
        &state,
        "/doc.txt",
        conditional_put("three", &[(header::IF_MATCH, expected)]),
    )
    .await;
    assert_eq!(late.status(), StatusCode::PRECONDITION_FAILED);
}

/// The writer's own `GET` straight after its `PUT` returns what it wrote, with no sync runner pass between them: the written item is found at its mount-prefixed path even though the backend names the entry by its backend-relative path.
#[tokio::test]
async fn a_get_straight_after_a_put_returns_the_new_content() {
    for existing in [false, true] {
        let (state, _cache) = put_state(
            Arc::new(RecordingBackend::new("drive")),
            existing,
            DEFAULT_MAX_PUT_BODY_BYTES,
        )
        .await;
        for content in [&b"v1-aaaa"[..], &b"v2-bbbb"[..]] {
            let put = handle_put(&state, "/drive/big.bin", put_request(Body::from(content)))
                .await
                .status();
            assert_eq!(put, StatusCode::CREATED, "existing: {existing}");
            let get = handle_get(&state, "/drive/big.bin", &HeaderMap::new()).await;
            assert_eq!(get.status(), StatusCode::OK, "existing: {existing}");
            let body = axum::body::to_bytes(get.into_body(), usize::MAX)
                .await
                .unwrap();
            assert_eq!(&body[..], content, "existing: {existing}");
        }
    }
}

/// A file written below a directory of the mount is read back at once at its full path: the backend names the entry only by its file name, so the item's path comes from the request, not from the entry.
#[tokio::test]
async fn a_get_straight_after_a_nested_put_returns_the_new_content() {
    let (state, _cache) = put_state(
        Arc::new(RecordingBackend::new("drive")),
        false,
        DEFAULT_MAX_PUT_BODY_BYTES,
    )
    .await;
    let put = handle_put(
        &state,
        "/drive/docs/new.bin",
        put_request(Body::from("nested")),
    )
    .await
    .status();
    assert_eq!(put, StatusCode::CREATED);
    let get = handle_get(&state, "/drive/docs/new.bin", &HeaderMap::new()).await;
    assert_eq!(get.status(), StatusCode::OK);
    let body = axum::body::to_bytes(get.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], b"nested");
}

/// A `HEAD` of a file carries the content digest its backend reports, read
/// when the request is answered rather than from the listing, so a client
/// compares its own copy without a `GET` and never against a stale value.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_head_sends_the_content_digest_read_live() {
    use cascade_engine::digest::{DigestHasher, DigestKind, HEADER};
    let root = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (state, _backend) = local_state(root.path(), cache.path());
    assert!(
        handle_put(&state, "/doc.txt", conditional_put("one", &[]))
            .await
            .status()
            .is_success()
    );
    let digest_of = |data: &[u8]| {
        let mut hasher = DigestHasher::new(DigestKind::Sha256);
        hasher.update(data);
        hasher.finish().to_string()
    };
    let head = handle_head(&state, "/doc.txt").await;
    assert_eq!(
        head.headers().get(HEADER).unwrap(),
        digest_of(b"one").as_str()
    );
    std::fs::write(root.path().join("doc.txt"), b"two").unwrap();
    let head = handle_head(&state, "/doc.txt").await;
    assert_eq!(
        head.headers().get(HEADER).unwrap(),
        digest_of(b"two").as_str()
    );
}

/// A `HEAD` of a directory answers as before, with no content digest: a
/// directory has no content, and asking the local backend for one must not
/// turn the `HEAD` into an error.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_head_of_a_directory_sends_no_content_digest() {
    use cascade_engine::digest::HEADER;
    let root = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let (state, _backend) = local_state(root.path(), cache.path());
    assert!(handle_mkcol(&state, "/dir").await.status().is_success());
    let head = handle_head(&state, "/dir").await;
    assert_eq!(head.status(), StatusCode::OK);
    assert!(head.headers().get(HEADER).is_none());
}
