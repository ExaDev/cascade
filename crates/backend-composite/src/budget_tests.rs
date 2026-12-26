//! How measured budgets become placement weights: this node reads its own
//! disk, a connected peer is asked, a target without a device weighs what it
//! declares, and a machine that cannot be asked is left out.

use std::collections::HashMap;
use std::path::Path;

use async_trait::async_trait;
use cascade_config::{TargetClass, TargetRole};
use cascade_engine::holdings::{
    BlockHolder, Blocks, HolderBlocks, HolderRole, PeerHoldings, PeerQueryError,
    RESERVED_FREE_BYTES, StorageBudget,
};
use cascade_engine::replication::Target;

use super::target_budgets;
use crate::assign::Figure;

/// A holder whose figures are fixed: its own budget, and what each connected
/// peer answers.
struct Fixed {
    own: Option<StorageBudget>,
    peers: HashMap<String, StorageBudget>,
}

#[async_trait]
impl BlockHolder for Fixed {
    fn holder_id(&self) -> String {
        "me".into()
    }

    async fn holdings(&self, _: &Path) -> anyhow::Result<HolderBlocks> {
        anyhow::bail!("not used")
    }

    async fn prefetch(&self, _: &Path, _: Blocks<'_>) -> anyhow::Result<u64> {
        anyhow::bail!("not used")
    }

    async fn evict(&self, _: &Path, _: Blocks<'_>) -> anyhow::Result<u64> {
        anyhow::bail!("not used")
    }

    async fn peer_holdings(&self, _: &str, _: &[String]) -> anyhow::Result<PeerHoldings> {
        anyhow::bail!("not used")
    }

    async fn block_size(&self, _: &Path) -> anyhow::Result<u32> {
        anyhow::bail!("not used")
    }

    fn hold_as(&self, _: HolderRole) {}

    async fn part_holders(&self) -> Vec<String> {
        Vec::new()
    }

    async fn connected_holders(&self) -> Vec<String> {
        self.peers.keys().cloned().collect()
    }

    async fn prefer_holders(&self, _: Vec<String>) {}

    async fn own_neighbours(&self) -> Option<Vec<String>> {
        None
    }

    async fn peer_neighbours(&self, _peer: &str) -> Result<Option<Vec<String>>, PeerQueryError> {
        Ok(None)
    }

    async fn own_budget(&self) -> anyhow::Result<StorageBudget> {
        self.own
            .ok_or_else(|| anyhow::anyhow!("the disk cannot be read"))
    }

    async fn peer_budget(&self, peer: &str) -> Result<StorageBudget, PeerQueryError> {
        self.peers
            .get(peer)
            .copied()
            .ok_or_else(|| PeerQueryError::Unanswered("no figure".into()))
    }
}

fn target(name: &str, role: TargetRole, device: Option<&str>, capacity: Option<u64>) -> Target {
    Target {
        name: name.into(),
        class: TargetClass::Fast,
        role,
        zone: None,
        capacity,
        device: device.map(Into::into),
    }
}

const fn budget(stored_bytes: u64, free_bytes: u64) -> StorageBudget {
    StorageBudget {
        stored_bytes,
        free_bytes,
    }
}

const fn figure(weight: u64) -> Figure {
    Figure {
        weight,
        room: weight,
    }
}

/// A machine's room is what its disk and its declared capacity leave, and a
/// cloud store's is its whole capacity: what it holds of it is counted from
/// the files found there.
#[tokio::test]
async fn each_target_has_the_room_its_disk_and_capacity_leave() {
    let holder = Fixed {
        own: Some(budget(1000, RESERVED_FREE_BYTES + 5000)),
        peers: HashMap::from([("dev-b".to_owned(), budget(1000, RESERVED_FREE_BYTES + 5000))]),
    };
    let targets = [
        target("a", TargetRole::Store, Some("me"), None),
        target("b", TargetRole::Store, Some("dev-b"), Some(4000)),
        target("cloud", TargetRole::Store, None, Some(7000)),
    ];
    let budgets = target_budgets(
        &targets,
        Some(&holder),
        Some("me"),
        &["dev-b".to_owned()],
        &HashMap::new(),
    )
    .await;
    let room = |name: &str| budgets.get(name).map(|f| f.room);
    assert_eq!(room("a"), Some(5000));
    assert_eq!(room("b"), Some(3000));
    assert_eq!(room("cloud"), Some(7000));
}

#[tokio::test]
async fn each_machine_weighs_what_it_reports_and_a_cloud_store_what_it_declares() {
    let holder = Fixed {
        own: Some(budget(1 << 30, 3 << 30)),
        peers: HashMap::from([("dev-b".to_owned(), budget(0, 8 << 30))]),
    };
    let targets = [
        target("a", TargetRole::Store, Some("me"), None),
        target("b", TargetRole::Store, Some("dev-b"), None),
        target("cloud", TargetRole::Store, None, Some(16 << 30)),
        target("cache", TargetRole::Cache, Some("dev-c"), None),
    ];
    let budgets = target_budgets(
        &targets,
        Some(&holder),
        Some("me"),
        &["dev-b".to_owned()],
        &HashMap::new(),
    )
    .await;
    assert_eq!(budgets.get("a").map(|f| f.weight), Some(4u64 << 30));
    assert_eq!(budgets.get("b").map(|f| f.weight), Some(8u64 << 30));
    assert_eq!(budgets.get("cloud").map(|f| f.weight), Some(16u64 << 30));
    assert!(!budgets.contains_key("cache"), "a cache is never weighed");
}

#[tokio::test]
async fn a_machine_that_cannot_be_asked_is_left_out() {
    let holder = Fixed {
        own: Some(budget(0, 4 << 30)),
        peers: HashMap::new(),
    };
    let targets = [
        target("a", TargetRole::Store, Some("me"), None),
        // Connected, but it gives no answer.
        target("b", TargetRole::Store, Some("dev-b"), None),
        // Not connected at all.
        target("c", TargetRole::Store, Some("dev-c"), None),
    ];
    let connected = ["dev-b".to_owned()];
    let budgets = target_budgets(
        &targets,
        Some(&holder),
        Some("me"),
        &connected,
        &HashMap::new(),
    )
    .await;
    assert_eq!(budgets.len(), 1);
    assert!(budgets.contains_key("a"));
}

#[tokio::test]
async fn without_a_mesh_only_declared_capacities_weigh() {
    let targets = [
        target("a", TargetRole::Store, Some("me"), None),
        target("cloud", TargetRole::Store, None, Some(1 << 30)),
    ];
    let budgets = target_budgets(&targets, None, None, &[], &HashMap::new()).await;
    assert_eq!(budgets.len(), 1);
    assert_eq!(budgets.get("cloud").map(|f| f.weight), Some(1u64 << 30));
}

/// A peer that is connected but gives no answer this pass keeps the figure it
/// last had, so one missed answer does not drop every target to even sharing.
#[tokio::test]
async fn a_peer_that_misses_one_answer_keeps_its_last_figure() {
    let holder = Fixed {
        own: Some(budget(0, 4 << 30)),
        peers: HashMap::new(),
    };
    let targets = [
        target("a", TargetRole::Store, Some("me"), None),
        target("b", TargetRole::Store, Some("dev-b"), None),
    ];
    let connected = ["dev-b".to_owned()];
    let last = HashMap::from([
        ("b".to_owned(), figure(8 << 30)),
        ("gone".to_owned(), figure(1)),
    ]);
    let budgets = target_budgets(&targets, Some(&holder), Some("me"), &connected, &last).await;
    assert_eq!(budgets.get("a").map(|f| f.weight), Some(4u64 << 30));
    assert_eq!(budgets.get("b").map(|f| f.weight), Some(8u64 << 30));
    assert!(
        !budgets.contains_key("gone"),
        "only listed targets are weighed"
    );
}

/// A machine that is not connected is left out whatever it last reported:
/// placement does not name it while it is down.
#[tokio::test]
async fn a_peer_that_is_not_connected_is_not_weighed_by_an_old_figure() {
    let holder = Fixed {
        own: Some(budget(0, 4 << 30)),
        peers: HashMap::new(),
    };
    let targets = [target("b", TargetRole::Store, Some("dev-b"), None)];
    let last = HashMap::from([("b".to_owned(), figure(8 << 30))]);
    let budgets = target_budgets(&targets, Some(&holder), Some("me"), &[], &last).await;
    assert!(budgets.is_empty());
}

/// This node's own disk failing to read for one pass is a missed answer like a
/// peer's: it keeps the figure it last had.
#[tokio::test]
async fn this_node_keeps_its_last_figure_when_its_own_disk_cannot_be_read() {
    let holder = Fixed {
        own: None,
        peers: HashMap::new(),
    };
    let targets = [target("a", TargetRole::Store, Some("me"), None)];
    let last = HashMap::from([("a".to_owned(), figure(4 << 30))]);
    let budgets = target_budgets(&targets, Some(&holder), Some("me"), &[], &last).await;
    assert_eq!(budgets.get("a").map(|f| f.weight), Some(4u64 << 30));
    let none = target_budgets(&targets, Some(&holder), Some("me"), &[], &HashMap::new()).await;
    assert!(none.is_empty(), "with no earlier figure it is left out");
}
