//! How content is cut up and named.
//!
//! Content is stored as blobs, each named by its SHA-256. The *chunks* are the content's bytes in order, [`BLOB_BYTES`] each and the last one what is left. A *page* is the names of consecutive chunks. The *root* says how long the chunks are together, whether they are sealed, and names the pages. The name of the content is the hash of its root, so that name fixes every byte, and one blob is checked without the others.
//!
//! The blobs of one content are numbered as *parts*: the root is part 0, then come the pages, then the chunks.

use sha2::{Digest as _, Sha256};
use std::fmt;

/// The most bytes one blob has. A blob travels in base64 in one JSON request, which may be 1 MiB.
pub const BLOB_BYTES: usize = 512 * 1024;

/// [`BLOB_BYTES`] as a file size.
const BLOB: u64 = BLOB_BYTES as u64;

/// The length of a blob's name.
const HASH_BYTES: usize = 32;

/// How many chunks one page names.
const CHUNKS_PER_PAGE: u64 = BLOB / HASH_BYTES as u64;

/// The bytes sealing adds to a chunk, which is the authentication tag.
pub const TAG_BYTES: usize = 16;

/// The length of a sealed content's salt.
pub const SALT_BYTES: usize = 32;

/// What a file on disk is charged at least, and in multiples of: the block most file systems allocate.
const DISK_BLOCK: u64 = 4096;

/// Begins every root, and changes when the form of a root does.
const MAGIC: &[u8; 4] = b"CPS1";
const OPEN: u8 = 0;
const SEALED: u8 = 1;

/// The name of a blob, and of the content whose root the blob is: the SHA-256 of its bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hash([u8; HASH_BYTES]);

impl Hash {
    /// The name of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    /// The name with these bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; HASH_BYTES]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; HASH_BYTES] {
        &self.0
    }

    /// Reads the form [`Display`](fmt::Display) writes: 64 lowercase hexadecimal digits.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = data_encoding::HEXLOWER.decode(text.as_bytes()).ok()?;
        bytes.try_into().ok().map(Self)
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&data_encoding::HEXLOWER.encode(&self.0))
    }
}

impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Why bytes are not a root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FormatError {
    #[error("this is not the root of any content")]
    NotARoot,
    #[error("the root names {named} pages where its length needs {needed}")]
    Pages { named: usize, needed: u64 },
    #[error("the last chunk is too short to be sealed")]
    Unsealed,
    #[error("the content is too long for one root")]
    TooLong,
}

/// What a part of some content is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The root itself.
    Root,
    /// The page with this index.
    Page {
        /// Its place among the pages, from 0.
        index: usize,
        /// How many bytes it has.
        bytes: usize,
    },
    /// The chunk with this index.
    Chunk {
        /// Its place among the chunks, from 0.
        index: u64,
        /// The part number of the page that names it.
        page: u64,
        /// Its place among the names in that page, from 0.
        slot: usize,
        /// How many bytes it has.
        bytes: usize,
    },
}

/// The root of some content. One that exists is well formed: its pages are as many as its length needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    salt: Option<[u8; SALT_BYTES]>,
    length: u64,
    pages: Vec<Hash>,
}

/// Bytes at a file's size rounded up to what a disk allocates for it.
const fn on_disk(bytes: u64) -> u64 {
    bytes.div_ceil(DISK_BLOCK) * DISK_BLOCK
}

/// The length of blob `index` of the blobs that hold `total` bytes.
fn blob_length(total: u64, index: u64) -> Option<usize> {
    let rest = total.checked_sub(index.checked_mul(BLOB)?)?;
    usize::try_from(rest.min(BLOB)).ok().filter(|n| *n > 0)
}

impl Root {
    /// The root of `length` stored bytes, whose chunks `pages` name. `salt` is that of sealed content, and `None` for open content.
    ///
    /// # Errors
    ///
    /// [`FormatError`]: the pages are not as many as the length needs, a sealed last chunk would have no tag, or the root would not fit in a blob.
    pub fn new(
        salt: Option<[u8; SALT_BYTES]>,
        length: u64,
        pages: Vec<Hash>,
    ) -> Result<Self, FormatError> {
        let root = Self {
            salt,
            length,
            pages,
        };
        if root.encoded_length() > BLOB_BYTES {
            return Err(FormatError::TooLong);
        }
        let needed = root.chunks().div_ceil(CHUNKS_PER_PAGE);
        if u64::try_from(root.pages.len()) != Ok(needed) {
            return Err(FormatError::Pages {
                named: root.pages.len(),
                needed,
            });
        }
        if salt.is_some() {
            let last = root.chunks().checked_sub(1);
            if last
                .and_then(|last| blob_length(length, last))
                .is_none_or(|bytes| bytes < TAG_BYTES)
            {
                return Err(FormatError::Unsealed);
            }
        }
        Ok(root)
    }

    const fn encoded_length(&self) -> usize {
        MAGIC.len()
            + 1
            + if self.salt.is_some() { SALT_BYTES } else { 0 }
            + size_of::<u64>()
            + self.pages.len() * HASH_BYTES
    }

    /// The root as the blob it is stored as. One root has one form, so equal content sealed alike has one name.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.encoded_length());
        bytes.extend_from_slice(MAGIC);
        match &self.salt {
            None => bytes.push(OPEN),
            Some(salt) => {
                bytes.push(SEALED);
                bytes.extend_from_slice(salt);
            }
        }
        bytes.extend_from_slice(&self.length.to_be_bytes());
        for page in &self.pages {
            bytes.extend_from_slice(&page.0);
        }
        bytes
    }

    /// Reads what [`encode`](Self::encode) wrote. The caller compares the bytes with the name it asked for.
    ///
    /// # Errors
    ///
    /// [`FormatError`].
    pub fn decode(bytes: &[u8]) -> Result<Self, FormatError> {
        if bytes.len() > BLOB_BYTES {
            return Err(FormatError::TooLong);
        }
        let rest = bytes.strip_prefix(MAGIC).ok_or(FormatError::NotARoot)?;
        let (kind, rest) = rest.split_first().ok_or(FormatError::NotARoot)?;
        let (salt, rest) = match *kind {
            OPEN => (None, rest),
            SEALED => rest
                .split_first_chunk::<SALT_BYTES>()
                .map(|(salt, rest)| (Some(*salt), rest))
                .ok_or(FormatError::NotARoot)?,
            _ => return Err(FormatError::NotARoot),
        };
        let (length, rest) = rest
            .split_first_chunk::<{ size_of::<u64>() }>()
            .ok_or(FormatError::NotARoot)?;
        Self::new(salt, u64::from_be_bytes(*length), names(rest)?)
    }

    /// The salt its key is derived with, or `None` when the content is open.
    #[must_use]
    pub const fn salt(&self) -> Option<&[u8; SALT_BYTES]> {
        self.salt.as_ref()
    }

    /// Whether the content is sealed, so that reading it needs its key.
    #[must_use]
    pub const fn is_sealed(&self) -> bool {
        self.salt.is_some()
    }

    /// How many chunks the content has.
    #[must_use]
    pub const fn chunks(&self) -> u64 {
        self.length.div_ceil(BLOB)
    }

    /// How many parts the content has, the root included.
    #[must_use]
    pub const fn parts(&self) -> u64 {
        // A root's pages fit in one blob, so their number is small.
        1 + self.pages.len() as u64 + self.chunks()
    }

    /// The part number of chunk `index`.
    #[must_use]
    pub const fn chunk_part(&self, index: u64) -> u64 {
        1 + self.pages.len() as u64 + index
    }

    /// What part `number` is, or `None` when the content has no such part.
    #[must_use]
    pub fn part(&self, number: u64) -> Option<Part> {
        let Some(after_root) = number.checked_sub(1) else {
            return Some(Part::Root);
        };
        let pages = self.pages.len() as u64;
        if after_root < pages {
            return Some(Part::Page {
                index: usize::try_from(after_root).ok()?,
                bytes: blob_length(self.chunks() * HASH_BYTES as u64, after_root)?,
            });
        }
        let index = after_root - pages;
        Some(Part::Chunk {
            index,
            page: 1 + index / CHUNKS_PER_PAGE,
            slot: usize::try_from(index % CHUNKS_PER_PAGE).ok()?,
            bytes: blob_length(self.length, index)?,
        })
    }

    /// The name of page `index`.
    #[must_use]
    pub fn page(&self, index: usize) -> Option<Hash> {
        self.pages.get(index).copied()
    }

    /// What keeping the content takes on disk: each blob in whole blocks. It follows from the root alone, so space is set aside before the first chunk arrives.
    #[must_use]
    pub fn charge(&self) -> u64 {
        let blobs = |total: u64| (total / BLOB) * BLOB + on_disk(total % BLOB);
        on_disk(self.encoded_length() as u64)
            + blobs(self.chunks() * HASH_BYTES as u64)
            + blobs(self.length)
    }
}

/// The name in `slot` of a page.
#[must_use]
pub fn name_in(page: &[u8], slot: usize) -> Option<Hash> {
    page.chunks_exact(HASH_BYTES)
        .nth(slot)
        .and_then(|name| name.try_into().ok())
        .map(Hash)
}

/// Every name in `bytes`, which has to hold whole ones.
fn names(bytes: &[u8]) -> Result<Vec<Hash>, FormatError> {
    let (names, rest) = bytes.as_chunks::<HASH_BYTES>();
    if !rest.is_empty() {
        return Err(FormatError::NotARoot);
    }
    Ok(names.iter().copied().map(Hash).collect())
}

/// Cuts the names of a content's chunks into its pages.
#[must_use]
pub fn paged(chunks: &[Hash]) -> Vec<Vec<u8>> {
    let per_page = BLOB_BYTES / HASH_BYTES;
    chunks
        .chunks(per_page)
        .map(|page| page.iter().flat_map(|name| name.0).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Hash {
        Hash::of(b"page")
    }

    #[test]
    fn a_root_reads_back_and_its_parts_add_up() {
        let length = BLOB * 3 + 7;
        let root = Root::new(None, length, vec![page()]).unwrap();
        assert_eq!(Root::decode(&root.encode()), Ok(root.clone()));
        assert_eq!(root.parts(), 1 + 1 + 4);
        assert_eq!(root.part(0), Some(Part::Root));
        assert_eq!(
            root.part(1),
            Some(Part::Page {
                index: 0,
                bytes: 4 * HASH_BYTES
            })
        );
        assert_eq!(
            root.part(root.chunk_part(3)),
            Some(Part::Chunk {
                index: 3,
                page: 1,
                slot: 3,
                bytes: 7
            })
        );
        assert_eq!(root.part(root.parts()), None);
        assert_eq!(root.part(u64::MAX), None);
        // Three whole chunks, the rest of a fourth, the page and the root, the last three in one block each.
        assert_eq!(root.charge(), 3 * BLOB + 3 * DISK_BLOCK);
    }

    #[test]
    fn a_second_page_begins_where_the_first_is_full() {
        let root = Root::new(None, BLOB * (CHUNKS_PER_PAGE + 1), vec![page(), page()]).unwrap();
        assert_eq!(
            root.part(root.chunk_part(CHUNKS_PER_PAGE)),
            Some(Part::Chunk {
                index: CHUNKS_PER_PAGE,
                page: 2,
                slot: 0,
                bytes: BLOB_BYTES
            })
        );
        assert_eq!(
            root.part(2),
            Some(Part::Page {
                index: 1,
                bytes: HASH_BYTES
            })
        );
    }

    #[test]
    fn a_root_that_claims_another_length_than_its_pages_is_none() {
        for (length, pages) in [
            (0, 1),
            (1, 0),
            (BLOB * CHUNKS_PER_PAGE + 1, 1),
            (u64::MAX, 1),
        ] {
            assert!(
                matches!(
                    Root::new(None, length, vec![page(); pages]),
                    Err(FormatError::Pages { .. })
                ),
                "{length} bytes in {pages} pages"
            );
        }
        // A holder charges what the length says, so a chunk without a tag cannot hide behind one.
        assert_eq!(
            Root::new(Some([0; SALT_BYTES]), BLOB + 1, vec![page()]),
            Err(FormatError::Unsealed)
        );
        assert_eq!(
            Root::new(Some([0; SALT_BYTES]), 0, vec![]),
            Err(FormatError::Unsealed)
        );
        assert_eq!(
            Root::new(None, u64::MAX, vec![page(); BLOB_BYTES / HASH_BYTES]),
            Err(FormatError::TooLong)
        );
    }

    #[test]
    fn bytes_that_are_no_root_are_refused() {
        let root = Root::new(Some([7; SALT_BYTES]), 100, vec![page()]).unwrap();
        let good = root.encode();
        assert_eq!(Root::decode(&good), Ok(root));
        for length in 0..good.len() {
            assert!(Root::decode(&good[..length]).is_err(), "{length} bytes");
        }
        let mut longer = good.clone();
        longer.push(0);
        assert!(Root::decode(&longer).is_err());
        let mut other = good;
        other[4] = 2;
        assert_eq!(Root::decode(&other), Err(FormatError::NotARoot));
        assert_eq!(
            Root::decode(&vec![0; BLOB_BYTES + 1]),
            Err(FormatError::TooLong)
        );
    }

    #[test]
    fn empty_open_content_is_a_root_alone() {
        let root = Root::new(None, 0, vec![]).unwrap();
        assert_eq!(root.parts(), 1);
        assert_eq!(root.part(1), None);
        assert_eq!(root.charge(), DISK_BLOCK);
    }

    #[test]
    fn a_name_reads_back_in_one_form_only() {
        let name = Hash::of(b"content");
        assert_eq!(Hash::parse(&name.to_string()), Some(name));
        assert_eq!(Hash::parse(&name.to_string().to_uppercase()), None);
        assert_eq!(Hash::parse("ab"), None);
        assert_eq!(Hash::parse(""), None);
    }
}
