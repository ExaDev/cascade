#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]
//! Presents trees of the content store on macOS through `FSKit`, without a kernel extension.
//!
//! Two processes take part. The host process stages the files of a tree in a directory and mounts a URL that names it (`mounter`). macOS then starts the file system extension, whose classes (`file_system`, `volume`) are Rust subclasses of those of `FSKit` and read the staged files themselves, so no request crosses to the host process. [`bundle`] writes the application bundle that macOS needs to find the extension.
//!
//! [`policy`] says which volumes such a mount may present. Both processes apply it.

pub mod bundle;
// The classes of `FSKit` can be subclassed and called only through Objective-C.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub mod coherency;
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub mod file_system;
pub mod location;
#[cfg(target_os = "macos")]
pub mod mounter;
pub mod native_macos;
pub mod policy;
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub mod volume;
