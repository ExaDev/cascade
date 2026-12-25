//! The executable of the file system extension, which macOS starts from the bundle that `cascade-fskit-bundle` writes.
#![forbid(unsafe_code)]

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    let status = cascade_presenter_fskit::file_system::run_extension();
    u8::try_from(status).map_or(std::process::ExitCode::FAILURE, Into::into)
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("FSKit exists on macOS only");
    std::process::ExitCode::FAILURE
}
