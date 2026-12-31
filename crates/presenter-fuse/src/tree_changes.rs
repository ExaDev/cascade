//! What the owner of a [`HostTree`](crate::host_tree::HostTree) learns of the changes that are made through it.

use std::path::Path;

/// What became different about a path below the root of a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The bytes of the file from `offset` on: `length` of them, or all up to its end if that is [`TO_THE_END`]. Its size and its times may differ too.
    Content { offset: u64, length: u64 },
    /// The size, the mode, the owner, the times or the number of links.
    Attributes,
    /// Whatever the path leads to: something was made, replaced or taken away there. If a directory is there now, everything below it may be new.
    Name,
}

/// A length that reaches the end of a file, however long that is.
pub const TO_THE_END: u64 = u64::MAX;

/// Is told of every change that is made through a tree.
pub trait ChangeObserver: Send + Sync + std::fmt::Debug {
    /// The request that changed `path` has done its work, and its caller has no answer yet. So whoever reads `path` after this call finds the change, and every change that a caller was told of was told here first.
    ///
    /// A request that failed is told as well where it may have done a part of its work. `path` is relative to the root, and the root itself is the empty path. A file with hard links is told by one of its names, and one that has lost its last name is not told of any more.
    ///
    /// The thread that serves the request makes the call and waits for it.
    fn changed(&self, path: &Path, change: Change);
}
