#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Content stored with peers that are daemons of their own: each machine is a process with its own configuration directory, and they have nothing in common but the loopback interface.

use std::fmt::Write as _;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Upper bound on a daemon starting: it takes well under a second on an idle machine.
const DEADLINE: Duration = Duration::from_mins(1);

/// More than one chunk, so there is a page with several names in it.
const CONTENT_BYTES: usize = 1_300_000;

/// A daemon, killed when dropped.
struct Daemon(Child);

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Machine {
    dir: tempfile::TempDir,
    id: String,
    address: String,
}

impl Machine {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/config.toml"),
            "[backends.mesh]\ntype = \"p2p\"\n",
        )
        .unwrap();
        // The port was free a moment ago, which is as good as a test can know.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let nameless = Self {
            dir,
            id: String::new(),
            address: format!("127.0.0.1:{port}"),
        };
        let data = nameless.path("p2p");
        let id = nameless.ok(&["p2p-identity", "--data-dir", &data]);
        Self {
            id: id.trim().to_owned(),
            ..nameless
        }
    }

    /// Writes the configuration of the peer-to-peer backend, in which this machine knows `peers`.
    fn knows(&self, peers: &[&Self]) {
        let mut listed = String::new();
        for Self { id, address, .. } in peers {
            writeln!(
                listed,
                "[[peers]]\ndevice_id = \"{id}\"\naddress = \"{address}\""
            )
            .unwrap();
        }
        std::fs::write(
            self.dir.path().join("config/mesh.toml"),
            format!(
                "name = \"mesh\"\ndata_dir = '{}'\nlisten_addr = \"{}\"\nexposure = \"lan-only\"\nstun_servers = []\n{listed}",
                self.dir.path().join("p2p").display(),
                self.address,
            ),
        )
        .unwrap();
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cascade"));
        command
            .arg("--config")
            .arg(self.dir.path().join("config"))
            .args(args)
            .env("HOME", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("xdg-config"))
            .env("XDG_CACHE_HOME", self.dir.path().join("xdg-cache"))
            .env("CASCADE_PRESENTER", "webdav")
            .env("CASCADE_WEBDAV_BIND", "127.0.0.1:0")
            .stdin(Stdio::null());
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// What a command that has to succeed printed.
    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// What a command that has to fail said.
    fn fails(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(!output.status.success(), "{args:?} succeeded");
        String::from_utf8(output.stderr).unwrap()
    }

    fn path(&self, name: &str) -> String {
        self.dir.path().join(name).to_str().unwrap().to_owned()
    }

    fn start(&self) -> Daemon {
        let log = std::fs::File::create(self.path("daemon.log")).unwrap();
        let mut daemon = Daemon(
            self.command(&["start", "--no-mount"])
                .stdout(log.try_clone().unwrap())
                .stderr(log)
                .spawn()
                .unwrap(),
        );
        let deadline = Instant::now() + DEADLINE;
        while std::net::TcpStream::connect(&self.address).is_err()
            || !self.dir.path().join("config/operations.db").exists()
        {
            let exited = daemon.0.try_wait().unwrap();
            assert!(
                exited.is_none() && Instant::now() < deadline,
                "did not start (daemon: {exited:?}):\n{}",
                std::fs::read_to_string(self.path("daemon.log")).unwrap()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        daemon
    }

    fn blobs(&self) -> Vec<PathBuf> {
        let blobs = self.dir.path().join("config/store/blobs");
        if blobs.exists() {
            files(&blobs)
        } else {
            Vec::new()
        }
    }
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else if path.is_file() {
            found.push(path);
        }
    }
    found
}

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|bytes| bytes == needle)
}

#[test]
fn content_is_stored_shared_and_survives_a_peer_with_every_machine_its_own_process() {
    let (owner, friend) = (Machine::new(), Machine::new());
    let (first, second) = (Machine::new(), Machine::new());
    owner.knows(&[&first, &second]);
    friend.knows(&[&first, &second]);
    first.knows(&[&owner, &friend]);
    second.knows(&[&owner, &friend]);
    let mut first_daemon = first.start();
    let _second_daemon = second.start();
    // The commands run beside the owner's daemon, which is the same device with the same peers.
    let mut owner_daemon = owner.start();

    let line = b"nobody but the owner and whom it shares this with reads this line\n";
    let bytes: Vec<u8> = line.iter().copied().cycle().take(CONTENT_BYTES).collect();
    std::fs::write(owner.path("weights.bin"), &bytes).unwrap();
    // The friend runs no daemon and offers nothing. It is last, so it is not asked when the others take a copy.
    let on = format!("{},{},{}", first.id, second.id, friend.id);
    let keep = |copies: &str| {
        owner
            .command(&["store", "keep", &owner.path("weights.bin")])
            .args(["--on", &on, "--copies", copies])
            .output()
            .unwrap()
    };

    // Trusted peers that offer nothing store nothing, and have nothing of the store on disk.
    assert!(!keep("1").status.success());
    assert!(!first.dir.path().join("config/store").exists());

    // A cap that is too small, given while the daemon runs.
    first.ok(&["store", "offer", &owner.id, "1MB"]);
    let refused = keep("1");
    assert!(!refused.status.success());
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(said.contains("offered are used"), "{said}");
    assert_eq!(first.blobs(), Vec::<PathBuf>::new());

    for holder in [&first, &second] {
        holder.ok(&["store", "offer", &owner.id, "10MB"]);
    }
    let kept = keep("2");
    assert!(
        kept.status.success(),
        "{}",
        String::from_utf8_lossy(&kept.stderr)
    );
    let content = String::from_utf8(kept.stdout)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_owned();
    let recorded = owner.ok(&["store", "kept"]);
    assert!(
        recorded.contains(&first.id) && recorded.contains(&second.id),
        "{recorded}"
    );
    assert!(!recorded.contains(&friend.id), "{recorded}");
    let shared = owner.path("reference.json");
    owner.ok(&[
        "store", "share", &content, "--with", &friend.id, "--out", &shared,
    ]);
    let reference: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&shared).unwrap()).unwrap();
    let text_key = reference["key"].as_str().unwrap().to_owned();
    let key = data_encoding::BASE64URL_NOPAD
        .decode(text_key.as_bytes())
        .unwrap();

    // Everything the holders wrote anywhere: blobs, ledger, state, operations and log.
    for holder in [&first, &second] {
        assert!(!holder.blobs().is_empty());
        for path in files(holder.dir.path()) {
            let written = std::fs::read(&path).unwrap();
            assert!(!holds(&written, &line[..24]), "{path:?} has the content");
            assert!(!holds(&written, &key), "{path:?} has the key");
            assert!(
                !holds(&written, text_key.as_bytes()),
                "{path:?} has the key"
            );
        }
        let status = holder.ok(&["store", "status"]);
        assert!(
            status.contains(&content) && !status.contains("arriving"),
            "{status}"
        );
    }

    // One goes away.
    first_daemon.0.kill().unwrap();
    first_daemon.0.wait().unwrap();
    let back = owner.path("back.bin");
    owner.ok(&["store", "fetch", &content, "--out", &back]);
    assert_eq!(std::fs::read(&back).unwrap(), bytes);
    // Two copies were wanted and one is left, which is told.
    let short = owner.fails(&["store", "repair", &content]);
    assert!(short.contains("1 of 2 copies"), "{short}");

    assert!(owner_daemon.0.try_wait().unwrap().is_none());

    // The friend has the reference, and without it only the name of something it cannot open.
    let handed = friend.path("reference.json");
    std::fs::copy(&shared, &handed).unwrap();
    let read = friend.path("read.bin");
    let sealed = friend.fails(&[
        "store", "fetch", &content, "--from", &second.id, "--out", &read,
    ]);
    assert!(sealed.contains("no key"), "{sealed}");
    assert!(!Path::new(&read).exists());
    friend.ok(&["store", "fetch", &handed, "--out", &read]);
    assert_eq!(std::fs::read(&read).unwrap(), bytes);
    owner.fails(&["store", "unshare", &content, "--with", &friend.id]);
    std::fs::remove_file(&read).unwrap();
    friend.fails(&["store", "fetch", &handed, "--out", &read]);

    // Open content is read by its name alone, and a name that is not published is not found.
    std::fs::write(second.path("public.bin"), &bytes).unwrap();
    let public = second.ok(&["store", "publish", &second.path("public.bin")]);
    let public = public.trim();
    friend.ok(&[
        "store", "fetch", public, "--from", &second.id, "--out", &read,
    ]);
    assert_eq!(std::fs::read(&read).unwrap(), bytes);
    second.ok(&["store", "unpublish", public]);
    friend.fails(&[
        "store",
        "fetch",
        public,
        "--from",
        &second.id,
        "--out",
        &friend.path("again.bin"),
    ]);

    // The key is destroyed only once every copy is gone, or when the owner says so.
    let left = owner.fails(&["store", "forget", &content]);
    assert!(left.contains("the key is kept"), "{left}");
    assert_eq!(second.blobs(), Vec::<PathBuf>::new());
    owner.ok(&["store", "forget", &content, "--anyway"]);
    assert!(owner.ok(&["store", "kept"]).contains("stores nothing"));
}
