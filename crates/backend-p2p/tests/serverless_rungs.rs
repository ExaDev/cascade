//! The serverless rungs of the connectivity ladder (`docs/design.md`, "NAT traversal"), between Linux network namespaces.
//!
//! Three Cascade devices take part and no server of any kind: no STUN server, no announce server and no operated relay. Two of the devices are each behind a NAT of their own and can only reach the third, a volunteer on the open network. Each runs the real [`SyncEngine`], told about the volunteer's offer to relay and nothing about where the other is.
//!
//! - [`peer_as_stun_then_hole_punch`]: behind NATs that keep a socket's mapping whatever it talks to, the two meet through the volunteer, learn from its STUN responder how their sockets look from outside, punch through both NATs and move their session to that path. A block crosses it.
//! - [`symmetric_pair_via_peer_relay`]: behind NATs that map each destination anew, no address one learns is of use to the other. The two look for a path in the same way, find none, and share the block through the volunteer.
//!
//! The same code runs on both, so each scenario shows that the other's outcome comes from the NATs.
//!
//! The file is empty without the `nat-integration` feature, and the tests skip themselves unless run as root with `ip` and `iptables` present, all of which the CI job provides. See `docs/nat-integration-tests.md` for the developer guide.

#![cfg(feature = "nat-integration")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::missing_panics_doc,
    clippy::missing_errors_doc,
    clippy::doc_markdown,
    clippy::too_many_lines
)]

use std::future::Future;
use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use cascade_backend_p2p::index::FolderIndex;
use cascade_backend_p2p::sync::{Peer, SyncEngine};
use cascade_backend_p2p::traversal::{
    ConnectivityStrategy, NatType, RelayRoute, decide_connectivity,
};
use cascade_engine::p2p::block::BlockHash;
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_engine::p2p::store::BlockStore;

/// The block that crosses between the two peers. It is larger than any datagram and not uniform, so a partial or corrupt transfer shows.
fn block() -> Vec<u8> {
    (0..256 * 1024_u32)
        .map(|i| u8::try_from(i % 251).unwrap())
        .collect()
}

/// The folder all three devices share.
const FOLDER: &str = "serverless";

/// How long any one thing a role waits for may take. Generous beside the few round trips each needs, and bounded so that a hang fails the test and not the job.
const PATIENCE: Duration = Duration::from_secs(30);

/// How long two peers behind symmetric NATs are watched for a direct path. An attempt starts with the session, asks STUN servers for a second and probes for five, and the rest is for a loaded runner to start late.
const SEARCH: Duration = Duration::from_secs(15);

/// How long the orchestrator waits for a role: both of the above, and as much again for the processes to start.
const ROLE_TIMEOUT: Duration = Duration::from_secs(90);

// ── Roles, each run by this binary again inside a namespace ──────────────────

/// Names the role. Absent in the orchestrating parent.
const ROLE_ENV: &str = "CASCADE_SERVERLESS_ROLE";

/// The directory that holds an identity for each role, and the files that say how a role did.
const DIR_ENV: &str = "CASCADE_SERVERLESS_DIR";

/// Where the peers reach the volunteer's listener.
const HUB_ADDR_ENV: &str = "CASCADE_SERVERLESS_HUB_ADDR";

/// The NATs' [`NatMode`].
const MODE_ENV: &str = "CASCADE_SERVERLESS_NAT";

/// The volunteer.
const HUB: &str = "hub";
/// The peer that asks for the session and the block.
const REQUESTER: &str = "requester";
/// The peer that holds the block.
const HOLDER: &str = "holder";

fn directory() -> PathBuf {
    PathBuf::from(std::env::var(DIR_ENV).expect("directory in environment"))
}

fn identity_of(role: &str) -> DeviceIdentity {
    DeviceIdentity::load(&directory().join(role)).expect("loading identity")
}

/// Run the role this process was started for, if it was started for one, and exit when the role fails. Returns `true` when a role ran, so that the `#[test]` body does not orchestrate.
#[must_use]
fn ran_as_role() -> bool {
    let Ok(role) = std::env::var(ROLE_ENV) else {
        return false;
    };
    tokio::runtime::Runtime::new()
        .expect("tokio runtime for the role")
        .block_on(async {
            let engine = engine_of(&role).await;
            match role.as_str() {
                HUB => volunteer(engine).await,
                HOLDER => hold(engine).await,
                REQUESTER => request(engine).await,
                other => panic!("unknown {ROLE_ENV}: {other}"),
            }
        });
    true
}

/// The engine of `role`, which trusts the other two devices.
async fn engine_of(role: &str) -> SyncEngine {
    let files = directory().join(format!("{role}-files"));
    std::fs::create_dir_all(&files).expect("a directory for the role's files");
    let engine = SyncEngine::new(
        FOLDER.to_owned(),
        Arc::new(FolderIndex::open(&files.join("index.db")).expect("index")),
        Arc::new(BlockStore::new(&files.join("blocks")).expect("block store")),
        identity_of(role),
    );
    for other in [HUB, REQUESTER, HOLDER] {
        if other != role {
            engine.trust(identity_of(other).device_id).await;
        }
    }
    engine
}

/// Wait until `state` holds.
async fn eventually<F: Future<Output = bool> + Send>(
    what: &str,
    state: impl Fn() -> F + Send + Sync,
) {
    let holds = async {
        while !state().await {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    tokio::time::timeout(PATIENCE, holds)
        .await
        .unwrap_or_else(|_| panic!("{what}: not within {PATIENCE:?}"));
}

/// Listen, and carry what the two peers send each other until killed.
async fn volunteer(engine: SyncEngine) {
    let (_cancel, cancelled) = tokio::sync::watch::channel(false);
    let (address, listener) = engine
        .start_listener("0.0.0.0:0".parse().unwrap(), cancelled)
        .await
        .expect("listening");
    println!("HUBPORT {}", address.port());
    std::io::stdout().flush().expect("telling the port");
    listener.await.expect("the listener");
}

/// The address of the volunteer, which is known from its offer to relay.
async fn learn_of_volunteer(engine: &SyncEngine) -> Peer {
    let address: SocketAddr = std::env::var(HUB_ADDR_ENV)
        .expect("hub address in environment")
        .parse()
        .expect("hub address parses");
    let device_id = identity_of(HUB).device_id;
    engine
        .record_relay_offer(device_id.clone(), vec![address])
        .await;
    Peer { device_id, address }
}

fn mode() -> NatMode {
    match std::env::var(MODE_ENV)
        .expect("NAT in environment")
        .as_str()
    {
        "Cone" => NatMode::Cone,
        "Symmetric" => NatMode::Symmetric,
        other => panic!("unknown {MODE_ENV}: {other}"),
    }
}

/// Check that this end sends straight to `peer` exactly when the NATs allow it.
async fn check_path(engine: &SyncEngine, peer: &str) {
    match mode() {
        NatMode::Cone => {
            eventually("a direct path", || engine.reaches_directly(peer)).await;
        }
        NatMode::Symmetric => {
            let until = tokio::time::Instant::now() + SEARCH;
            while tokio::time::Instant::now() < until {
                assert!(
                    !engine.reaches_directly(peer).await,
                    "a direct path between symmetric NATs"
                );
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
    assert!(engine.has_peer(peer).await, "the session ended");
    assert!(!engine.has_direct_peer(peer).await, "dialled past a NAT");
}

/// Hold the block and be reachable through the volunteer, until killed.
async fn hold(engine: SyncEngine) {
    let block = block();
    let hash = BlockHash::from_data(&block);
    let files = directory().join(format!("{HOLDER}-files/blocks"));
    BlockStore::new(&files)
        .expect("block store")
        .store_block(&hash, &block)
        .await
        .expect("storing the block");
    let volunteer = learn_of_volunteer(&engine).await;
    engine.connect_to(volunteer).await.expect("the volunteer");
    let requester = identity_of(REQUESTER).device_id;
    eventually("the requester's session", || engine.has_peer(&requester)).await;
    check_path(&engine, &requester).await;
    std::fs::write(directory().join(HOLDER_DONE), []).expect("saying so");
    std::future::pending::<()>().await;
}

/// What the holder leaves behind once it has seen the path it should have.
const HOLDER_DONE: &str = "holder-done";

/// Reach the holder, knowing no address of it, and fetch the block over the path the NATs allow.
async fn request(engine: SyncEngine) {
    let volunteer = learn_of_volunteer(&engine).await;
    let holder = Peer {
        device_id: identity_of(HOLDER).device_id,
        // Nobody is there: only the volunteer leads to the holder.
        address: "192.0.2.1:9".parse().unwrap(),
    };
    let strategy = decide_connectivity(
        NatType::Unknown,
        NatType::Unknown,
        &[],
        &engine.peer_relays().await,
        &[],
        holder.address,
    );
    assert_eq!(
        strategy,
        ConnectivityStrategy::Relay {
            route: RelayRoute::Peer {
                device_id: volunteer.device_id,
                address: volunteer.address,
            }
        }
    );
    let device_id = holder.device_id.clone();
    let connected = async {
        // The volunteer refuses until the holder has come to it.
        while !engine.has_peer(&device_id).await {
            engine
                .connect_to_with_strategy(holder.clone())
                .await
                .expect("asking the volunteer");
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    };
    tokio::time::timeout(PATIENCE, connected)
        .await
        .expect("no session with the holder");
    check_path(&engine, &device_id).await;

    let block = block();
    let size = u32::try_from(block.len()).unwrap();
    let fetched = engine
        .fetch_block("block.bin", 0, size, BlockHash::from_data(&block).0)
        .await
        .expect("fetching the block");
    assert!(fetched == block, "another block came");
}

// ── Network namespace harness ────────────────────────────────────────────────

/// Namespace names, distinct from those of `nat_integration.rs`, so that the two never collide.
const NS_INTERNET: &str = "cascade-sl-internet";
const NS_ROUTER_A: &str = "cascade-sl-router-a";
const NS_ROUTER_B: &str = "cascade-sl-router-b";
const NS_PEER_A: &str = "cascade-sl-peer-a";
const NS_PEER_B: &str = "cascade-sl-peer-b";
const NAMESPACES: [&str; 5] = [NS_INTERNET, NS_ROUTER_A, NS_ROUTER_B, NS_PEER_A, NS_PEER_B];

/// The volunteer's address, which both routers reach.
const HUB_IP: &str = "203.0.113.1";

/// How the NAT in front of each peer picks the source ports it shows. Either way it lets in only what answers something sent from inside.
#[derive(Debug, Clone, Copy)]
enum NatMode {
    /// One external port per internal socket, whatever it sends to: what Linux masquerading does while the port is free.
    Cone,
    /// A random external port for each destination, so the one a STUN server saw is not the one the peer would have to answer.
    Symmetric,
}

/// The namespaces, removed when this is dropped.
struct NetNsHarness;

impl NetNsHarness {
    /// Two peers, each behind a router of its own, and the open network with the volunteer that both routers are on. `None` when this process may not build it.
    fn setup(mode: NatMode) -> Option<Self> {
        if !is_root() {
            eprintln!("serverless_rungs: not running as root — skipping");
            return None;
        }
        if !command_exists("ip") || !command_exists("iptables") {
            eprintln!("serverless_rungs: ip or iptables not found — skipping");
            return None;
        }

        Self::teardown_namespaces();
        for ns in NAMESPACES {
            run_required("ip", &["netns", "add", ns]);
            ns_run(ns, "ip", &["link", "set", "lo", "up"]);
        }
        // The open network is one segment, a bridge that holds the volunteer's address.
        ns_run(
            NS_INTERNET,
            "ip",
            &["link", "add", "open", "type", "bridge"],
        );
        address(NS_INTERNET, "open", HUB_IP);
        for (site, router, peer, public, inside) in [
            ("a", NS_ROUTER_A, NS_PEER_A, "203.0.113.2", "10.10.1"),
            ("b", NS_ROUTER_B, NS_PEER_B, "203.0.113.3", "10.10.2"),
        ] {
            let uplink = format!("sl-up-{site}");
            Self::add_veth(&uplink, "wan", NS_INTERNET, router);
            ns_run(
                NS_INTERNET,
                "ip",
                &["link", "set", &uplink, "master", "open"],
            );
            ns_run(NS_INTERNET, "ip", &["link", "set", &uplink, "up"]);
            Self::add_veth("lan", "eth", router, peer);
            address(router, "wan", public);
            let gateway = format!("{inside}.1");
            address(router, "lan", &gateway);
            address(peer, "eth", &format!("{inside}.2"));
            ns_run(peer, "ip", &["route", "add", "default", "via", &gateway]);
            Self::nat(router, mode);
        }
        Some(Self)
    }

    /// Create a veth pair with each end in its namespace.
    fn add_veth(name: &str, peer_name: &str, ns: &str, peer_ns: &str) {
        run_required(
            "ip",
            &[
                "link", "add", name, "netns", ns, "type", "veth", "peer", "name", peer_name,
                "netns", peer_ns,
            ],
        );
    }

    /// Make `router` hide `lan` behind `wan` and let in only answers.
    fn nat(router: &str, mode: NatMode) {
        ns_run(router, "sysctl", &["-w", "net.ipv4.ip_forward=1"]);
        let mut hide = vec![
            "-t",
            "nat",
            "-A",
            "POSTROUTING",
            "-o",
            "wan",
            "-j",
            "MASQUERADE",
        ];
        if matches!(mode, NatMode::Symmetric) {
            hide.push("--random");
        }
        ns_run(router, "iptables", &hide);
        let answers = "ESTABLISHED,RELATED";
        ns_run(
            router,
            "iptables",
            &[
                "-A",
                "FORWARD",
                "-i",
                "wan",
                "-m",
                "conntrack",
                "--ctstate",
                answers,
                "-j",
                "ACCEPT",
            ],
        );
        ns_run(
            router,
            "iptables",
            &["-A", "FORWARD", "-i", "wan", "-j", "DROP"],
        );
        // Dropped before it is tracked for good, since an early probe from the other peer would otherwise take the very port this side's socket is about to be shown at.
        ns_run(
            router,
            "iptables",
            &["-A", "INPUT", "-i", "wan", "-j", "DROP"],
        );
    }

    fn teardown_namespaces() {
        for ns in NAMESPACES {
            let _ = Command::new("ip").args(["netns", "delete", ns]).output();
        }
    }
}

impl Drop for NetNsHarness {
    fn drop(&mut self) {
        Self::teardown_namespaces();
    }
}

/// Give `device` in `ns` the address `ip` in a network of 24 bits, and bring it up.
fn address(ns: &str, device: &str, ip: &str) {
    ns_run(
        ns,
        "ip",
        &["addr", "add", &format!("{ip}/24"), "dev", device],
    );
    ns_run(ns, "ip", &["link", "set", device, "up"]);
}

// ── Processes ────────────────────────────────────────────────────────────────

/// A role's process, killed when this is dropped.
struct Role {
    name: &'static str,
    process: std::process::Child,
}

impl Role {
    /// Start `name` inside `ns`, by running the test `test` of this binary again. libtest takes the name as a filter, so it must be that of the calling `#[test]` function, which then finds its role in the environment.
    fn start(
        test: &str,
        ns: &str,
        name: &'static str,
        envs: &[(&str, String)],
        stdout: std::process::Stdio,
    ) -> Self {
        let process = Command::new("ip")
            .args(["netns", "exec", ns])
            .arg(std::env::current_exe().expect("current_exe"))
            .args([test, "--exact", "--nocapture", "--test-threads=1"])
            .env(ROLE_ENV, name)
            .envs(envs.iter().map(|(key, value)| (key, value)))
            .stdin(std::process::Stdio::null())
            .stdout(stdout)
            .spawn()
            .unwrap_or_else(|err| panic!("spawning {name}: {err}"));
        Self { name, process }
    }

    /// Whether the process ends well in time.
    fn succeeds(&mut self) -> bool {
        let deadline = std::time::Instant::now() + ROLE_TIMEOUT;
        while std::time::Instant::now() < deadline {
            if let Some(status) = self.process.try_wait().expect("waiting for a role") {
                return status.success();
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        eprintln!("{} did not finish within {ROLE_TIMEOUT:?}", self.name);
        false
    }

    /// The port the volunteer says it listens at. What it prints afterwards is read and dropped, so that it never blocks on a full pipe.
    fn port(&mut self) -> u16 {
        use std::io::{BufRead, BufReader};
        let stdout = self.process.stdout.take().expect("the volunteer's output");
        let mut lines = BufReader::new(stdout).lines();
        // libtest starts the line with the test's name.
        let port = lines
            .by_ref()
            .map(|line| line.expect("reading the volunteer's output"))
            .find_map(|line| Some(line.split_once("HUBPORT ")?.1.trim().parse().unwrap()))
            .expect("the volunteer ended without naming its port");
        std::thread::spawn(move || lines.for_each(drop));
        port
    }
}

impl Drop for Role {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .is_some_and(|s| s.trim() == "0")
}

fn command_exists(command: &str) -> bool {
    Command::new("which")
        .arg(command)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn ns_run(ns: &str, cmd: &str, args: &[&str]) {
    let status = Command::new("ip")
        .arg("netns")
        .arg("exec")
        .arg(ns)
        .arg(cmd)
        .args(args)
        .status()
        .unwrap_or_else(|err| panic!("failed to spawn `ip netns exec {ns} {cmd}`: {err}"));
    assert!(
        status.success(),
        "`ip netns exec {ns} {cmd} {args:?}` exited with {status}"
    );
}

fn run_required(cmd: &str, args: &[&str]) {
    let status = Command::new(cmd)
        .args(args)
        .status()
        .unwrap_or_else(|err| panic!("failed to spawn `{cmd} {args:?}`: {err}"));
    assert!(status.success(), "`{cmd} {args:?}` exited with {status}");
}

// ── Tests ────────────────────────────────────────────────────────────────────

/// Run the three devices behind NATs of the given kind. `test` is the name of the calling `#[test]` function. Each role checks its own part.
fn share_a_block(test: &str, mode: NatMode) {
    if ran_as_role() {
        return;
    }
    let Some(_harness) = NetNsHarness::setup(mode) else {
        println!("{test}: prerequisites missing — test skipped");
        return;
    };
    let dir = tempfile::tempdir().expect("tempdir");
    for role in [HUB, REQUESTER, HOLDER] {
        DeviceIdentity::generate()
            .expect("generate identity")
            .save(&dir.path().join(role))
            .expect("save identity");
    }
    let mut envs = vec![
        (DIR_ENV, dir.path().to_string_lossy().into_owned()),
        (MODE_ENV, format!("{mode:?}")),
    ];
    let piped = std::process::Stdio::piped();
    let mut hub = Role::start(test, NS_INTERNET, HUB, &envs, piped);
    envs.push((HUB_ADDR_ENV, format!("{HUB_IP}:{}", hub.port())));
    let shown = std::process::Stdio::inherit;
    let _holder = Role::start(test, NS_PEER_B, HOLDER, &envs, shown());
    let mut requester = Role::start(test, NS_PEER_A, REQUESTER, &envs, shown());
    assert!(requester.succeeds(), "the requester failed");

    let holder_done = dir.path().join(HOLDER_DONE);
    let deadline = std::time::Instant::now() + PATIENCE;
    while !holder_done.exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the holder did not see the path it should have"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Two peers behind NATs that keep a mapping need only a third peer to find a direct path to each other.
#[test]
fn peer_as_stun_then_hole_punch() {
    share_a_block("peer_as_stun_then_hole_punch", NatMode::Cone);
}

/// Two peers behind NATs that no address gets through share the block through the third peer.
#[test]
fn symmetric_pair_via_peer_relay() {
    share_a_block("symmetric_pair_via_peer_relay", NatMode::Symmetric);
}
