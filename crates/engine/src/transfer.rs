//! How long moving or storing content of a given size may take.
//!
//! A fixed deadline fails every file too large to move within it, however healthy the transfer, so deadlines on content grow with its length.

use std::time::Duration;

/// What any request is allowed before its content is counted.
pub const BASE_ALLOWANCE: Duration = Duration::from_mins(2);

/// The slowest rate a transfer or a store is waited for, in bytes per second.
pub const SLOWEST_BYTES_PER_SEC: u64 = 1 << 20;

/// The time allowed to transfer or store `len` bytes once: [`BASE_ALLOWANCE`] and the time `len` takes at [`SLOWEST_BYTES_PER_SEC`].
#[must_use]
pub const fn allowance(len: u64) -> Duration {
    BASE_ALLOWANCE.saturating_add(Duration::from_secs(len / SLOWEST_BYTES_PER_SEC))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allowance_grows_with_the_content() {
        assert_eq!(allowance(0), BASE_ALLOWANCE);
        assert_eq!(
            allowance(600 * SLOWEST_BYTES_PER_SEC),
            BASE_ALLOWANCE + Duration::from_mins(10)
        );
    }
}
