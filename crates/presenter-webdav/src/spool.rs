//! Temporary files in the cache directory: the one a `PUT` body is received into, and the one a cache entry is written through before it is renamed into place.
//!
//! Both are named alike and removed when dropped, so the start-up sweep clears whatever a killed process left of either.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use axum::body::{Body, HttpBody as _};
use axum::http::StatusCode;
use cascade_engine::content::ContentSource;
use tokio::io::{AsyncReadExt as _, AsyncSeekExt as _, AsyncWriteExt as _, BufWriter};

/// File-name prefix of a temporary file still being written or read.
pub const PARTIAL_CACHE_PREFIX: &str = ".partial-";

/// Remove `path`, logging any failure other than the file already being gone.
pub fn remove_cache_file(path: &Path) {
    if let Err(error) = std::fs::remove_file(path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::error!(%error, path = %path.display(), "could not remove a cache file");
    }
}

/// A temporary cache file that is removed when dropped, so a write that fails or is abandoned (its request dropped when the client disconnects) leaves nothing behind.
#[derive(Debug)]
pub struct PartialCacheFile {
    path: PathBuf,
}

impl PartialCacheFile {
    /// Create an empty temporary file in `dir`, open for reading and writing.
    ///
    /// Synchronous, so a caller dropped at any later await point has a file for the guard to remove: a creation handed to the blocking pool would finish after the drop and leave the file behind.
    ///
    /// # Errors
    ///
    /// Any I/O error creating the file.
    pub fn create_in(dir: &Path) -> std::io::Result<(Self, std::fs::File)> {
        use std::hash::BuildHasher as _;

        // The process id lets the start-up sweep tell whether the writer has ended. The random part keeps the name distinct from any other writer's, including a process with the same id in another pid namespace, and `create_new` refuses a name that exists rather than truncating another writer's file.
        static NEXT_WRITE: AtomicU64 = AtomicU64::new(0);
        let random = std::collections::hash_map::RandomState::new()
            .hash_one(NEXT_WRITE.fetch_add(1, Ordering::Relaxed));
        let path = dir.join(format!(
            "{PARTIAL_CACHE_PREFIX}{}-{random:016x}",
            std::process::id()
        ));
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)?;
        Ok((Self { path }, file))
    }

    /// Rename the file to `target`, replacing what is there. The file is removed if the rename fails.
    ///
    /// # Errors
    ///
    /// Any I/O error renaming.
    pub async fn rename_to(self, target: &Path) -> std::io::Result<()> {
        // Once renamed, nothing is left at this path for the guard to remove.
        tokio::fs::rename(&self.path, target).await
    }
}

impl Drop for PartialCacheFile {
    fn drop(&mut self) {
        remove_cache_file(&self.path);
    }
}

/// A `PUT` body received into a temporary file, read back by the backend a piece at a time.
#[derive(Debug)]
pub struct SpooledBody {
    // Declared before `partial` so the handle is closed before the file is removed, which Windows requires.
    file: tokio::sync::Mutex<tokio::fs::File>,
    partial: PartialCacheFile,
    len: u64,
}

impl SpooledBody {
    /// Make the body the cache entry at `cache_path`, without copying it.
    ///
    /// # Errors
    ///
    /// Any I/O error renaming; the temporary file is then removed.
    pub async fn into_cache_entry(self, cache_path: &Path) -> std::io::Result<()> {
        // Windows refuses to rename a file that is open.
        drop(self.file);
        self.partial.rename_to(cache_path).await
    }
}

#[async_trait]
impl ContentSource for SpooledBody {
    fn len(&self) -> u64 {
        self.len
    }

    async fn read_exact_at(&self, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        let mut file = self.file.lock().await;
        file.seek(std::io::SeekFrom::Start(offset)).await?;
        file.read_exact(buf).await?;
        Ok(())
    }
}

/// Most bytes of a body gathered before they are written to the temporary file.
const WRITE_BUFFER: usize = 256 * 1024;

/// How much of a `PUT` body refused as larger than `limit` is read before answering: twice the limit, so a body somewhat over it is read to its end, while a much larger one is cut off rather than read in full.
const fn refused_body_read_limit(limit: usize) -> u64 {
    (limit as u64).saturating_mul(2)
}

/// The status for a failure to store a body: the client can act on a full disk.
fn storage_status(error: &std::io::Error) -> StatusCode {
    tracing::error!(%error, "could not write the PUT body to the cache directory");
    if error.kind() == std::io::ErrorKind::StorageFull {
        StatusCode::INSUFFICIENT_STORAGE
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    }
}

/// Receive a `PUT` body of at most `limit` bytes into a temporary file in `dir`, holding only the frame in hand and the write buffer however long the body is.
///
/// # Errors
///
/// Returns the status to answer with: `413` when the body is larger than `limit`, `400` when it cannot be read to its end, `507` when the directory's disk is full and `500` for any other failure to write it. No file is left behind on any of them. A body refused as too large is read on and discarded up to [`refused_body_read_limit`] bytes in all, so a client that has finished sending receives the `413`: answering before the body is read leaves unread bytes when the connection closes, which some clients (on Windows) see as a reset instead of the response. A declared length past that is refused without reading the body.
pub async fn spool_put_body(
    mut body: Body,
    limit: usize,
    dir: &Path,
) -> Result<SpooledBody, StatusCode> {
    use http_body_util::BodyExt as _;

    let read_limit = refused_body_read_limit(limit);
    let declared = body.size_hint().lower();
    if declared > read_limit {
        tracing::warn!(limit, "PUT body declares more bytes than the limit");
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let mut spool = if declared > limit as u64 {
        None
    } else {
        tokio::fs::create_dir_all(dir)
            .await
            .map_err(|error| storage_status(&error))?;
        let (partial, file) =
            PartialCacheFile::create_in(dir).map_err(|error| storage_status(&error))?;
        Some((
            BufWriter::with_capacity(WRITE_BUFFER, tokio::fs::File::from_std(file)),
            partial,
        ))
    };
    let mut length = 0_u64;
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|error| {
            tracing::warn!(%error, limit, "could not read the PUT body");
            StatusCode::BAD_REQUEST
        })?;
        let Ok(data) = frame.into_data() else {
            continue; // Trailers carry no content.
        };
        length = length.saturating_add(data.len() as u64);
        if length > read_limit {
            tracing::warn!(
                limit,
                "PUT body is larger than the limit; closing without reading the rest"
            );
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        if length > limit as u64 {
            // Over the limit: the rest is read only to be discarded.
            spool = None;
        } else if let Some((writer, _)) = spool.as_mut() {
            writer
                .write_all(&data)
                .await
                .map_err(|error| storage_status(&error))?;
        }
    }
    let Some((mut writer, partial)) = spool else {
        tracing::warn!(limit, "PUT body is larger than the limit");
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    };
    writer
        .flush()
        .await
        .map_err(|error| storage_status(&error))?;
    Ok(SpooledBody {
        file: tokio::sync::Mutex::new(writer.into_inner()),
        partial,
        len: length,
    })
}
