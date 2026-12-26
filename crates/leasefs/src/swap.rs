//! Pages of `class = ephemeral-swap` devices, which hold guest memory.

use std::collections::BTreeMap;
use std::fmt;

use fabric_schema::tree::CAS_CHUNK_BYTES;
use fabric_traits::{FabricResult, swap_pages};

/// Swap pages by device and page number, held in the memory of the process only, so guest memory never reaches the disk in the clear.
#[derive(Default)]
pub struct SwapPages(BTreeMap<([u8; 16], u64), Vec<u8>>);

impl fmt::Debug for SwapPages {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SwapPages({} pages)", self.0.len())
    }
}

impl SwapPages {
    pub fn write(&mut self, device: [u8; 16], offset: u64, data: &[u8]) -> FabricResult<()> {
        let pages = swap_pages(offset, data.len() as u64)?;
        let written = pages.zip(data.chunks(CAS_CHUNK_BYTES));
        self.0
            .extend(written.map(|(page, bytes)| ((device, page), bytes.to_vec())));
        Ok(())
    }

    pub fn read(&self, device: [u8; 16], offset: u64, len: u64) -> FabricResult<Vec<u8>> {
        let mut out = Vec::new();
        for page in swap_pages(offset, len)? {
            match self.0.get(&(device, page)) {
                Some(bytes) => out.extend_from_slice(bytes),
                None => out.resize(out.len().saturating_add(CAS_CHUNK_BYTES), 0),
            }
        }
        Ok(out)
    }

    pub fn discard(&mut self, device: [u8; 16], offset: u64, len: u64) -> FabricResult<()> {
        let pages = swap_pages(offset, len)?;
        // Only the pages of the range are visited, since a caller discards small ranges of a large device.
        let held: Vec<_> = self
            .0
            .range((device, pages.start)..(device, pages.end))
            .map(|(key, _)| *key)
            .collect();
        for key in held {
            self.0.remove(&key);
        }
        Ok(())
    }
}
