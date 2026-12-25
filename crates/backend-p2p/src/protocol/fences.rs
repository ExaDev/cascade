//! The `fences` capability domain's frames: a node tells a peer the highest
//! fencing token it has recorded for each fence scope, and the peer raises its
//! own marks to match and answers with the marks it then holds, so a stale
//! writer is refused by every peer and not only by the one that saw the new
//! lease holder.
//!
//! Both frames belong to [`CapabilityDomain::Fences`]: a node sends a
//! `FenceAdvance` only to a peer that advertised the domain, so a peer that
//! predates it never receives a frame type it cannot decode.

use anyhow::Result;

use super::BepMessage;
#[cfg(doc)]
use super::CapabilityDomain;
use super::xdr::{
    OPTION_NONE, OPTION_SOME, decode_string, decode_u32, decode_u64, encode_string, encode_u32,
    encode_u64,
};

/// The most marks one fences frame carries.
///
/// Bounds the receiver's allocation for a [`BepMessage::FenceAdvance`] or
/// [`BepMessage::FenceAck`] against a malicious or buggy peer; a sender with
/// more scopes sends several frames.
pub const MAX_FENCE_MARKS: u32 = 1024;

/// The highest fencing token a node has recorded for one fence scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FenceMark {
    /// The fence scope, a folder-relative path prefix.
    pub scope: String,
    /// The highest token recorded for the scope, or `None` when the node has
    /// recorded none (only in a [`BepMessage::FenceAck`] from a peer that may
    /// not raise this node's marks, or has never seen the scope).
    pub token: Option<u64>,
}

fn mark_count(len: usize) -> Result<u32> {
    let count = u32::try_from(len).map_err(|_| anyhow::anyhow!("too many fence marks"))?;
    if count > MAX_FENCE_MARKS {
        anyhow::bail!("fence mark count {count} exceeds maximum {MAX_FENCE_MARKS}");
    }
    Ok(count)
}

fn encode_marks(body: &mut Vec<u8>, marks: &[FenceMark]) -> Result<()> {
    encode_u32(body, mark_count(marks.len())?);
    for mark in marks {
        encode_string(body, &mark.scope)?;
        match mark.token {
            Some(token) => {
                encode_u32(body, OPTION_SOME);
                encode_u64(body, token);
            }
            None => encode_u32(body, OPTION_NONE),
        }
    }
    Ok(())
}

fn decode_marks(data: &[u8]) -> Result<(Vec<FenceMark>, &[u8])> {
    let (count, mut rest) = decode_u32(data)?;
    if count > MAX_FENCE_MARKS {
        anyhow::bail!("fence mark count {count} exceeds maximum {MAX_FENCE_MARKS}");
    }
    let mut marks = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (scope, next) = decode_string(rest)?;
        let (sentinel, next) = decode_u32(next)?;
        let (token, next) = match sentinel {
            OPTION_NONE => (None, next),
            OPTION_SOME => {
                let (token, next) = decode_u64(next)?;
                (Some(token), next)
            }
            other => anyhow::bail!("bad fence token sentinel {other}"),
        };
        marks.push(FenceMark { scope, token });
        rest = next;
    }
    Ok((marks, rest))
}

/// Encode a `FenceAdvance` body: `u64 request_id`, `string folder`,
/// `u32 count`, then per mark `string scope` and an optional `u64 token`.
pub(super) fn encode_advance(
    body: &mut Vec<u8>,
    request_id: u64,
    folder: &str,
    marks: &[FenceMark],
) -> Result<()> {
    encode_u64(body, request_id);
    encode_string(body, folder)?;
    encode_marks(body, marks)
}

/// Encode a `FenceAck` body: `u64 request_id`, `u32 count`, then per mark
/// `string scope` and an optional `u64 token`.
pub(super) fn encode_ack(body: &mut Vec<u8>, request_id: u64, marks: &[FenceMark]) -> Result<()> {
    encode_u64(body, request_id);
    encode_marks(body, marks)
}

pub(super) fn decode_advance(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (folder, rest) = decode_string(rest)?;
    let (marks, _) = decode_marks(rest)?;
    Ok(BepMessage::FenceAdvance {
        request_id,
        folder,
        marks,
    })
}

pub(super) fn decode_ack(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (marks, _) = decode_marks(rest)?;
    Ok(BepMessage::FenceAck { request_id, marks })
}
