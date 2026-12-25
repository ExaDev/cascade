//! Encrypting content before it is stored.
//!
//! One key may seal any number of contents, as the inputs and checkpoints of one job. Each content has a random salt in its root, and its chunks are sealed with AES-256-GCM under a key derived from both, so no two contents share a cipher key. The nonce is the chunk's index and whether it is the last, so a chunk opens only in its own place and content cut short does not open.

use crate::content::{SALT_BYTES, TAG_BYTES};
use aes_gcm::{Aes256Gcm, KeyInit as _, aead::Aead as _};
use hkdf::Hkdf;
use sha2::Sha256;
use std::fmt;
use zeroize::Zeroizing;

/// Binds the derived key to this use and to this form of sealing.
const KEY_INFO: &[u8] = b"cascade peer store v1 chunk key";

const KEY_BYTES: usize = 32;
const NONCE_BYTES: usize = 12;

/// The key to sealed content. Whoever has it and the content's name can read the content, and a peer that was given it is assumed to keep it.
#[derive(Clone, PartialEq, Eq)]
pub struct ContentKey(Zeroizing<[u8; KEY_BYTES]>);

impl fmt::Debug for ContentKey {
    // The key is a secret, so it is never printed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentKey(..)")
    }
}

/// The operating system gave no random bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the operating system has no source of random bytes")]
pub struct NoRandomness;

/// Random bytes from the operating system.
fn random<const N: usize>() -> Result<[u8; N], NoRandomness> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| NoRandomness)?;
    Ok(bytes)
}

/// A new content's salt.
pub(crate) fn salt() -> Result<[u8; SALT_BYTES], NoRandomness> {
    random()
}

impl ContentKey {
    /// A new random key.
    ///
    /// # Errors
    ///
    /// [`NoRandomness`].
    pub fn generate() -> Result<Self, NoRandomness> {
        random().map(|bytes| Self(Zeroizing::new(bytes)))
    }

    /// The key with these bytes.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes
            .try_into()
            .ok()
            .map(|bytes| Self(Zeroizing::new(bytes)))
    }

    /// The key itself, to store it or to hand it to someone who may read the content.
    #[must_use]
    pub fn reveal(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }
}

/// A chunk did not open: the key is another content's, or the chunk is not the one that belongs there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the content does not open with this key")]
pub struct WrongKey;

/// Seals and opens the chunks of one content.
pub(crate) struct Cipher(Aes256Gcm);

impl Cipher {
    /// The cipher of the content with this salt.
    pub(crate) fn new(key: &ContentKey, salt: &[u8; SALT_BYTES]) -> Self {
        let mut derived = Zeroizing::new([0; KEY_BYTES]);
        // The only failure is asking for more than 255 hashes of output, and this asks for one.
        #[allow(clippy::expect_used)]
        Hkdf::<Sha256>::new(Some(salt), key.reveal())
            .expand(KEY_INFO, &mut *derived)
            .expect("one hash of output is within HKDF's bound");
        Self(Aes256Gcm::new((&*derived).into()))
    }

    fn nonce(index: u64, last: bool) -> [u8; NONCE_BYTES] {
        let mut nonce = [0; NONCE_BYTES];
        let (flag, counter) = nonce.split_at_mut(NONCE_BYTES - size_of::<u64>());
        flag.fill(u8::from(last));
        counter.copy_from_slice(&index.to_be_bytes());
        nonce
    }

    /// Seals chunk `index`. The caller never seals two different chunks at one index of one content: the salt is new for each content, and a chunk sealed again is compared with the first.
    pub(crate) fn seal(&self, index: u64, last: bool, chunk: &[u8]) -> Vec<u8> {
        // The only failure is a message over 64 GiB, and a chunk is at most one blob.
        #[allow(clippy::expect_used)]
        let sealed = self
            .0
            .encrypt(&Self::nonce(index, last).into(), chunk)
            .expect("a chunk is within the cipher's bound");
        debug_assert_eq!(sealed.len(), chunk.len() + TAG_BYTES);
        sealed
    }

    pub(crate) fn open(&self, index: u64, last: bool, sealed: &[u8]) -> Result<Vec<u8>, WrongKey> {
        self.0
            .decrypt(&Self::nonce(index, last).into(), sealed)
            .map_err(|_| WrongKey)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_opens_only_in_its_place_with_its_key_and_salt() {
        let key = ContentKey::generate().unwrap();
        let cipher = Cipher::new(&key, &[1; SALT_BYTES]);
        let sealed = cipher.seal(4, false, b"chunk");
        assert_eq!(cipher.open(4, false, &sealed).unwrap(), b"chunk");
        assert_eq!(cipher.open(5, false, &sealed), Err(WrongKey));
        assert_eq!(cipher.open(4, true, &sealed), Err(WrongKey));
        let other_salt = Cipher::new(&key, &[2; SALT_BYTES]);
        assert_eq!(other_salt.open(4, false, &sealed), Err(WrongKey));
        let other_key = Cipher::new(&ContentKey::generate().unwrap(), &[1; SALT_BYTES]);
        assert_eq!(other_key.open(4, false, &sealed), Err(WrongKey));
        let mut altered = sealed;
        altered[0] ^= 1;
        assert_eq!(cipher.open(4, false, &altered), Err(WrongKey));
    }

    #[test]
    fn a_key_is_not_printed() {
        let key = ContentKey(Zeroizing::new([0xAB; KEY_BYTES]));
        assert_eq!(format!("{key:?}"), "ContentKey(..)");
    }
}
