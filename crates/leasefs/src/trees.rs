//! Directory snapshots of a [`LocalCasLeaseStore`]: [`MerkleTree`]s kept in `trees/`, whose files are chunks like any other.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use fabric_schema::lease::Digest32;
use fabric_schema::tree::{CAS_CHUNK_BYTES, MerkleTree, TreeFileEntry};
use fabric_traits::{FabricError, FabricResult, ReconcileReport};

use crate::{LocalCasLeaseStore, TEMPORARY_FILES, encode_hex, matches_filter, write_file_durable};

impl LocalCasLeaseStore {
    fn tree_path(&self, root: Digest32) -> PathBuf {
        self.root_dir
            .join("trees")
            .join(format!("{}.cbor", encode_hex(&root.0)))
    }

    pub(crate) fn has_tree(&self, root: Digest32) -> FabricResult<bool> {
        self.tree_path(root)
            .try_exists()
            .map_err(|e| FabricError::Transport(format!("look for tree: {e}")))
    }

    pub(crate) fn load_tree(&self, root: Digest32) -> FabricResult<MerkleTree> {
        let bytes = fs::read(self.tree_path(root)).map_err(|e| {
            FabricError::NotFound(format!("read tree {}: {e}", encode_hex(&root.0)))
        })?;
        if *blake3::hash(&bytes).as_bytes() != root.0 {
            return Err(FabricError::Denied(
                "stored tree failed BLAKE3 integrity verification".into(),
            ));
        }
        minicbor::decode(&bytes).map_err(|e| FabricError::Transport(format!("decode tree: {e}")))
    }

    pub(crate) fn store_tree(&self, tree: &MerkleTree) -> FabricResult<Digest32> {
        let (bytes, root) = tree.encode_with_root()?;
        if !self.has_tree(root)? {
            let name = format!("{}.cbor", encode_hex(&root.0));
            write_file_durable(&self.root_dir.join("trees"), &name, &bytes)?;
        }
        Ok(root)
    }

    /// Snapshots the regular files under `source`. A symbolic link counts as what it leads to, as in every other store, since the same directory must have the same root in all of them.
    pub(crate) fn ingest_directory(&self, source: &Path) -> FabricResult<Digest32> {
        if !source.is_dir() {
            return Err(FabricError::NotFound(format!(
                "directory {}",
                source.display()
            )));
        }
        let mut tree = MerkleTree::default();
        self.ingest_below(source, "", &mut Vec::new(), &mut tree)?;
        self.store_tree(&tree)
    }

    /// `entered` holds the real paths of the directories between the source and `dir`, which `dir` may not lead back to.
    fn ingest_below(
        &self,
        dir: &Path,
        prefix: &str,
        entered: &mut Vec<PathBuf>,
        tree: &mut MerkleTree,
    ) -> FabricResult<()> {
        let real = dir.canonicalize().map_err(|e| failed(dir, &e))?;
        if entered.contains(&real) {
            return Err(FabricError::InvalidState(format!(
                "{} links back to a directory it is in",
                dir.display()
            )));
        }
        entered.push(real);
        for entry in fs::read_dir(dir).map_err(|e| failed(dir, &e))? {
            let path = entry.map_err(|e| failed(dir, &e))?.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                return Err(FabricError::InvalidState(format!(
                    "the name of {} is not UTF-8, which a tree cannot hold",
                    path.display()
                )));
            };
            let relative = format!("{prefix}{name}");
            // Neither is true of a link that leads nowhere, a socket, a pipe or a device.
            if path.is_dir() {
                self.ingest_below(&path, &format!("{relative}/"), entered, tree)?;
            } else if path.is_file() {
                tree.files.insert(relative, self.ingest_file(&path)?);
            }
        }
        entered.pop();
        Ok(())
    }

    fn ingest_file(&self, path: &Path) -> FabricResult<TreeFileEntry> {
        let content = fs::read(path).map_err(|e| failed(path, &e))?;
        Ok(TreeFileEntry {
            size_bytes: content.len() as u64,
            executable: is_executable(path).map_err(|e| failed(path, &e))?,
            file_digest: Digest32(*blake3::hash(&content).as_bytes()),
            chunks: content
                .chunks(CAS_CHUNK_BYTES)
                .map(|chunk| self.write_chunk(chunk))
                .collect::<FabricResult<_>>()?,
        })
    }

    /// Replaces the directory `target` with the snapshot `root`, which is complete beside it before `target` is touched.
    pub(crate) fn materialise(&self, root: Digest32, target: &Path) -> FabricResult<()> {
        let tree = self.load_tree(root)?;
        let (Some(parent), Some(name)) = (target.parent(), target.file_name()) else {
            return Err(FabricError::InvalidState(format!(
                "{} is no directory that can be replaced",
                target.display()
            )));
        };
        let sequence = TEMPORARY_FILES.fetch_add(1, Ordering::Relaxed);
        let mut staged = name.to_owned();
        staged.push(format!(".{}.{sequence}.tmp", std::process::id()));
        let staged = parent.join(staged);

        let replaced = self.write_tree(&tree, &staged).and_then(|()| {
            if target.exists() {
                fs::remove_dir_all(target).map_err(|e| failed(target, &e))?;
            }
            fs::rename(&staged, target).map_err(|e| failed(target, &e))
        });
        if replaced.is_err() {
            // The failure is the one to report.
            let _ = fs::remove_dir_all(&staged);
        }
        replaced
    }

    fn write_tree(&self, tree: &MerkleTree, dir: &Path) -> FabricResult<()> {
        fs::create_dir_all(dir).map_err(|e| failed(dir, &e))?;
        for (relative, entry) in &tree.files {
            let path = dir.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| failed(parent, &e))?;
            }
            self.write_entry(entry, &path)?;
        }
        Ok(())
    }

    /// Writes the file `entry` to `path`, whose directory exists.
    pub(crate) fn write_entry(&self, entry: &TreeFileEntry, path: &Path) -> FabricResult<()> {
        let mut content = Vec::new();
        for chunk in &entry.chunks {
            content.extend(self.get_chunk_verified(*chunk)?);
        }
        fs::write(path, content).map_err(|e| failed(path, &e))?;
        if entry.executable {
            make_executable(path).map_err(|e| failed(path, &e))?;
        }
        Ok(())
    }

    /// Takes the files of `overlay` whose path passes the globs into `base`.
    pub(crate) fn reconcile_trees(
        &self,
        base: Digest32,
        overlay: Digest32,
        include_globs: &[String],
        exclude_globs: &[String],
    ) -> FabricResult<ReconcileReport> {
        let mut merged = self.load_tree(base)?;
        let mut merged_files = 0u64;
        for (path, entry) in self.load_tree(overlay)?.files {
            if matches_filter(&path, include_globs, exclude_globs) {
                merged.files.insert(path, entry);
                merged_files = merged_files.saturating_add(1);
            }
        }
        Ok(ReconcileReport {
            merged_files,
            conflicts_resolved: 0,
            new_cas_root: self.store_tree(&merged)?,
        })
    }
}

pub fn failed(path: &Path, error: &io::Error) -> FabricError {
    FabricError::Transport(format!("{}: {error}", path.display()))
}

#[cfg(unix)]
pub fn is_executable(path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(path)?.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // The Unix version reads the file's mode, which can fail.
pub const fn is_executable(_path: &Path) -> io::Result<bool> {
    Ok(false)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // The Unix version sets the file's mode, which can fail.
const fn make_executable(_path: &Path) -> io::Result<()> {
    Ok(())
}
