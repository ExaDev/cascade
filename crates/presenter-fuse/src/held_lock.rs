//! An advisory lock that ends with its holder.

use std::fs::{File, TryLockError};

/// An advisory lock on a file or a directory, given up when this is dropped.
///
/// Closing the descriptor alone would not always give it up. A child that another thread has just forked holds a copy of every descriptor until it calls `exec`, and the lock lasts as long as one of them is open.
#[derive(Debug)]
pub struct HeldLock(File);

impl HeldLock {
    /// Lock `file` against every other holder.
    ///
    /// # Errors
    /// [`TryLockError::WouldBlock`] when somebody holds a lock on it, and [`TryLockError::Error`] when it cannot be locked.
    pub fn exclusive(file: File) -> Result<Self, TryLockError> {
        file.try_lock()?;
        Ok(Self(file))
    }

    /// Lock `file` against exclusive holders.
    ///
    /// # Errors
    /// [`TryLockError::WouldBlock`] when somebody holds an exclusive lock on it, and [`TryLockError::Error`] when it cannot be locked.
    pub fn shared(file: File) -> Result<Self, TryLockError> {
        file.try_lock_shared()?;
        Ok(Self(file))
    }
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        // If this fails, the lock ends with the last copy of the descriptor.
        let _ = self.0.unlock();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_lock_is_free_although_a_copy_of_its_descriptor_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let open = || File::open(dir.path()).unwrap();
        for lock in [HeldLock::exclusive, HeldLock::shared] {
            let file = open();
            // What a child has between `fork` and `exec`.
            let copy = file.try_clone().unwrap();
            let held = lock(file).unwrap();
            let refused = HeldLock::exclusive(open());
            assert!(
                matches!(refused, Err(TryLockError::WouldBlock)),
                "{refused:?}"
            );
            drop(held);
            HeldLock::exclusive(open()).unwrap();
            drop(copy);
        }
    }

    #[test]
    fn shared_holders_exclude_an_exclusive_one_only() {
        let dir = tempfile::tempdir().unwrap();
        let open = || File::open(dir.path()).unwrap();
        let first = HeldLock::shared(open()).unwrap();
        let second = HeldLock::shared(open()).unwrap();
        drop(first);
        assert!(HeldLock::exclusive(open()).is_err());
        drop(second);
        let writer = HeldLock::exclusive(open()).unwrap();
        assert!(HeldLock::shared(open()).is_err());
        drop(writer);
    }
}
