use super::*;

fn synced(version: &str) -> Synced {
    Synced {
        version: version.to_owned(),
        sha256: "ab".repeat(32),
        stamp: Stamp {
            size: 12,
            mtime_ns: -1_234_567_890_123_456_789,
        },
        fingerprint: Some("12:3".to_owned()),
    }
}

#[test]
fn bases_round_trip_and_tombstones_replace_them() {
    let state = State::in_memory().unwrap();
    assert_eq!(state.get("a.md").unwrap(), None);
    state.set_synced("a.md", &synced("v1")).unwrap();
    assert_eq!(state.get("a.md").unwrap(), Some(Base::Synced(synced("v1"))));
    state.set_tombstone("a.md", "v1").unwrap();
    assert_eq!(
        state.get("a.md").unwrap(),
        Some(Base::Tombstone {
            version: "v1".to_owned()
        })
    );
    assert_eq!(state.synced_count().unwrap(), 0);
    state.remove("a.md").unwrap();
    assert_eq!(state.get("a.md").unwrap(), None);
}

#[test]
fn under_a_prefix_means_the_path_and_its_subtree_only() {
    let state = State::in_memory().unwrap();
    for path in [
        "a", "a/x.md", "a/b/y.md", "a b.md", "a-c/z.md", "a0.md", "ab.md", "b.md",
    ] {
        state.set_synced(path, &synced("v")).unwrap();
    }
    let under: Vec<String> = state
        .under("a")
        .unwrap()
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(under, ["a", "a/b/y.md", "a/x.md"]);
    assert_eq!(state.all().unwrap().len(), 8);
    assert_eq!(state.synced_count().unwrap(), 8);
}

#[test]
fn state_survives_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("replica").join("state.db");
    {
        let state = State::open(&path).unwrap();
        state.begin().unwrap();
        state.set_synced("a.md", &synced("v1")).unwrap();
        state.commit().unwrap();
    }
    let state = State::open(&path).unwrap();
    assert_eq!(state.get("a.md").unwrap(), Some(Base::Synced(synced("v1"))));
}
