//! A file as content.

use crate::{
    content::{BLOB_BYTES, FormatError, Hash, Part, Root, TAG_BYTES, paged},
    holder::{HolderError, Parts},
    seal::{Cipher, ContentKey, NoRandomness, salt},
};
use async_trait::async_trait;
use std::{
    fs::File,
    io::{Read as _, Seek as _, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
};

/// Why a file could not be made into content.
#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error("the file cannot be read: {0}")]
    Read(#[from] std::io::Error),
    #[error(transparent)]
    Format(#[from] FormatError),
    #[error(transparent)]
    Random(#[from] NoRandomness),
    #[error("the file changed while it was read")]
    Changed,
}

struct Inner {
    path: PathBuf,
    cipher: Option<Cipher>,
    root: Root,
    pages: Vec<Vec<u8>>,
}

/// A file as content: its root and pages, with the chunks made from the file each time they are asked for, so nothing sealed or open is written anywhere.
#[derive(Clone)]
pub struct Packed(Arc<Inner>);

impl std::fmt::Debug for Packed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Packed")
            .field("path", &self.0.path)
            .field("root", &self.0.root)
            .finish_non_exhaustive()
    }
}

/// Fills a buffer of `size` bytes from `file`, or as much of it as the file still has.
fn read_up_to(file: &mut File, size: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::with_capacity(size);
    file.take(size as u64).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// How much of the file one chunk holds.
const fn plain_bytes(sealed: bool) -> usize {
    if sealed {
        BLOB_BYTES - TAG_BYTES
    } else {
        BLOB_BYTES
    }
}

impl Packed {
    /// Seals the file at `path` with `key`. It reads the whole file.
    ///
    /// # Errors
    ///
    /// [`PackError`].
    pub fn sealed(path: &Path, key: &ContentKey) -> Result<Self, PackError> {
        let salt = salt()?;
        Self::new(path, Some((Cipher::new(key, &salt), salt)))
    }

    /// The file at `path` as open content, which anyone it is given to can read. It reads the whole file.
    ///
    /// # Errors
    ///
    /// [`PackError`].
    pub(crate) fn open(path: &Path) -> Result<Self, PackError> {
        Self::new(path, None)
    }

    fn new(
        path: &Path,
        sealing: Option<(Cipher, [u8; crate::content::SALT_BYTES])>,
    ) -> Result<Self, PackError> {
        let (cipher, salt) = sealing.unzip();
        let mut file = File::open(path)?;
        let size = plain_bytes(cipher.is_some());
        let mut names = Vec::new();
        let mut length = 0_u64;
        let mut chunk = read_up_to(&mut file, size)?;
        // Sealed content has at least one chunk, whose tag says that there is nothing in it.
        while !chunk.is_empty() || (cipher.is_some() && names.is_empty()) {
            let next = read_up_to(&mut file, size)?;
            let stored = match &cipher {
                Some(cipher) => cipher.seal(names.len() as u64, next.is_empty(), &chunk),
                None => chunk,
            };
            length += stored.len() as u64;
            names.push(Hash::of(&stored));
            chunk = next;
        }
        let pages = paged(&names);
        let root = Root::new(
            salt,
            length,
            pages.iter().map(|page| Hash::of(page)).collect(),
        )?;
        Ok(Self(Arc::new(Inner {
            path: path.to_owned(),
            cipher,
            root,
            pages,
        })))
    }

    /// The name of the content.
    #[must_use]
    pub fn name(&self) -> Hash {
        Hash::of(&self.0.root.encode())
    }

    /// The content's root.
    #[must_use]
    pub fn root(&self) -> &Root {
        &self.0.root
    }

    /// Part `number`, or `None` when there is none.
    ///
    /// # Errors
    ///
    /// [`PackError`]. A file that was changed since it was packed is refused, since sealing other bytes at the same place would undo the sealing of both.
    pub(crate) fn part(&self, number: u64) -> Result<Option<Vec<u8>>, PackError> {
        let Inner {
            path,
            cipher,
            root,
            pages,
        } = &*self.0;
        let (index, page, slot) = match root.part(number) {
            None => return Ok(None),
            Some(Part::Root) => return Ok(Some(root.encode())),
            Some(Part::Page { index, .. }) => return Ok(pages.get(index).cloned()),
            Some(Part::Chunk {
                index, page, slot, ..
            }) => (index, page, slot),
        };
        let size = plain_bytes(cipher.is_some());
        let mut file = File::open(path)?;
        file.seek(SeekFrom::Start(index * size as u64))?;
        let chunk = read_up_to(&mut file, size)?;
        let stored = match cipher {
            Some(cipher) => cipher.seal(index, index + 1 == root.chunks(), &chunk),
            None => chunk,
        };
        let expected = usize::try_from(page - 1)
            .ok()
            .and_then(|page| pages.get(page))
            .and_then(|page| crate::content::name_in(page, slot));
        if expected != Some(Hash::of(&stored)) {
            return Err(PackError::Changed);
        }
        Ok(Some(stored))
    }
}

#[async_trait]
impl Parts for Packed {
    fn root(&self) -> &Root {
        self.root()
    }

    async fn part(&self, number: u64) -> Result<Vec<u8>, HolderError> {
        let packed = self.clone();
        tokio::task::spawn_blocking(move || packed.part(number))
            .await
            .map_err(|error| HolderError::Source(error.to_string()))?
            .map_err(|error| HolderError::Source(error.to_string()))?
            .ok_or(HolderError::NotHeld)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(bytes: &[u8]) -> tempfile::NamedTempFile {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), bytes).unwrap();
        file
    }

    #[test]
    fn the_same_file_sealed_twice_has_two_names_and_open_has_one() {
        let file = file(b"weights");
        let key = ContentKey::generate().unwrap();
        // A holder that has a copy of the file cannot tell whether that is what it was given.
        assert_ne!(
            Packed::sealed(file.path(), &key).unwrap().name(),
            Packed::sealed(file.path(), &key).unwrap().name()
        );
        assert_eq!(
            Packed::open(file.path()).unwrap().name(),
            Packed::open(file.path()).unwrap().name()
        );
    }

    #[test]
    fn a_file_changed_since_it_was_packed_is_not_sealed_again() {
        let file = file(b"before");
        let packed = Packed::sealed(file.path(), &ContentKey::generate().unwrap()).unwrap();
        let chunk = packed.root().chunk_part(0);
        assert!(packed.part(chunk).unwrap().is_some());
        std::fs::write(file.path(), b"after!").unwrap();
        assert!(matches!(packed.part(chunk), Err(PackError::Changed)));
    }

    #[test]
    fn content_of_every_length_near_a_chunk_has_the_parts_its_root_says() {
        for length in [
            0,
            1,
            BLOB_BYTES - TAG_BYTES,
            BLOB_BYTES - 1,
            BLOB_BYTES,
            BLOB_BYTES + 1,
        ] {
            let file = file(&vec![5; length]);
            let key = ContentKey::generate().unwrap();
            for packed in [
                Packed::sealed(file.path(), &key).unwrap(),
                Packed::open(file.path()).unwrap(),
            ] {
                for number in 0..packed.root().parts() {
                    let bytes = packed.part(number).unwrap().unwrap().len();
                    match packed.root().part(number).unwrap() {
                        Part::Root => {}
                        Part::Page { bytes: said, .. } | Part::Chunk { bytes: said, .. } => {
                            assert_eq!(bytes, said, "part {number} of {length} bytes");
                        }
                    }
                }
                assert!(packed.part(packed.root().parts()).unwrap().is_none());
            }
        }
    }
}
