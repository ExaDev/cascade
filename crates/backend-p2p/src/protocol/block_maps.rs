//! The `block_maps` capability domain's frames: a node asks a peer which
//! blocks it has of each named file, so placement can verify a copy that is
//! spread over several holders, and a read can ask the holder of each block.
//!
//! Both frames belong to [`CapabilityDomain::BlockMaps`]: a node sends a
//! `BlockMapRequest` only to a peer that advertised the domain, so a peer that
//! predates it never receives a frame type it cannot decode.

use anyhow::{Result, ensure};
use cascade_engine::holdings::IndexSet;

use super::BepMessage;
#[cfg(doc)]
use super::CapabilityDomain;
use super::xdr::{
    OPTION_NONE, OPTION_SOME, decode_opaque, decode_string, decode_u32, decode_u64, encode_opaque,
    encode_string, encode_u32, encode_u64,
};
use crate::framed::MAX_FRAME_BODY;

/// The width of a file's content id: a SHA-256.
const CONTENT_ID_LEN: usize = 32;

/// The most blocks a file has: its row carries a hash of 32 bytes for each,
/// and has to fit one frame.
const MAX_FILE_BLOCKS: u64 = (MAX_FRAME_BODY / 32) as u64;

/// The most files one frame asks or answers for. A map takes a bit for each
/// block, so this many of the largest take half of what a frame may carry.
pub const MAX_BLOCK_MAP_FILES: usize = 128;

const _: () = assert!(MAX_BLOCK_MAP_FILES * (MAX_FRAME_BODY / 32 / 8) <= MAX_FRAME_BODY / 2);

/// One version of a file, as a [`BepMessage::BlockMapRequest`] names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileContent {
    /// The folder-relative path.
    pub path: String,
    /// The SHA-256 of the version's block hashes, one after another. Blocks of
    /// another version are not reported.
    pub content_id: [u8; CONTENT_ID_LEN],
}

fn encode_count(body: &mut Vec<u8>, count: usize) -> Result<()> {
    ensure!(
        count <= MAX_BLOCK_MAP_FILES,
        "block map count {count} exceeds maximum {MAX_BLOCK_MAP_FILES}"
    );
    encode_u32(body, u32::try_from(count)?);
    Ok(())
}

fn decode_count(data: &[u8]) -> Result<(usize, &[u8])> {
    let (count, rest) = decode_u32(data)?;
    let count = usize::try_from(count)?;
    ensure!(
        count <= MAX_BLOCK_MAP_FILES,
        "block map count {count} exceeds maximum {MAX_BLOCK_MAP_FILES}"
    );
    Ok((count, rest))
}

/// Encode a `BlockMapRequest` body: `u64 request_id`, `string folder`,
/// `u32 count`, then per file `string path` and opaque `content_id`.
pub(super) fn encode_request(
    body: &mut Vec<u8>,
    request_id: u64,
    folder: &str,
    files: &[FileContent],
) -> Result<()> {
    encode_u64(body, request_id);
    encode_string(body, folder)?;
    encode_count(body, files.len())?;
    for file in files {
        encode_string(body, &file.path)?;
        encode_opaque(body, &file.content_id)?;
    }
    Ok(())
}

/// Encode a `BlockMapResponse` body: `u64 request_id`, `u32 count`, then per
/// file asked, in the order asked, a `u32` sentinel followed, when the map is
/// present, by `u64 total_blocks` and the map as opaque bytes, bit `i % 8` of
/// byte `i / 8` set for each block `i` held.
pub(super) fn encode_response(
    body: &mut Vec<u8>,
    request_id: u64,
    maps: &[Option<IndexSet>],
) -> Result<()> {
    encode_u64(body, request_id);
    encode_count(body, maps.len())?;
    for map in maps {
        match map {
            None => encode_u32(body, OPTION_NONE),
            Some(map) => {
                encode_u32(body, OPTION_SOME);
                encode_u64(body, map.len());
                encode_opaque(body, map.as_bytes())?;
            }
        }
    }
    Ok(())
}

pub(super) fn decode_request(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (folder, rest) = decode_string(rest)?;
    let (count, mut rest) = decode_count(rest)?;
    let mut files = Vec::with_capacity(count);
    for _ in 0..count {
        let (path, next) = decode_string(rest)?;
        let (content_id, next) = decode_opaque(next)?;
        files.push(FileContent {
            path,
            content_id: content_id.try_into()?,
        });
        rest = next;
    }
    Ok(BepMessage::BlockMapRequest {
        request_id,
        folder,
        files,
    })
}

pub(super) fn decode_response(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (count, mut rest) = decode_count(rest)?;
    let mut maps = Vec::with_capacity(count);
    for _ in 0..count {
        let (sentinel, next) = decode_u32(rest)?;
        let (map, next) = match sentinel {
            OPTION_NONE => (None, next),
            OPTION_SOME => {
                let (total, next) = decode_u64(next)?;
                ensure!(
                    total <= MAX_FILE_BLOCKS,
                    "block map of {total} blocks exceeds maximum {MAX_FILE_BLOCKS}"
                );
                let (bits, next) = decode_opaque(next)?;
                let map = IndexSet::from_bytes(total, bits.to_vec())
                    .ok_or_else(|| anyhow::anyhow!("block map does not fit {total} blocks"))?;
                (Some(map), next)
            }
            other => anyhow::bail!("bad block map sentinel {other}"),
        };
        maps.push(map);
        rest = next;
    }
    Ok(BepMessage::BlockMapResponse { request_id, maps })
}
