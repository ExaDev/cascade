#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_backend_local::preset::Preset;
use cascade_capabilities::adopt::{human, plan, presets};
use serde_json::{Value, json};

fn tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, body) in [
        ("repo/Cargo.toml", "[package]"),
        ("repo/src/main.rs", "fn main() {}"),
        ("repo/target/debug/out", "0123456789"),
        ("repo/.env", "KEY=value"),
        ("notes/a.txt", "abc"),
    ] {
        std::fs::create_dir_all(dir.path().join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.path().join(path), body).unwrap();
    }
    dir
}

fn planned(dir: &std::path::Path, keep_regenerable: bool) -> Value {
    let plan = plan(&json!({"dir": dir, "keep_regenerable": keep_regenerable})).unwrap();
    serde_json::to_value(plan).unwrap()
}

#[test]
fn credentials_are_always_left_out_and_regenerable_directories_by_default() {
    assert_eq!(presets(false), [Preset::Secrets, Preset::Regenerable]);
    assert_eq!(presets(true), [Preset::Secrets]);
}

#[test]
fn the_plan_reports_what_the_exclusions_leave_out() {
    let dir = tree();
    let text = human(&planned(dir.path(), false));
    assert!(
        text.contains("3 files, 24 bytes would be indexed"),
        "{text}"
    );
    assert!(
        text.contains("1 directories (never entered), 1 files"),
        "{text}"
    );
    assert!(text.contains("repo: 2, 21"), "{text}");
}

#[test]
fn keeping_regenerable_directories_indexes_them_and_still_leaves_credentials_out() {
    let dir = tree();
    let value = planned(dir.path(), true);
    assert_eq!(value["files"], 4);
    assert_eq!(value["skipped_files"], 1);
    assert_eq!(value["skipped_dirs"], 0);
}

#[test]
fn the_json_plan_names_every_counter() {
    let dir = tree();
    let value = planned(dir.path(), false);
    assert_eq!(value["files"], 3);
    assert_eq!(value["bytes"], 24);
    assert_eq!(value["skipped_dirs"], 1);
    assert_eq!(value["skipped_files"], 1);
    assert_eq!(value["top_level"]["repo"]["files"], 2);
    assert_eq!(value["largest"][0]["path"], "repo/src/main.rs");
}

#[test]
fn planning_a_missing_directory_or_a_malformed_input_fails_loudly() {
    let dir = tempfile::tempdir().unwrap();
    let missing = plan(&json!({"dir": dir.path().join("absent")})).unwrap_err();
    assert_eq!(missing.code, "walk");
    let malformed = plan(&json!({"dir": "x", "surprise": true})).unwrap_err();
    assert_eq!(malformed.code, "invalid_input");
}
