//! Cross-resource schema pieces: the error envelope.

use serde::{Deserialize, Serialize};

/// The error envelope, as the PWA (and the contract test) parse it. The server
/// builds this shape in the request-id middleware; this type exists so the wire
/// shape is named and testable.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ErrorBody {
    /// The single error object.
    pub error: ErrorDetail,
}

/// The body of an [`ErrorBody`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ErrorDetail {
    /// The stable machine-readable code.
    pub code: String,
    /// A human-readable message, not part of the contract.
    pub message: String,
    /// The per-request id.
    pub request_id: String,
    /// Structured per-code context; absent when empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}
