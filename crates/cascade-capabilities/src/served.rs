//! The versions each caller was last served or wrote, which are the base of a write that names none.

use cascade_engine::{commit::served::ServedVersions, manage::DeviceId};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// A [`ServedVersions`] per caller: each bearer's plain write is an edit of the version that bearer read, not one another caller read since.
#[derive(Debug, Default)]
pub struct ServedByCaller {
    callers: Mutex<HashMap<DeviceId, Arc<ServedVersions>>>,
}

impl ServedByCaller {
    /// The record of the versions served to and written by `caller`.
    #[must_use]
    pub fn of(&self, caller: &DeviceId) -> Arc<ServedVersions> {
        Arc::clone(
            self.callers
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .entry(caller.clone())
                .or_default(),
        )
    }
}
