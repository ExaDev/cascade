use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use crate::commit::FencingToken;
use crate::content::Content;
use crate::digest::{DigestHasher, DigestKind};
use crate::types::ItemId;

/// What a commit asked for.
#[derive(Debug, Clone)]
struct Recorded {
    precondition: Precondition,
    fence: Option<Fence>,
    block_size: Option<u32>,
}

/// A path-addressed backend that commits and versions files the way a real
/// target must, logs which write method each change came through, and can be
/// told to have files committed again under a read.
#[derive(Default)]
struct PathBackend {
    files: Mutex<HashMap<String, (Vec<u8>, u64)>>,
    log: Mutex<Vec<String>>,
    commits: Mutex<Vec<Recorded>>,
    /// Downloads during which another writer commits the file.
    racing_downloads: AtomicU32,
}

impl PathBackend {
    fn with(files: &[(&str, &str)]) -> Arc<Self> {
        let backend = Self::default();
        for (path, body) in files {
            backend
                .files
                .lock()
                .unwrap()
                .insert((*path).to_owned(), (body.as_bytes().to_vec(), 1));
        }
        Arc::new(backend)
    }

    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    fn body(&self, path: &str) -> Option<String> {
        self.files
            .lock()
            .unwrap()
            .get(path)
            .map(|(body, _)| String::from_utf8(body.clone()).unwrap())
    }

    fn entry(path: &str) -> FileEntry {
        FileEntry::file(
            ItemId::new("mem", path),
            ItemId::new("mem", ""),
            path.into(),
        )
    }

    fn put(&self, path: &str, data: &[u8], via: &str) -> FileEntry {
        let mut files = self.files.lock().unwrap();
        let version = files.get(path).map_or(1, |(_, v)| v + 1);
        files.insert(path.to_owned(), (data.to_vec(), version));
        self.log.lock().unwrap().push(format!("{via} {path}"));
        Self::entry(path)
    }
}

fn path_str(path: &Path) -> String {
    path.to_str().unwrap().trim_start_matches('/').to_owned()
}

#[async_trait]
impl Backend for PathBackend {
    fn id(&self) -> &'static str {
        "mem"
    }
    fn display_name(&self) -> &'static str {
        "mem"
    }
    async fn quota(&self) -> anyhow::Result<Option<Quota>> {
        Ok(None)
    }
    async fn changes(&self, _: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
        anyhow::bail!("unused")
    }
    async fn metadata(&self, path: &Path) -> anyhow::Result<FileEntry> {
        let path = path_str(path);
        if self.files.lock().unwrap().contains_key(&path) {
            Ok(Self::entry(&path))
        } else {
            Err(BackendError::NotFound(path).into())
        }
    }
    async fn download(&self, file: &FileEntry) -> anyhow::Result<Vec<u8>> {
        let path = file.id.native_id().to_owned();
        let body = self
            .files
            .lock()
            .unwrap()
            .get(&path)
            .map(|(body, _)| body.clone())
            .ok_or_else(|| BackendError::NotFound(path.clone()))?;
        if self
            .racing_downloads
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            self.put(&path, b"newer", "race");
        }
        Ok(body)
    }
    async fn upload(&self, path: &Path, data: &[u8], _: &FileId) -> anyhow::Result<FileEntry> {
        Ok(self.put(&path_str(path), data, "upload"))
    }
    async fn update(&self, file_id: &FileId, data: &[u8]) -> anyhow::Result<FileEntry> {
        Ok(self.put(file_id.native_id(), data, "update"))
    }
    async fn create_dir(&self, path: &Path) -> anyhow::Result<FileEntry> {
        self.log
            .lock()
            .unwrap()
            .push(format!("mkdir {}", path_str(path)));
        Ok(Self::entry(&path_str(path)))
    }
    async fn delete(&self, file: &FileEntry) -> anyhow::Result<()> {
        self.files.lock().unwrap().remove(file.id.native_id());
        self.log
            .lock()
            .unwrap()
            .push(format!("delete {}", file.id.native_id()));
        Ok(())
    }
    async fn move_entry(&self, src: &Path, dst: &Path) -> anyhow::Result<FileEntry> {
        self.log
            .lock()
            .unwrap()
            .push(format!("move {} {}", path_str(src), path_str(dst)));
        Ok(Self::entry(&path_str(dst)))
    }
    async fn poll_interval(&self) -> Option<Duration> {
        None
    }
    fn path_of_native_id(&self, native_id: &str) -> Option<PathBuf> {
        Some(PathBuf::from(native_id))
    }
    async fn committed_version(&self, path: &Path) -> anyhow::Result<Option<ContentVersion>> {
        Ok(self
            .files
            .lock()
            .unwrap()
            .get(&path_str(path))
            .map(|(_, v)| ContentVersion::new(v.to_string())))
    }
    async fn content_digest(&self, path: &Path) -> anyhow::Result<Option<ContentDigest>> {
        Ok(self
            .files
            .lock()
            .unwrap()
            .get(&path_str(path))
            .map(|(body, _)| {
                let mut hasher = DigestHasher::new(DigestKind::Sha256);
                hasher.update(body);
                hasher.finish()
            }))
    }
    async fn commit(&self, commit: &Commit<'_>) -> anyhow::Result<Committed> {
        let path = path_str(commit.path);
        let actual = self.committed_version(commit.path).await?;
        let expected = match &commit.precondition {
            Precondition::CreateIfAbsent => None,
            Precondition::ReplaceIfVersion(v) => Some(v.clone()),
        };
        if actual != expected {
            return Err(CommitError::PreconditionFailed {
                path: commit.path.to_path_buf(),
                expected,
                actual,
            }
            .into());
        }
        self.commits.lock().unwrap().push(Recorded {
            precondition: commit.precondition.clone(),
            fence: commit.fence.clone(),
            block_size: commit.block_size,
        });
        let entry = self.put(&path, &commit.content.to_bytes().await?, "commit");
        let version = self.committed_version(commit.path).await?.unwrap();
        Ok(Committed { entry, version })
    }
}

fn scoped(inner: &Arc<PathBackend>) -> ScopedBackend {
    let inner: Arc<PathBackend> = Arc::clone(inner);
    ScopedBackend::reading_own_policy(inner, "laptop")
}

fn lease(scope: &str, token: u64) -> Fence {
    Fence {
        scope: scope.into(),
        token: FencingToken(token),
    }
}

fn commit_error(error: &anyhow::Error) -> &CommitError {
    error
        .downcast_ref::<CommitError>()
        .unwrap_or_else(|| panic!("not a commit error: {error:#}"))
}

fn root() -> FileId {
    FileId("mem:".into())
}

#[tokio::test]
async fn a_mount_write_in_a_lease_scope_without_a_held_lease_is_refused() {
    let inner = PathBackend::with(&[
        ("sessions/.cascade", ":policy writers=lease\n"),
        ("sessions/a.jsonl", "old"),
    ]);
    let backend = scoped(&inner);
    let error = backend
        .upload(Path::new("sessions/b.jsonl"), b"new", &root())
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceRequired { .. }
    ));
    let error = backend
        .update(&FileId("mem:sessions/a.jsonl".into()), b"new")
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceRequired { .. }
    ));
    for error in [
        backend
            .delete(&PathBackend::entry("sessions/a.jsonl"))
            .await
            .unwrap_err(),
        backend
            .move_entry(Path::new("sessions/a.jsonl"), Path::new("a.jsonl"))
            .await
            .unwrap_err(),
        backend
            .move_entry(Path::new("notes.txt"), Path::new("sessions/notes.txt"))
            .await
            .unwrap_err(),
        backend
            .create_dir(Path::new("sessions/sub"))
            .await
            .unwrap_err(),
        backend
            .delete_if_version(Path::new("sessions/a.jsonl"), &ContentVersion::new("1"))
            .await
            .unwrap_err(),
    ] {
        assert!(matches!(
            commit_error(&error),
            CommitError::FenceRequired { .. }
        ));
    }
    assert!(inner.log().is_empty(), "{:?}", inner.log());
    assert_eq!(inner.body("sessions/a.jsonl").as_deref(), Some("old"));
}

#[tokio::test]
async fn a_conditional_delete_the_scope_admits_reaches_the_backend_which_refuses_it_by_default() {
    // The test backend does not override `delete_if_version`, so the trait's default answers: a backend that cannot check atomically refuses rather than deleting unchecked.
    let inner = PathBackend::with(&[("notes/a.md", "body")]);
    let error = scoped(&inner)
        .delete_if_version(Path::new("notes/a.md"), &ContentVersion::new("1"))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::Unsupported {
            operation: "conditional delete",
            ..
        }
    ));
    assert_eq!(inner.body("notes/a.md").as_deref(), Some("body"));
}

#[tokio::test]
async fn a_held_lease_commits_mount_writes_under_its_fence() {
    let inner = PathBackend::with(&[("sessions/.cascade", ":policy writers=lease\n")]);
    let backend = scoped(&inner);
    backend.hold_lease(lease("sessions", 7));
    backend
        .upload(Path::new("sessions/a.jsonl"), b"one", &root())
        .await
        .unwrap();
    backend
        .update(&FileId("mem:sessions/a.jsonl".into()), b"two")
        .await
        .unwrap();
    assert_eq!(inner.body("sessions/a.jsonl").as_deref(), Some("two"));
    let commits = inner.commits.lock().unwrap().clone();
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].precondition, Precondition::CreateIfAbsent);
    assert_eq!(
        commits[1].precondition,
        Precondition::ReplaceIfVersion(ContentVersion::new("1"))
    );
    assert!(
        commits
            .iter()
            .all(|c| c.fence == Some(lease("sessions", 7)))
    );
    assert!(inner.log().iter().all(|line| line.starts_with("commit ")));
    backend.release_lease("sessions");
    let error = backend
        .upload(Path::new("sessions/a.jsonl"), b"three", &root())
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceRequired { .. }
    ));
}

#[tokio::test]
async fn writes_outside_a_lease_scope_stay_plain() {
    let inner = PathBackend::with(&[("sessions/.cascade", ":policy writers=lease\n")]);
    let backend = scoped(&inner);
    backend
        .upload(Path::new("notes.txt"), b"x", &root())
        .await
        .unwrap();
    assert_eq!(inner.log(), vec!["upload notes.txt".to_owned()]);
    assert!(inner.commits.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_block_size_scope_commits_mount_writes_with_its_size() {
    let inner = PathBackend::with(&[(".cascade", ":policy block_size=64KiB\n")]);
    let backend = scoped(&inner);
    backend
        .upload(Path::new("db.bin"), b"x", &root())
        .await
        .unwrap();
    let commits = inner.commits.lock().unwrap().clone();
    assert_eq!(commits.len(), 1);
    assert_eq!(commits[0].block_size, Some(64 * 1024));
}

#[tokio::test]
async fn a_volume_scope_refuses_writes() {
    let inner = PathBackend::with(&[(".cascade", ":policy class=volume\n")]);
    let error = scoped(&inner)
        .upload(Path::new("disk.img"), b"x", &root())
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PolicyUnavailable { key: "class", .. }
    ));
    assert!(inner.log().is_empty());
}

/// A volume scope is refused on every read too, so a disabled class is a loud
/// error rather than its files being served as ordinary sync files, and the
/// error says the class is disabled.
#[tokio::test]
async fn a_volume_scope_refuses_reads_while_the_class_is_disabled() {
    let inner = PathBackend::with(&[
        ("vol/.cascade", ":policy class=volume\n"),
        ("vol/disk.img", "old"),
    ]);
    let backend = scoped(&inner);
    let file = PathBackend::entry("vol/disk.img");
    for error in [
        backend.download(&file).await.unwrap_err(),
        backend.read_range(&file, 0, 1).await.unwrap_err(),
    ] {
        assert!(matches!(
            commit_error(&error),
            CommitError::PolicyUnavailable { key: "class", .. }
        ));
        assert!(
            error.to_string().contains("volume class is disabled"),
            "{error:#}"
        );
    }
}

/// The scope's own `.cascade` file stays readable and writable in a volume
/// scope, so the setting that disabled the scope can be read, changed and
/// removed through the mount.
#[tokio::test]
async fn a_volume_scope_keeps_its_cascade_file_editable() {
    let inner = PathBackend::with(&[
        ("vol/.cascade", ":policy class=volume\n"),
        ("vol/disk.img", "old"),
    ]);
    let backend = scoped(&inner);
    let config = PathBackend::entry("vol/.cascade");
    assert_eq!(
        backend.download(&config).await.unwrap(),
        b":policy class=volume\n"
    );
    backend
        .update(&FileId("mem:vol/.cascade".into()), b":policy class=sync\n")
        .await
        .unwrap();
    backend
        .update(&FileId("mem:vol/disk.img".into()), b"new")
        .await
        .unwrap();
    assert_eq!(inner.body("vol/disk.img").as_deref(), Some("new"));
    backend.delete(&config).await.unwrap();
    assert_eq!(inner.body("vol/.cascade"), None);
}

/// Configuring a volume scope through the wrapper is the loud error: a
/// `.cascade` file of any format that sets `class = volume` is refused, in
/// whichever way it is written, and nothing is stored.
#[tokio::test]
async fn writing_a_volume_class_setting_is_refused() {
    let inner = PathBackend::with(&[("vol/.cascade", ":policy class=sync\n")]);
    let backend = scoped(&inner);
    for error in [
        backend
            .upload(
                Path::new("vol/.cascade.toml"),
                b"[policy]\nclass = \"volume\"\n",
                &root(),
            )
            .await
            .unwrap_err(),
        backend
            .update(
                &FileId("mem:vol/.cascade".into()),
                b":policy class=volume\n",
            )
            .await
            .unwrap_err(),
        backend
            .commit(&Commit {
                path: Path::new("vol/.cascade.json"),
                content: Content::Bytes(br#"{"policy": {"class": "volume"}}"#),
                precondition: Precondition::CreateIfAbsent,
                fence: None,
                block_size: None,
            })
            .await
            .unwrap_err(),
        backend
            .commit_edit(&Commit {
                path: Path::new("vol/.cascade.yaml"),
                content: Content::Bytes(b"policy:\n  class: volume\n"),
                precondition: Precondition::CreateIfAbsent,
                fence: None,
                block_size: None,
            })
            .await
            .unwrap_err(),
    ] {
        assert!(
            error.to_string().contains("volume class is disabled"),
            "{error:#}"
        );
    }
    assert_eq!(
        inner.body("vol/.cascade").as_deref(),
        Some(":policy class=sync\n")
    );
    assert_eq!(inner.body("vol/.cascade.toml"), None);
    assert_eq!(inner.body("vol/.cascade.json"), None);
    assert_eq!(inner.body("vol/.cascade.yaml"), None);
}

/// A `.cascade` file that does not parse fails the write rather than letting
/// it through as if the scope had no policy.
#[tokio::test]
async fn an_unreadable_policy_fails_closed() {
    let inner = PathBackend::with(&[("sessions/.cascade", ":policy writers=sometimes\n")]);
    let error = scoped(&inner)
        .upload(Path::new("sessions/a.jsonl"), b"x", &root())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("sessions/.cascade"), "{error:#}");
    assert!(inner.log().is_empty());
}

#[tokio::test]
async fn writing_a_cascade_file_through_the_wrapper_applies_at_once() {
    let inner = PathBackend::with(&[]);
    let backend = scoped(&inner);
    backend
        .upload(Path::new("sessions/a.jsonl"), b"x", &root())
        .await
        .unwrap();
    backend
        .upload(
            Path::new("sessions/.cascade"),
            b":policy writers=lease\n",
            &root(),
        )
        .await
        .unwrap();
    let error = backend
        .upload(Path::new("sessions/b.jsonl"), b"x", &root())
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceRequired { .. }
    ));
}

#[tokio::test]
async fn a_latest_read_retries_until_the_version_holds_still() {
    let inner = PathBackend::with(&[(".cascade", ":policy reads=latest\n"), ("doc.txt", "old")]);
    let backend = scoped(&inner);
    let file = PathBackend::entry("doc.txt");
    assert!(backend.reads_latest(&file).await.unwrap());
    inner.racing_downloads.store(1, Ordering::SeqCst);
    // The first read sees "old" while a commit lands; the retry reads "newer".
    assert_eq!(backend.download(&file).await.unwrap(), b"newer");
    inner
        .racing_downloads
        .store(LATEST_READ_ATTEMPTS, Ordering::SeqCst);
    assert!(backend.download(&file).await.is_err());
}

#[tokio::test]
async fn a_local_read_is_served_as_read() {
    let inner = PathBackend::with(&[("doc.txt", "old")]);
    let backend = scoped(&inner);
    let file = PathBackend::entry("doc.txt");
    assert!(!backend.reads_latest(&file).await.unwrap());
    inner.racing_downloads.store(1, Ordering::SeqCst);
    assert_eq!(backend.download(&file).await.unwrap(), b"old");
}

fn conditional(path: &'static str, version: &str) -> Commit<'static> {
    Commit {
        path: Path::new(path),
        content: Content::Bytes(b"api"),
        precondition: Precondition::ReplaceIfVersion(ContentVersion::new(version)),
        fence: None,
        block_size: None,
    }
}

/// A direct commit (the HTTP API's conditional PUT) in a lease scope is held
/// to the lease like a mount write: refused without a held lease, given the
/// held lease's fence otherwise; elsewhere it gets the scope's block size.
#[tokio::test]
async fn a_direct_commit_follows_the_scope_policy() {
    let inner = PathBackend::with(&[
        ("sessions/.cascade", ":policy writers=lease\n"),
        ("sessions/a.jsonl", "old"),
        ("vol/.cascade", ":policy class=volume\n"),
        ("vol/disk.img", "old"),
        ("db/.cascade", ":policy block_size=64KiB\n"),
        ("db/rows", "old"),
    ]);
    let backend = scoped(&inner);
    let error = backend
        .commit(&conditional("sessions/a.jsonl", "1"))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::FenceRequired { .. }
    ));
    let error = backend
        .commit(&conditional("vol/disk.img", "1"))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PolicyUnavailable { key: "class", .. }
    ));
    assert!(inner.commits.lock().unwrap().is_empty());

    backend.hold_lease(lease("sessions", 4));
    backend
        .commit(&conditional("sessions/a.jsonl", "1"))
        .await
        .unwrap();
    backend.commit(&conditional("db/rows", "1")).await.unwrap();
    let commits = inner.commits.lock().unwrap().clone();
    assert_eq!(commits[0].fence, Some(lease("sessions", 4)));
    assert_eq!(commits[1].block_size, Some(64 * 1024));
}

/// The wrapper passes the inner backend's digest through, so a mount reports
/// what its store derives.
#[tokio::test]
async fn a_content_digest_is_the_inner_backends() {
    let inner = PathBackend::with(&[("docs/a.txt", "one")]);
    let backend = scoped(&inner);
    assert_eq!(
        backend
            .content_digest(Path::new("docs/a.txt"))
            .await
            .unwrap(),
        inner.content_digest(Path::new("docs/a.txt")).await.unwrap()
    );
    assert!(
        backend
            .content_digest(Path::new("docs/a.txt"))
            .await
            .unwrap()
            .is_some()
    );
}

/// A volume scope offers no digest of its content, which it refuses to every
/// reader, while its own `.cascade` file keeps one.
#[tokio::test]
async fn a_volume_scope_offers_no_content_digest() {
    let inner = PathBackend::with(&[
        ("vol/.cascade", ":policy class=volume\n"),
        ("vol/disk.img", "old"),
    ]);
    let backend = scoped(&inner);
    assert_eq!(
        backend
            .content_digest(Path::new("vol/disk.img"))
            .await
            .unwrap(),
        None
    );
    assert!(
        backend
            .content_digest(Path::new("vol/.cascade"))
            .await
            .unwrap()
            .is_some()
    );
}
