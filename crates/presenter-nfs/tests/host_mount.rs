//! Mounts volumes on this host through the presenter, as a daemon does.
//!
//! The tests mount file systems, for which they must run as root, so they are ignored by default. The `nfs-kernel-client` job in `.github/workflows/ci.yml` runs them.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used)]

mod common;

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cascade_presenter_nfs::cas::presenter::{NfsStatePresenter, VolumeTerms};
use cascade_presenter_nfs::host_mount::MountCommand;
use cascade_presenter_nfs::nfs::rpc::{Call, Refusal, read_record, record};
use cascade_presenter_nfs::nfs::v4::proto::NFS_V4;
use cascade_presenter_nfs::nfs::xdr::{NFS_PROGRAM, NFS_V3};
use common::{Fixture, MODE, artifact, held, lease, presenter, terms};
use fabric_schema::lease::Digest32;
use fabric_schema::runtime::MediaType;
use fabric_traits::{CasLeaseStore, StatePresenter};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;

/// How long the steps of one test may take. A client waits for ever for a server that does not answer.
const PATIENCE: Duration = Duration::from_mins(2);

/// Runs `test` on another thread, and takes the mount away from it when it does not finish.
fn patiently(mount_point: &Path, test: impl FnOnce() + Send + 'static) {
    let (done, finished) = std::sync::mpsc::channel();
    let steps = std::thread::spawn(move || {
        test();
        done.send(()).unwrap();
    });
    let result = finished.recv_timeout(PATIENCE);
    // Nothing is mounted any more when the test succeeded.
    let _ = Command::new("umount").arg("-f").arg(mount_point).output();
    assert_ne!(
        result,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout),
        "the client did not finish in time"
    );
    steps.join().unwrap();
}

fn is_mounted(path: &Path) -> bool {
    let output = Command::new("mount").output().unwrap();
    String::from_utf8_lossy(&output.stdout).contains(&format!(" on {} ", path.display()))
}

struct Mounted {
    fixture: Fixture,
    presenter: NfsStatePresenter,
    session: [u8; 16],
    path: PathBuf,
}

/// Presents a volume with an empty `file`, for writing, at `path`.
fn present(path: &Path) -> Mounted {
    let fixture = Fixture::new();
    let presenter = presenter(&fixture);
    let base = fixture.snapshot(&[("file", b"")]);
    let artifact = artifact(base, MediaType::RAW_CAS_DIR);
    let terms = VolumeTerms {
        mount_point: Some(path.to_owned()),
        ..terms(Some(fixture.renewed(held(1))))
    };
    fixture.runtime.block_on(async {
        presenter.admit(&artifact, terms).await.unwrap();
        let state = presenter.present(&artifact, MODE, false).await.unwrap();
        assert_eq!(state.mount_or_fd_hint, path.display().to_string());
    });
    assert!(is_mounted(path));
    Mounted {
        fixture,
        presenter,
        session: base.0[..16].try_into().unwrap(),
        path: path.to_owned(),
    }
}

impl Mounted {
    fn open(&self) -> File {
        OpenOptions::new()
            .append(true)
            .open(self.path.join("file"))
            .unwrap()
    }

    /// Unmounts the volume and returns the content of its last snapshot.
    fn end(self) -> Vec<u8> {
        let target = self.fixture.directory.path().join("target");
        self.fixture.runtime.block_on(async {
            let root: Digest32 = self.presenter.quiesce(self.session).await.unwrap().unwrap();
            self.fixture
                .store
                .materialise_tree(root, &target)
                .await
                .unwrap();
        });
        assert!(!is_mounted(&self.path));
        fs::read(target.join("file")).unwrap()
    }
}

/// `File::sync_all` is `F_FULLFSYNC` on macOS, which is a different request from `fsync(2)`.
fn fsync(file: &File) -> rustix::io::Result<()> {
    rustix::fs::fsync(file)
}

/// `fsync(2)` on the mount returns when the store has committed the data under the lease, and fails without the lease.
#[test]
#[ignore = "mounts a file system"]
fn fsync_waits_for_a_commit_under_the_lease() {
    let point = tempfile::tempdir().unwrap();
    let path = point.path().canonicalize().unwrap();
    let mount_point = path.clone();
    patiently(&path, move || {
        let mounted = present(&mount_point);
        let mut file = mounted.open();
        let content = vec![1; 100_000];
        // The client may send the data before it is asked to.
        let before = mounted.fixture.epoch();
        file.write_all(&content).unwrap();
        fsync(&file).unwrap();
        assert!(mounted.fixture.epoch() > before);

        let renew = |lease| {
            mounted
                .fixture
                .runtime
                .block_on(mounted.presenter.renew_lease(mounted.session, lease))
                .unwrap();
        };
        renew(lease(1, 0));
        file.write_all(b"lost").unwrap();
        assert!(fsync(&file).is_err());
        renew(held(1));
        drop(file);
        let stored = mounted.end();
        assert_eq!(stored.get(..content.len()), Some(&content[..]));
    });
}

/// Answers the calls of every connection as a server that has only `NFSv3` does, and records the program and version of each.
async fn serve_version_3(listener: TcpListener, calls: Arc<Mutex<Vec<(u32, u32)>>>) {
    loop {
        let (mut stream, _) = listener.accept().await.unwrap();
        let calls = Arc::clone(&calls);
        tokio::spawn(async move {
            while let Ok(Some(message)) = read_record(&mut stream, 1 << 20).await {
                let call = Call::decode(&message).unwrap();
                calls.lock().unwrap().push((call.program, call.version));
                let result = if call.version == NFS_V4 {
                    Err(Refusal::VersionMismatch {
                        low: NFS_V3,
                        high: NFS_V3,
                    })
                } else {
                    // The result of NULL, which is what a client that looks for a version calls.
                    Ok(Vec::new())
                };
                if stream
                    .write_all(&record(&call.reply(result)))
                    .await
                    .is_err()
                {
                    return;
                }
            }
        });
    }
}

/// A server without `NFSv4` makes the mount fail, and is not asked for another version.
#[test]
#[ignore = "mounts a file system"]
fn a_server_without_version_4_is_not_mounted() {
    let point = tempfile::tempdir().unwrap();
    let path = point.path().canonicalize().unwrap();
    let mount_point = path.clone();
    patiently(&path, move || {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let listener = runtime.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let address = listener.local_addr().unwrap();
        let calls = Arc::new(Mutex::new(Vec::new()));
        runtime.spawn(serve_version_3(listener, Arc::clone(&calls)));

        let error = MountCommand::new(address, &mount_point).run().unwrap_err();
        println!("{error}");
        assert!(!is_mounted(&mount_point));
        let calls = calls.lock().unwrap();
        assert!(calls.contains(&(NFS_PROGRAM, NFS_V4)));
        assert!(
            calls.iter().all(|call| *call == (NFS_PROGRAM, NFS_V4)),
            "{calls:?}"
        );
    });
}

/// The `open` calls of the files and directories that got `F_FULLFSYNC` before `fsync(2)` returned to the client, in an `fs_usage` trace of both.
///
/// A request names a descriptor, and the `open` that returned it last names the file.
#[cfg(target_os = "macos")]
fn flushed_before_the_client_went_on(trace: &str) -> Vec<&str> {
    let mut open = std::collections::BTreeMap::new();
    let mut flushed = Vec::new();
    for line in trace.lines() {
        let mut fields = line.split_whitespace().skip(1);
        let call = fields.next();
        let descriptor = fields.find(|field| field.starts_with("F="));
        match (call, descriptor) {
            (Some("fsync"), _) => return flushed,
            (Some(call), Some(descriptor)) if call.starts_with("open") => {
                open.insert(descriptor, line);
            }
            (Some("fcntl"), Some(descriptor)) if line.contains("<FULLFSYNC>") => {
                flushed.extend(open.get(descriptor));
            }
            _ => {}
        }
    }
    panic!("the trace has no fsync(2) of the client:\n{trace}");
}

/// On APFS the daemon answers `fsync(2)` only after `F_FULLFSYNC`, which reaches the medium, of everything that the commit wrote: the data, the root of the volume, the state of the store, and the head that names the root.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "mounts a file system"]
fn fsync_becomes_a_full_fsync_of_the_daemon() {
    let point = tempfile::tempdir().unwrap();
    let path = point.path().canonicalize().unwrap();
    let mount_point = path.clone();
    patiently(&path, move || {
        let mounted = present(&mount_point);
        let mut file = mounted.open();
        let trace = std::thread::spawn(|| {
            let process = std::process::id().to_string();
            Command::new("fs_usage")
                .args(["-w", "-t", "10", "-f", "filesys", &process])
                .output()
                .unwrap()
        });
        // The trace says nothing when it is ready.
        std::thread::sleep(Duration::from_secs(5));
        file.write_all(b"content").unwrap();
        fsync(&file).unwrap();
        let trace = trace.join().unwrap();
        // The calls of the server and those of the client are in one trace, in the order in which they returned.
        let trace = String::from_utf8_lossy(&trace.stdout);
        let flushed = flushed_before_the_client_went_on(&trace);
        for written in ["/chunks/", "/manifests/", "/wal/fence.cbor.", "/head.next"] {
            assert!(
                flushed.iter().any(|open| open.contains(written)),
                "no full flush of {written}:\n{}\nin\n{trace}",
                flushed.join("\n")
            );
        }
        drop(file);
        assert_eq!(mounted.end(), b"content");
    });
}
