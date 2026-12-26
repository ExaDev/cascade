//! Which of the blocks a node fetches it keeps, and how much room it has for
//! them.
//!
//! Placement counts on the room a store target reports, and a file spread over
//! several hosts is larger than any of them. So a node checks the room for its
//! share before it fetches any of it, and a read hands its blocks to the
//! reader whether or not they can be kept here.

use std::sync::PoisonError;

use anyhow::{Result, ensure};
use cascade_engine::holdings::{HolderRole, StorageBudget};
use cascade_engine::p2p::block::BlockHash;
use tracing::warn;

use super::SyncEngine;
use crate::index::IndexEntry;

/// What becomes of a block once it is fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// It is this node's to store: a failure to store it fails the fetch.
    Always,
    /// It is stored while there is room, and the fetch succeeds either way.
    IfRoom,
    /// It is handed on and not stored.
    Never,
}

impl SyncEngine {
    /// Set how this node keeps the blocks it stores.
    pub fn hold_as(&self, role: HolderRole) {
        *self.role.lock().unwrap_or_else(PoisonError::into_inner) = role;
    }

    fn role(&self) -> HolderRole {
        *self.role.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How many more bytes of blocks this node can store.
    ///
    /// # Errors
    ///
    /// The block store or the disk cannot be read.
    pub fn room(&self) -> Result<u64> {
        let capacity = match self.role() {
            HolderRole::Cache => None,
            HolderRole::Store { capacity } => capacity,
        };
        let budget = StorageBudget {
            // Only a capacity is measured against what is stored.
            stored_bytes: match capacity {
                Some(_) => self.blocks.tracked_bytes()?,
                None => 0,
            },
            free_bytes: self.blocks.free_bytes()?,
        };
        Ok(budget.room(capacity))
    }

    /// Check there is room for `bytes` more.
    ///
    /// # Errors
    ///
    /// There is not, or it cannot be read.
    pub fn ensure_room(&self, bytes: u64) -> Result<()> {
        let room = self.room()?;
        ensure!(
            bytes <= room,
            "no room here: {bytes} bytes to store and {room} bytes free for them"
        );
        Ok(())
    }

    /// What a read of `entry` does with the blocks it fetches; see
    /// [`HolderRole`].
    pub(crate) fn keep_for_read(&self, entry: &IndexEntry) -> Keep {
        match self.role() {
            HolderRole::Cache => Keep::IfRoom,
            HolderRole::Store { .. } => match self.ensure_room(entry.size) {
                Ok(()) => Keep::IfRoom,
                Err(_) => Keep::Never,
            },
        }
    }

    /// Store a block fetched from a peer as `keep` says.
    pub(super) async fn keep_block(
        &self,
        block: &BlockHash,
        data: &[u8],
        keep: Keep,
    ) -> Result<()> {
        let stored = match keep {
            Keep::Never => return Ok(()),
            Keep::Always => self.blocks.store_block(block, data).await,
            Keep::IfRoom => match self.ensure_room(data.len() as u64) {
                Ok(()) => self.blocks.store_block(block, data).await,
                Err(full) => Err(full),
            },
        };
        match stored {
            Ok(()) => {
                self.note_fetched_block();
                Ok(())
            }
            Err(error) if keep == Keep::IfRoom => {
                warn!(
                    target: "cascade::backend::p2p",
                    %block,
                    error = %format!("{error:#}"),
                    "a block that was read is not kept here",
                );
                Ok(())
            }
            Err(error) => Err(error),
        }
    }
}
