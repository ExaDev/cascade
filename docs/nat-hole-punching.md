# NAT traversal and hole punching

How two devices behind home routers, carrier NATs or corporate firewalls come to share a session, and how that session gets off the relay. [`design.md`](design.md) has the whole ladder, from LAN multicast to an operated relay.

## Which way a session starts

`decide_connectivity` ([`traversal.rs`](../crates/backend-p2p/src/traversal.rs)) picks one of two strategies:

| | Remote is `Open` | Remote is behind a NAT, or unknown |
|---|---|---|
| **Local is `Open`** | Direct | Direct |
| **Local is behind a NAT, or unknown** | Direct | Relay |

A direct session needs an address the peer advertised. Without one the pair goes through a relay, and without a relay the best address known is dialled all the same, since a peer that forwards a port answers although its NAT was detected. Among relays, a volunteering peer comes before an operated server.

The NAT types are those of RFC 4787, found by the two-server test of RFC 5780 ([`nat.rs`](../crates/backend-p2p/src/nat.rs)). Beyond this table they decide only whether a device volunteers as a relay, which takes `Open` or `FullCone`.

## How a relayed session finds a direct path

Punching a hole needs a way for the two ends to talk before they have a path. A relayed session is one, so hole punching is not a third strategy. Each relayed session looks for a direct path as soon as it is up, and moves to the path it finds. A pair whose NATs allow none stays on the relay. Nobody has to predict which pairs those are.

[wire-mesh](https://github.com/ExaDev/wire-mesh) does the work (`hole_punch.rs` in `wire-mesh-tokio`), and [`sealed.rs`](../crates/backend-p2p/src/sealed.rs) sets it up:

1. Each end opens one UDP socket and asks the STUN servers it knows how that socket looks from outside.
2. It sends its addresses and a fresh nonce to the other end through the session's own channel, so the relay sees neither.
3. Both ends probe all the addresses the other named. A probe carries a tag that only a holder of both nonces can make.
4. Once a probe has gone each way, the same socket carries QUIC with the two devices' certificates, and each end proves over it that it holds both nonces.
5. The session's traffic moves to that path, sealed as before.

A NAT's mapping belongs to the socket that made it, which is why one socket does all of this.

Whether a pair succeeds depends on how its NATs map and filter:

| Local \ Remote | Full cone | Restricted cone | Port-restricted cone | Symmetric |
|---|---|---|---|---|
| **Full cone** | Punched | Punched | Punched | Punched |
| **Restricted cone** | Punched | Punched | Punched | Punched |
| **Port-restricted cone** | Punched | Punched | Punched | Relayed |
| **Symmetric** | Punched | Punched | Relayed | Relayed |

A symmetric NAT maps each destination anew, so the address a STUN server saw is of no use to the peer. The peer can still answer the probes that reach it, unless its own NAT lets in only the exact address and port it has sent to.

## STUN servers

A device asks the configured `stun_servers` and every volunteering peer that has offered it a relay. A volunteer answers STUN on UDP at the same port number as its TCP listener ([`sync.rs`](../crates/backend-p2p/src/sync.rs)), so a mesh with one reachable device needs no server that is not a member. A firewall in front of a volunteer has to let that UDP port in as well.

## Posture

Hole punching follows the `exposure` posture. At `lan-only` a device looks for no direct path and answers no STUN requests. `private` and `public` permit both.

## Frames kept for compatibility

`SyncPunch`, in which two devices used to agree on when to probe, keeps its number and its encoding in the [node protocol](node-protocol.md). It is accepted and has no effect.

## Sources

- RFC 4787, Network Address Translation (NAT) Behavioral Requirements for Unicast UDP. <https://datatracker.ietf.org/doc/html/rfc4787> ([Wayback](https://web.archive.org/web/2026/https://datatracker.ietf.org/doc/html/rfc4787))
- RFC 5780, NAT Behavior Discovery Using STUN. <https://datatracker.ietf.org/doc/html/rfc5780> ([Wayback](https://web.archive.org/web/2026/https://datatracker.ietf.org/doc/html/rfc5780))
- RFC 5389, Session Traversal Utilities for NAT (STUN). <https://datatracker.ietf.org/doc/html/rfc5389> ([Wayback](https://web.archive.org/web/2026/https://datatracker.ietf.org/doc/html/rfc5389))
- RFC 8445, Interactive Connectivity Establishment (ICE). <https://datatracker.ietf.org/doc/html/rfc8445> ([Wayback](https://web.archive.org/web/2026/https://datatracker.ietf.org/doc/html/rfc8445))
- Tailscale, "How NAT traversal works". <https://tailscale.com/blog/how-nat-traversal-works> ([Wayback](https://web.archive.org/web/2026/https://tailscale.com/blog/how-nat-traversal-works))
