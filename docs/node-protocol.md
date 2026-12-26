# Cascade node protocol

> Status: **protocol version 1, frozen**. This document specifies the wire
> contract by which nodes interoperate in a Cascade mesh, so that an independent
> implementation — in any language — can be a first-class peer, not a client of a
> Cascade binary. The protocol is the contract; no single codebase is. The
> capability-negotiation handshake, the exec control verbs and live stdio stream
> frames, and the oplog sync frames are all frozen at version 1: their byte
> layouts are fixed and exercised by the language-neutral conformance vectors in
> [`conformance/`](conformance/). The one part still in co-design is the *internal
> byte shape of an oplog entry* — its payload schema, signature, and the
> deterministic reduce/merge — which the oplog frames carry as opaque,
> length-prefixed bytes; the frame envelope around it is frozen.

## Why a specified protocol

Cascade's mesh is valuable beyond the Cascade binary: its device identity,
authenticated transport, capability-token authorisation, content exchange, and
exec and op-log frames are exactly what another tool would otherwise reimplement
to mesh with it. Rather than have such tools depend on the Cascade binary at
runtime, they should be able to implement this protocol and join as peers.

The hazard of two implementations is drift: an under-specified protocol degrades
"interoperable" to "interoperable in theory" the first time one side relies on
behaviour the other never promised. So three rules are load-bearing:

1. **The wire is specified here, not by reference to the Rust code.** Behaviour
   that matters for interop is written down; the implementation conforms to the
   document, not the reverse.
2. **Versioned, with a capability-negotiation handshake.** Nodes advertise a
   protocol version and the capability domains they support, and degrade
   gracefully — heterogeneous peers (one with capabilities the other lacks) are
   the normal case, not an error.
3. **Conformance vectors are the forcing function.** A shared, language-neutral
   set of test vectors — handshake transcripts, token-verification cases, frame
   encode/decode fixtures — is executed by every implementation's CI. Two
   implementations that both pass the vectors stay compatible; documentation
   alone does not guarantee that.

## Identity

A node's identity is its **device ID**: the base32 encoding of the SHA-256 of its
self-generated TLS certificate. All peer connections are TLS-encrypted and
authenticated by device ID — a peer is exactly the holder of the private key for
the certificate whose hash is its ID. This is the existing Cascade scheme; an
interoperating implementation adopts it verbatim so identities are mutually
verifiable.

## Transport and handshake

Peer connections are mutually authenticated before the first frame: TLS on a direct connection, and a wire-mesh secure channel through a relay, bound to the same certificates. Both are TLS 1.3 with X25519MLKEM768 as the only key exchange, which a peer has to offer. A relayed session may move to a UDP path punched between its two ends (`conformance/spec/secure-channel.md` in [wire-mesh](https://github.com/ExaDev/wire-mesh)). Reachability is governed by a
single `DiscoveryReach` posture (`lan-only` / `private` / `public`); WAN peers
traverse NAT via a volunteering peer or the opaque byte-pipe relay
(HMAC-gated, payload-blind). On connect, immediately
after TLS verification and *before* any other post-TLS frame, each peer sends a
single **Handshake** frame (message type 17) carrying:

- the protocol **version** (a `u32`; version 1 is the first negotiated version),
- the set of **capability domains** the node implements (see below), each a
  frozen `u32` discriminant,
- identity proof (implicit in the TLS layer).

The usable capability set for the connection is the **intersection** of what the
local node advertises and what the peer advertised, taken in the frozen domain
discriminant order `content < management < exec < oplog < holdings < fences < budget < capabilities < sites < block_maps`, so the negotiated set
is independent of the order either side listed its domains. A peer must not send
frames for a capability domain that is not in the negotiated set (one the other
did not advertise), and must reject (or quarantine) frames it does not understand
rather than guess. A node advertises `exec` only when it has an exec provider
wired in, and `oplog` only when the oplog subsystem is built; the present
implementation advertises `content`, `management`, `holdings`, `block_maps`, and `exec` when an
exec provider is wired in, and `capabilities` when the node serves a capability registry.

A peer that sends `ClusterConfig` (the content domain's opening frame) without a
preceding Handshake is treated as a **pre-version peer** advertising only
`content` and `management` — the documented baseline before versioned
negotiation. This keeps a node that predates the handshake interoperable as a
plain file-plus-management peer; in a greenfield mesh the Handshake is strictly
required and the absence of one is a protocol error.

## Capability domains

A node advertises which of these it implements; the mesh is heterogeneous by
design.

| Domain          | Frames                                                          | Wire tag | Status                       |
| --------------- | --------------------------------------------------------------- | -------- | ---------------------------- |
| `content`       | block exchange (BEP-derived)                                    | 0        | implemented                  |
| `management`    | `ManageRequest` / `ManageResponse`                              | 1        | implemented                  |
| `exec`          | PTY/process control (as `management`) + `ExecStream` stdio      | 2        | frozen (v1)                  |
| `oplog`         | `OplogHave` / `OplogRequest` / `OplogData` per-peer log sync    | 3        | envelope frozen (v1)         |
| `holdings`      | `HoldingsRequest` / `HoldingsResponse` block holdings exchange  | 4        | frozen (v1)                  |
| `fences`        | `FenceAdvance` / `FenceAck` fence high-water marks              | 5        | frozen (v1)                  |
| `budget`        | `BudgetRequest` / `BudgetResponse` stored and free bytes        | 6        | frozen (v1)                  |
| `capabilities`  | `CapabilityRequest` / `CapabilityResponse` Herald frames        | 7        | frozen (v1)                  |
| `sites`         | `SitesRequest` / `SitesResponse` devices heard on the local link | 8        | frozen (v1)                                              |
| `block_maps`    | `BlockMapRequest` / `BlockMapResponse` which blocks a node has  | 9        | frozen (v1)                  |

The `oplog` envelope is frozen; the *entry payload* it carries is opaque, so a
node may advertise `oplog` only once it has agreed the entry schema with its
peers.

A node that implements only `content` + `management` is a normal Cascade file
node; one that adds `exec` can broker terminals and processes; one that adds
`oplog` participates in a replicated operation log. None is required of all
peers.

## Authorisation

Authority is a **capability grant** — a verb over a scope — held on a node and
carried, between nodes, as a **signed capability token**. Tokens are signed by
the issuing node's device key; a bearer presents one and the verifier checks
signature, expiry, and revocation before authorising the carried grant through
the same path an on-node grant takes. Delegation forms **bounded chains**: each
hop can only narrow authority, never widen it, and a token's expiry is clamped to
its parent's. Every authorised command is written to an append-only audit log.

The dangerous verb classes — backend administration, node lifecycle, grant
administration, and **exec** (both `exec:pty` and `exec:proc`) — are never
satisfied by a node-wide grant; they require an explicit folder scope and a
deliberate grant. The verifier enforces this with a single rule: a dangerous
capability whose grant scope is node-wide (root or empty folder — `/`, ``, `//`,
`/.`) never authorises. An exec token narrows and expiry-clamps through the same
capability-agnostic delegation path as every other token. See
[`exec-capability.md`](exec-capability.md) for why exec sits in this tier.

## Frame categories

- **`content` — block exchange.** Content-addressed, immutable blocks. The
  substrate for file bytes; adaptive block sizes; index rows exchanged as a
  delta against what each peer already holds (see `ClusterConfig` below), and
  passed on to a node's other peers as they are written; per-file version
  vectors, with concurrent versions resolved to the same winner on every node
  and the loser kept as a conflict copy that syncs like any other file.
  (Implemented.)
- **`management` — control.** `ManageRequest` / `ManageResponse`: a verb command
  set (status, pin, cache, config, policy, backend, lifecycle, grant
  administration) dispatched into the same handlers the local CLI drives, gated
  by per-command authorisation and audited. (Implemented.)
- **`oplog` — per-peer log sync.** An operation log replicated as content: each
  peer's log is a **single-writer, append-only file**, so two peers' logs can
  never block-conflict, and distributing them is replication — consumers merge all
  peers' logs by a deterministic reduce. The unit is a per-peer log file, never one
  shared log file (whose per-block LWW would corrupt concurrent appends). The sync
  is three frames — `OplogHave` (advertise the head sequence of a named peer's
  log), `OplogRequest` (ask for entries after a sequence), `OplogData` (carry a
  contiguous range of opaque, signed entries). The frame envelope (owning peer id,
  contiguous sequence range, length-prefixed opaque entries) is frozen at version
  1. The **internal byte shape of an entry, its signature, and the deterministic
  reduce/merge** are the remaining co-design items — the protocol crate treats each
  entry as opaque bytes and never interprets them.
- **`holdings` — block holdings exchange.** `HoldingsRequest` asks a peer how
  many blocks of each named file it holds and at which version;
  `HoldingsResponse` answers per path, with the peer's count of blocks fetched
  since it started (a progress counter) and the error that stopped its last
  fetch of the file, if any. A replication policy counts a peer as a copy of a
  file only once it has answered with every block of the version the asking
  node holds, and passes over a peer whose counter stops moving. Answers are
  read-gated like block requests: a peer that may not read the folder gets the
  same answer as for a path with no live row. (Implemented.)
- **`block_maps`: block map exchange.** `BlockMapRequest` asks a peer which blocks it has of each named file version, a version being named by the SHA-256 of its block hashes; `BlockMapResponse` answers with a bit per block. A file larger than its holders is spread over them by block range, and a replication policy counts a holder for the blocks it says it has. Answers are read-gated as `holdings` answers are. (Implemented.)
- **`fences` — fence high-water marks.** `FenceAdvance` tells a peer the
  highest fencing token the sender has recorded for each named fence scope;
  the peer raises its own marks to match (a mark only rises) and answers with
  `FenceAck`, the token it then holds per scope. A node sends one when a new
  lease holder raises a fence, and waits for every connected peer's answer
  before the raise returns, so no connected peer accepts the old holder's
  token afterwards; it sends all its marks when a session opens, before its
  index, so once a peer that was away holds the sender's rows it holds its
  marks too and checks its next local commit against them (a write it
  accepted while away is an ordinary row and syncs like any other); and it
  sends the mark a fenced commit raised. A node also raises
  its marks to any higher token a `FenceAck` reports. Marks are write-gated: a
  node raises its marks only from a peer that may write to the folder, and
  answers any other peer with no token for each scope, which the sender takes
  as "not a target of this scope". (Implemented.)
- **`exec` — process/PTY control and streams.** Control verbs travel as
  `management` frames: the seven verbs `pty.spawn`, `pty.write`, `pty.resize`,
  `pty.kill`, `proc.spawn`, `proc.signal`, `proc.kill` are `ManageCommand`
  variants (wire discriminants 13..=19), and a `*.spawn` reply carries the new
  session id in a `ManageResult::ExecSpawned { session }` (result discriminant 2).
  Live `stdin`/`stdout`/`stderr` travel as **`ExecStream` frames multiplexed over
  the single peer connection** (message type 18), never through the
  content-addressed block store (a live stream is not immutable content).
  Backpressure is explicit: a consumer advertises a credit window with
  `ExecStreamAck` (message type 19) and the producer must not send past it, so a
  slow consumer throttles the producer rather than the node buffering unboundedly.
  Process exit is reported through the control plane, never as a stream frame.
  Exec stream frames are governed per-frame by the session's owner, so a revoked
  grant cuts the stream at the next frame. See
  [`exec-capability.md`](exec-capability.md).

## Frame envelope and message types

Every frame is `[4-byte big-endian body length][4-byte big-endian message type][XDR body]`.
Message-type allocations are append-only and never renumbered. Variable-width
fields are length-prefixed XDR opaque/string (4-byte length, then the bytes,
then zero-padding to a 4-byte boundary); fixed fields are big-endian `u32`,
`u64`, `i32`, `i64`. Optional fields are a one-word sentinel (`0` = none, `1` =
some) followed, when present, by the value.

| Type | Frame              | Domain        | Frozen |
| ---- | ------------------ | ------------- | ------ |
| 0    | `ClusterConfig`    | content       | yes    |
| 1    | `Index`            | content       | yes    |
| 2    | `IndexUpdate`      | content       | yes    |
| 3    | `Request`          | content       | yes    |
| 4    | `Response`         | content       | yes    |
| 5    | `Ping`             | transport     | yes    |
| 6    | `Close`            | transport     | yes    |
| 7    | `Gossip`           | transport     | yes    |
| 8    | `Candidates`       | transport     | yes    |
| 9    | `SyncPunch`        | transport     | yes    |
| 10   | `ObservedAddress`  | transport     | yes    |
| 11   | `RelayOffer`       | transport     | yes    |
| 12   | `RelayConnect`     | transport     | yes    |
| 13   | `RelayData`        | transport     | yes    |
| 14   | `RelayInbound`     | transport     | yes    |
| 15   | `ManageRequest`    | management    | yes    |
| 16   | `ManageResponse`   | management    | yes    |
| 17   | `Handshake`        | transport     | yes    |
| 18   | `ExecStream`       | exec          | yes    |
| 19   | `ExecStreamAck`    | exec          | yes    |
| 20   | `OplogHave`        | oplog         | yes    |
| 21   | `OplogRequest`     | oplog         | yes    |
| 22   | `OplogData`        | oplog (envelope) |  yes |
| 23   | `ExecExit`         | exec          | yes    |
| 24   | `HoldingsRequest`  | holdings      | yes    |
| 25   | `HoldingsResponse` | holdings      | yes    |
| 26   | `FenceAdvance`     | fences        | yes    |
| 27   | `FenceAck`         | fences        | yes    |
| 28   | `BudgetRequest`    | budget        | yes    |
| 29   | `BudgetResponse`   | budget        | yes    |
| 30   | `CapabilityRequest`  | capabilities | yes   |
| 31   | `CapabilityResponse` | capabilities | yes   |
| 32   | `SitesRequest`     | sites         | yes    |
| 33   | `SitesResponse`    | sites         | yes    |
| 34   | `BlockMapRequest`  | block_maps    | yes    |
| 35   | `BlockMapResponse` | block_maps    | yes    |

`SyncPunch` is accepted and has no effect. A node that sends `RelayOffer` answers STUN binding requests (RFC 5389) on UDP at the port of each address it offers, unless its posture is `lan-only`.

Transport frames (the handshake itself, keepalive, NAT-traversal, and relay
frames) are domain-independent: every peer speaks them regardless of the
negotiated capability set. The remaining frames are governed by the domain in the
table; the receiver refuses an inbound frame whose domain is not in the
negotiated set. (Exec *control* travels as `management` frames and is governed by
the management domain plus the exec capability grant, not by the exec domain
mapping; the exec domain governs only the `ExecStream`/`ExecStreamAck`/
`ExecExit` stdio frames.)

### Capability frames (types 30 and 31)

The `capabilities` domain runs any capability the node registers, over a connection that already proved its peer. A `CapabilityRequest` body is an optional string (the signed capability token the caller presents for this request, as the JSON the management plane takes) and an opaque payload; a `CapabilityResponse` body is an opaque payload. Each payload is the JSON of one Herald frame (`docs/capability-reference.md` lists the capabilities): the client sends a list, call, start, subscribe, unsubscribe, operation, events or cancel frame, each carrying a request id the client chooses, and the node answers with frames that carry the same id. Any number of requests can be in flight on one connection, and a subscription answers with one frame per event and then an end frame.

The caller is the peer that the session's handshake proved, fixed for the connection and never taken from a frame. A token is verified for the peer that presents it (issuer, expiry, revocation, bearer) and confers authority beside the peer's on-node grants, exactly as it does for a management request. A node that does not serve a registry does not advertise the domain, so a peer never sends it a frame; a node that only calls a peer's capabilities advertises nothing for it.

### ClusterConfig (type 0) and the delta index exchange

Body: `u32 folder_count`, then `folder_count` x (string `id`, string `label`),
then an optional string `data_token` (a signed capability token in its JSON
form), then `u32 index_state_count` and `index_state_count` x (string `folder`,
string `device_id`, `u64 index_id`, `u64 max_sequence`). `index_state_count` is
bounded.

The index-state section follows BEP v1's delta index exchange. Every index has
an `index_id`: a random non-zero `u64` drawn when the index is created and
redrawn if it is ever reset, so `(index_id, max_sequence)` names one point in
that index's history. Each node numbers its own index rows with a per-index
sequence that only increases, carried as `FileInfo.sequence`, and records for
each peer the id of that peer's index and the highest sequence of it held
locally. In its `ClusterConfig` a node lists, per folder, one entry for its own
index (its id and highest sequence) and one for the recipient's index (the id
and highest sequence it holds of it; zero for both when it holds nothing).

A node sends its opening `Index` only after reading the peer's first
`ClusterConfig` on a session; a later one on the same session sends nothing
again. If the peer's entry for this node's index carries this index's current
`index_id` and a `max_sequence` this index has reached, the node sends the rows
with a sequence above it; otherwise (this index was reset, or restored from a
backup older than what the peer holds), or when the peer listed no such entry,
it sends the whole index. A restored index written past the peer's
`max_sequence` again before they reconnect is not detected: it keeps its
`index_id`, so the rows written between the backup and that sequence are not
sent. A peer whose entry for its own index carries an
`index_id` other than the one recorded for it has been reset, and the recorded
sequence for it restarts at zero.

One sender per session reads the rows from the index in increasing sequence
order and sends them in that order, the first frame an `Index` and the rest
`IndexUpdate`s, each body within the frame size limit, so a large index spans
several frames. It then sends each row as it is written, whichever local edit
or peer wrote it, except a row the recipient itself sent that was stored
unchanged. Read access is checked before every frame: a peer that may not
read the folder is sent an empty `Index` and nothing more while that lasts;
the rows written meanwhile follow, in order, once it may. A row too large for
any frame stops sending to that peer rather than be passed over, and a local
write that would produce one is refused.

Rows a node sets aside because their sender may not write the folder keep the
`max_sequence` it reports for that sender's index below the lowest of them,
so the sender sends them again on a later session, once it may write.

The section was appended after the frame was first frozen. A decoder that
predates it reads the folders and the data token and ignores the rest; a frame
that ends after the data token decodes with no index states, and its sender is
sent the whole index.

### Handshake (type 17)

Body: `u32 protocol_version`, `u32 domain_count`, then `domain_count` × `u32`
domain discriminant (`0` content, `1` management, `2` exec, `3` oplog, `4`
holdings, `5` fences, `6` budget, `7` capabilities, `8` sites, `9` block_maps). An
unknown discriminant is dropped, never assumed. `domain_count` is bounded.

### Exec control verbs (within `ManageRequest`, type 15)

The `ManageRequest` body is `u64 request_id`, the command, the target
`ManageScope`, then an optional token (JSON string). The command is a `u32`
discriminant followed by its fields:

- `pty.spawn` (13): opt-string `shell`, string-list `argv`, opt-string `cwd`,
  env (count then `(name, value)` string pairs), `u32` `cols`, `u32` `rows`.
- `pty.write` (14): `u64 session`, opaque `bytes`.
- `pty.resize` (15): `u64 session`, `u32 cols`, `u32 rows`.
- `pty.kill` (16): `u64 session`, `i32 signal`.
- `proc.spawn` (17): string-list `argv`, opt-string `cwd`, env.
- `proc.signal` (18): `u64 session`, `i32 signal`.
- `proc.kill` (19): `u64 session`.

`cols`/`rows` are carried as `u32` words on the wire and range-checked to `u16`
on decode. A `*.spawn` reply is a `ManageResponse` (type 16) whose
`ManageResult` is `ExecSpawned` (discriminant 2): `u64 session`. The signal is a
signed `i32`; POSIX signal numbers apply on Unix, and a Windows node supports
only terminate/kill — the signal-to-action mapping beyond TERM/KILL is
platform-specific and not part of the frozen wire contract.

The scope a `write`/`resize`/`kill`/`signal` is authorised over is **the scope
its session was spawned under**, resolved from node state, not the scope on the
wire — a caller holding `exec:pty` over `/work` cannot drive a session spawned
under `/personal` by lying in the wire scope.

### Exec stdio (`ExecStream`, type 18)

Body: `u64 session`, `u64 seq` (per-session monotonic, for ordering and ack),
`u32 stream` (`0` stdin, `1` stdout, `2` stderr — frozen; an unknown value
fails to decode), opaque `bytes`. Stdin travels manager → node (only `stream ==
0`); stdout/stderr travel node → manager. The bytes never enter the
content-addressed block store.

### Exec backpressure (`ExecStreamAck`, type 19)

Body: `u64 session`, `u64 ack_seq` (highest contiguous sequence accepted), `u32
window` (credit, in bytes, the consumer will accept past `ack_seq`). The producer
must not send beyond the window.

### Exec exit (`ExecExit`, type 23)

Body: `u64 session`, `Option<i32> code` (presence sentinel `0`=absent / `1`=present
then `i32`), `Option<i32> signal` (same encoding). Sent exactly once by the node's
exec output pump after the last `ExecStream` output frame, on the session's
terminal exit. It is a single control frame, not credit-gated: it carries no
sequence number and the manager routes it to the exec-stream consumer registered
for `(device_id, session)` without acking. Exactly one of `code`/`signal` is
present for a normal Unix exit; both absent means the exit status was
indeterminate (the CLI maps that to exit code `1`). A signal-killed process
carries `signal`; the CLI maps it to `128 + signal` per the shell convention.

### Oplog sync (types 20–22)

- `OplogHave` (20): string `peer`, `u64 head_seq`.
- `OplogRequest` (21): string `peer`, `u64 from_seq` (exclusive lower bound).
- `OplogData` (22): string `peer`, `u64 from_seq`, `u32 op_count`, then
  `op_count` × opaque entry. The i-th entry (zero-based) carries sequence
  `from_seq + 1 + i`; a receiver rejects a frame whose `from_seq` would leave a
  gap. Each entry is opaque to the protocol crate — its schema, signature, and the
  reduce/merge consumers apply are the co-design items, not part of the frozen
  envelope.

### Budget exchange (types 28–29)

- `BudgetRequest` (28): `u64 request_id`, string `folder`.
- `BudgetResponse` (29): `u64 request_id` (echoing the request's), `u64 stored_bytes` (what the answering node's block store holds), `u64 free_bytes` (free on the disk that block store is on). A node answers only a peer that may read the folder, and a request for another folder gets no answer.
- `SitesRequest` (32): `u64 request_id`, `string folder`. Answered only for a peer that may read the folder.
- `SitesResponse` (33): `u64 request_id` (echoing the request's), `u32 listening` (0 when the node listens for no LAN announcements and so cannot say), `u32 count` (at most 1024), then `count` strings, each the id of a device heard on the local link lately that may also read the folder.

A node sends these frames only to a peer that advertised `budget`. A placement pass weighs each store target by `stored_bytes + free_bytes`.

### Holdings exchange (types 24–25)

- `HoldingsRequest` (24): `u64 request_id`, string `folder`, `u32 path_count`,
  then `path_count` × string path. `path_count` is at most 1024; a requester
  with more paths sends several requests.
- `HoldingsResponse` (25): `u64 request_id` (echoing the request's),
  `u64 fetched_blocks`, `u32 report_count`, then per report: string `path`, an
  optional version vector (the `FileInfo` encoding: `u32 count`, then `count` ×
  (`u64 device_short_id`, `u64 counter`)), `u64 total_blocks`,
  `u64 held_blocks`, and an optional string `error`. A path with no live row, or
  any path asked by a peer that may not read the folder, is reported with no
  version and zero blocks. `report_count` is at most 1024.

A node sends these frames only to a peer that advertised `holdings`, so a peer
that predates the domain never receives them; such a peer still exchanges
content, but its copies cannot be verified and a replication policy does not
count them.

### Block map exchange (types 34–35)

- `BlockMapRequest` (34): `u64 request_id`, string `folder`, `u32 file_count`, then per file: string `path` and an opaque `content_id` of 32 bytes, the SHA-256 of the version's block hashes one after another. `file_count` is at most 128; a requester with more files sends several requests.
- `BlockMapResponse` (35): `u64 request_id` (echoing the request's), `u32 file_count`, then per file asked, in the order asked, a `u32` sentinel (`0` absent, `1` present) followed when present by `u64 total_blocks` and the map as opaque bytes: block `i` is held when bit `i mod 8`, least significant first, of byte `i / 8` is set. The map is exactly `total_blocks` bits rounded up to a byte with the spare bits zero, and `total_blocks` is at most 524,288, the most a row that fits one frame can carry. It is absent for a version the answering node does not know, for another folder, and for a peer that may not read the folder.

A node advertises this domain together with `holdings`, and sends these frames only to a peer that advertised it. A peer that predates the domain is given whole files only.

### Fence marks (types 26–27)

- `FenceAdvance` (26): `u64 request_id`, string `folder`, `u32 mark_count`,
  then per mark: string `scope` and an optional `u64 token` (sentinel, then the
  token). `mark_count` is at most 1024; a sender with more scopes sends several
  frames. A sender always sets the token.
- `FenceAck` (27): `u64 request_id` (echoing the advance's), `u32 mark_count`,
  then per scope advanced, in the order sent: string `scope` and an optional
  `u64 token`, the highest token the answering node holds for the scope once
  it has handled the advance. No token means the answering node recorded none:
  the sender may not write to the folder, or named another folder.
  `mark_count` is at most 1024.

A node sends these frames only to a peer that advertised `fences`, so a peer
that predates the domain never receives them; such a peer keeps its own marks
only, and a stale writer can still commit through it.

## Versioning and compatibility

Every connection negotiates a protocol version and capability set at handshake.
The current version is **1**. A version bump that changes a frame's meaning is
gated by the conformance vectors: an implementation claiming a version must pass
that version's vectors. Unknown capabilities and unknown frame types are ignored
or quarantined per posture, never assumed. A new capability domain with its
own new frame types (as `holdings` and `fences` were added) changes no
existing frame's meaning, so it does not bump the version: a peer that predates
it drops the unknown domain discriminant and never receives its frames.

## Conformance vectors

The forcing function against drift is a set of language-neutral, byte-exact test
vectors in [`conformance/`](conformance/), versioned by protocol version and
consumed by every implementation's CI:

- `frames.v1.json` — for each frozen frame, the canonical message described for a
  human and the lowercase hex of its full `[len][type][body]` frame. A conformant
  codec must decode the hex to the message and re-encode the message to exactly
  the same hex. Covers the handshake, the holdings, fences, budget, sites and block map exchanges, the exec `ManageCommand` verbs, the
  `ExecStream`/`ExecStreamAck`/`ExecExit` stdio frames, and the oplog frames
  (with arbitrary opaque entry bytes, since the entry payload is not frozen).
- `handshake.v1.json` — for each `(local domains, peer domains)` pair, the
  expected negotiated set and the domains whose frames the local node must refuse
  from that peer. Drives the heterogeneous-peer and graceful-degradation rules,
  including the pre-version-peer baseline.
- `tokens.v1.json` — fully materialised capability tokens (issuer certificate and
  signature inline, so verification needs no shared private key), each with the
  verifying node, the connected device, the wall clock, and the revocation set,
  plus the verdict the verifier must reach (`ok`, or a named hard rejection).
  Covers the success path, delegation chains, scope containment, expiry,
  revocation, bearer binding, and an `exec:pty` token. The signing bytes are the
  serialiser-independent canonical encoding, so the verdicts reproduce across
  languages.

Cascade runs these same JSON files in its own CI (`conformance_frames`,
`conformance_handshake`, `conformance_tokens`), so a drift in either Cascade's
codec/verifier or an external peer's is caught by the shared vectors rather than
discovered in production.

## Status

Implemented today: identity, TLS transport, discovery/relay, capability tokens
and delegation, `content`, `management`, the version/capability handshake, the
`holdings` and `fences` exchanges, and the `exec` control verbs and stdio stream
frames, all frozen at version 1 and
pinned by the conformance vectors. The `oplog` frame envelope is frozen; its
entry payload, signature, and deterministic reduce/merge remain co-designed with
the first external peer implementation, and the frames carry the entry as opaque
bytes until that co-design lands.
