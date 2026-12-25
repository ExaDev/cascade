//! UDP multicast peer discovery for LAN.
//!
//! Devices announce their presence on a multicast group at port 21027.
//! Announcements carry the device ID and listening port so peers can
//! establish direct BEP connections.
//!
//! The free functions [`announce`] and [`listen`] preserve the exact
//! wire behaviour relied upon by the backend's discovery loops. The
//! [`LanDiscovery`] type wraps them behind the [`Discovery`] trait so
//! LAN multicast can be composed with other discovery sources through a
//! [`DiscoveryService`](super::DiscoveryService) without changing what
//! goes on the wire.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::Discovery;
use cascade_announce_wire::candidate::{Candidate, CandidateKind};

/// Default multicast port (same as Syncthing's local discovery).
pub const DISCOVERY_PORT: u16 = 21027;

/// Multicast group address for LAN discovery.
const MULTICAST_GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 255, 250);

/// How long a single [`LanDiscovery::resolve`] listens for announcements
/// before returning the peers it has seen. Mirrors the cadence the
/// backend's listen loop already used so the trait surface behaves like
/// the existing path.
const RESOLVE_LISTEN_WINDOW: Duration = Duration::from_secs(15);

/// `local_preference` assigned to a LAN-discovered host candidate.
///
/// LAN-multicast peers expose exactly one reachable address each, so
/// there is no interface ranking to encode here. The maximum value
/// keeps these host candidates ranked above any externally-derived
/// candidate sharing the same RFC 8445 type preference.
const LAN_HOST_LOCAL_PREFERENCE: u16 = u16::MAX;

/// Announcement payload broadcast by each device.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Announcement {
    /// Device ID (base32-encoded SHA-256 of TLS certificate).
    pub device_id: String,
    /// TCP port where the BEP server is listening.
    pub listen_port: u16,
}

/// A discovered peer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredPeer {
    /// Device ID.
    pub device_id: String,
    /// Socket address for direct BEP connection.
    pub address: SocketAddr,
}

/// Send a single discovery announcement.
pub fn announce(device_id: &str, listen_port: u16) -> Result<()> {
    let payload = serde_json::to_vec(&Announcement {
        device_id: device_id.to_string(),
        listen_port,
    })?;

    let socket = UdpSocket::bind("0.0.0.0:0").context("binding discovery socket")?;
    let addr = SocketAddrV4::new(MULTICAST_GROUP, DISCOVERY_PORT);
    socket
        .send_to(&payload, addr)
        .context("sending discovery announcement")?;

    Ok(())
}

/// Listen for discovery announcements from other peers.
///
/// Blocks until `timeout` has elapsed, returning all peers discovered during
/// the listening window.
///
/// # Errors
///
/// Fails when the listener cannot be bound to [`DISCOVERY_PORT`] or join the
/// multicast group, or a receive fails other than by timing out.
pub fn listen(timeout: Duration) -> Result<Vec<DiscoveredPeer>> {
    listen_on(DISCOVERY_PORT, timeout)
}

/// Bind a UDP socket to `port` on `ip` with the port shared.
///
/// Several cascade daemons run on one host (one per `--config` directory), and each listens for LAN announcements on the same multicast port, as does each one-shot [`Discovery::resolve`] of a [`LanDiscovery`] beside the daemon's own listen loop. `SO_REUSEADDR` (and `SO_REUSEPORT` where the platform has it, which BSD-derived systems such as macOS need before a second socket may bind a port another holds) lets every such socket bind, and the kernel delivers each multicast datagram to every socket that joined the group, so each listener sees every announcement.
fn bind_shared(ip: Ipv4Addr, port: u16) -> std::io::Result<UdpSocket> {
    let socket = socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::DGRAM,
        Some(socket2::Protocol::UDP),
    )?;
    socket.set_reuse_address(true)?;
    #[cfg(all(
        unix,
        not(any(target_os = "solaris", target_os = "illumos", target_os = "cygwin"))
    ))]
    socket.set_reuse_port(true)?;
    socket.bind(&SocketAddrV4::new(ip, port).into())?;
    Ok(socket.into())
}

/// [`listen`] on `port` instead of [`DISCOVERY_PORT`].
fn listen_on(port: u16, timeout: Duration) -> Result<Vec<DiscoveredPeer>> {
    let socket = bind_shared(Ipv4Addr::UNSPECIFIED, port)
        .with_context(|| format!("binding discovery listener on UDP port {port}"))?;

    // Join multicast group.
    socket
        .join_multicast_v4(&MULTICAST_GROUP, &Ipv4Addr::UNSPECIFIED)
        .context("joining multicast group")?;

    collect(&socket, timeout)
}

/// The announcements that arrive on `socket` until `window` has passed, however many there are.
fn collect(socket: &UdpSocket, window: Duration) -> Result<Vec<DiscoveredPeer>> {
    let deadline = Instant::now() + window;
    let mut peers = Vec::new();
    let mut buf = [0u8; 4096];

    loop {
        // The read timeout is per datagram, so it is what is left of the window each time: on a network where announcements keep arriving, a constant one would never pass.
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        socket
            .set_read_timeout(Some(left))
            .context("setting discovery read timeout")?;
        match socket.recv_from(&mut buf) {
            Ok((len, src)) => {
                if let Some(slice) = buf.get(..len)
                    && let Ok(announcement) = serde_json::from_slice::<Announcement>(slice)
                {
                    let address = SocketAddr::new(src.ip(), announcement.listen_port);
                    peers.push(DiscoveredPeer {
                        device_id: announcement.device_id,
                        address,
                    });
                }
            }
            Err(ref e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                break;
            }
            Err(e) => {
                return Err(e).context("receiving discovery announcement");
            }
        }
    }

    Ok(peers)
}

/// Convert a LAN-discovered peer's reachable address into a host
/// [`Candidate`]. LAN peers are always directly reachable on the local
/// segment, so they are host candidates by definition.
const fn discovered_peer_to_candidate(peer: &DiscoveredPeer) -> Candidate {
    Candidate::new(peer.address, CandidateKind::Host, LAN_HOST_LOCAL_PREFERENCE)
}

/// LAN UDP-multicast discovery source.
///
/// Wraps the blocking [`announce`]/[`listen`] free functions behind the
/// async [`Discovery`] trait. The blocking std-net calls run on
/// `spawn_blocking` so the trait methods are safe to `await` inside a
/// tokio runtime without stalling a worker thread.
#[derive(Debug, Default, Clone, Copy)]
pub struct LanDiscovery;

impl LanDiscovery {
    /// Construct a LAN discovery source.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Listen once and return every peer that announced during the
    /// window, regardless of device ID. The backend's listen loop uses
    /// this to drive outbound connects to all freshly-seen peers; the
    /// [`Discovery::resolve`] trait method filters this to a single
    /// device ID.
    ///
    /// # Errors
    ///
    /// Returns the [`listen`] error, or the error of a listen task that
    /// panicked. A failed bind returns at once rather than after `timeout`,
    /// so a caller that listens in a loop must pause before retrying.
    pub async fn listen_all(&self, timeout: Duration) -> Result<Vec<DiscoveredPeer>> {
        tokio::task::spawn_blocking(move || listen(timeout))
            .await
            .context("LAN discovery listen task panicked")?
    }
}

#[async_trait]
impl Discovery for LanDiscovery {
    /// Listen for LAN announcements and return the host candidates of
    /// any peer matching `device_id`. A peer may announce more than once
    /// during the window; each announcement becomes one candidate and
    /// the [`DiscoveryService`](super::DiscoveryService) deduplicates
    /// across sources.
    async fn resolve(&self, device_id: &str) -> Vec<Candidate> {
        match self.listen_all(RESOLVE_LISTEN_WINDOW).await {
            Ok(peers) => peers
                .iter()
                .filter(|peer| peer.device_id == device_id)
                .map(discovered_peer_to_candidate)
                .collect(),
            Err(e) => {
                tracing::debug!(
                    target: "cascade::p2p::discovery::lan",
                    error = %format!("{e:#}"),
                    "LAN discovery listen failed",
                );
                Vec::new()
            }
        }
    }

    /// Broadcast a single LAN announcement carrying the listen port of
    /// the highest-priority host candidate. Non-host candidates carry
    /// no LAN-routable port, so they are ignored — the announcement
    /// wire shape only conveys the device ID and one BEP listen port.
    async fn announce(&self, self_id: &str, candidates: &[Candidate]) {
        let Some(listen_port) = candidates
            .iter()
            .filter(|c| c.kind == CandidateKind::Host)
            .max_by_key(|c| c.priority)
            .map(|c| c.address.port())
        else {
            return;
        };
        let id = self_id.to_string();
        match tokio::task::spawn_blocking(move || announce(&id, listen_port)).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => tracing::debug!(
                target: "cascade::p2p::discovery::lan",
                error = %format!("{e:#}"),
                "LAN discovery announce failed",
            ),
            Err(e) => tracing::debug!(
                target: "cascade::p2p::discovery::lan",
                error = %e,
                "LAN discovery announce task panicked",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two listeners bind the same discovery port, as two daemons on one host do, and the second is not refused with "address in use".
    #[test]
    fn two_listeners_share_the_discovery_port() {
        let first = bind_shared(Ipv4Addr::LOCALHOST, 0).unwrap();
        let port = first.local_addr().unwrap().port();
        let second = bind_shared(Ipv4Addr::LOCALHOST, port);
        assert!(second.is_ok(), "second bind on port {port}: {second:?}");
    }

    /// A listener returns when its window has passed although announcements never stop, as on a network of many nodes.
    #[test]
    fn a_window_ends_while_announcements_keep_arriving() {
        /// Far more than the window has room for, so the sender is still at it when the window ends.
        const ANNOUNCEMENTS: usize = 1_000;
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = socket.local_addr().unwrap();
        let sender = std::thread::spawn(move || {
            let payload = serde_json::to_vec(&Announcement {
                device_id: "DEVICE".to_owned(),
                listen_port: 22000,
            })
            .unwrap();
            let from = UdpSocket::bind("127.0.0.1:0").unwrap();
            for _ in 0..ANNOUNCEMENTS {
                // The listener is gone once it has returned, which the sender may be told of.
                from.send_to(&payload, address).ok();
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let peers = collect(&socket, Duration::from_millis(200)).unwrap();
        assert!(!sender.is_finished(), "it listened until nobody announced");
        assert_eq!(peers.first().unwrap().device_id, "DEVICE");
        sender.join().unwrap();
    }

    #[test]
    fn announcement_serialise_round_trip() {
        let a = Announcement {
            device_id: "ABCDEFGH-1234".to_string(),
            listen_port: 22000,
        };
        let json = serde_json::to_vec(&a).unwrap();
        let decoded: Announcement = serde_json::from_slice(&json).unwrap();
        assert_eq!(decoded, a);
    }

    #[test]
    fn announcement_json_format() {
        let a = Announcement {
            device_id: "DEVICE1".to_string(),
            listen_port: 12345,
        };
        let json = serde_json::to_string(&a).unwrap();
        assert!(json.contains("\"device_id\""));
        assert!(json.contains("\"listen_port\""));
        assert!(json.contains("DEVICE1"));
        assert!(json.contains("12345"));
    }

    #[test]
    fn discovered_peer_becomes_host_candidate() {
        let peer = DiscoveredPeer {
            device_id: "DEVICE-A".to_string(),
            address: SocketAddr::from(([192, 168, 0, 5], 22000)),
        };
        let candidate = discovered_peer_to_candidate(&peer);
        assert_eq!(candidate.kind, CandidateKind::Host);
        assert_eq!(candidate.address, peer.address);
        assert_eq!(
            candidate.priority,
            cascade_announce_wire::candidate::compute_priority(
                CandidateKind::Host,
                LAN_HOST_LOCAL_PREFERENCE
            ),
        );
    }
}
