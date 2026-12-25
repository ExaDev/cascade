//! The `sites` capability domain's frames: a node asks a peer which devices it
//! hears on its local link.
//!
//! Both frames belong to [`CapabilityDomain::Sites`]: a node sends a
//! `SitesRequest` only to a peer that advertised the domain, so a peer that
//! predates it never receives a frame type it cannot decode.

use anyhow::{Result, ensure};

use super::BepMessage;
#[cfg(doc)]
use super::CapabilityDomain;
use super::xdr::{decode_string, decode_u32, decode_u64, encode_string, encode_u32, encode_u64};

/// The most devices one `SitesResponse` names.
pub const MAX_HEARD_DEVICES: usize = 1024;

/// Encode a `SitesRequest` body: `u64 request_id`, `string folder`.
pub(super) fn encode_request(body: &mut Vec<u8>, request_id: u64, folder: &str) -> Result<()> {
    encode_u64(body, request_id);
    encode_string(body, folder)
}

/// Encode a `SitesResponse` body: `u64 request_id`, `u32 listening` (0 or 1),
/// `u32 count`, then `count` device id strings.
pub(super) fn encode_response(
    body: &mut Vec<u8>,
    request_id: u64,
    heard: Option<&[String]>,
) -> Result<()> {
    encode_u64(body, request_id);
    encode_u32(body, u32::from(heard.is_some()));
    let heard = heard.unwrap_or_default();
    ensure!(
        heard.len() <= MAX_HEARD_DEVICES,
        "a sites response names too many devices"
    );
    encode_u32(body, u32::try_from(heard.len())?);
    for device in heard {
        encode_string(body, device)?;
    }
    Ok(())
}

pub(super) fn decode_request(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (folder, _) = decode_string(rest)?;
    Ok(BepMessage::SitesRequest { request_id, folder })
}

pub(super) fn decode_response(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (listening, rest) = decode_u32(rest)?;
    let (count, mut rest) = decode_u32(rest)?;
    let count = usize::try_from(count)?;
    ensure!(
        count <= MAX_HEARD_DEVICES,
        "a sites response names too many devices"
    );
    let mut heard = Vec::with_capacity(count);
    for _ in 0..count {
        let (device, after) = decode_string(rest)?;
        heard.push(device);
        rest = after;
    }
    Ok(BepMessage::SitesResponse {
        request_id,
        heard: (listening != 0).then_some(heard),
    })
}

#[cfg(test)]
mod tests {
    use super::{BepMessage, MAX_HEARD_DEVICES, decode_response, encode_response};

    fn round_trip(heard: Option<Vec<String>>) -> Option<Vec<String>> {
        let mut body = Vec::new();
        encode_response(&mut body, 7, heard.as_deref()).ok()?;
        match decode_response(&body) {
            Ok(BepMessage::SitesResponse {
                request_id: 7,
                heard,
            }) => heard,
            other => Some(vec![format!("{other:?}")]),
        }
    }

    #[test]
    fn hearing_nobody_and_not_knowing_stay_apart() {
        assert_eq!(round_trip(Some(Vec::new())), Some(Vec::new()));
        assert_eq!(round_trip(None), None);
        let two = Some(vec!["A".to_owned(), "B".to_owned()]);
        assert_eq!(round_trip(two.clone()), two);
    }

    #[test]
    fn an_oversized_response_is_refused_both_ways() {
        let many = vec![String::new(); MAX_HEARD_DEVICES + 1];
        assert!(encode_response(&mut Vec::new(), 1, Some(&many)).is_err());
        // request id, listening, then a count over the limit.
        let mut body = 1_u64.to_be_bytes().to_vec();
        body.extend(1_u32.to_be_bytes());
        body.extend(u32::MAX.to_be_bytes());
        assert!(decode_response(&body).is_err());
    }
}
