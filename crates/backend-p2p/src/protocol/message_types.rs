//! The frozen message type discriminants of the BEP frame family. Each value
//! is the first `u32` of a frame body and never changes once released.

#[cfg(doc)]
use super::BepMessage;

pub(super) const MSG_CLUSTER_CONFIG: u32 = 0;
pub(super) const MSG_INDEX: u32 = 1;
pub(super) const MSG_INDEX_UPDATE: u32 = 2;
pub(super) const MSG_REQUEST: u32 = 3;
pub(super) const MSG_RESPONSE: u32 = 4;
pub(super) const MSG_PING: u32 = 5;
pub(super) const MSG_CLOSE: u32 = 6;
pub(super) const MSG_GOSSIP: u32 = 7;
pub(super) const MSG_CANDIDATES: u32 = 8;
pub(super) const MSG_SYNC_PUNCH: u32 = 9;
pub(super) const MSG_OBSERVED_ADDRESS: u32 = 10;
pub(super) const MSG_RELAY_OFFER: u32 = 11;
pub(super) const MSG_RELAY_CONNECT: u32 = 12;
pub(super) const MSG_RELAY_DATA: u32 = 13;
pub(super) const MSG_RELAY_INBOUND: u32 = 14;
pub(super) const MSG_MANAGE_REQUEST: u32 = 15;
pub(super) const MSG_MANAGE_RESPONSE: u32 = 16;
/// Capability-negotiation / version handshake, exchanged on connect before any
/// other post-TLS frame. FROZEN at 17.
pub(super) const MSG_HANDSHAKE: u32 = 17;
/// Live exec stdio multiplexed over the single peer stream. FROZEN at 18.
pub(super) const MSG_EXEC_STREAM: u32 = 18;
/// Backpressure credit for [`MSG_EXEC_STREAM`]. FROZEN at 19.
pub(super) const MSG_EXEC_STREAM_ACK: u32 = 19;
/// Advertise the head sequence of a named peer's append-only oplog. FROZEN at
/// 20.
pub(super) const MSG_OPLOG_HAVE: u32 = 20;
/// Request the oplog entries of a named peer after a given sequence. FROZEN at
/// 21.
pub(super) const MSG_OPLOG_REQUEST: u32 = 21;
/// Carry a contiguous range of opaque, signed oplog entries. FROZEN at 22.
pub(super) const MSG_OPLOG_DATA: u32 = 22;
/// Carry the exit status of a finished exec session. FROZEN at 23.
///
/// Sent once by the node's exec output pump after the last
/// [`BepMessage::ExecStream`] output frame, on the session's terminal
/// [`cascade_exec::ExecEvent::Exited`]. It is a single control frame, not
/// credit-gated: the manager routes it to the exec-stream consumer registered
/// for `(device_id, session)` so a one-shot `exec` can exit with the remote
/// process's code (a signal-killed process carries `signal`, which the CLI maps
/// to `128 + signal` per shell convention).
pub(super) const MSG_EXEC_EXIT: u32 = 23;
/// Ask a peer which blocks of named files it holds. FROZEN at 24.
pub(super) const MSG_HOLDINGS_REQUEST: u32 = 24;
/// Answer a [`MSG_HOLDINGS_REQUEST`]. FROZEN at 25.
pub(super) const MSG_HOLDINGS_RESPONSE: u32 = 25;
/// Raise a peer's fence high-water marks. FROZEN at 26.
pub(super) const MSG_FENCE_ADVANCE: u32 = 26;
/// Answer a [`MSG_FENCE_ADVANCE`]. FROZEN at 27.
pub(super) const MSG_FENCE_ACK: u32 = 27;
/// Ask a peer for its storage budget. FROZEN at 28.
pub(super) const MSG_BUDGET_REQUEST: u32 = 28;
/// Answer a [`MSG_BUDGET_REQUEST`]. FROZEN at 29.
pub(super) const MSG_BUDGET_RESPONSE: u32 = 29;
/// A capability frame from a client: one Herald request, as JSON, with the
/// capability token its caller presents, if any. FROZEN at 30.
pub(super) const MSG_CAPABILITY_REQUEST: u32 = 30;
/// A capability frame from a node: one Herald answer, as JSON. FROZEN at 31.
pub(super) const MSG_CAPABILITY_RESPONSE: u32 = 31;
/// Sites domain: ask a peer which devices it hears on its local link.
pub(super) const MSG_SITES_REQUEST: u32 = 32;
/// Sites domain: the answer to a sites request.
pub(super) const MSG_SITES_RESPONSE: u32 = 33;
/// Block maps domain: ask a peer which blocks of named files it has. FROZEN at
/// 34.
pub(super) const MSG_BLOCK_MAP_REQUEST: u32 = 34;
/// Answer a [`MSG_BLOCK_MAP_REQUEST`]. FROZEN at 35.
pub(super) const MSG_BLOCK_MAP_RESPONSE: u32 = 35;
