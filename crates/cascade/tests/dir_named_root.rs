#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! A user's file or directory named `root` is not the backend's root, whose id is also `root`: what is written beside and inside it stays where it was put, both as it is written and when a daemon rebuilds its state from the backend (cascade issue 266).

use std::io::{BufRead as _, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use reqwest::{Method, StatusCode};

/// Upper bound on a daemon starting or showing what its backend holds: each takes well under a second on an idle machine.
const DEADLINE: Duration = Duration::from_secs(30);

/// Each kind of backend whose ids are the paths of its entries.
const BACKENDS: [&str; 3] = ["local", "p2p", "composite"];

/// A config directory with one backend of `kind`, mounted at `files`.
struct Home {
    dir: tempfile::TempDir,
}

/// A running daemon and the address of its `files` folder, killed when dropped.
struct Daemon {
    child: Child,
    url: String,
    client: reqwest::Client,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Home {
    fn new(kind: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("store");
        std::fs::create_dir(&store).unwrap();
        std::fs::create_dir(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/config.toml"),
            format!("[backends.files]\ntype = \"{kind}\"\n"),
        )
        .unwrap();
        let backend = match kind {
            "local" => format!("root_path = '{}'\nid = \"files\"\n", store.display()),
            "p2p" => format!(
                "name = \"files\"\ndata_dir = '{}'\nlisten_addr = \"127.0.0.1:0\"\n",
                store.display()
            ),
            "composite" => format!(
                "config_root = '{0}'\n[children.mesh]\ntype = \"p2p\"\nname = \"mesh\"\ndata_dir = '{0}'\nlisten_addr = \"127.0.0.1:0\"\n",
                store.display()
            ),
            other => panic!("unknown backend kind {other}"),
        };
        std::fs::write(dir.path().join("config/files.toml"), backend).unwrap();
        Self { dir }
    }

    fn start(&self) -> Daemon {
        let log = std::fs::File::create(self.dir.path().join("daemon.log")).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_cascade"))
            .arg("--config")
            .arg(self.dir.path().join("config"))
            .args(["start", "--no-mount", "--no-p2p"])
            .env("HOME", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("xdg-config"))
            .env("XDG_CACHE_HOME", self.dir.path().join("xdg-cache"))
            .env("CASCADE_PRESENTER", "webdav")
            .env("CASCADE_WEBDAV_BIND", "127.0.0.1:0")
            .stdin(Stdio::null())
            .env("RUST_LOG", "debug")
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let (sent, received) = std::sync::mpsc::channel();
        // Keeps draining, so the daemon never blocks on a full pipe.
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(Result::ok) {
                if let Some((_, url)) = line.split_once("WebDAV URL: ") {
                    let _ = sent.send(url.trim().to_owned());
                }
            }
        });
        let url = received
            .recv_timeout(DEADLINE)
            .unwrap_or_else(|_| panic!("the daemon did not start:\n{}", self.log()));
        Daemon {
            child,
            url: format!("{url}/files"),
            client: reqwest::Client::new(),
        }
    }

    /// What the daemons started here have logged.
    fn log(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("daemon.log")).unwrap()
    }

    /// Stop `daemon` and throw away what it recorded of the backend, so that the next start rebuilds it.
    fn forget_state(&self, daemon: Daemon) {
        drop(daemon);
        for name in ["state.db", "state.db-wal", "state.db-shm"] {
            let _ = std::fs::remove_file(self.dir.path().join("config").join(name));
        }
    }
}

impl Daemon {
    async fn send(&self, method: &str, path: &str, body: &str) -> (StatusCode, String) {
        let response = self
            .client
            .request(
                Method::from_bytes(method.as_bytes()).unwrap(),
                format!("{}/{path}", self.url),
            )
            .header("Depth", "1")
            .body(body.to_owned())
            .send()
            .await
            .unwrap();
        (response.status(), response.text().await.unwrap())
    }

    async fn put(&self, path: &str, content: &str) {
        let (status, body) = self.send("PUT", path, content).await;
        assert!(status.is_success(), "PUT {path}: {status} {body}");
    }

    async fn make_dir(&self, path: &str) {
        let (status, body) = self.send("MKCOL", path, "").await;
        assert_eq!(status, StatusCode::CREATED, "MKCOL {path}: {body}");
    }

    /// The names a listing of `path` shows.
    async fn list(&self, path: &str) -> Vec<String> {
        let (status, body) = self.send("PROPFIND", path, "").await;
        assert_eq!(status.as_u16(), 207, "PROPFIND {path}: {body}");
        let mut names: Vec<String> = body
            .split("<D:href>")
            .skip(2)
            .map(|rest| {
                let href = rest.split("</D:href>").next().unwrap();
                href.trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        names.sort();
        names
    }

    /// Wait for `path` to read as `content`, which it does once the sync runner has seen it.
    async fn await_content(&self, path: &str, content: &str) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            self.list("").await;
            let found = self.send("GET", path, "").await;
            if found == (StatusCode::OK, content.to_owned()) {
                return;
            }
            assert!(Instant::now() < deadline, "GET {path}: {found:?}");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

#[tokio::test]
async fn a_directory_named_root_keeps_to_itself() {
    for kind in BACKENDS {
        let home = Home::new(kind);
        let daemon = home.start();
        daemon.put("a.txt", "top").await;
        daemon.make_dir("root").await;
        daemon.make_dir("other").await;
        daemon.put("other/sibling.txt", "sibling").await;
        daemon.put("root/a.txt", "nested").await;
        daemon.put("root/a.txt", "nested again").await;

        for round in ["written", "rebuilt"] {
            for (path, content) in [
                ("a.txt", "top"),
                ("root/a.txt", "nested again"),
                ("other/sibling.txt", "sibling"),
            ] {
                daemon.await_content(path, content).await;
            }
            let top = daemon.list("").await;
            if top != ["a.txt", "other", "root"] {
                let (_, listing) = daemon.send("PROPFIND", "", "").await;
                panic!(
                    "{kind} {round}: the top level lists {top:?}\n{listing}\n{}",
                    home.log()
                );
            }
            assert_eq!(daemon.list("root").await, ["a.txt"], "{kind} {round}");
            assert_eq!(
                daemon.list("other").await,
                ["sibling.txt"],
                "{kind} {round}"
            );
        }

        home.forget_state(daemon);
        let daemon = home.start();
        daemon.await_content("other/sibling.txt", "sibling").await;
        daemon.await_content("root/a.txt", "nested again").await;
        daemon.await_content("a.txt", "top").await;
        assert_eq!(daemon.list("").await, ["a.txt", "other", "root"], "{kind}");
        assert_eq!(daemon.list("root").await, ["a.txt"], "{kind}");
        assert_eq!(daemon.list("other").await, ["sibling.txt"], "{kind}");
    }
}

#[tokio::test]
async fn a_file_named_root_keeps_to_itself() {
    for kind in BACKENDS {
        let home = Home::new(kind);
        let daemon = home.start();
        daemon.put("root", "a file").await;
        daemon.make_dir("other").await;
        daemon.put("other/sibling.txt", "sibling").await;

        home.forget_state(daemon);
        let daemon = home.start();
        daemon.await_content("other/sibling.txt", "sibling").await;
        daemon.await_content("root", "a file").await;
        assert_eq!(daemon.list("").await, ["other", "root"], "{kind}");
        assert_eq!(daemon.list("other").await, ["sibling.txt"], "{kind}");
    }
}
