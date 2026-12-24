//! Why something about a group or a link could not be done.

use thiserror::Error;

/// Why something about a group or a link could not be done.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MembershipError {
    /// The text is no group id.
    #[error("`{0}` is not a group id: 64 lowercase hexadecimal digits")]
    Group(String),
    /// The group's founding record is not held and was not handed over.
    #[error("the founding record of group {0} is neither held nor in the import")]
    Unfounded(String),
    /// The founding record is not one the group can start from.
    #[error("the founding record does not hold: {0}")]
    Founding(String),
    /// The peer's TLS certificate cannot be read.
    #[error("the peer's certificate cannot be used: {0}")]
    Certificate(String),
    /// The device certificate does not hold for the peer.
    #[error("the device certificate does not hold for this peer: {0}")]
    DeviceCertificate(String),
    /// The state database or the group store failed.
    #[error("the membership store failed: {0}")]
    Storage(String),
}
