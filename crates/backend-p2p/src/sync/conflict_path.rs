//! Conflict-copy path construction and device-id derivation helpers, split
//! out of `sync.rs` to keep that file under the source-length cap. Declared
//! from there via `mod conflict_path;`, so this is a child module of the
//! parent and the helpers are re-exported into the parent's namespace, keeping
//! `super::<helper>` resolution intact for sibling modules and tests.

use std::fmt::Write as _;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{FILE_TYPE_FILE, FileInfo, IndexEntry, Result, Version};

/// Build the conflict-copy path for `original`.
///
/// The conflict suffix is inserted before the file extension, so
/// `dir/report.txt` becomes `dir/report.conflict-<id>-<ts>.txt`. A leading
/// dot is treated as part of the stem rather than an extension separator, so
/// `.gitignore` becomes `.gitignore.conflict-<id>-<ts>` with no trailing
/// extension.
///
/// `content_id` identifies the losing version's content (see
/// [`conflict_content_id`]) and `timestamp` is its modified time, in Unix
/// seconds. Both depend only on the loser, so every node that preserves the
/// same loser builds the same path, and two different losers never share one.
pub(super) fn conflict_copy_path(original: &str, content_id: &str, timestamp: i64) -> String {
    let (parent, filename) = match original.rsplit_once('/') {
        Some((p, f)) => (Some(p), f),
        None => (None, original),
    };
    let (stem, ext) = split_filename(filename);
    let suffixed = if ext.is_empty() {
        format!("{stem}.conflict-{content_id}-{timestamp}")
    } else {
        format!("{stem}.conflict-{content_id}-{timestamp}.{ext}")
    };
    match parent {
        Some(p) => format!("{p}/{suffixed}"),
        None => suffixed,
    }
}

/// Split a filename into `(stem, extension)` on the LAST `.`. A leading
/// dot is treated as part of the stem (hidden-file convention), not as
/// an extension separator. An empty extension means there is no
/// extension to preserve.
pub(super) fn split_filename(filename: &str) -> (&str, &str) {
    // Skip the leading dot for the purposes of finding the extension
    // separator — `.gitignore` is a stem, not a stem + ext. `split_at`
    // panics on an out-of-bounds index; the `min(filename.len())` guard
    // makes the bound trivially in range and avoids the workspace's
    // `indexing_slicing` lint.
    let search_start = usize::from(filename.starts_with('.'));
    let (_, search_slice) = filename.split_at(search_start.min(filename.len()));
    search_slice.rfind('.').map_or((filename, ""), |rel_idx| {
        let abs_idx = search_start + rel_idx;
        let (stem, dot_ext) = filename.split_at(abs_idx);
        // Strip the leading '.' from the extension half. `dot_ext` is
        // non-empty (it starts with the `.` we just located via
        // `rfind`).
        let (_, ext) = dot_ext.split_at(1);
        (stem, ext)
    })
}

pub(super) fn entry_to_file_info(entry: &IndexEntry) -> Result<FileInfo> {
    let block_size = cascade_p2p::block::block_size_for_file(entry.size);
    let mut hashes = Vec::with_capacity(entry.block_hashes.len() / 32);
    for chunk in entry.block_hashes.chunks(32) {
        let mut h = [0u8; 32];
        if chunk.len() != 32 {
            anyhow::bail!("malformed block_hashes column: trailing partial hash");
        }
        h.copy_from_slice(chunk);
        hashes.push(h);
    }
    Ok(FileInfo {
        name: entry.path.clone(),
        file_type: FILE_TYPE_FILE,
        size: entry.size,
        modified: entry.modified,
        // The row's sequence in this index: each index numbers its own rows,
        // monotonically across upserts and tombstones, which is what
        // `FileInfo::sequence` carries (see its doc for the delta exchange).
        sequence: u64::try_from(entry.row_version).unwrap_or(0),
        block_size,
        deleted: entry.deleted,
        // The backend has no mid-write or permission-denied state for
        // an `IndexEntry` today, so locally-produced rows always emit
        // these flags as false. The receive path respects the wire
        // fields when peers set them.
        invalid: false,
        no_permissions: false,
        version: Version {
            counters: entry.version.clone(),
        },
        block_hashes: hashes,
    })
}

/// Identify a version's content for its conflict-copy name: the first
/// [`CONTENT_ID_BYTES`] bytes of the SHA-256 of its concatenated block
/// hashes, in lowercase hex.
pub(super) fn conflict_content_id(block_hashes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(block_hashes);
    let (head, _) = digest.as_slice().split_at(CONTENT_ID_BYTES);
    let mut id = String::with_capacity(CONTENT_ID_BYTES * 2);
    for byte in head {
        // Writing to a `String` cannot fail.
        let _ = write!(id, "{byte:02x}");
    }
    id
}

/// Bytes of content hash in a conflict-copy name: 48 bits, so two different
/// losers of one path in the same second sharing a name is negligible.
const CONTENT_ID_BYTES: usize = 6;

/// Derive this device's 64-bit short id from its persistent device id.
///
/// `DeviceIdentity::device_id` is a 52-character base32 SHA-256 of the
/// TLS certificate. Hashing again and folding to 8 bytes gives a
/// stable per-device u64 to use as the version vector entry key.
pub(super) fn derive_device_short_id(device_id: &str) -> u64 {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(device_id.as_bytes());
    // SHA-256 is always 32 bytes; take the first 8 via `chunks_exact`
    // so the slice access satisfies the workspace's `indexing_slicing`
    // lint without requiring an `#[allow]` escape.
    let (head, _) = digest.as_slice().split_at(8);
    let mut buf = [0u8; 8];
    buf.copy_from_slice(head);
    u64::from_be_bytes(buf)
}

/// Current wall-clock time as seconds since the Unix epoch.
pub(super) fn unix_timestamp_seconds() -> i64 {
    let now = SystemTime::now();
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // Saturating cast — wall-clock seconds within i64 range for ~292B
    // years; the only way to hit the ceiling is a malformed clock, in
    // which case the saturating value is still a valid (if odd) sibling
    // path stamp.
    i64::try_from(secs).unwrap_or(i64::MAX)
}
