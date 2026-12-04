//! The `holdings` capability domain's frames: a node asks a peer how many
//! blocks of each named file it holds, and at which version, so a placement
//! pass can count the peer as a copy only once it has every block of the
//! current version.
//!
//! Both frames belong to [`CapabilityDomain::Holdings`]: a node sends a
//! `HoldingsRequest` only to a peer that advertised the domain, so a peer that
//! predates it never receives a frame type it cannot decode.

use anyhow::Result;

#[cfg(doc)]
use super::CapabilityDomain;
use super::xdr::{
    OPTION_NONE, OPTION_SOME, decode_opt_string, decode_string, decode_u32, decode_u64,
    encode_opt_string, encode_string, encode_u32, encode_u64,
};
use super::{BepMessage, Version, decode_version, encode_version};

/// The most paths one holdings frame carries.
///
/// Bounds the receiver's allocation for a [`BepMessage::HoldingsRequest`] or
/// [`BepMessage::HoldingsResponse`] against a malicious or buggy peer; a
/// requester with more paths sends several requests.
pub const MAX_HOLDINGS_PATHS: u32 = 1024;

/// One file as the answering peer holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldingReport {
    /// The folder-relative path, as asked.
    pub path: String,
    /// The version of the file the peer's index holds, or `None` when it has
    /// no live row for the path or may not tell this requester (the same
    /// answer either way, as a block request gets).
    pub version: Option<Version>,
    /// Blocks the file has at that version.
    pub total_blocks: u64,
    /// Blocks of that version in the peer's block store.
    pub held_blocks: u64,
    /// Why the peer's last fetch of the file's missing blocks failed (a full
    /// disk, no peer supplying a block), until a fetch succeeds.
    pub error: Option<String>,
}

fn path_count(len: usize) -> Result<u32> {
    let count = u32::try_from(len).map_err(|_| anyhow::anyhow!("too many holdings paths"))?;
    if count > MAX_HOLDINGS_PATHS {
        anyhow::bail!("holdings path count {count} exceeds maximum {MAX_HOLDINGS_PATHS}");
    }
    Ok(count)
}

/// Encode a `HoldingsRequest` body: `u64 request_id`, `string folder`,
/// `u32 count`, then `count` × `string path`.
pub(super) fn encode_request(
    body: &mut Vec<u8>,
    request_id: u64,
    folder: &str,
    paths: &[String],
) -> Result<()> {
    encode_u64(body, request_id);
    encode_string(body, folder)?;
    encode_u32(body, path_count(paths.len())?);
    for path in paths {
        encode_string(body, path)?;
    }
    Ok(())
}

/// Encode a `HoldingsResponse` body: `u64 request_id`, `u64 fetched_blocks`,
/// `u32 count`, then per report `string path`, an optional version vector
/// (`u32` sentinel, then the vector as in `FileInfo`), `u64 total_blocks`,
/// `u64 held_blocks` and an optional `string error`.
pub(super) fn encode_response(
    body: &mut Vec<u8>,
    request_id: u64,
    fetched_blocks: u64,
    reports: &[HoldingReport],
) -> Result<()> {
    encode_u64(body, request_id);
    encode_u64(body, fetched_blocks);
    encode_u32(body, path_count(reports.len())?);
    for report in reports {
        encode_string(body, &report.path)?;
        match &report.version {
            Some(version) => {
                encode_u32(body, OPTION_SOME);
                encode_version(body, version)?;
            }
            None => encode_u32(body, OPTION_NONE),
        }
        encode_u64(body, report.total_blocks);
        encode_u64(body, report.held_blocks);
        encode_opt_string(body, report.error.as_deref())?;
    }
    Ok(())
}

fn decode_count(data: &[u8]) -> Result<(u32, &[u8])> {
    let (count, rest) = decode_u32(data)?;
    if count > MAX_HOLDINGS_PATHS {
        anyhow::bail!("holdings path count {count} exceeds maximum {MAX_HOLDINGS_PATHS}");
    }
    Ok((count, rest))
}

pub(super) fn decode_request(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (folder, rest) = decode_string(rest)?;
    let (count, mut rest) = decode_count(rest)?;
    let mut paths = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (path, next) = decode_string(rest)?;
        paths.push(path);
        rest = next;
    }
    Ok(BepMessage::HoldingsRequest {
        request_id,
        folder,
        paths,
    })
}

pub(super) fn decode_response(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (fetched_blocks, rest) = decode_u64(rest)?;
    let (count, mut rest) = decode_count(rest)?;
    let mut reports = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (path, next) = decode_string(rest)?;
        let (sentinel, next) = decode_u32(next)?;
        let (version, next) = match sentinel {
            OPTION_NONE => (None, next),
            OPTION_SOME => {
                // A vector over the counter cap decodes as `None`: the peer's
                // version cannot be compared, so the copy is not counted.
                decode_version(next)?
            }
            other => anyhow::bail!("bad holdings version sentinel {other}"),
        };
        let (total_blocks, next) = decode_u64(next)?;
        let (held_blocks, next) = decode_u64(next)?;
        let (error, next) = decode_opt_string(next)?;
        reports.push(HoldingReport {
            path,
            version,
            total_blocks,
            held_blocks,
            error,
        });
        rest = next;
    }
    Ok(BepMessage::HoldingsResponse {
        request_id,
        fetched_blocks,
        reports,
    })
}
