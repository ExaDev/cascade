//! Shared harness for multi-peer sync tests: real [`P2pBackend`] nodes over
//! loopback TCP and mutual TLS, with links that can be cut and restored like a
//! network outage, and polling assertions bounded by a deadline.
//!
//! Each test binary that declares `mod p2p_harness;` uses a different subset
//! of these helpers, so the module allows `dead_code`: an unused helper in one
//! binary is used by another.
#![allow(dead_code)]

use std::future::Future;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use cascade_backend_p2p::index::FolderIndex;
use cascade_backend_p2p::sync::Peer;
use cascade_backend_p2p::{ConfiguredPeer, P2pBackend, P2pBackendConfig, open_from_config};
use cascade_engine::backend::Backend;
use cascade_engine::p2p::block::BlockHash;
use cascade_engine::p2p::folder_id::folder_id_for;
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_engine::p2p::store::BlockStore;
use cascade_engine::types::FileId;
use tempfile::TempDir;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::{JoinHandle, JoinSet};

/// Upper bound for any one observable state to appear. Every wait in these
/// tests covers a handful of frames and at most a few block fetches over
/// loopback, which complete in well under a second on an idle machine; the
/// rest is margin for a loaded CI runner. A wait that runs out is a failure,
/// never a skip.
pub const DEADLINE: Duration = Duration::from_secs(20);

/// Interval between polls of a waited-for condition.
const POLL: Duration = Duration::from_millis(50);

/// Folder id of every node [`Node::new`] makes, so all of them sync the same folder.
pub const FOLDER: &str = "shared";

/// One backend instance with its own temporary directory and, once
/// [`Node::listen`] has run, a listener other nodes can dial.
pub struct Node {
    dir: TempDir,
    folder: String,
    pub backend: Arc<P2pBackend>,
    listener: Option<(SocketAddr, watch::Sender<bool>)>,
}

impl Node {
    pub fn new(name: &str) -> Self {
        Self::in_folder(name, FOLDER)
    }

    /// A node that syncs `folder` rather than the one [`Node::new`] does.
    pub fn in_folder(name: &str, folder: &str) -> Self {
        Self::open(tempfile::tempdir().unwrap(), name, folder)
    }

    /// A node whose backend is opened from its configuration, as the daemon opens it. It syncs the folder that the name `folder` stands for between peers, [`folder_id_for`].
    pub fn configured(name: &str, folder: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let backend = open_from_config(&configuration(dir.path(), folder)).unwrap();
        assert_eq!(backend.id(), folder_id_for(folder), "{name}");
        Self {
            backend: Arc::new(backend),
            folder: folder_id_for(folder),
            dir,
            listener: None,
        }
    }

    /// The same device as this node, syncing `folder` as well: another backend with this one's identity.
    pub fn also_in_folder(&self, name: &str, folder: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        self.identity().save(&dir.path().join("identity")).unwrap();
        Self::open(dir, name, folder)
    }

    /// A node that no peer can dial and is configured to look for its peers through an operated relay, as a daemon's backend behind a firewall is. It shares nothing until it is given an authority or told that it is ready.
    pub fn through_relay(node: RelayedNode<'_>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        node.identity.save(&dir.path().join("identity")).unwrap();
        let backend = P2pBackend::open_awaiting_authority(P2pBackendConfig {
            peers: node.peers,
            relay_endpoints: vec![node.relay],
            relay_shared_secret: Some(node.secret),
            // Nobody is given the address. A loopback listener is what keeps the node's direct paths off every other interface.
            listen_addr: Some("127.0.0.1:0".parse().unwrap()),
            ..config_in(&dir, node.name, node.folder)
        })
        .unwrap();
        Self {
            backend: Arc::new(backend),
            folder: node.folder.to_owned(),
            dir,
            listener: None,
        }
    }

    fn open(dir: TempDir, name: &str, folder: &str) -> Self {
        Self {
            backend: Arc::new(open_in(&dir, name, folder)),
            folder: folder.to_owned(),
            dir,
            listener: None,
        }
    }

    /// Close this node's backend, waiting until its tasks have released its
    /// files, then open a new backend on the same files with the same
    /// identity, as a daemon restart does.
    pub async fn restart(&mut self, name: &str) {
        self.backend.close().await.unwrap();
        self.listener = None;
        self.backend = Arc::new(open_in(&self.dir, name, &self.folder));
    }

    /// Close this node's backend and drop it, as a daemon does when it removes
    /// the backend or exits, returning the directory that held its files.
    pub async fn shut_down(self) -> TempDir {
        self.backend.close().await.unwrap();
        let Self { dir, backend, .. } = self;
        assert_eq!(
            Arc::strong_count(&backend),
            1,
            "nothing but the node may hold the backend it shuts down",
        );
        drop(backend);
        dir
    }

    pub fn id(&self) -> String {
        self.backend.sync().device_id().to_string()
    }

    /// This node's identity, as its files hold it.
    pub fn identity(&self) -> DeviceIdentity {
        DeviceIdentity::load(&self.dir.path().join("identity")).unwrap()
    }

    /// Start this node's listener on first call and return its address.
    pub async fn listen(&mut self) -> SocketAddr {
        if let Some((addr, _)) = &self.listener {
            return *addr;
        }
        let (cancel, rx) = watch::channel(false);
        let (addr, _) = self
            .backend
            .sync()
            .start_listener("127.0.0.1:0".parse().unwrap(), rx)
            .await
            .unwrap();
        self.listener = Some((addr, cancel));
        addr
    }

    /// The `SQLite` index file this node's backend writes, for opening a
    /// second handle on it the way another process on the host would.
    pub fn index_path(&self) -> PathBuf {
        self.dir.path().join("index.db")
    }

    fn root(&self) -> FileId {
        FileId(format!("{}:root", self.backend.id()))
    }

    pub async fn put(&self, path: &str, body: &str) {
        self.backend
            .upload(Path::new(path), body.as_bytes(), &self.root())
            .await
            .unwrap();
    }

    /// Write `body` at `path` as this node's own upload.
    pub async fn put_bytes(&self, path: &str, body: &[u8]) {
        self.backend
            .upload(Path::new(path), body, &self.root())
            .await
            .unwrap();
    }

    pub async fn remove(&self, path: &str) {
        let entry = self.backend.metadata(Path::new(path)).await.unwrap();
        self.backend.delete(&entry).await.unwrap();
    }

    pub async fn rename(&self, src: &str, dst: &str) {
        self.backend
            .move_entry(Path::new(src), Path::new(dst))
            .await
            .unwrap();
    }

    /// Whether `path` is live (present and not a tombstone) in this node's
    /// index, regardless of whether its blocks are held locally.
    pub async fn has(&self, path: &str) -> bool {
        self.backend.metadata(Path::new(path)).await.is_ok()
    }

    /// The content of `path`, fetching blocks from connected peers when they
    /// are not held locally. `None` when the path is absent or unreadable.
    pub async fn read(&self, path: &str) -> Option<String> {
        let entry = self.backend.metadata(Path::new(path)).await.ok()?;
        let bytes = self.backend.download(&entry).await.ok()?;
        String::from_utf8(bytes).ok()
    }

    /// Sorted names of the live files at the folder root.
    pub async fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .backend
            .list_children("root")
            .await
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        names.sort();
        names
    }

    /// Whether this node holds every block of `path` itself, so its content
    /// stays readable with no peer connected. Reads the index and block
    /// store files directly, fetching nothing.
    pub fn holds_blocks(&self, path: &str) -> bool {
        let Some(entry) = FolderIndex::open(&self.dir.path().join("index.db"))
            .unwrap()
            .get(path)
            .unwrap()
        else {
            return false;
        };
        let store = BlockStore::new(&self.dir.path().join("blocks")).unwrap();
        entry
            .block_hashes
            .chunks_exact(32)
            .all(|chunk| store.has_block(&BlockHash(chunk.try_into().unwrap())))
    }

    /// The indexes of `path`'s blocks this node holds itself, read from its
    /// index and block store files; empty when it has no row for the path.
    pub fn held_blocks(&self, path: &str) -> Vec<usize> {
        let entry = FolderIndex::open(&self.dir.path().join("index.db"))
            .unwrap()
            .get(path)
            .unwrap();
        let store = self.block_store();
        entry
            .iter()
            .flat_map(|entry| entry.block_hashes.chunks_exact(32))
            .enumerate()
            .filter(|(_, chunk)| store.has_block(&BlockHash((*chunk).try_into().unwrap())))
            .map(|(index, _)| index)
            .collect()
    }

    /// How many conflict copies this node has still to write.
    pub fn pending_copies(&self) -> usize {
        FolderIndex::open(&self.dir.path().join("index.db"))
            .unwrap()
            .pending_copies()
            .unwrap()
            .len()
    }

    /// Bytes of blocks on this node's disk.
    pub fn stored_bytes(&self) -> u64 {
        self.block_store().stored_bytes().unwrap()
    }

    fn block_store(&self) -> BlockStore {
        BlockStore::new(&self.dir.path().join("blocks")).unwrap()
    }

    /// The version vector stored for `path`, read from the index file.
    pub fn version(&self, path: &str) -> Option<Vec<(u64, u64)>> {
        FolderIndex::open(&self.dir.path().join("index.db"))
            .unwrap()
            .get(path)
            .unwrap()
            .map(|e| e.version)
    }

    /// The block size recorded on `path`'s row (`None` for the size-adaptive
    /// default), read from the index file. Panics when the path has no row.
    pub fn block_size(&self, path: &str) -> Option<u32> {
        FolderIndex::open(&self.dir.path().join("index.db"))
            .unwrap()
            .get(path)
            .unwrap()
            .unwrap()
            .block_size
    }
}

/// The configuration of a P2P backend named `name` that keeps its files in `dir` and looks for nobody by itself.
pub fn configuration(dir: &Path, name: &str) -> toml::Value {
    let mut table = toml::Table::new();
    table.insert("name".into(), name.into());
    table.insert("data_dir".into(), dir.to_str().unwrap().into());
    table.insert("exposure".into(), "lan-only".into());
    table.insert("stun_servers".into(), toml::Value::Array(Vec::new()));
    toml::Value::Table(table)
}

/// What [`Node::through_relay`] opens a node from.
pub struct RelayedNode<'a> {
    pub name: &'a str,
    pub folder: &'a str,
    pub identity: &'a DeviceIdentity,
    pub peers: Vec<ConfiguredPeer>,
    pub relay: SocketAddr,
    pub secret: [u8; 32],
}

fn open_in(dir: &TempDir, name: &str, folder: &str) -> P2pBackend {
    P2pBackend::open(config_in(dir, name, folder)).unwrap()
}

fn config_in(dir: &TempDir, name: &str, folder: &str) -> P2pBackendConfig {
    P2pBackendConfig {
        instance_id: format!("p2p-{name}"),
        folder_id: folder.into(),
        display_name: name.into(),
        index_path: dir.path().join("index.db"),
        block_store_root: dir.path().join("blocks"),
        identity_dir: dir.path().join("identity"),
        ..Default::default()
    }
}

/// Trust every pair among `nodes` in both directions.
pub async fn trust_all(nodes: &[&Node]) {
    for a in nodes {
        for b in nodes {
            if a.id() != b.id() {
                a.backend.sync().trust(b.id()).await;
            }
        }
    }
}

/// A live connection between two nodes through a TCP forwarder, so it can be
/// cut the way a network outage would cut it, slowed, and its traffic counted.
pub struct Link {
    forwarder: JoinHandle<()>,
    bytes: Arc<AtomicU64>,
}

impl Link {
    /// Bytes carried so far in both directions, frames and blocks alike.
    pub fn bytes(&self) -> u64 {
        self.bytes.load(Ordering::Relaxed)
    }
}

/// How a [`link`] carries traffic: its rate and the one-way delay it adds.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shape {
    /// The most bytes a second each direction carries (`None`: unlimited).
    pub rate: Option<u64>,
    /// How long each chunk takes to arrive after it was sent. Chunks are
    /// delayed independently, so many requests can be on the wire at once,
    /// as on a real link with this one-way latency.
    pub latency: Duration,
}

/// Copy `from` to `to`, adding every byte to `bytes`, delaying each chunk by
/// the shape's latency, and when a rate is set sleeping after each chunk so
/// the pipe carries at most that many bytes a second.
async fn pump(
    mut from: tokio::net::tcp::OwnedReadHalf,
    mut to: tokio::net::tcp::OwnedWriteHalf,
    bytes: Arc<AtomicU64>,
    shape: Shape,
) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(tokio::time::Instant, Vec<u8>)>();
    let reader = async move {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = match from.read(&mut buf).await {
                Ok(0) | Err(_) => return,
                Ok(n) => n,
            };
            let due = tokio::time::Instant::now() + shape.latency;
            if tx.send((due, buf[..n].to_vec())).is_err() {
                return;
            }
        }
    };
    let writer = async move {
        while let Some((due, chunk)) = rx.recv().await {
            tokio::time::sleep_until(due).await;
            if to.write_all(&chunk).await.is_err() {
                return;
            }
            let n = u64::try_from(chunk.len()).unwrap();
            bytes.fetch_add(n, Ordering::Relaxed);
            if let Some(rate) = shape.rate {
                tokio::time::sleep(Duration::from_nanos(n * 1_000_000_000 / rate)).await;
            }
        }
    };
    // The writer drains what the reader queued, then ends when the reader's
    // end of the queue is dropped.
    tokio::join!(reader, writer);
}

/// Connect `dialler` to `listener` through a forwarder and wait until both
/// sides register the session.
pub async fn link(dialler: &Node, listener: &mut Node) -> Link {
    link_shaped(dialler, listener, Shape::default()).await
}

/// [`link`] with the forwarder carrying at most `rate` bytes a second each
/// way (`None`: unlimited).
pub async fn link_limited(dialler: &Node, listener: &mut Node, rate: Option<u64>) -> Link {
    link_shaped(
        dialler,
        listener,
        Shape {
            rate,
            ..Shape::default()
        },
    )
    .await
}

/// [`link`] with the forwarder shaping both directions as `shape` says.
pub async fn link_shaped(dialler: &Node, listener: &mut Node, shape: Shape) -> Link {
    let target = listener.listen().await;
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    let bytes = Arc::new(AtomicU64::new(0));
    let counted = bytes.clone();
    let forwarder = tokio::spawn(async move {
        let mut pipes = JoinSet::new();
        loop {
            let (inbound, _) = socket.accept().await.unwrap();
            let counted = counted.clone();
            pipes.spawn(async move {
                let outbound = TcpStream::connect(target).await.unwrap();
                let (in_read, in_write) = inbound.into_split();
                let (out_read, out_write) = outbound.into_split();
                let up = pump(in_read, out_write, counted.clone(), shape);
                let down = pump(out_read, in_write, counted, shape);
                // Either direction closing ends the connection, as a cut does.
                tokio::select! {
                    () = up => {}
                    () = down => {}
                }
            });
        }
    });
    dialler
        .backend
        .sync()
        .connect_to(Peer {
            device_id: listener.id(),
            address: addr,
        })
        .await
        .unwrap();
    let listener: &Node = listener;
    assert_eventually("link to come up", || async {
        dialler.backend.sync().has_peer(&listener.id()).await
            && listener.backend.sync().has_peer(&dialler.id()).await
    })
    .await;
    Link { forwarder, bytes }
}

/// Every node of a test with a link between each pair, so any node can be
/// killed (all its links cut) while the rest stay connected.
pub struct Mesh {
    pub nodes: Vec<Node>,
    links: Vec<(usize, usize, Link)>,
}

impl Mesh {
    /// `names.len()` trusted nodes, each linked to every other.
    pub async fn new(names: &[&str]) -> Self {
        Self::shaped(names, Shape::default()).await
    }

    /// [`Self::new`] with every link shaped as `shape` says.
    pub async fn shaped(names: &[&str], shape: Shape) -> Self {
        let mut nodes: Vec<Node> = names.iter().map(|name| Node::new(name)).collect();
        trust_all(&nodes.iter().collect::<Vec<_>>()).await;
        let mut links = Vec::new();
        for a in 0..nodes.len() {
            for b in (a + 1)..nodes.len() {
                let (left, right) = nodes.split_at_mut(b);
                links.push((a, b, link_shaped(&left[a], &mut right[0], shape).await));
            }
        }
        Self { nodes, links }
    }

    /// Bytes carried so far on the link between nodes `a` and `b`.
    pub fn link_bytes(&self, a: usize, b: usize) -> u64 {
        self.links
            .iter()
            .find(|(x, y, _)| (*x, *y) == (a.min(b), a.max(b)))
            .map_or(0, |(_, _, link)| link.bytes())
    }

    /// Cut every link of node `i`, as if its host went down, and wait until
    /// no other node holds a session to it.
    pub async fn kill(&mut self, i: usize) {
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.links)
            .into_iter()
            .partition(|(a, b, _)| *a == i || *b == i);
        self.links = kept;
        for (a, b, link) in gone {
            cut(&self.nodes[a], &self.nodes[b], link).await;
        }
    }
}

/// Cut `link` between `a` and `b` and wait until neither side holds the
/// session any more.
pub async fn cut(a: &Node, b: &Node, link: Link) {
    link.forwarder.abort();
    let _ = link.forwarder.await;
    assert_eventually("link to go down", || async {
        !a.backend.sync().has_peer(&b.id()).await && !b.backend.sync().has_peer(&a.id()).await
    })
    .await;
}

/// Poll `condition` until it holds, panicking with `what` once
/// [`DEADLINE`] passes.
pub async fn assert_eventually<F, Fut>(what: &str, mut condition: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    let deadline = tokio::time::Instant::now() + DEADLINE;
    while tokio::time::Instant::now() < deadline {
        if condition().await {
            return;
        }
        tokio::time::sleep(POLL).await;
    }
    panic!("timed out after {DEADLINE:?} waiting for {what}");
}
