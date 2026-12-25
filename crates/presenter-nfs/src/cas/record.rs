//! How a volume is kept in the store: a tree of records, each named by the digest of its content, so that a commit stores only what changed and the directories above it.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fabric_schema::lease::Digest32;
use fabric_schema::tree::CAS_CHUNK_BYTES;
use fabric_traits::{CasLeaseStore, FabricError, FabricResult};
use minicbor::{Decode, Encode};

const DIGEST_BYTES: usize = 32;

/// Bytes of any length in the store. More than one chunk is named by a blob of the digests of its chunks, and so on until one chunk is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct Blob {
    #[n(1)]
    top: Digest32,
    #[n(2)]
    length: u64,
}

impl Blob {
    pub const ENCODED_BYTES: usize = DIGEST_BYTES + 8;

    /// The form that a commit writes as an extent, which has the same length for every blob.
    pub fn to_bytes(self) -> Vec<u8> {
        [&self.top.0[..], &self.length.to_be_bytes()].concat()
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (top, length) = bytes.split_first_chunk::<DIGEST_BYTES>()?;
        Some(Self {
            top: Digest32(*top),
            length: u64::from_be_bytes(length.try_into().ok()?),
        })
    }

    pub async fn store(store: &dyn CasLeaseStore, data: &[u8]) -> FabricResult<Self> {
        let mut level = digests_of(store, data).await?;
        while level.len() > 1 {
            level = digests_of(store, &joined(&level)).await?;
        }
        let top = match level.first() {
            Some(top) => *top,
            None => store.put_chunk(&[]).await?,
        };
        Ok(Self {
            top,
            length: data.len() as u64,
        })
    }

    pub async fn load(self, store: &dyn CasLeaseStore) -> FabricResult<Vec<u8>> {
        let length = usize::try_from(self.length).map_err(|_| corrupt("a record is too long"))?;
        // The sizes of the levels above the data, of which the last is the first to load.
        let mut levels = Vec::new();
        let mut size = length;
        while size > CAS_CHUNK_BYTES {
            levels.push(size);
            size = size.div_ceil(CAS_CHUNK_BYTES) * DIGEST_BYTES;
        }
        let mut data = store.get_chunk(self.top).await?;
        for size in levels.into_iter().rev() {
            data = load_chunks(store, &split_digests(&data)?).await?;
            if data.len() != size {
                return Err(corrupt("a record has another length than its name says"));
            }
        }
        if data.len() == length {
            Ok(data)
        } else {
            Err(corrupt("a record has another length than its name says"))
        }
    }
}

async fn digests_of(store: &dyn CasLeaseStore, data: &[u8]) -> FabricResult<Vec<Digest32>> {
    let mut digests = Vec::new();
    for chunk in data.chunks(CAS_CHUNK_BYTES) {
        digests.push(store.put_chunk(chunk).await?);
    }
    Ok(digests)
}

pub async fn load_chunks(store: &dyn CasLeaseStore, digests: &[Digest32]) -> FabricResult<Vec<u8>> {
    let mut data = Vec::new();
    for digest in digests {
        data.extend_from_slice(&store.get_chunk(*digest).await?);
    }
    Ok(data)
}

pub fn joined(digests: &[Digest32]) -> Vec<u8> {
    digests.iter().flat_map(|digest| digest.0).collect()
}

pub fn split_digests(data: &[u8]) -> FabricResult<Vec<Digest32>> {
    let (digests, rest) = data.as_chunks::<DIGEST_BYTES>();
    if rest.is_empty() {
        Ok(digests.iter().copied().map(Digest32).collect())
    } else {
        Err(corrupt("a list of digests ends in the middle of one"))
    }
}

pub fn corrupt(what: &str) -> FabricError {
    FabricError::InvalidState(format!("corrupt volume: {what}"))
}

/// A time as whole seconds from the epoch, rounded down, and the nanoseconds after them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct Timestamp {
    #[n(1)]
    seconds: i64,
    #[n(2)]
    nanoseconds: u32,
}

impl From<SystemTime> for Timestamp {
    fn from(time: SystemTime) -> Self {
        let signed = |duration: Duration| i64::try_from(duration.as_secs()).unwrap_or(i64::MAX);
        match time.duration_since(UNIX_EPOCH) {
            Ok(after) => Self {
                seconds: signed(after),
                nanoseconds: after.subsec_nanos(),
            },
            Err(before) => {
                let before = before.duration();
                match before.subsec_nanos() {
                    0 => Self {
                        seconds: -signed(before),
                        nanoseconds: 0,
                    },
                    nanoseconds => Self {
                        seconds: -signed(before) - 1,
                        nanoseconds: 1_000_000_000 - nanoseconds,
                    },
                }
            }
        }
    }
}

impl From<Timestamp> for SystemTime {
    fn from(time: Timestamp) -> Self {
        let whole = Duration::from_secs(time.seconds.unsigned_abs());
        let seconds = if time.seconds < 0 {
            UNIX_EPOCH - whole
        } else {
            UNIX_EPOCH + whole
        };
        seconds + Duration::from_nanos(u64::from(time.nanoseconds))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
pub struct FileRecord {
    #[n(1)]
    pub size: u64,
    #[n(2)]
    pub executable: bool,
    #[n(3)]
    pub modified: Timestamp,
    /// The digests of the chunks of the content, one after the other.
    #[n(4)]
    pub chunks: Blob,
}

/// An entry of a directory, whose record is the map of its names to these.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
pub enum EntryRecord {
    #[n(0)]
    File(#[n(0)] FileRecord),
    #[n(1)]
    Directory(#[n(0)] Blob),
}

pub type DirectoryRecord = BTreeMap<String, EntryRecord>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_survives_its_record() {
        for time in [
            UNIX_EPOCH,
            UNIX_EPOCH + Duration::new(1_700_000_000, 999_999_999),
            UNIX_EPOCH - Duration::new(3, 1),
            UNIX_EPOCH - Duration::new(3, 0),
        ] {
            assert_eq!(SystemTime::from(Timestamp::from(time)), time);
        }
    }

    #[tokio::test]
    async fn a_blob_of_any_length_is_loaded_as_it_was_stored() {
        let directory = tempfile::tempdir().unwrap();
        let store = cascade_leasefs::LocalCasLeaseStore::open(
            directory.path(),
            fabric_schema::clock::LeaseTimingPolicy::default(),
        )
        .unwrap();
        // One chunk holds the digests of 128 chunks, so the last length has three levels.
        for length in [0, 1, 4096, 4097, 128 * 4096, 128 * 4096 + 1, 200 * 4096] {
            let data: Vec<u8> = (0_u32..).flat_map(u32::to_be_bytes).take(length).collect();
            let blob = Blob::store(&store, &data).await.unwrap();
            assert_eq!(Blob::from_bytes(&blob.to_bytes()), Some(blob));
            assert_eq!(blob.to_bytes().len(), Blob::ENCODED_BYTES);
            assert_eq!(blob.load(&store).await.unwrap(), data, "{length} bytes");
        }
    }
}
