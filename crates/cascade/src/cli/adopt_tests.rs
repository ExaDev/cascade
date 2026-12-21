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

#[tokio::test]
async fn planning_a_missing_directory_fails_loudly() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent");
    let command = AdoptCommand::Plan {
        dir: missing,
        keep_regenerable: false,
        json: false,
    };
    assert!(run(&command).await.is_err());
}

#[test]
fn the_report_names_each_outcome_and_the_first_failures() {
    let report = RunReport {
        added: 3,
        identical: 2,
        variants: 1,
        bytes_stored: 40,
        skipped_dirs: 4,
        skipped_files: 5,
        symlinks: 6,
        failed: vec![("a/b".to_string(), "boom".to_string())],
    };
    let text = render_report(Path::new("/src"), &report, false);
    assert!(text.contains("adoption finished"), "{text}");
    assert!(text.contains("3 files were added"), "{text}");
    assert!(text.contains("same bytes: 2"), "{text}");
    assert!(text.contains("other bytes: 1"), "{text}");
    assert!(
        text.contains("4 directories (never entered), 5 files, and 6 symbolic links"),
        "{text}"
    );
    assert!(text.contains("Failed: 1"), "{text}");
    assert!(text.contains("  a/b: boom"), "{text}");
    let dry = render_report(Path::new("/src"), &report, true);
    assert!(dry.contains("dry run"), "{dry}");
    assert!(dry.contains("would be added"), "{dry}");
}

#[tokio::test]
async fn an_adoption_with_a_bad_url_fails() {
    let dir = tree();
    let command = AdoptCommand::Run {
        dir: dir.path().to_path_buf(),
        url: "not a url".to_string(),
        origin: "alpha".to_string(),
        keep_regenerable: false,
        concurrency: 1,
        dry_run: true,
    };
    assert!(run(&command).await.is_err());
}

fn manifest_of(dir: &Path, presets: &[Preset]) -> (Vec<String>, String, u64) {
    let (mut out, mut problems) = (Vec::new(), Vec::new());
    let failures = write_manifest(dir, presets, &mut out, &mut problems).unwrap();
    let mut lines: Vec<String> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    lines.sort();
    (lines, String::from_utf8(problems).unwrap(), failures)
}

#[test]
fn the_manifest_lists_each_adoptable_file_with_its_size_and_sha256() {
    let dir = tree();
    let (lines, problems, failures) = manifest_of(dir.path(), &presets(false));
    assert_eq!(failures, 0, "{problems}");
    let fields: Vec<Vec<&str>> = lines.iter().map(|l| l.split('\t').collect()).collect();
    let paths: Vec<&str> = fields.iter().map(|f| f[0]).collect();
    assert_eq!(
        paths,
        ["notes/a.txt", "repo/Cargo.toml", "repo/src/main.rs"]
    );
    // SHA-256 of "abc".
    assert_eq!(fields[0][1], "3");
    assert_eq!(
        fields[0][2],
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(fields[0][3].parse::<u128>().unwrap() > 0);
}

#[test]
fn the_manifest_never_lists_what_adoption_leaves_out() {
    let dir = tree();
    let (lines, _, _) = manifest_of(dir.path(), &presets(false));
    assert!(
        lines
            .iter()
            .all(|l| !l.contains(".env") && !l.contains("target/"))
    );
    let (kept, _, _) = manifest_of(dir.path(), &presets(true));
    assert!(
        kept.iter()
            .any(|l| l.starts_with("repo/target/debug/out\t"))
    );
}

#[test]
fn a_name_with_a_tab_is_reported_and_the_rest_is_still_listed() {
    let dir = tree();
    if std::fs::write(dir.path().join("bad\tname"), b"x").is_err() {
        return;
    }
    let (lines, problems, failures) = manifest_of(dir.path(), &presets(false));
    assert_eq!(failures, 1);
    assert!(problems.contains("tab or newline"), "{problems}");
    assert_eq!(lines.len(), 3);
}
