//! How a name on disk maps to a path in the shared tree.
//!
//! macOS keeps the Unicode normalisation a name was created with (APFS) or decomposes it (HFS+), and a Linux filesystem compares names byte by byte, so one note can reach the tree as `café.md` in composed form (NFC) from one device and in decomposed form (NFD) from another. Most macOS and Windows filesystems are also case-insensitive, so `Notes.md` and `notes.md` are one file there and two on Linux.
//!
//! The rule: a tree path is the slash-joined NFC form of the on-disk relative path, so the same name in either normalisation is the same tree path. Two names that would be one file on a case-insensitive or normalisation-insensitive filesystem share a [`fold_key`]; the replica never lets a second name with a taken fold key into the directory or into the tree, and reports it as a name collision instead, so the outcome is the same on every platform whatever its filesystem compares.

use std::path::{Component, Path, PathBuf};

use unicode_normalization::UnicodeNormalization as _;

/// Why an on-disk path has no tree path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    /// A component is not valid UTF-8, so it has no name in the tree.
    NotUtf8(PathBuf),
    /// The path is empty, absolute or climbs out of the root.
    NotRelative(PathBuf),
}

impl std::fmt::Display for NameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotUtf8(path) => write!(f, "{} is not valid UTF-8", path.display()),
            Self::NotRelative(path) => {
                write!(
                    f,
                    "{} is not a relative path below the root",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for NameError {}

/// The tree path of `relative`, a path below the replica root: its components in NFC, joined with `/`.
///
/// # Errors
///
/// [`NameError::NotUtf8`] when a component is not UTF-8, [`NameError::NotRelative`] when `relative` is empty or has a root, prefix or `..` component.
pub fn tree_path(relative: &Path) -> Result<String, NameError> {
    let mut parts = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(part) => {
                let part = part
                    .to_str()
                    .ok_or_else(|| NameError::NotUtf8(relative.to_path_buf()))?;
                parts.push(part.nfc().collect::<String>());
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(NameError::NotRelative(relative.to_path_buf()));
            }
        }
    }
    if parts.is_empty() {
        return Err(NameError::NotRelative(relative.to_path_buf()));
    }
    Ok(parts.join("/"))
}

/// The on-disk path of tree path `path` below `root`, one component per `/`-separated segment, built with [`Path::join`] so it uses the platform's separator.
#[must_use]
pub fn disk_path(root: &Path, path: &str) -> PathBuf {
    path.split('/')
        .fold(root.to_path_buf(), |dir, part| dir.join(part))
}

/// The key two tree paths share when a case-insensitive, normalisation-insensitive filesystem would hold them as one file: NFC with every character lower-cased.
#[must_use]
pub fn fold_key(path: &str) -> String {
    path.nfc().flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
#[path = "name_tests.rs"]
mod tests;
