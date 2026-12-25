//! The `capabilities` domain's frames: a client sends one Herald request, a
//! node answers with Herald frames, so a peer runs any capability the node
//! registers over the connection the TLS handshake already authenticated.
//!
//! Both frames belong to [`CapabilityDomain::Capabilities`]: a node sends a
//! `CapabilityRequest` only to a peer that advertised the domain, so a peer
//! that predates it never receives a frame type it cannot decode. The body of
//! each frame is the JSON of a Herald client or server frame, opaque to this
//! protocol: Herald names the request in each answer, so any number of requests
//! can be in flight on one connection.

use anyhow::Result;

use super::BepMessage;
#[cfg(doc)]
use super::CapabilityDomain;
use super::xdr::{decode_opaque, decode_opt_string, encode_opaque, encode_opt_string};

/// Encode a `CapabilityRequest` body: `optional string token`, `opaque payload`.
pub(super) fn encode_request(
    body: &mut Vec<u8>,
    token: Option<&str>,
    payload: &[u8],
) -> Result<()> {
    encode_opt_string(body, token)?;
    encode_opaque(body, payload)
}

/// Encode a `CapabilityResponse` body: `opaque payload`.
pub(super) fn encode_response(body: &mut Vec<u8>, payload: &[u8]) -> Result<()> {
    encode_opaque(body, payload)
}

pub(super) fn decode_request(data: &[u8]) -> Result<BepMessage> {
    let (token, rest) = decode_opt_string(data)?;
    let (payload, _) = decode_opaque(rest)?;
    Ok(BepMessage::CapabilityRequest {
        token,
        payload: payload.to_vec(),
    })
}

pub(super) fn decode_response(data: &[u8]) -> Result<BepMessage> {
    let (payload, _) = decode_opaque(data)?;
    Ok(BepMessage::CapabilityResponse {
        payload: payload.to_vec(),
    })
}
