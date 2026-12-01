//! Copying, moving and deleting whole trees through the [`Backend`] trait.
//!
//! [`Backend::delete`] removes one file or one empty directory, and
//! [`Backend::move_entry`] works within a single backend, so anything that
//! copies or moves between backends, or removes a directory with its
//! contents, goes through these functions. They never write a directory as a
//! file, refuse to replace a file with a directory or the reverse, and delete
//! a move's source only once every item has been copied and verified.

use std::path::{Path, PathBuf};

use crate::backend::{Backend, BackendError};
use crate::types::{FileEntry, FileId};

/// Whether `err` is a backend's report that its target does not exist.
#[must_use]
pub fn is_not_found(err: &anyhow::Error) -> bool {
    matches!(
        err.downcast_ref::<BackendError>(),
        Some(BackendError::NotFound(_))
    )
}

/// Keep one entry per name from a directory listing.
///
/// A backend may list several entries under one name (Google Drive allows
/// it); a path can name only one. The entry kept is the one with the smallest
/// [`crate::types::ItemId`], a rule that does not depend on listing order, so
/// every caller that turns a name into an entry picks the same one.
pub fn keep_one_per_name(children: &mut Vec<FileEntry>) {
    children.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.0.cmp(&b.id.0)));
    children.dedup_by(|later, kept| later.name == kept.name);
}

/// Look up `path` on `backend`, mapping "not found" to `None` and passing
/// every other failure through.
async fn existing(backend: &dyn Backend, path: &Path) -> anyhow::Result<Option<FileEntry>> {
    match backend.metadata(path).await {
        Ok(entry) => Ok(Some(entry)),
        Err(err) if is_not_found(&err) => Ok(None),
        Err(err) => Err(err),
    }
}

/// The [`FileId`] of the directory that will hold `path` on `backend`.
///
/// # Errors
///
/// Fails when the parent cannot be resolved or is not a directory.
pub async fn parent_file_id(backend: &dyn Backend, path: &Path) -> anyhow::Result<FileId> {
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let entry = if parent.as_os_str().is_empty() {
        backend.metadata(Path::new("/")).await?
    } else {
        backend.metadata(parent).await?
    };
    if !entry.is_dir {
        anyhow::bail!("{} is not a directory", parent.display());
    }
    Ok(FileId(entry.id.0))
}

/// Copy `src_entry` (found at `src_path` on `src`) to `dst_path` on `dst`,
/// recursing into directories.
///
/// An existing destination of the same kind is reused: a directory receives
/// the copied children and a file is overwritten. An existing destination of
/// the other kind is refused, as is a source directory that lists two entries
/// under one name, which one destination path cannot hold. Every copied file
/// is read back from the destination and its size checked against the bytes
/// written.
///
/// # Errors
///
/// Fails on the first item that cannot be read, written or verified; items
/// copied before it stay at the destination.
pub async fn copy_tree(
    src: &dyn Backend,
    src_entry: &FileEntry,
    src_path: &Path,
    dst: &dyn Backend,
    dst_path: &Path,
) -> anyhow::Result<()> {
    let target = existing(dst, dst_path).await?;
    if let Some(target) = &target
        && target.is_dir != src_entry.is_dir
    {
        let (from, to) = if src_entry.is_dir {
            ("directory", "file")
        } else {
            ("file", "directory")
        };
        return Err(BackendError::Conflict(format!(
            "cannot copy the {from} {} over the {to} {}",
            src_path.display(),
            dst_path.display()
        ))
        .into());
    }

    if !src_entry.is_dir {
        let data = src.download(src_entry).await?;
        if let Some(target) = target {
            dst.update(&FileId(target.id.0), &data).await?;
        } else {
            let parent = parent_file_id(dst, dst_path).await?;
            dst.upload(dst_path, &data, &parent).await?;
        }
        let written = dst.metadata(dst_path).await?;
        let expected = u64::try_from(data.len())?;
        if written.is_dir || written.size != Some(expected) {
            anyhow::bail!(
                "copy of {} to {} did not verify: wrote {expected} bytes, destination reports {:?}",
                src_path.display(),
                dst_path.display(),
                written.size
            );
        }
        return Ok(());
    }

    if target.is_none() {
        dst.create_dir(dst_path).await?;
    }
    let children = src.list_children(src_entry.id.native_id()).await?;
    let mut names: Vec<&str> = children.iter().map(|child| child.name.as_str()).collect();
    names.sort_unstable();
    if let Some(pair) = names.windows(2).find(|pair| pair.first() == pair.get(1)) {
        anyhow::bail!(
            "{} holds more than one entry named {:?}, which one destination path cannot hold",
            src_path.display(),
            pair.first()
        );
    }
    for child in &children {
        let child_src = child_path(src_path, &child.name);
        let child_dst = child_path(dst_path, &child.name);
        Box::pin(copy_tree(src, child, &child_src, dst, &child_dst)).await?;
    }
    Ok(())
}

/// The backend path of `name` inside `parent`.
///
/// Backend paths are `/`-separated on every platform (an S3 key or a P2P
/// index path takes the string as written), so this never uses
/// [`Path::join`], which would insert `\` on Windows.
fn child_path(parent: &Path, name: &str) -> PathBuf {
    let parent = parent.to_string_lossy();
    let parent = parent.trim_end_matches('/');
    if parent.is_empty() {
        PathBuf::from(name)
    } else {
        PathBuf::from(format!("{parent}/{name}"))
    }
}

/// Delete `entry` from `backend`, removing a directory's contents first.
///
/// Children are listed by the directory's native id and removed depth first,
/// each through the non-recursive [`Backend::delete`], so a directory is
/// removed only once it is empty.
///
/// # Errors
///
/// Fails on the first item that cannot be listed or deleted; nothing after it
/// is removed, and the directory itself is never reported deleted with
/// contents left.
pub async fn delete_tree(backend: &dyn Backend, entry: &FileEntry) -> anyhow::Result<()> {
    if entry.is_dir {
        let children = backend.list_children(entry.id.native_id()).await?;
        for child in &children {
            Box::pin(delete_tree(backend, child)).await?;
        }
    }
    backend.delete(entry).await
}

/// Move `src_path` on `src` to `dst_path` on another backend `dst`: copy the
/// whole tree with [`copy_tree`], then delete the source with [`delete_tree`].
///
/// # Errors
///
/// Fails if the copy fails, in which case the source is left untouched, or
/// if removing the source fails after a complete copy.
pub async fn move_across(
    src: &dyn Backend,
    src_path: &Path,
    dst: &dyn Backend,
    dst_path: &Path,
) -> anyhow::Result<()> {
    let entry = src.metadata(src_path).await?;
    copy_tree(src, &entry, src_path, dst, dst_path).await?;
    delete_tree(src, &entry).await
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    use std::time::Duration;

    use async_trait::async_trait;

    use super::*;
    use crate::types::{Change, Cursor, ItemId, Quota};

    /// Path-keyed in-memory backend: native ids are paths, the root is `""`,
    /// and `delete` refuses a non-empty directory as the trait requires.
    #[derive(Debug)]
    struct TreeBackend {
        id: String,
        /// path -> `Some(content)` for a file, `None` for a directory.
        nodes: Mutex<BTreeMap<String, Option<Vec<u8>>>>,
        /// When set, writing this path fails.
        fail_write: Option<String>,
    }

    impl TreeBackend {
        fn new(id: &str, nodes: &[(&str, Spec)]) -> Self {
            Self {
                id: id.to_owned(),
                nodes: Mutex::new(
                    nodes
                        .iter()
                        .map(|(path, spec)| {
                            let content = match spec {
                                Spec::Dir => None,
                                Spec::File(bytes) => Some(bytes.to_vec()),
                            };
                            ((*path).to_owned(), content)
                        })
                        .collect(),
                ),
                fail_write: None,
            }
        }

        fn failing_write(mut self, path: &str) -> Self {
            self.fail_write = Some(path.to_owned());
            self
        }

        fn snapshot(&self) -> BTreeMap<String, Option<Vec<u8>>> {
            self.nodes.lock().unwrap().clone()
        }

        fn key(path: &Path) -> String {
            path.to_string_lossy().trim_matches('/').to_owned()
        }

        fn entry(&self, path: &str, node: Option<&Vec<u8>>) -> FileEntry {
            let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
            let id = ItemId::new(&self.id, path);
            let parent_id = ItemId::new(&self.id, parent);
            match node {
                Some(content) => FileEntry::file(id, parent_id, name.to_owned())
                    .with_size(Some(content.len() as u64)),
                None => FileEntry::dir(id, parent_id, name.to_owned()),
            }
        }

        fn write(&self, path: &str, data: &[u8]) -> anyhow::Result<FileEntry> {
            if self.fail_write.as_deref() == Some(path) {
                anyhow::bail!("write to {path} refused");
            }
            self.nodes
                .lock()
                .unwrap()
                .insert(path.to_owned(), Some(data.to_vec()));
            Ok(self.entry(path, Some(&data.to_vec())))
        }
    }

    #[async_trait]
    impl Backend for TreeBackend {
        fn id(&self) -> &str {
            &self.id
        }
        fn display_name(&self) -> &str {
            &self.id
        }
        fn root_native_id(&self) -> &'static str {
            ""
        }
        async fn quota(&self) -> anyhow::Result<Option<Quota>> {
            Ok(None)
        }
        async fn changes(&self, _cursor: Option<&Cursor>) -> anyhow::Result<(Vec<Change>, Cursor)> {
            Ok((Vec::new(), Cursor(String::new())))
        }
        async fn metadata(&self, path: &Path) -> anyhow::Result<FileEntry> {
            let key = Self::key(path);
            if key.is_empty() {
                return Ok(self.entry("", None));
            }
            let nodes = self.nodes.lock().unwrap();
            let node = nodes
                .get(&key)
                .ok_or_else(|| BackendError::NotFound(key.clone()))?;
            Ok(self.entry(&key, node.as_ref()))
        }
        async fn download(&self, file: &FileEntry) -> anyhow::Result<Vec<u8>> {
            self.nodes
                .lock()
                .unwrap()
                .get(file.id.native_id())
                .cloned()
                .flatten()
                .ok_or_else(|| anyhow::anyhow!("{} is not a file", file.id))
        }
        async fn upload(
            &self,
            path: &Path,
            data: &[u8],
            _parent_id: &FileId,
        ) -> anyhow::Result<FileEntry> {
            self.write(&Self::key(path), data)
        }
        async fn update(&self, file_id: &FileId, data: &[u8]) -> anyhow::Result<FileEntry> {
            self.write(file_id.native_id(), data)
        }
        async fn create_dir(&self, path: &Path) -> anyhow::Result<FileEntry> {
            let key = Self::key(path);
            self.nodes.lock().unwrap().insert(key.clone(), None);
            Ok(self.entry(&key, None))
        }
        async fn delete(&self, file: &FileEntry) -> anyhow::Result<()> {
            let key = file.id.native_id().to_owned();
            let mut nodes = self.nodes.lock().unwrap();
            let prefix = format!("{key}/");
            if nodes.keys().any(|path| path.starts_with(&prefix)) {
                return Err(BackendError::Conflict(format!("directory not empty: {key}")).into());
            }
            nodes
                .remove(&key)
                .ok_or_else(|| BackendError::NotFound(key.clone()))?;
            Ok(())
        }
        async fn move_entry(&self, _src: &Path, _dst: &Path) -> anyhow::Result<FileEntry> {
            anyhow::bail!("unused")
        }
        async fn list_children(&self, parent_native_id: &str) -> anyhow::Result<Vec<FileEntry>> {
            let nodes = self.nodes.lock().unwrap();
            let prefix = if parent_native_id.is_empty() {
                String::new()
            } else {
                format!("{parent_native_id}/")
            };
            Ok(nodes
                .iter()
                .filter(|(path, _)| {
                    path.strip_prefix(&prefix)
                        .is_some_and(|rest| !rest.is_empty() && !rest.contains('/'))
                })
                .map(|(path, node)| self.entry(path, node.as_ref()))
                .collect())
        }
        async fn poll_interval(&self) -> Option<Duration> {
            None
        }
    }

    /// How a test lays out one node: a directory, or a file's content.
    #[derive(Debug, Clone, Copy)]
    enum Spec {
        Dir,
        File(&'static [u8]),
    }

    const DIR: Spec = Spec::Dir;

    const fn file(content: &'static [u8]) -> Spec {
        Spec::File(content)
    }

    #[tokio::test]
    async fn move_across_moves_a_folder_tree_and_then_removes_the_source() {
        let src = TreeBackend::new(
            "src",
            &[
                ("album", DIR),
                ("album/a.jpg", file(b"aaa")),
                ("album/sub", DIR),
                ("album/sub/b.jpg", file(b"bbbb")),
            ],
        );
        let dst = TreeBackend::new("dst", &[]);

        move_across(&src, Path::new("album"), &dst, Path::new("copied"))
            .await
            .unwrap();

        let expected: BTreeMap<String, Option<Vec<u8>>> = [
            ("copied".to_owned(), None),
            ("copied/a.jpg".to_owned(), Some(b"aaa".to_vec())),
            ("copied/sub".to_owned(), None),
            ("copied/sub/b.jpg".to_owned(), Some(b"bbbb".to_vec())),
        ]
        .into_iter()
        .collect();
        assert_eq!(dst.snapshot(), expected);
        assert!(
            src.snapshot().is_empty(),
            "the source is removed after the copy"
        );
    }

    #[tokio::test]
    async fn a_failed_copy_leaves_the_source_in_place() {
        let src = TreeBackend::new(
            "src",
            &[
                ("album", DIR),
                ("album/a.jpg", file(b"aaa")),
                ("album/b.jpg", file(b"bbb")),
            ],
        );
        let dst = TreeBackend::new("dst", &[]).failing_write("copied/b.jpg");
        let before = src.snapshot();

        assert!(
            move_across(&src, Path::new("album"), &dst, Path::new("copied"))
                .await
                .is_err()
        );
        assert_eq!(src.snapshot(), before);
    }

    #[tokio::test]
    async fn a_folder_never_replaces_a_file_or_the_reverse() {
        let src = TreeBackend::new(
            "src",
            &[
                ("album", DIR),
                ("album/a.jpg", file(b"a")),
                ("note", file(b"n")),
            ],
        );
        let dst = TreeBackend::new("dst", &[("taken", file(b"keep")), ("folder", DIR)]);
        let before_src = src.snapshot();
        let before_dst = dst.snapshot();

        assert!(
            move_across(&src, Path::new("album"), &dst, Path::new("taken"))
                .await
                .is_err()
        );
        assert!(
            move_across(&src, Path::new("note"), &dst, Path::new("folder"))
                .await
                .is_err()
        );
        assert_eq!(src.snapshot(), before_src);
        assert_eq!(dst.snapshot(), before_dst);
    }

    #[tokio::test]
    async fn copying_a_file_over_a_file_overwrites_it() {
        let src = TreeBackend::new("src", &[("note", file(b"new contents"))]);
        let dst = TreeBackend::new("dst", &[("note", file(b"old"))]);
        let entry = src.metadata(Path::new("note")).await.unwrap();

        copy_tree(&src, &entry, Path::new("note"), &dst, Path::new("note"))
            .await
            .unwrap();
        assert_eq!(
            dst.snapshot().get("note").cloned().flatten(),
            Some(b"new contents".to_vec())
        );
    }

    #[tokio::test]
    async fn delete_tree_empties_a_folder_before_removing_it() {
        let backend = TreeBackend::new(
            "b",
            &[
                ("keep", file(b"k")),
                ("gone", DIR),
                ("gone/a", file(b"a")),
                ("gone/sub", DIR),
                ("gone/sub/b", file(b"b")),
            ],
        );
        let entry = backend.metadata(Path::new("gone")).await.unwrap();
        delete_tree(&backend, &entry).await.unwrap();
        let remaining: Vec<String> = backend.snapshot().into_keys().collect();
        assert_eq!(remaining, vec!["keep".to_owned()]);
    }

    /// A folder renamed across mounts arrives whole at the destination, and
    /// the source is gone, rather than being written as an empty file.
    #[tokio::test]
    async fn vfs_rename_moves_a_folder_across_backends() {
        let src = std::sync::Arc::new(TreeBackend::new(
            "src",
            &[("album", DIR), ("album/a.jpg", file(b"aaa"))],
        ));
        let dst = std::sync::Arc::new(TreeBackend::new("dst", &[]));
        let mut tree = crate::vfs::VfsTree::new(std::sync::Arc::new(TreeBackend::new("root", &[])));
        tree.mount(PathBuf::from("Work"), src.clone());
        tree.mount(PathBuf::from("Archive"), dst.clone());

        tree.rename(Path::new("Work/album"), Path::new("Archive/album"))
            .await
            .unwrap();

        assert_eq!(
            dst.snapshot().get("album/a.jpg").cloned().flatten(),
            Some(b"aaa".to_vec())
        );
        assert!(src.snapshot().is_empty());
    }

    #[test]
    fn child_paths_use_forward_slashes_on_every_platform() {
        assert_eq!(child_path(Path::new("a/b"), "c"), PathBuf::from("a/b/c"));
        assert_eq!(child_path(Path::new(""), "c"), PathBuf::from("c"));
        assert_eq!(child_path(Path::new("a/"), "c").to_string_lossy(), "a/c");
    }

    #[test]
    fn keep_one_per_name_keeps_the_smallest_id() {
        let parent = ItemId::new("b", "root");
        let mut children = vec![
            FileEntry::file(ItemId::new("b", "z"), parent.clone(), "dup".to_owned()),
            FileEntry::dir(ItemId::new("b", "m"), parent.clone(), "dup".to_owned()),
            FileEntry::file(ItemId::new("b", "a"), parent, "other".to_owned()),
        ];
        keep_one_per_name(&mut children);
        let kept: Vec<(&str, &str)> = children
            .iter()
            .map(|e| (e.name.as_str(), e.id.native_id()))
            .collect();
        assert_eq!(kept, vec![("dup", "m"), ("other", "a")]);
    }
}
