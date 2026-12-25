//! Filehandles: which file each one names, wherever renames have moved it.

use std::collections::{BTreeMap, HashMap};
use std::ops::Bound;

use super::codec::{Reader, put_u64};
use super::proto::{NFS4ERR_BADHANDLE, NFS4ERR_STALE};

/// Identifies a file for as long as the server runs, and is its `fileid`.
pub type FileId = u64;

pub const ROOT: FileId = 1;

/// The files that clients have been told about.
///
/// A handle holds a number and not the path, because a path may be longer than a handle can be and because a file keeps its handle when it is renamed.
#[derive(Debug)]
pub struct FileTable {
    instance: u64,
    next: FileId,
    by_path: BTreeMap<String, FileId>,
    files: HashMap<FileId, FileRecord>,
}

#[derive(Debug)]
struct FileRecord {
    path: String,
    /// How often this server has changed the file, or the entries of the directory.
    generation: u64,
    /// The verifier of the exclusive OPEN that created the file.
    create_verifier: Option<[u8; 8]>,
}

impl FileTable {
    /// `instance` tells the handles of this server from those of an earlier one.
    #[must_use]
    pub fn new(instance: u64) -> Self {
        let mut table = Self {
            instance,
            next: ROOT,
            by_path: BTreeMap::new(),
            files: HashMap::new(),
        };
        table.id("/");
        table
    }

    /// The id of the file at `path`, which is new when the path is.
    pub fn id(&mut self, path: &str) -> FileId {
        if let Some(id) = self.by_path.get(path) {
            return *id;
        }
        let id = self.next;
        self.next += 1;
        self.by_path.insert(path.to_owned(), id);
        self.files.insert(
            id,
            FileRecord {
                path: path.to_owned(),
                generation: 0,
                create_verifier: None,
            },
        );
        id
    }

    /// The path of a file, unless it was removed.
    #[must_use]
    pub fn path(&self, id: FileId) -> Option<&str> {
        self.files.get(&id).map(|file| file.path.as_str())
    }

    #[must_use]
    pub fn handle(&self, id: FileId) -> Vec<u8> {
        let mut handle = Vec::new();
        put_u64(&mut handle, self.instance);
        put_u64(&mut handle, id);
        handle
    }

    /// The file that a handle names, or the status that refuses it.
    pub fn resolve(&self, handle: &[u8]) -> Result<FileId, u32> {
        let mut reader = Reader::new(handle);
        let instance = reader.u64().map_err(|_| NFS4ERR_BADHANDLE)?;
        let id = reader.u64().map_err(|_| NFS4ERR_BADHANDLE)?;
        if !reader.is_empty() {
            return Err(NFS4ERR_BADHANDLE);
        }
        if instance == self.instance && self.files.contains_key(&id) {
            Ok(id)
        } else {
            Err(NFS4ERR_STALE)
        }
    }

    /// Forgets the file at `path` and everything below it, and returns what it forgot.
    pub fn removed(&mut self, path: &str) -> Vec<FileId> {
        let mut gone = Vec::new();
        for path in self.paths_from(path) {
            if let Some(id) = self.by_path.remove(&path) {
                self.files.remove(&id);
                gone.push(id);
            }
        }
        gone
    }

    /// Moves the handles below `from` to `to`, and returns the files that were at `to` before.
    pub fn renamed(&mut self, from: &str, to: &str) -> Vec<FileId> {
        let replaced = self.removed(to);
        for old in self.paths_from(from) {
            let Some(id) = self.by_path.remove(&old) else {
                continue;
            };
            let Some(below) = old.strip_prefix(from) else {
                continue;
            };
            let new = format!("{to}{below}");
            if let Some(file) = self.files.get_mut(&id) {
                file.path.clone_from(&new);
            }
            self.by_path.insert(new, id);
        }
        replaced
    }

    /// `path` and the known paths below it.
    fn paths_from(&self, path: &str) -> Vec<String> {
        let below = format!("{path}/");
        let mut paths: Vec<String> = self
            .by_path
            .range::<str, _>((Bound::Included(below.as_str()), Bound::Unbounded))
            .map(|(known, _)| known)
            .take_while(|known| known.starts_with(&below))
            .cloned()
            .collect();
        paths.push(path.to_owned());
        paths
    }

    #[must_use]
    pub fn generation(&self, id: FileId) -> u64 {
        self.files.get(&id).map_or(0, |file| file.generation)
    }

    pub fn changed(&mut self, id: FileId) {
        if let Some(file) = self.files.get_mut(&id) {
            file.generation += 1;
        }
    }

    #[must_use]
    pub fn create_verifier(&self, id: FileId) -> Option<[u8; 8]> {
        self.files.get(&id)?.create_verifier
    }

    pub fn created_exclusively(&mut self, id: FileId, verifier: [u8; 8]) {
        if let Some(file) = self.files.get_mut(&id) {
            file.create_verifier = Some(verifier);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_follows_the_file_and_everything_below_it_through_a_rename() {
        let mut table = FileTable::new(7);
        let (dir, file) = (table.id("/a"), table.id("/a/f"));
        let (sibling, target) = (table.id("/ab"), table.id("/c"));
        let handles = [dir, file, sibling, target].map(|id| table.handle(id));

        table.renamed("/a", "/c");

        assert_eq!(table.resolve(&handles[0]), Ok(dir));
        assert_eq!(table.path(dir), Some("/c"));
        assert_eq!(table.path(file), Some("/c/f"));
        assert_eq!(table.path(sibling), Some("/ab"));
        assert_eq!(table.resolve(&handles[3]), Err(NFS4ERR_STALE));
        assert_ne!(table.id("/a"), dir);
    }

    #[test]
    fn a_file_created_where_another_was_removed_has_another_handle() {
        let mut table = FileTable::new(7);
        let first = table.id("/f");
        let handle = table.handle(first);
        table.removed("/f");
        assert_eq!(table.resolve(&handle), Err(NFS4ERR_STALE));
        assert_ne!(table.id("/f"), first);
    }

    #[test]
    fn a_handle_of_another_instance_is_stale_and_one_of_another_form_is_bad() {
        let handle = FileTable::new(1).handle(ROOT);
        assert_eq!(FileTable::new(2).resolve(&handle), Err(NFS4ERR_STALE));
        assert_eq!(FileTable::new(1).resolve(b"/"), Err(NFS4ERR_BADHANDLE));
    }
}
