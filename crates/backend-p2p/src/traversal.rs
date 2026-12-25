//! Whether to dial a peer or to reach it through a relay.
//!
//! Given the local and remote `NAT` types, the addresses the remote advertised and the relays at hand, [`decide_connectivity`] picks one of the two strategies described in `docs/nat-hole-punching.md`:
//!
//! 1. `Direct`: at least one side is `Open` (no `NAT`), or there is no relay. Dial the best address known.
//! 2. `Relay`: tunnel through a relay.
//!
//! Punching a hole through two `NAT`s is not a strategy of its own. It needs a way for the two ends to talk before they have a path, which a session through a relay is, so every such session looks for a direct path as soon as it is up and moves to it ([`crate::sealed`]). A pair whose `NAT`s allow none stays on the relay, and nothing has to predict which pairs those are.
//!
//! Sources:
//! - RFC 4787 — `NAT` Behavioral Requirements for Unicast UDP.
//!   <https://datatracker.ietf.org/doc/html/rfc4787>
//! - RFC 5780 — `NAT` Behavior Discovery Using STUN.
//!   <https://datatracker.ietf.org/doc/html/rfc5780>
//! - RFC 8445 — Interactive Connectivity Establishment.
//!   <https://datatracker.ietf.org/doc/html/rfc8445>

use std::net::SocketAddr;

use serde::{Deserialize, Serialize};

use cascade_announce_wire::candidate::Candidate;

/// Detected `NAT` classification for one peer.
///
/// Matches the four-way `RFC 4787` split, plus `Open` for hosts on a
/// public address and `Unknown` for detection failures where no
/// classification is available. This is the canonical `NatType` —
/// [`crate::nat`] (the `STUN`-based producer) re-imports it so the
/// detector and the decision speak the same dialect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NatType {
    /// Host is directly reachable on a public address (no `NAT`).
    Open,
    /// Full-cone `NAT` — mapping is endpoint-independent and
    /// filtering accepts any source once a mapping exists.
    FullCone,
    /// Address-restricted cone `NAT` — mapping is
    /// endpoint-independent but filtering requires the local side to
    /// have first sent to the remote `IP`.
    RestrictedCone,
    /// Port-restricted cone `NAT` — both mapping and filtering are
    /// address-and-port-dependent; less permissive than `FullCone`
    /// but still punchable.
    PortRestrictedCone,
    /// Symmetric `NAT` — mapping changes per destination, so the address a STUN server saw is of no use to the peer.
    Symmetric,
    /// Detection failed or has not yet run. Treated conservatively as
    /// requiring relay.
    Unknown,
}

/// The chosen path for connecting to a remote peer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectivityStrategy {
    /// Dial the remote directly at the given address.
    Direct {
        /// The highest-priority address the remote advertised, or the one the caller had when it advertised none.
        addr: SocketAddr,
    },
    /// Tunnel through a relay, from which the session moves to a direct path if the two ends find one.
    Relay {
        /// The relay to tunnel through. A peer relay is preferred over an
        /// operated one so the mesh can route around restrictive `NAT`
        /// without depending on operated infrastructure.
        route: RelayRoute,
    },
}

/// A volunteering peer relay advertised via [`crate::protocol::BepMessage::RelayOffer`].
///
/// A node whose detected `NAT` type is `Open` or `FullCone`, and whose
/// relay-volunteer policy permits it, offers itself as a relay to trusted
/// peers it shares a folder with. [`decide_connectivity`] prefers such a
/// peer over an operated relay endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerRelay {
    /// Device id of the volunteering relay, learned from the connection
    /// the offer arrived on.
    pub device_id: String,
    /// Reachable BEP endpoints the volunteer accepts relay connections on,
    /// in preference order.
    pub addresses: Vec<SocketAddr>,
}

/// Where a [`ConnectivityStrategy::Relay`] tunnels through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayRoute {
    /// A volunteering peer relay. Reached by dialling `address` (the first
    /// reachable endpoint the volunteer advertised) and asking it, via
    /// [`crate::protocol::BepMessage::RelayConnect`], to bridge to the
    /// target device.
    Peer {
        /// Device id of the volunteering relay.
        device_id: String,
        /// The volunteer endpoint to dial.
        address: SocketAddr,
    },
    /// An operated relay endpoint drawn from the configured pool.
    Operated {
        /// The relay server endpoint to dial.
        endpoint: SocketAddr,
    },
}

/// Decide how to reach a peer.
///
/// - When either side is `Open` and the remote advertised an address, dial it: whichever side is behind a `NAT` can reach the other.
/// - Otherwise go through a relay, if there is one. A volunteering `peer_relays` entry that advertised at least one endpoint is preferred over the operated `known_relays`, so the mesh gets past restrictive `NAT`s without depending on operated infrastructure.
/// - Without a relay, dial the best address there is. A peer that forwards a port, or is on the same network, answers even though detection found it behind a `NAT`.
///
/// `known_address` is where the caller has the peer at, and is dialled only when the remote advertised nothing.
#[must_use]
pub fn decide_connectivity(
    local: NatType,
    remote: NatType,
    remote_candidates: &[Candidate],
    peer_relays: &[PeerRelay],
    known_relays: &[SocketAddr],
    known_address: SocketAddr,
) -> ConnectivityStrategy {
    let advertised = remote_candidates
        .iter()
        .max_by_key(|candidate| candidate.priority)
        .map(|candidate| candidate.address);
    if (matches!(local, NatType::Open) || matches!(remote, NatType::Open))
        && let Some(addr) = advertised
    {
        return ConnectivityStrategy::Direct { addr };
    }
    // A volunteer that advertised no endpoint cannot be dialled.
    let volunteer = peer_relays.iter().find_map(|relay| {
        relay.addresses.first().map(|address| RelayRoute::Peer {
            device_id: relay.device_id.clone(),
            address: *address,
        })
    });
    let operated = known_relays.first().map(|endpoint| RelayRoute::Operated {
        endpoint: *endpoint,
    });
    volunteer.or(operated).map_or_else(
        || ConnectivityStrategy::Direct {
            addr: advertised.unwrap_or(known_address),
        },
        |route| ConnectivityStrategy::Relay { route },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use cascade_announce_wire::candidate::{Candidate, CandidateKind};
    use std::net::{IpAddr, Ipv4Addr};

    fn addr(port: u16) -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), port)
    }

    /// Where the caller has the peer at, for when nothing else is known.
    fn known() -> SocketAddr {
        addr(9)
    }

    fn host_candidate(port: u16) -> Candidate {
        Candidate::new(addr(port), CandidateKind::Host, u16::MAX)
    }

    fn srflx_candidate(port: u16) -> Candidate {
        Candidate::new(addr(port), CandidateKind::ServerReflexive, 0)
    }

    /// All `NatType` variants, so that the tests cover every pair.
    const ALL_NAT_TYPES: [NatType; 6] = [
        NatType::Open,
        NatType::FullCone,
        NatType::RestrictedCone,
        NatType::PortRestrictedCone,
        NatType::Symmetric,
        NatType::Unknown,
    ];

    /// The table of `docs/nat-hole-punching.md`.
    #[test]
    fn a_pair_is_direct_when_either_is_open_and_relayed_otherwise() {
        let candidates = [host_candidate(22_000)];
        let relays = [addr(3478)];
        for local in ALL_NAT_TYPES {
            for remote in ALL_NAT_TYPES {
                let expected = if [local, remote].contains(&NatType::Open) {
                    ConnectivityStrategy::Direct { addr: addr(22_000) }
                } else {
                    ConnectivityStrategy::Relay {
                        route: RelayRoute::Operated {
                            endpoint: addr(3478),
                        },
                    }
                };
                assert_eq!(
                    decide_connectivity(local, remote, &candidates, &[], &relays, known()),
                    expected,
                    "({local:?}, {remote:?})",
                );
            }
        }
    }

    #[test]
    fn direct_picks_highest_priority_remote_candidate() {
        // Two candidates: a host (priority dominated by type_pref=126)
        // and an srflx (type_pref=100). Host must win.
        let host = host_candidate(22_000);
        let srflx = srflx_candidate(54_321);
        let candidates = vec![srflx, host];
        let strategy =
            decide_connectivity(NatType::Open, NatType::Open, &candidates, &[], &[], known());
        match strategy {
            ConnectivityStrategy::Direct { addr } => assert_eq!(addr, addr_for(22_000)),
            other @ ConnectivityStrategy::Relay { .. } => panic!("expected Direct, got {other:?}"),
        }
    }

    #[test]
    fn direct_with_no_candidates_falls_back_to_relay_when_available() {
        let relay_addr = addr(3478);
        let strategy = decide_connectivity(
            NatType::Open,
            NatType::Symmetric,
            &[],
            &[],
            &[relay_addr],
            known(),
        );
        assert_eq!(
            strategy,
            ConnectivityStrategy::Relay {
                route: RelayRoute::Operated {
                    endpoint: relay_addr
                }
            }
        );
    }

    #[test]
    fn relay_prefers_peer_relay_over_operated_endpoint() {
        // Both a peer relay and an operated relay are available for a pair
        // that the table routes to `Relay` (Symmetric ↔ Symmetric). The
        // peer relay must win so the mesh routes around restrictive NAT
        // without leaning on operated infrastructure.
        let operated = addr(3478);
        let peer_relay = PeerRelay {
            device_id: "VOLUNTEER-DEVICE".into(),
            addresses: vec![addr(22_000)],
        };
        let strategy = decide_connectivity(
            NatType::Symmetric,
            NatType::Symmetric,
            &[],
            std::slice::from_ref(&peer_relay),
            &[operated],
            known(),
        );
        assert_eq!(
            strategy,
            ConnectivityStrategy::Relay {
                route: RelayRoute::Peer {
                    device_id: "VOLUNTEER-DEVICE".into(),
                    address: addr(22_000),
                }
            }
        );
    }

    #[test]
    fn relay_skips_peer_relay_with_no_addresses() {
        // A volunteer that advertised no reachable endpoint cannot be
        // dialled, so the decision falls back to the operated pool rather
        // than choosing an unusable peer relay.
        let operated = addr(3478);
        let unreachable_peer = PeerRelay {
            device_id: "VOLUNTEER-DEVICE".into(),
            addresses: vec![],
        };
        let strategy = decide_connectivity(
            NatType::Symmetric,
            NatType::Symmetric,
            &[],
            std::slice::from_ref(&unreachable_peer),
            &[operated],
            known(),
        );
        assert_eq!(
            strategy,
            ConnectivityStrategy::Relay {
                route: RelayRoute::Operated { endpoint: operated }
            }
        );
    }

    #[test]
    fn relay_uses_peer_relay_when_no_operated_endpoint() {
        let peer_relay = PeerRelay {
            device_id: "VOLUNTEER-DEVICE".into(),
            addresses: vec![addr(22_000)],
        };
        let strategy = decide_connectivity(
            NatType::Symmetric,
            NatType::Symmetric,
            &[],
            std::slice::from_ref(&peer_relay),
            &[],
            known(),
        );
        assert_eq!(
            strategy,
            ConnectivityStrategy::Relay {
                route: RelayRoute::Peer {
                    device_id: "VOLUNTEER-DEVICE".into(),
                    address: addr(22_000),
                }
            }
        );
    }

    #[test]
    fn relay_picks_first_known_relay() {
        let relays = vec![addr(3478), addr(3479)];
        let strategy = decide_connectivity(
            NatType::Symmetric,
            NatType::RestrictedCone,
            &[],
            &[],
            &relays,
            known(),
        );
        assert_eq!(
            strategy,
            ConnectivityStrategy::Relay {
                route: RelayRoute::Operated {
                    endpoint: addr(3478)
                }
            }
        );
    }

    #[test]
    fn without_a_relay_the_best_address_known_is_dialled() {
        let candidates = [srflx_candidate(54_321), host_candidate(22_000)];
        for local in ALL_NAT_TYPES {
            for remote in ALL_NAT_TYPES {
                for (candidates, expected) in
                    [(candidates.as_slice(), addr(22_000)), (&[], known())]
                {
                    assert_eq!(
                        decide_connectivity(local, remote, candidates, &[], &[], known()),
                        ConnectivityStrategy::Direct { addr: expected },
                        "({local:?}, {remote:?})",
                    );
                }
            }
        }
    }

    #[test]
    fn unknown_pessimistically_routes_through_relay() {
        // `Unknown` on either side must take the relay path when there is one, never `Direct`.
        let relay_addr = addr(3478);
        for partner in [
            NatType::FullCone,
            NatType::RestrictedCone,
            NatType::PortRestrictedCone,
            NatType::Symmetric,
        ] {
            let strategy =
                decide_connectivity(NatType::Unknown, partner, &[], &[], &[relay_addr], known());
            assert_eq!(
                strategy,
                ConnectivityStrategy::Relay {
                    route: RelayRoute::Operated {
                        endpoint: relay_addr
                    }
                },
                "(Unknown ↔ {partner:?}) must relay",
            );
        }
    }

    fn addr_for(port: u16) -> SocketAddr {
        addr(port)
    }
}
