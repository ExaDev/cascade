//! Test module for `adopt.rs`, declared from there so it stays a child module.

use super::*;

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

#[test]
fn credentials_are_always_left_out_and_regenerable_directories_by_default() {
    assert_eq!(presets(false), [Preset::Secrets, Preset::Regenerable]);
    assert_eq!(presets(true), [Preset::Secrets]);
}

#[test]
fn the_plan_reports_what_the_exclusions_leave_out() {
    let dir = tree();
    let plan = walk_plan(dir.path(), &presets(false)).unwrap();
    let text = render(dir.path(), &plan, false).unwrap();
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
    let plan = walk_plan(dir.path(), &presets(true)).unwrap();
    assert_eq!(plan.files, 4);
    assert_eq!(plan.skipped_files, 1);
    assert_eq!(plan.skipped_dirs, 0);
}

#[test]
fn the_json_plan_names_every_counter() {
    let dir = tree();
    let plan = walk_plan(dir.path(), &presets(false)).unwrap();
    let value: serde_json::Value =
        serde_json::from_str(&render(dir.path(), &plan, true).unwrap()).unwrap();
    assert_eq!(value["files"], 3);
    assert_eq!(value["bytes"], 24);
    assert_eq!(value["skipped_dirs"], 1);
    assert_eq!(value["skipped_files"], 1);
    assert_eq!(value["top_level"]["repo"]["files"], 2);
    assert_eq!(value["largest"][0]["path"], "repo/src/main.rs");
}

#[test]
fn planning_a_missing_directory_fails_loudly() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent");
    let command = AdoptCommand::Plan {
        dir: missing,
        keep_regenerable: false,
        json: false,
    };
    assert!(run(&command).is_err());
}
