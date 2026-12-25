//! XDR (RFC 4506) for `NFSv4`.

/// The arguments cannot be decoded: `NFS4ERR_BADXDR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadXdr;

/// Decodes arguments from the front of a buffer.
#[derive(Debug, Clone, Copy)]
pub struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    #[must_use]
    pub const fn new(data: &'a [u8]) -> Self {
        Self { rest: data }
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    /// What is left to decode.
    #[must_use]
    pub const fn rest(&self) -> &'a [u8] {
        self.rest
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], BadXdr> {
        let (head, tail) = self.rest.split_at_checked(len).ok_or(BadXdr)?;
        self.rest = tail;
        Ok(head)
    }

    /// Fixed-length opaque data whose length is a multiple of four, so that it has no padding.
    pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N], BadXdr> {
        self.take(N)?.try_into().map_err(|_| BadXdr)
    }

    pub fn u32(&mut self) -> Result<u32, BadXdr> {
        self.fixed().map(u32::from_be_bytes)
    }

    pub fn u64(&mut self) -> Result<u64, BadXdr> {
        self.fixed().map(u64::from_be_bytes)
    }

    pub fn bool(&mut self) -> Result<bool, BadXdr> {
        match self.u32()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(BadXdr),
        }
    }

    pub fn opaque(&mut self) -> Result<&'a [u8], BadXdr> {
        let len = usize::try_from(self.u32()?).map_err(|_| BadXdr)?;
        let data = self.take(len)?;
        self.take(len.next_multiple_of(4) - len)?;
        Ok(data)
    }

    /// The numbers of the bits that a `bitmap4` sets, in ascending order.
    pub fn bitmap(&mut self) -> Result<Vec<u32>, BadXdr> {
        let words = self.u32()?;
        let mut bits = Vec::new();
        for word_index in 0..words {
            let word = self.u32()?;
            let first = word_index.checked_mul(32).ok_or(BadXdr)?;
            bits.extend(
                (0..32)
                    .filter(|bit| word >> bit & 1 == 1)
                    .map(|bit| first + bit),
            );
        }
        Ok(bits)
    }
}

pub fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub fn put_bool(out: &mut Vec<u8>, value: bool) {
    put_u32(out, u32::from(value));
}

pub fn put_opaque(out: &mut Vec<u8>, data: &[u8]) {
    // A message is far shorter than 4 GiB: the server caps both what it reads and what it returns.
    put_u32(out, u32::try_from(data.len()).unwrap_or(u32::MAX));
    out.extend_from_slice(data);
    out.resize(out.len() + data.len().next_multiple_of(4) - data.len(), 0);
}

/// Encodes a `bitmap4` that sets `bits`.
pub fn put_bitmap(out: &mut Vec<u8>, bits: &[u32]) {
    let words = bits.iter().max().map_or(0, |last| last / 32 + 1);
    put_u32(out, words);
    for index in 0..words {
        let word = bits
            .iter()
            .filter(|bit| **bit / 32 == index)
            .fold(0, |word, bit| word | 1 << (bit % 32));
        put_u32(out, word);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bitmap_has_the_wire_form_of_rfc_7530() {
        // Type (1) and size (4) are in the first word, mode (33) in the second.
        let mut out = Vec::new();
        put_bitmap(&mut out, &[1, 4, 33]);
        assert_eq!(out, [0, 0, 0, 2, 0, 0, 0, 0x12, 0, 0, 0, 2]);
        assert_eq!(Reader::new(&out).bitmap(), Ok(vec![1, 4, 33]));
        let mut none = Vec::new();
        put_bitmap(&mut none, &[]);
        assert_eq!(none, [0; 4]);
    }

    #[test]
    fn opaque_data_is_padded_to_four_bytes() {
        let mut out = Vec::new();
        put_opaque(&mut out, b"hello");
        assert_eq!(out, *b"\0\0\0\x05hello\0\0\0");
        let mut reader = Reader::new(&out);
        assert_eq!(reader.opaque(), Ok(&b"hello"[..]));
        assert!(reader.is_empty());
    }

    #[test]
    fn truncated_arguments_are_an_error() {
        assert_eq!(Reader::new(&[0, 0, 0]).u32(), Err(BadXdr));
        assert_eq!(Reader::new(&[0, 0, 0, 9, 1]).opaque(), Err(BadXdr));
        assert_eq!(Reader::new(b"\0\0\0\x05hello").opaque(), Err(BadXdr));
        assert_eq!(Reader::new(&[0xff; 8]).bitmap(), Err(BadXdr));
    }
}
