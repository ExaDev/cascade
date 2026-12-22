//! Test module for `progress.rs`, declared from there so it stays a child module.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::time::{Duration, Instant};

use super::*;

const HOUR: Duration = Duration::from_hours(1);

fn tracker(files: u64, period: Duration, start: Instant) -> ProgressTracker {
    ProgressTracker::new(ProgressInterval { files, period }, 10, 10_000, start)
}

fn after(start: Instant, millis: u64) -> Instant {
    start + Duration::from_millis(millis)
}

#[test]
fn the_default_interval_comes_from_the_named_constants() {
    let interval = ProgressInterval::default();
    assert_eq!(interval.files, PROGRESS_EVERY_FILES);
    assert_eq!(interval.period, PROGRESS_EVERY);
}

#[test]
fn a_report_is_due_after_every_n_files() {
    let start = Instant::now();
    let mut progress = tracker(3, HOUR, start);
    let due: Vec<u64> = (1..=7)
        .filter_map(|n| progress.finished(Some(Outcome::Added), 10, after(start, n)))
        .map(|report| report.files_done)
        .collect();
    assert_eq!(due, [3, 6]);
}

#[test]
fn a_report_counts_each_outcome() {
    let start = Instant::now();
    let mut progress = tracker(4, HOUR, start);
    progress.finished(Some(Outcome::Added), 5, after(start, 1));
    progress.finished(Some(Outcome::Identical), 7, after(start, 2));
    progress.finished(Some(Outcome::Variant), 11, after(start, 3));
    let report = progress.finished(None, 13, after(start, 4)).unwrap();
    assert_eq!(
        report,
        Progress {
            files_done: 4,
            files_total: 10,
            bytes_done: 36,
            bytes_total: 10_000,
            added: 1,
            identical: 1,
            variants: 1,
            failed: 1,
            elapsed_secs: 0,
            bytes_per_second: Some(9000),
            files_per_second: Some(1000),
        }
    );
}

#[test]
fn a_report_is_due_after_the_period_when_few_files_finish() {
    let start = Instant::now();
    let period = Duration::from_secs(10);
    let mut progress = tracker(1000, period, start);
    progress.finished(Some(Outcome::Added), 10, after(start, 1));
    assert_eq!(progress.tick(after(start, 9_999)), None);
    let report = progress.tick(after(start, 10_000)).unwrap();
    assert_eq!(report.files_done, 1);
    assert_eq!(report.elapsed_secs, 10);
    assert_eq!(progress.tick(after(start, 10_001)), None, "just reported");
    // A stalled run still reports, with nothing done in the window.
    let stalled = progress.tick(after(start, 20_000)).unwrap();
    assert_eq!(stalled.bytes_per_second, Some(0));
    assert_eq!(stalled.files_per_second, Some(0));
}

#[test]
fn a_file_count_report_restarts_the_period() {
    let start = Instant::now();
    let period = Duration::from_secs(10);
    let mut progress = tracker(2, period, start);
    progress.finished(Some(Outcome::Added), 10, after(start, 8_000));
    assert!(
        progress
            .finished(Some(Outcome::Added), 10, after(start, 9_000))
            .is_some()
    );
    assert_eq!(progress.tick(after(start, 10_000)), None);
    assert!(progress.tick(after(start, 19_000)).is_some());
}

#[test]
fn the_rate_is_over_the_window_since_the_last_report() {
    let start = Instant::now();
    let mut progress = tracker(2, HOUR, start);
    progress.finished(Some(Outcome::Added), 100, after(start, 500));
    let first = progress
        .finished(Some(Outcome::Added), 100, after(start, 1_000))
        .unwrap();
    assert_eq!(first.bytes_per_second, Some(200));
    assert_eq!(first.files_per_second, Some(2));
    progress.finished(Some(Outcome::Identical), 1_000, after(start, 2_000));
    let second = progress
        .finished(Some(Outcome::Identical), 1_000, after(start, 3_000))
        .unwrap();
    assert_eq!(second.bytes_per_second, Some(1_000));
    assert_eq!(second.files_per_second, Some(1));
}

#[test]
fn an_empty_window_has_no_rate() {
    let start = Instant::now();
    let mut progress = tracker(1, HOUR, start);
    let report = progress.finished(Some(Outcome::Added), 100, start).unwrap();
    assert_eq!(report.bytes_per_second, None);
    assert_eq!(report.files_per_second, None);
}

fn sample() -> Progress {
    Progress {
        files_done: 1200,
        files_total: 5000,
        bytes_done: 3 * 1024 * 1024 + 100 * 1024,
        bytes_total: 9 * 1024 * 1024 * 1024,
        added: 10,
        identical: 1185,
        variants: 2,
        failed: 3,
        elapsed_secs: 75,
        bytes_per_second: Some(1536 * 1024),
        files_per_second: Some(40),
    }
}

#[test]
fn the_text_line_names_each_count_and_the_rate() {
    assert_eq!(
        sample().text_line(),
        "progress: 1200/5000 files, 3.0 MiB/9.0 GiB, added 10, same bytes 1185, variants 2, failed 3, 1.5 MiB/s, 40 files/s, 75 s elapsed"
    );
    let unrated = Progress {
        bytes_per_second: None,
        files_per_second: None,
        ..sample()
    };
    assert!(
        unrated
            .text_line()
            .contains("failed 3, rate not yet known,"),
        "{}",
        unrated.text_line()
    );
}

#[test]
fn the_json_line_is_one_object_with_every_field() {
    let line = sample().json_line();
    assert!(!line.contains('\n'));
    let value: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(value["files_done"], 1200);
    assert_eq!(value["files_total"], 5000);
    assert_eq!(value["bytes_done"], sample().bytes_done);
    assert_eq!(value["bytes_total"], sample().bytes_total);
    assert_eq!(value["added"], 10);
    assert_eq!(value["identical"], 1185);
    assert_eq!(value["variants"], 2);
    assert_eq!(value["failed"], 3);
    assert_eq!(value["elapsed_secs"], 75);
    assert_eq!(value["bytes_per_second"], 1536 * 1024);
    assert_eq!(value["files_per_second"], 40);
}

#[test]
fn byte_counts_are_shown_in_binary_units() {
    for (bytes, shown) in [
        (0, "0 B"),
        (1023, "1023 B"),
        (1024, "1.0 KiB"),
        (1536, "1.5 KiB"),
        (5 * 1024 * 1024 - 1, "4.9 MiB"),
        (u64::MAX, "15.9 EiB"),
    ] {
        assert_eq!(human_bytes(bytes), shown, "{bytes}");
    }
}
