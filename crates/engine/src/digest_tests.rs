//! Test module for `digest.rs`, declared from there so it stays a child module.

use std::num::NonZeroU32;

use sha2::{Digest, Sha256};

use super::*;

fn block(size: u32) -> DigestKind {
    DigestKind::BlockSha256 {
        block_size: NonZeroU32::new(size).unwrap(),
    }
}

/// The digest computed from the whole content at once.
fn of(kind: DigestKind, data: &[u8]) -> ContentDigest {
    let mut hasher = DigestHasher::new(kind);
    hasher.update(data);
    hasher.finish()
}

#[test]
fn a_whole_content_digest_is_the_sha256_of_the_bytes() {
    let expected: [u8; 32] = Sha256::digest(b"hello").into();
    assert_eq!(
        of(DigestKind::Sha256, b"hello"),
        ContentDigest::new(DigestKind::Sha256, expected)
    );
}

#[test]
fn a_block_digest_is_the_sha256_of_the_ordered_block_hashes() {
    let data: Vec<u8> = (0..10_u8).collect();
    let mut hashes = Vec::new();
    for chunk in data.chunks(4) {
        hashes.extend_from_slice(&Sha256::digest(chunk));
    }
    assert_eq!(
        of(block(4), &data),
        ContentDigest::from_block_hashes(NonZeroU32::new(4).unwrap(), &hashes)
    );
}

#[test]
fn an_empty_content_has_no_blocks() {
    let none: [u8; 32] = Sha256::digest([]).into();
    assert_eq!(of(block(4), b""), ContentDigest::new(block(4), none));
}

#[test]
fn the_digest_does_not_depend_on_how_the_bytes_are_fed() {
    let data: Vec<u8> = (0..=255_u8).cycle().take(1000).collect();
    for kind in [DigestKind::Sha256, block(7), block(64), block(4096)] {
        let whole = of(kind, &data);
        for piece in [1, 3, 7, 64, 333] {
            let mut hasher = DigestHasher::new(kind);
            for chunk in data.chunks(piece) {
                hasher.update(chunk);
            }
            assert_eq!(hasher.finish(), whole, "{kind:?} fed {piece} at a time");
        }
    }
}

#[test]
fn block_sizes_give_different_digests_of_the_same_bytes() {
    let data = [1_u8; 100];
    assert_ne!(of(block(10), &data), of(block(20), &data));
}

#[test]
fn a_digest_round_trips_through_its_text_form() {
    for digest in [of(DigestKind::Sha256, b"abc"), of(block(131_072), b"abc")] {
        let text = digest.to_string();
        assert_eq!(text.parse::<ContentDigest>().unwrap(), digest, "{text}");
    }
}

#[test]
fn the_text_form_names_the_algorithm_and_block_size() {
    let text = of(block(131_072), b"").to_string();
    assert_eq!(
        text,
        "block-sha-256=131072:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        of(DigestKind::Sha256, b"").to_string(),
        "sha-256=e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn malformed_text_is_refused() {
    let hex = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    for text in [
        String::new(),
        "sha-256".to_owned(),
        "md5=abc".to_owned(),
        format!("sha-256={}", &hex[..62]),
        format!("sha-256={}", hex.to_uppercase()),
        format!("block-sha-256={hex}"),
        format!("block-sha-256=0:{hex}"),
        format!("block-sha-256=-1:{hex}"),
    ] {
        assert!(text.parse::<ContentDigest>().is_err(), "{text:?}");
    }
}
