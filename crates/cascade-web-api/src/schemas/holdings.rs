//! Block-level completion status of one path (cascade issue 57).

use cascade_engine::holdings::{HolderBlocks, PathHoldings};
use serde::{Deserialize, Serialize};

/// Every holder's blocks of one path, and whether the path meets its
/// replication policy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct HoldingsResponse {
    /// The path within the folder.
    pub path: String,
    /// One entry per holder the serving node can see.
    pub holders: Vec<HolderBlocks>,
    /// How many holders that are not caches have every block.
    pub complete_holders: usize,
    /// The complete copies the replication policy requires, when one applies.
    pub required_copies: Option<u32>,
    /// Whether fewer holders are complete than the policy requires.
    pub degraded: bool,
}

impl From<PathHoldings> for HoldingsResponse {
    fn from(holdings: PathHoldings) -> Self {
        Self {
            complete_holders: holdings.complete_holders(),
            degraded: holdings.degraded(),
            path: holdings.path,
            holders: holdings.holders,
            required_copies: holdings.required_copies,
        }
    }
}
