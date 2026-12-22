//! The content a write stores, held in memory or read a piece at a time.
//!
//! A writer whose content is too large to hold (a presenter that has spooled an upload to disk) gives a [`ContentSource`]; a backend that stores content in pieces then holds one piece at a time, and only a store that takes one whole object calls [`Content::to_bytes`].

use std::borrow::Cow;
use std::fmt;
use std::io;

use async_trait::async_trait;

/// Content read by position. Every read of one source returns the same bytes, so a write that has to read it twice (a conflict copy, a second durability target) stores the same content.
#[async_trait]
pub trait ContentSource: fmt::Debug + Send + Sync {
    /// The content's length in bytes.
    fn len(&self) -> u64;

    /// Whether the content is empty.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Fill the whole of `buf` with the content starting at `offset`.
    ///
    /// # Errors
    ///
    /// Any I/O error, including [`io::ErrorKind::UnexpectedEof`] when the content ends before `buf` is full.
    async fn read_exact_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()>;
}

/// The whole new content of a write.
#[derive(Debug, Clone, Copy)]
pub enum Content<'a> {
    /// Held in memory.
    Bytes(&'a [u8]),
    /// Read from a source as it is stored.
    Source(&'a dyn ContentSource),
}

impl<'a> From<&'a [u8]> for Content<'a> {
    fn from(bytes: &'a [u8]) -> Self {
        Self::Bytes(bytes)
    }
}

impl<'a> Content<'a> {
    /// The content's length in bytes.
    #[must_use]
    pub fn len(self) -> u64 {
        match self {
            Self::Bytes(bytes) => bytes.len() as u64,
            Self::Source(source) => source.len(),
        }
    }

    /// Whether the content is empty.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The bytes from `offset`, at most `max` of them and fewer only where the content ends; empty at or past the end. Bytes held in memory are borrowed; a source is read into `buf`, which a caller walking the content reuses so that it holds one piece.
    ///
    /// # Errors
    ///
    /// Any I/O error of the source.
    pub async fn piece<'b>(
        self,
        offset: u64,
        max: usize,
        buf: &'b mut Vec<u8>,
    ) -> io::Result<&'b [u8]>
    where
        'a: 'b,
    {
        let remaining = self.len().saturating_sub(offset);
        // The smaller of the two always fits `usize`, being at most `max`.
        let length = usize::try_from(remaining).map_or(max, |remaining| remaining.min(max));
        match self {
            Self::Bytes(bytes) => {
                let start = usize::try_from(offset).map_or(bytes.len(), |o| o.min(bytes.len()));
                Ok(bytes.get(start..start + length).unwrap_or_default())
            }
            Self::Source(source) => {
                buf.resize(length, 0);
                if length > 0 {
                    source.read_exact_at(offset, buf).await?;
                }
                Ok(buf)
            }
        }
    }

    /// The whole content at once, for a store that takes one object or a file read in full (a `.cascade` file). Reading a source this way holds all of it.
    ///
    /// # Errors
    ///
    /// Any I/O error of the source, or [`io::ErrorKind::OutOfMemory`] when the content is longer than this platform can address.
    pub async fn to_bytes(self) -> io::Result<Cow<'a, [u8]>> {
        match self {
            Self::Bytes(bytes) => Ok(Cow::Borrowed(bytes)),
            Self::Source(source) => {
                let length = usize::try_from(source.len())
                    .map_err(|_| io::Error::from(io::ErrorKind::OutOfMemory))?;
                let mut bytes = vec![0; length];
                source.read_exact_at(0, &mut bytes).await?;
                Ok(Cow::Owned(bytes))
            }
        }
    }
}

#[cfg(test)]
#[path = "content_tests.rs"]
mod tests;
