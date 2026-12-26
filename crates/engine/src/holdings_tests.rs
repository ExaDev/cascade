use super::*;

fn weight(total: u64) -> u64 {
    StorageBudget {
        stored_bytes: total / 2,
        free_bytes: total - total / 2,
    }
    .weight()
}

#[test]
fn weight_keeps_three_significant_bits_and_never_exceeds_the_total() {
    assert_eq!(weight(0), 0);
    assert_eq!(weight(7), 7);
    for total in [8, 100, 1_000_000, 1_040_000, u64::MAX] {
        let banded = weight(total);
        assert!(banded <= total);
        // Three significant bits keep at least four fifths of the value.
        assert!(u128::from(banded) * 5 >= u128::from(total) * 4);
    }
}

#[test]
fn nearby_totals_share_a_weight_and_a_doubling_does_not() {
    assert_eq!(weight(1_000_000), weight(1_040_000));
    assert_eq!(weight(2_000_000), 2 * weight(1_000_000));
    assert_ne!(weight(1_000_000), weight(1_100_000));
}

#[test]
fn weight_ignores_how_the_total_splits_into_stored_and_free() {
    let a = StorageBudget {
        stored_bytes: 900,
        free_bytes: 100,
    };
    let b = StorageBudget {
        stored_bytes: 0,
        free_bytes: 1000,
    };
    assert_eq!(a.weight(), b.weight());
}

#[test]
fn room_is_what_both_the_disk_and_the_capacity_leave() {
    let budget = StorageBudget {
        stored_bytes: 600,
        free_bytes: RESERVED_FREE_BYTES + 1000,
    };
    assert_eq!(budget.room(None), 1000);
    assert_eq!(budget.room(Some(900)), 300);
    assert_eq!(budget.room(Some(5000)), 1000);
    assert_eq!(budget.room(Some(100)), 0, "over its capacity already");
    let full = StorageBudget {
        stored_bytes: 0,
        free_bytes: RESERVED_FREE_BYTES - 1,
    };
    assert_eq!(full.room(None), 0);
}

#[test]
fn an_index_set_round_trips_and_refuses_bytes_that_are_not_its_own() {
    let mut set = IndexSet::new(10);
    assert!(set.is_empty());
    for index in [0, 7, 9, 10, 99] {
        set.insert(index);
    }
    assert_eq!(set.count(), 3, "an index past the bound is not added");
    assert_eq!(set.missing().collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 8]);
    let bytes = set.as_bytes().to_vec();
    assert_eq!(IndexSet::from_bytes(10, bytes.clone()), Some(set));
    assert_eq!(IndexSet::from_bytes(17, bytes.clone()), None, "too short");
    assert_eq!(IndexSet::from_bytes(8, bytes), None, "too long");
    assert_eq!(
        IndexSet::from_bytes(10, vec![0, 0b100]),
        None,
        "past the bound"
    );
    assert_eq!(IndexSet::from_bytes(0, Vec::new()), Some(IndexSet::new(0)));
}

fn part(holder: &str, total: u64, missing: &[u64]) -> HolderBlocks {
    let held = total - missing.len() as u64;
    HolderBlocks {
        holder: holder.into(),
        total_blocks: total,
        held_blocks: held,
        missing_blocks: missing.to_vec(),
        state: if missing.is_empty() {
            HoldState::Complete
        } else {
            HoldState::Streaming
        },
        version: None,
        error: None,
        cache: false,
    }
}

fn held_by(holders: Vec<HolderBlocks>) -> PathHoldings {
    PathHoldings {
        path: "f".into(),
        holders,
        required_copies: Some(2),
    }
}

/// Copies are counted per block: parts that cover the file between them are
/// copies, and the block the fewest holders have sets the figure.
#[test]
fn copies_are_counted_for_the_block_that_has_the_fewest() {
    let thirds = held_by(vec![
        part("a", 3, &[0]),
        part("b", 3, &[1]),
        part("c", 3, &[2]),
    ]);
    assert_eq!((thirds.complete_holders(), thirds.fewest_copies()), (0, 2));
    assert!(!thirds.degraded());
    let gap = held_by(vec![
        part("a", 3, &[0]),
        part("b", 3, &[0]),
        part("c", 3, &[]),
    ]);
    assert_eq!(gap.fewest_copies(), 1);
    assert!(gap.degraded());
    let mut cache = part("c", 3, &[]);
    cache.cache = true;
    let mut silent = part("d", 3, &[1]);
    silent.missing_blocks = Vec::new();
    let uncounted = held_by(vec![part("a", 3, &[]), cache, silent]);
    assert_eq!(uncounted.fewest_copies(), 1);
}
