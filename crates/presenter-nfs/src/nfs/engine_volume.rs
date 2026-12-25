//! The engine's tree of backends as a [`Volume`].

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, PoisonError};

use tokio::runtime::Handle;

use super::context::{NfsContext, tree_path};
use super::volume::{
    AttributeChange, Attributes, Space, Stability, Volume, VolumeError, VolumeResult, parent_path,
};
use super::write::{self, CreateMode, WriteError};

/// The free space of a backend that has no limit. A client keeps it in a signed 64-bit integer, and some add to it.
const UNLIMITED: u64 = 1 << 60;

/// Exports what [`NfsContext`] serves.
///
/// The engine stores a file only as a whole and returns once the backend has it, so every write is durable at once. It records neither the mode nor a time that a client sets.
///
/// The methods run futures on the current Tokio runtime, so call them on a thread that may block.
#[derive(Debug)]
pub struct EngineVolume {
    context: Arc<NfsContext>,
    writable: bool,
}

impl EngineVolume {
    #[must_use]
    pub const fn new(context: Arc<NfsContext>, writable: bool) -> Self {
        Self { context, writable }
    }

    /// Whether `path` is the root, a mount or a directory above a mount. The backends know nothing of these.
    fn is_mount_directory(&self, path: &str) -> bool {
        let path = tree_path(path);
        path.is_empty()
            || self
                .context
                .vfs()
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .children()
                .iter()
                .any(|(prefix, _)| prefix.starts_with(path))
    }

    /// Refuses to remove, move or replace a mount.
    fn check_not_mount(&self, path: &str) -> VolumeResult<()> {
        if self.is_mount_directory(path) {
            Err(VolumeError::Forbidden)
        } else {
            Ok(())
        }
    }

    fn require_directory(&self, path: &str) -> VolumeResult<()> {
        let parent = parent_path(path).ok_or(VolumeError::Invalid)?;
        if self.is_mount_directory(parent)
            || self
                .context
                .metadata_sync(parent)
                .map_err(|e| volume_error(&e))?
                .is_dir
        {
            Ok(())
        } else {
            Err(VolumeError::NotDirectory)
        }
    }

    fn split(path: &str) -> VolumeResult<(&str, &str)> {
        let parent = parent_path(path).ok_or(VolumeError::Invalid)?;
        let (_, name) = path.rsplit_once('/').ok_or(VolumeError::Invalid)?;
        Ok((parent, name))
    }
}

impl From<WriteError> for VolumeError {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Traversal | WriteError::Invalid => Self::Invalid,
            WriteError::NotFound => Self::NotFound,
            WriteError::Forbidden => Self::Forbidden,
            WriteError::Conflict => Self::Exists,
            WriteError::NoSpace => Self::NoSpace,
            WriteError::Io => Self::Io,
        }
    }
}

fn volume_error(error: &anyhow::Error) -> VolumeError {
    let category = VolumeError::from(WriteError::from_backend(error));
    if category == VolumeError::Io {
        // The client learns only that there was an I/O error.
        tracing::warn!(error = format!("{error:#}"), "NFS volume operation failed");
    }
    category
}

impl Volume for EngineVolume {
    fn writable(&self) -> bool {
        self.writable
    }

    fn space(&self) -> VolumeResult<Space> {
        let backend = {
            let tree = self
                .context
                .vfs()
                .read()
                .unwrap_or_else(PoisonError::into_inner);
            Arc::clone(tree.resolve(Path::new("")).0)
        };
        let quota = Handle::current()
            .block_on(backend.quota())
            .map_err(|e| volume_error(&e))?;
        let total = quota
            .as_ref()
            .and_then(|quota| quota.total)
            .unwrap_or(UNLIMITED);
        let free = quota.map_or(total, |quota| {
            quota
                .available
                .or_else(|| quota.used.map(|used| total.saturating_sub(used)))
                .unwrap_or(total)
        });
        Ok(Space { total, free })
    }

    fn attributes(&self, path: &str) -> VolumeResult<Attributes> {
        let entry = if self.is_mount_directory(path) {
            None
        } else {
            let entry = self
                .context
                .metadata_sync(path)
                .map_err(|e| volume_error(&e))?;
            if !entry.is_dir {
                let mut change = DefaultHasher::new();
                (&entry.size, &entry.mod_time, &entry.hash).hash(&mut change);
                return Ok(Attributes {
                    is_dir: false,
                    // A backend leaves the size unset for an object that has no bytes to read.
                    size: entry.size.unwrap_or(0),
                    executable: false,
                    change: change.finish(),
                    modified: entry.mod_time.map(Into::into),
                });
            }
            Some(entry)
        };
        // Not every backend gives a directory a time that moves with its entries, so the entries themselves tell whether it changed.
        let mut names = self.list(path)?;
        names.sort_unstable();
        let mut change = DefaultHasher::new();
        Hash::hash(&names, &mut change);
        Ok(Attributes {
            is_dir: true,
            size: 0,
            executable: true,
            change: change.finish(),
            modified: entry.and_then(|entry| entry.mod_time).map(Into::into),
        })
    }

    fn list(&self, path: &str) -> VolumeResult<Vec<String>> {
        let entries = self
            .context
            .list_dir_sync(path)
            .map_err(|e| volume_error(&e))?;
        Ok(entries.into_iter().map(|entry| entry.name).collect())
    }

    fn read(&self, path: &str, offset: u64, len: u32) -> VolumeResult<Vec<u8>> {
        let (backend, relative) = write::resolve(&self.context, path);
        Handle::current()
            .block_on(async {
                let entry = backend.metadata(&relative).await?;
                backend.read_range(&entry, offset, len).await
            })
            .map_err(|e| volume_error(&e))
    }

    fn write(
        &self,
        path: &str,
        offset: u64,
        data: &[u8],
        _durable: bool,
    ) -> VolumeResult<Stability> {
        write::write_existing_file(&self.context, path, offset, data)?;
        Ok(Stability::Durable)
    }

    fn commit(&self, _path: &str) -> VolumeResult<()> {
        Ok(())
    }

    fn create_file(&self, path: &str) -> VolumeResult<()> {
        self.require_directory(path)?;
        let (parent, name) = Self::split(path)?;
        write::create_file(&self.context, parent, name, CreateMode::Guarded)?;
        Ok(())
    }

    fn create_dir(&self, path: &str) -> VolumeResult<()> {
        self.require_directory(path)?;
        // A backend may accept a directory that exists.
        match self.attributes(path) {
            Err(VolumeError::NotFound) => {}
            Err(error) => return Err(error),
            Ok(_) => return Err(VolumeError::Exists),
        }
        let (parent, name) = Self::split(path)?;
        write::make_dir(&self.context, parent, name)?;
        Ok(())
    }

    fn set_attributes(&self, path: &str, change: &AttributeChange) -> VolumeResult<()> {
        if let Some(size) = change.size {
            write::truncate_file(&self.context, path, size)?;
        }
        Ok(())
    }

    fn remove(&self, path: &str) -> VolumeResult<()> {
        self.check_not_mount(path)?;
        let attributes = self.attributes(path)?;
        // Some backends delete a directory with everything in it.
        if attributes.is_dir && !self.list(path)?.is_empty() {
            return Err(VolumeError::NotEmpty);
        }
        let (parent, name) = Self::split(path)?;
        write::remove_any(&self.context, parent, name)?;
        Ok(())
    }

    fn rename(&self, from: &str, to: &str) -> VolumeResult<()> {
        self.check_not_mount(from)?;
        self.check_not_mount(to)?;
        let (from_parent, from_name) = Self::split(from)?;
        let (to_parent, to_name) = Self::split(to)?;
        write::rename_entry(&self.context, from_parent, from_name, to_parent, to_name)?;
        Ok(())
    }
}
