//! The `budget` capability domain's frames: a node asks a peer how many bytes
//! it stores for a folder and how many its disk has free, so placement can
//! weigh each target by what it can hold.
//!
//! Both frames belong to [`CapabilityDomain::Budget`]: a node sends a
//! `BudgetRequest` only to a peer that advertised the domain, so a peer that
//! predates it never receives a frame type it cannot decode.

use anyhow::Result;

use super::BepMessage;
#[cfg(doc)]
use super::CapabilityDomain;
use super::xdr::{decode_string, decode_u64, encode_string, encode_u64};

/// Encode a `BudgetRequest` body: `u64 request_id`, `string folder`.
pub(super) fn encode_request(body: &mut Vec<u8>, request_id: u64, folder: &str) -> Result<()> {
    encode_u64(body, request_id);
    encode_string(body, folder)
}

/// Encode a `BudgetResponse` body: `u64 request_id`, `u64 stored_bytes`,
/// `u64 free_bytes`.
pub(super) fn encode_response(
    body: &mut Vec<u8>,
    request_id: u64,
    stored_bytes: u64,
    free_bytes: u64,
) {
    encode_u64(body, request_id);
    encode_u64(body, stored_bytes);
    encode_u64(body, free_bytes);
}

pub(super) fn decode_request(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (folder, _) = decode_string(rest)?;
    Ok(BepMessage::BudgetRequest { request_id, folder })
}

pub(super) fn decode_response(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (stored_bytes, rest) = decode_u64(rest)?;
    let (free_bytes, _) = decode_u64(rest)?;
    Ok(BepMessage::BudgetResponse {
        request_id,
        stored_bytes,
        free_bytes,
    })
}
