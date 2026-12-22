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

#[test]
fn the_json_report_is_one_object_with_each_total_and_every_failure() {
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
    let line = render_report_json(&report, true);
    assert!(!line.contains('\n'));
    let value: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "dry_run": true,
            "added": 3,
            "identical": 2,
            "variants": 1,
            "bytes_stored": 40,
            "skipped_dirs": 4,
            "skipped_files": 5,
            "symlinks": 6,
            "failed": [{"path": "a/b", "reason": "boom"}],
        })
    );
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
        json: false,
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

/// The help names the progress interval the constants set, so the two cannot drift apart.
#[test]
fn the_help_states_the_progress_interval_of_the_constants() {
    use super::super::adopt_progress::{PROGRESS_EVERY, PROGRESS_EVERY_FILES};
    use clap::Subcommand;
    let adopt = AdoptCommand::augment_subcommands(clap::Command::new("adopt"));
    let help = adopt
        .find_subcommand("run")
        .unwrap()
        .get_long_about()
        .unwrap()
        .to_string();
    let interval = format!(
        "every {PROGRESS_EVERY_FILES} files or {} seconds",
        PROGRESS_EVERY.as_secs()
    );
    assert!(help.contains(&interval), "{help}");
}
