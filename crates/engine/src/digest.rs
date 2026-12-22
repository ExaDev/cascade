//! A file's content digest: a value the store reports for what it holds at a path and a client computes from its own copy, so the two can tell whether they hold the same bytes without transferring them.
//!
//! Two forms exist, because stores record their content differently. [`DigestKind::Sha256`] is the SHA-256 of the whole content. [`DigestKind::BlockSha256`] is the SHA-256 of the ordered SHA-256s of the content's blocks of `block_size` bytes (the last block may be shorter; empty content has no blocks), which is what a content-addressed block store already records for each file, so it reports the digest without reading the content. The form travels with the value, so a client computes the same one from a single streaming pass over its copy.

use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use data_encoding::HEXLOWER;
use sha2::{Digest, Sha256};

/// The HTTP header that carries a [`ContentDigest`] in its text form.
pub const HEADER: &str = "cascade-content-digest";

/// The text form's name for [`DigestKind::Sha256`].
const SHA256_NAME: &str = "sha-256";

/// The text form's name for [`DigestKind::BlockSha256`].
const BLOCK_SHA256_NAME: &str = "block-sha-256";

/// How a digest is derived from content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestKind {
    /// The SHA-256 of the whole content.
    Sha256,
    /// The SHA-256 of the concatenated SHA-256s of the content's blocks of `block_size` bytes, in order.
    BlockSha256 {
        /// The size of every block but the last.
        block_size: NonZeroU32,
    },
}

/// A digest of one file's content and the form it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentDigest {
    kind: DigestKind,
    value: [u8; 32],
}

impl ContentDigest {
    /// A digest of form `kind` whose value is `value`.
    #[must_use]
    pub const fn new(kind: DigestKind, value: [u8; 32]) -> Self {
        Self { kind, value }
    }

    /// The [`DigestKind::BlockSha256`] digest of content whose blocks of `block_size` bytes hash to `block_hashes`, their 32-byte SHA-256s concatenated in order.
    #[must_use]
    pub fn from_block_hashes(block_size: NonZeroU32, block_hashes: &[u8]) -> Self {
        Self::new(
            DigestKind::BlockSha256 { block_size },
            Sha256::digest(block_hashes).into(),
        )
    }

    /// The form of this digest, which a client computes its own copy's digest in.
    #[must_use]
    pub const fn kind(&self) -> DigestKind {
        self.kind
    }
}

/// `sha-256=<hex>` or `block-sha-256=<block size>:<hex>`, the hex in lower case.
impl fmt::Display for ContentDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hex = HEXLOWER.encode(&self.value);
        match self.kind {
            DigestKind::Sha256 => write!(f, "{SHA256_NAME}={hex}"),
            DigestKind::BlockSha256 { block_size } => {
                write!(f, "{BLOCK_SHA256_NAME}={block_size}:{hex}")
            }
        }
    }
}

/// Text that is not a digest's text form.
#[derive(Debug, thiserror::Error)]
#[error("{0:?} is not a content digest (sha-256=<hex> or block-sha-256=<block size>:<hex>)")]
pub struct DigestParseError(String);

impl FromStr for ContentDigest {
    type Err = DigestParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let refused = || DigestParseError(text.to_owned());
        let (name, rest) = text.split_once('=').ok_or_else(refused)?;
        let (kind, hex) = match name {
            SHA256_NAME => (DigestKind::Sha256, rest),
            BLOCK_SHA256_NAME => {
                let (size, hex) = rest.split_once(':').ok_or_else(refused)?;
                let block_size = size.parse::<NonZeroU32>().map_err(|_| refused())?;
                (DigestKind::BlockSha256 { block_size }, hex)
            }
            _ => return Err(refused()),
        };
        let value = HEXLOWER
            .decode(hex.as_bytes())
            .ok()
            .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
            .ok_or_else(refused)?;
        Ok(Self::new(kind, value))
    }
}

/// Computes a [`ContentDigest`] of one form from content fed in pieces of any size, holding one block's hash state and never the content.
#[derive(Debug, Clone)]
pub struct DigestHasher {
    kind: DigestKind,
    /// The whole content's hash for [`DigestKind::Sha256`]; the hash of the block hashes so far for [`DigestKind::BlockSha256`].
    outer: Sha256,
    /// The hash of the current block's bytes so far.
    block: Sha256,
    /// How many bytes of the current block have been fed.
    in_block: usize,
}

impl DigestHasher {
    /// A hasher for digests of form `kind`.
    #[must_use]
    pub fn new(kind: DigestKind) -> Self {
        Self {
            kind,
            outer: Sha256::new(),
            block: Sha256::new(),
            in_block: 0,
        }
    }

    /// Feed the next `data` of the content.
    pub fn update(&mut self, mut data: &[u8]) {
        let DigestKind::BlockSha256 { block_size } = self.kind else {
            self.outer.update(data);
            return;
        };
        let block_size = block_size.get() as usize;
        while !data.is_empty() {
            let (head, tail) = data.split_at(data.len().min(block_size - self.in_block));
            self.block.update(head);
            self.in_block += head.len();
            if self.in_block == block_size {
                self.end_block();
            }
            data = tail;
        }
    }

    /// Fold the current block's hash into the digest and start the next block.
    fn end_block(&mut self) {
        let block = std::mem::replace(&mut self.block, Sha256::new());
        self.outer.update(block.finalize());
        self.in_block = 0;
    }

    /// The digest of everything fed.
    #[must_use]
    pub fn finish(mut self) -> ContentDigest {
        if self.in_block > 0 {
            self.end_block();
        }
        ContentDigest::new(self.kind, self.outer.finalize().into())
    }
}

#[cfg(test)]
#[path = "digest_tests.rs"]
mod tests;
