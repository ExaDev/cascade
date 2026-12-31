#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! FUSE presenter — exposes the VFS tree as a mounted Linux FUSE filesystem.
//!
//! Implements the engine's `VfsPresenter` trait. On Linux, the FUSE mount is
//! served via the `fuser` crate. On other platforms, all operations return
//! errors — the crate compiles but does not mount.
//!
//! What presents the tree of the engine is behind the feature `vfs`, which is on by default. Without it the crate serves any [`node_fs::NodeFs`], such as the `host_tree::HostTree` of a Unix system, and does not depend on the engine.

#[cfg(target_os = "linux")]
pub mod adopted_mount;
#[cfg(target_os = "linux")]
mod connection;
#[cfg(unix)]
pub mod held_lock;
#[cfg(unix)]
pub mod host_tree;
#[cfg(feature = "vfs")]
pub mod inode;
pub mod io_uring_recall;
pub mod live_mount;
#[cfg(target_os = "linux")]
pub mod mount;
pub mod node_fs;
#[cfg(feature = "vfs")]
pub mod ops;
#[cfg(any(target_os = "linux", test))]
mod passthrough;
#[cfg(target_os = "linux")]
pub mod posix_presenter;
pub mod split_dax;
#[cfg(unix)]
pub mod tree_changes;
#[cfg(unix)]
pub mod tree_presenter;
#[cfg(target_os = "linux")]
mod uring;
#[cfg(feature = "vfs")]
mod vfs_presenter;
#[cfg(any(target_os = "linux", all(unix, test)))]
mod wire;

#[cfg(feature = "vfs")]
pub use vfs_presenter::FusePresenter;

/// Handle to a process-wide multi-thread runtime for unit tests.
///
/// Presenter and `FuseOps` constructors take a runtime handle explicitly; a
/// shared static runtime gives synchronous tests one, and lets async tests
/// pass one without reaching for their own thread's ambient runtime.
#[cfg(all(test, feature = "vfs"))]
pub(crate) fn test_runtime_handle() -> tokio::runtime::Handle {
    static RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> = std::sync::LazyLock::new(|| {
        tokio::runtime::Runtime::new().expect("build the shared test runtime")
    });
    RUNTIME.handle().clone()
}
