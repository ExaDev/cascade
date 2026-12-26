//! Capability domains a node advertises in its [`BepMessage::Handshake`], and
//! the negotiation of the usable set for a connection.

#[cfg(doc)]
use super::BepMessage;

/// A capability domain a node advertises in its [`BepMessage::Handshake`].
///
/// The mesh is heterogeneous by design: a node advertises only the domains it
/// implements, and a peer must not send frames for a domain the other did not
/// advertise (see `docs/node-protocol.md`). Kept wire-typed so the protocol
/// crate stays free of the engine's notion of which subsystems are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CapabilityDomain {
    /// Content-addressed block exchange (BEP-derived).
    Content,
    /// `ManageRequest` / `ManageResponse` control plane.
    Management,
    /// Process / PTY control plus live stdio streams.
    Exec,
    /// Per-peer append-only operation-log sync.
    Oplog,
    /// Block holdings exchange: `HoldingsRequest` / `HoldingsResponse`, which
    /// tell a peer how many blocks of each named file this node holds and at
    /// which version, so placement can count a verified copy.
    Holdings,
    /// Fence high-water marks: `FenceAdvance` / `FenceAck`, which carry the
    /// highest fencing token recorded per fence scope between peers, so a
    /// stale lease holder is refused by every peer.
    Fences,
    /// Storage budget exchange: `BudgetRequest` / `BudgetResponse`, which
    /// tell a peer how many bytes this node stores and how many its disk has
    /// free, so placement can weigh targets by what they can hold.
    Budget,
    /// Capabilities over the peer connection: `CapabilityRequest` /
    /// `CapabilityResponse` carry a node's declared capabilities, each call
    /// with the schemas its contract states, so a peer runs any capability the
    /// node registers, as the peer the TLS handshake named.
    Capabilities,
    /// Site exchange: `SitesRequest` / `SitesResponse`, which tell a peer the
    /// devices this node hears on its local link, so placement can tell
    /// machines on one link from machines apart.
    Sites,
    /// Block map exchange: `BlockMapRequest` / `BlockMapResponse`, which tell
    /// a peer which blocks of a file this node has, so a file spread over
    /// several holders by block range can be verified and read.
    BlockMaps,
}

/// Wire discriminant for [`CapabilityDomain::Content`]. FROZEN.
const CAP_DOMAIN_CONTENT: u32 = 0;
/// Wire discriminant for [`CapabilityDomain::Management`]. FROZEN.
const CAP_DOMAIN_MANAGEMENT: u32 = 1;
/// Wire discriminant for [`CapabilityDomain::Exec`]. FROZEN.
pub(super) const CAP_DOMAIN_EXEC: u32 = 2;
/// Wire discriminant for [`CapabilityDomain::Oplog`]. FROZEN.
const CAP_DOMAIN_OPLOG: u32 = 3;
/// Wire discriminant for [`CapabilityDomain::Holdings`]. FROZEN.
const CAP_DOMAIN_HOLDINGS: u32 = 4;
/// Wire discriminant for [`CapabilityDomain::Fences`]. FROZEN.
const CAP_DOMAIN_FENCES: u32 = 5;
/// Wire discriminant for [`CapabilityDomain::Budget`]. FROZEN.
const CAP_DOMAIN_BUDGET: u32 = 6;
/// Wire discriminant for [`CapabilityDomain::Capabilities`]. FROZEN.
const CAP_DOMAIN_CAPABILITIES: u32 = 7;
/// Wire discriminant for [`CapabilityDomain::Sites`]. FROZEN.
const CAP_DOMAIN_SITES: u32 = 8;
/// Wire discriminant for [`CapabilityDomain::BlockMaps`]. FROZEN.
const CAP_DOMAIN_BLOCK_MAPS: u32 = 9;

impl CapabilityDomain {
    /// The stable wire/storage identifier for this domain.
    #[must_use]
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::Content => "content",
            Self::Management => "management",
            Self::Exec => "exec",
            Self::Oplog => "oplog",
            Self::Holdings => "holdings",
            Self::Fences => "fences",
            Self::Budget => "budget",
            Self::Capabilities => "capabilities",
            Self::Sites => "sites",
            Self::BlockMaps => "block_maps",
        }
    }

    /// Parse a domain from its [wire form](Self::as_wire). Returns `None` for an
    /// unrecognised identifier so an unknown domain is dropped, never assumed.
    #[must_use]
    pub fn from_wire(s: &str) -> Option<Self> {
        match s {
            "content" => Some(Self::Content),
            "management" => Some(Self::Management),
            "exec" => Some(Self::Exec),
            "oplog" => Some(Self::Oplog),
            "holdings" => Some(Self::Holdings),
            "fences" => Some(Self::Fences),
            "budget" => Some(Self::Budget),
            "capabilities" => Some(Self::Capabilities),
            "sites" => Some(Self::Sites),
            "block_maps" => Some(Self::BlockMaps),
            _ => None,
        }
    }

    /// The frozen u32 wire discriminant for this domain.
    #[must_use]
    pub(super) const fn wire_tag(self) -> u32 {
        match self {
            Self::Content => CAP_DOMAIN_CONTENT,
            Self::Management => CAP_DOMAIN_MANAGEMENT,
            Self::Exec => CAP_DOMAIN_EXEC,
            Self::Oplog => CAP_DOMAIN_OPLOG,
            Self::Holdings => CAP_DOMAIN_HOLDINGS,
            Self::Fences => CAP_DOMAIN_FENCES,
            Self::Budget => CAP_DOMAIN_BUDGET,
            Self::Capabilities => CAP_DOMAIN_CAPABILITIES,
            Self::Sites => CAP_DOMAIN_SITES,
            Self::BlockMaps => CAP_DOMAIN_BLOCK_MAPS,
        }
    }

    /// Parse a domain from its frozen u32 wire discriminant. Returns `None` for
    /// an unrecognised value so an unknown domain decode-fails rather than being
    /// assumed.
    #[must_use]
    pub(super) const fn from_wire_tag(tag: u32) -> Option<Self> {
        match tag {
            CAP_DOMAIN_CONTENT => Some(Self::Content),
            CAP_DOMAIN_MANAGEMENT => Some(Self::Management),
            CAP_DOMAIN_EXEC => Some(Self::Exec),
            CAP_DOMAIN_OPLOG => Some(Self::Oplog),
            CAP_DOMAIN_HOLDINGS => Some(Self::Holdings),
            CAP_DOMAIN_FENCES => Some(Self::Fences),
            CAP_DOMAIN_BUDGET => Some(Self::Budget),
            CAP_DOMAIN_CAPABILITIES => Some(Self::Capabilities),
            CAP_DOMAIN_SITES => Some(Self::Sites),
            CAP_DOMAIN_BLOCK_MAPS => Some(Self::BlockMaps),
            _ => None,
        }
    }

    /// Every domain this protocol version knows, in their frozen discriminant
    /// order. The canonical ordering for a negotiated set, so two implementations
    /// that intersect the same inputs produce the same ordered result.
    const ALL: [Self; 10] = [
        Self::Content,
        Self::Management,
        Self::Exec,
        Self::Oplog,
        Self::Holdings,
        Self::Fences,
        Self::Budget,
        Self::Capabilities,
        Self::Sites,
        Self::BlockMaps,
    ];
}

/// Negotiate the usable capability set for a connection: the intersection of
/// what the local node advertises and what the peer advertised, in canonical
/// discriminant order.
///
/// A domain is usable only when *both* ends advertise it — the mesh is
/// heterogeneous, and a frame for a domain only one side speaks must never be
/// sent or honoured. The result is deduplicated and ordered by frozen
/// discriminant so the outcome is independent of the order either side listed
/// its domains, which is what lets the conformance vectors pin a single expected
/// negotiated set.
#[must_use]
pub fn negotiate_domains(
    local: &[CapabilityDomain],
    peer: &[CapabilityDomain],
) -> Vec<CapabilityDomain> {
    CapabilityDomain::ALL
        .into_iter()
        .filter(|domain| local.contains(domain) && peer.contains(domain))
        .collect()
}
