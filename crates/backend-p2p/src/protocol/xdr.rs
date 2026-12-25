//! XDR primitive codecs shared by the BEP frame encoders and decoders in the
//! parent module: fixed-width integers, length-prefixed opaque data and
//! strings padded to a 4-byte boundary, one-word presence sentinels for
//! optional values, and counted string lists. Split out of `protocol.rs` to
//! keep that file under the source-length cap.

use std::io;

use anyhow::Result;

use super::MAX_EXEC_LIST_LEN;

/// Wire sentinel for an absent optional value (for example a `None` expiry or
/// an unbounded policy dimension). Paired with [`OPTION_SOME`].
pub(super) const OPTION_NONE: u32 = 0;
/// Wire sentinel for a present optional value.
pub(super) const OPTION_SOME: u32 = 1;

pub(super) fn encode_u32(buf: &mut Vec<u8>, val: u32) {
    buf.extend_from_slice(&val.to_be_bytes());
}

pub(super) fn encode_u64(buf: &mut Vec<u8>, val: u64) {
    buf.extend_from_slice(&val.to_be_bytes());
}

pub(super) fn encode_i64(buf: &mut Vec<u8>, val: i64) {
    buf.extend_from_slice(&val.to_be_bytes());
}

pub(super) fn encode_opaque(buf: &mut Vec<u8>, data: &[u8]) -> Result<()> {
    let len = u32::try_from(data.len())
        .map_err(|_| anyhow::anyhow!("opaque data length {} exceeds u32", data.len()))?;
    encode_u32(buf, len);
    buf.extend_from_slice(data);
    let pad = (4 - (data.len() % 4)) % 4;
    buf.extend(std::iter::repeat_n(0u8, pad));
    Ok(())
}

pub(super) fn encode_string(buf: &mut Vec<u8>, s: &str) -> Result<()> {
    encode_opaque(buf, s.as_bytes())
}

pub(super) fn decode_u32(data: &[u8]) -> io::Result<(u32, &[u8])> {
    let (bytes, rest) = data
        .split_first_chunk::<4>()
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "need 4 bytes for uint32"))?;
    Ok((u32::from_be_bytes(*bytes), rest))
}

pub(super) fn decode_u64(data: &[u8]) -> io::Result<(u64, &[u8])> {
    let (bytes, rest) = data
        .split_first_chunk::<8>()
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "need 8 bytes for uint64"))?;
    Ok((u64::from_be_bytes(*bytes), rest))
}

pub(super) fn decode_i64(data: &[u8]) -> io::Result<(i64, &[u8])> {
    let (bytes, rest) = data
        .split_first_chunk::<8>()
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "need 8 bytes for int64"))?;
    Ok((i64::from_be_bytes(*bytes), rest))
}

pub(super) fn decode_opaque(data: &[u8]) -> io::Result<(&[u8], &[u8])> {
    let (len, rest) = decode_u32(data)?;
    let len = usize::try_from(len).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if rest.len() < len {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "opaque data truncated",
        ));
    }
    let (opaque_data, remainder) = rest.split_at(len);
    let pad = (4 - (len % 4)) % 4;
    let remainder = remainder.get(pad..).unwrap_or(&[]);
    Ok((opaque_data, remainder))
}

pub(super) fn decode_string(data: &[u8]) -> io::Result<(String, &[u8])> {
    let (bytes, rest) = decode_opaque(data)?;
    let s = String::from_utf8(bytes.to_vec())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok((s, rest))
}

/// Encode a list of strings as a count followed by each length-prefixed string.
pub(super) fn encode_string_list(buf: &mut Vec<u8>, items: &[String]) -> Result<()> {
    let count = u32::try_from(items.len())
        .map_err(|_| anyhow::anyhow!("string list length exceeds u32"))?;
    if count > MAX_EXEC_LIST_LEN {
        anyhow::bail!("string list length {count} exceeds maximum {MAX_EXEC_LIST_LEN}");
    }
    encode_u32(buf, count);
    for item in items {
        encode_string(buf, item)?;
    }
    Ok(())
}

pub(super) fn encode_i32(buf: &mut Vec<u8>, val: i32) {
    buf.extend_from_slice(&val.to_be_bytes());
}

/// Encode an `Option<i64>` as a one-word presence sentinel followed, when
/// present, by the value. Keeps an absent dimension distinct from a zero value.
pub(super) fn encode_opt_i64(buf: &mut Vec<u8>, val: Option<i64>) {
    match val {
        None => encode_u32(buf, OPTION_NONE),
        Some(v) => {
            encode_u32(buf, OPTION_SOME);
            encode_i64(buf, v);
        }
    }
}

/// Encode an `Option<i32>` as a one-word presence sentinel followed, when
/// present, by the value. Mirrors [`encode_opt_i64`] for the `i32`-typed exit
/// code and signal carried by [`BepMessage::ExecExit`](super::BepMessage::ExecExit).
pub(super) fn encode_opt_i32(buf: &mut Vec<u8>, val: Option<i32>) {
    match val {
        None => encode_u32(buf, OPTION_NONE),
        Some(v) => {
            encode_u32(buf, OPTION_SOME);
            encode_i32(buf, v);
        }
    }
}

/// Encode an `Option<&str>` as a one-word presence sentinel followed, when
/// present, by the string.
pub(super) fn encode_opt_string(buf: &mut Vec<u8>, val: Option<&str>) -> Result<()> {
    match val {
        None => encode_u32(buf, OPTION_NONE),
        Some(s) => {
            encode_u32(buf, OPTION_SOME);
            encode_string(buf, s)?;
        }
    }
    Ok(())
}

pub(super) fn decode_i32(data: &[u8]) -> Result<(i32, &[u8])> {
    let (bytes, rest) = data
        .split_first_chunk::<4>()
        .ok_or_else(|| anyhow::anyhow!("need 4 bytes for int32"))?;
    Ok((i32::from_be_bytes(*bytes), rest))
}

/// Decode a `u16` carried on the wire as a `u32` word, rejecting an
/// out-of-range value rather than silently truncating it.
pub(super) fn decode_u16(data: &[u8]) -> Result<(u16, &[u8])> {
    let (val, rest) = decode_u32(data)?;
    let narrowed =
        u16::try_from(val).map_err(|_| anyhow::anyhow!("value {val} exceeds u16 range"))?;
    Ok((narrowed, rest))
}

/// Decode a length-prefixed list of strings written by [`encode_string_list`].
pub(super) fn decode_string_list(data: &[u8]) -> Result<(Vec<String>, &[u8])> {
    let (count, mut rest) = decode_u32(data)?;
    if count > MAX_EXEC_LIST_LEN {
        anyhow::bail!("string list length {count} exceeds maximum {MAX_EXEC_LIST_LEN}");
    }
    let mut items = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (item, next) = decode_string(rest)?;
        items.push(item);
        rest = next;
    }
    Ok((items, rest))
}

/// Decode an `Option<i64>` written by [`encode_opt_i64`].
pub(super) fn decode_opt_i64(data: &[u8]) -> Result<(Option<i64>, &[u8])> {
    let (tag, rest) = decode_u32(data)?;
    match tag {
        OPTION_NONE => Ok((None, rest)),
        OPTION_SOME => {
            let (val, rest) = decode_i64(rest)?;
            Ok((Some(val), rest))
        }
        other => anyhow::bail!("invalid option sentinel {other}"),
    }
}

/// Decode an `Option<i32>` written by [`encode_opt_i32`].
pub(super) fn decode_opt_i32(data: &[u8]) -> Result<(Option<i32>, &[u8])> {
    let (tag, rest) = decode_u32(data)?;
    match tag {
        OPTION_NONE => Ok((None, rest)),
        OPTION_SOME => {
            let (val, rest) = decode_i32(rest)?;
            Ok((Some(val), rest))
        }
        other => anyhow::bail!("invalid option sentinel {other}"),
    }
}

/// Decode an `Option<String>` written by [`encode_opt_string`].
pub(super) fn decode_opt_string(data: &[u8]) -> Result<(Option<String>, &[u8])> {
    let (tag, rest) = decode_u32(data)?;
    match tag {
        OPTION_NONE => Ok((None, rest)),
        OPTION_SOME => {
            let (val, rest) = decode_string(rest)?;
            Ok((Some(val), rest))
        }
        other => anyhow::bail!("invalid option sentinel {other}"),
    }
}
