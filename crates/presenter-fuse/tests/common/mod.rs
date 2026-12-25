//! What the tests that mount through a presenter share.

use std::path::Path;
use std::time::Duration;

/// Bound on an operation that takes no measurable time unless it hangs.
pub const HANG: Duration = Duration::from_mins(1);

/// Run `test`, and fail if it does not end.
pub fn run<T>(test: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let result = runtime.block_on(async { tokio::time::timeout(HANG, test).await });
    // A thread that hangs in a system call must not keep the runtime.
    runtime.shutdown_background();
    result.expect("the test hangs")
}

/// Whether the mount table lists `path`.
pub fn is_mounted(path: &Path) -> bool {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let table = std::fs::read_to_string("/proc/self/mountinfo").unwrap();
    table
        .lines()
        .any(|line| line.split(' ').nth(4) == path.to_str())
}
