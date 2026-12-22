#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use common::{call, node, run};
use herald::Outcome;
use serde_json::json;
use tempfile::TempDir;

#[tokio::test]
async fn an_adoption_with_a_bad_endpoint_fails_before_it_reads_anything() {
    let dir = TempDir::new().unwrap();
    let source = TempDir::new().unwrap();
    let node = node(dir.path());
    let outcome = run(
        &node,
        call(
            None,
            cascade_capabilities::LOCAL_OWNER,
            "adopt.run",
            json!({"dir": source.path(), "url": "not a url", "origin": "alpha", "dry_run": true}),
        ),
    )
    .await
    .unwrap();
    let Outcome::Error(failure) = outcome else {
        panic!("expected an error outcome, got {outcome:?}");
    };
    assert_eq!(failure["code"], "endpoint");
}

#[tokio::test]
async fn an_origin_that_could_leave_the_variant_directory_is_refused() {
    let dir = TempDir::new().unwrap();
    let source = TempDir::new().unwrap();
    let node = node(dir.path());
    let outcome = run(
        &node,
        call(
            None,
            cascade_capabilities::LOCAL_OWNER,
            "adopt.run",
            json!({"dir": source.path(), "url": "http://127.0.0.1:9/", "origin": "../x", "dry_run": true}),
        ),
    )
    .await
    .unwrap();
    let Outcome::Error(failure) = outcome else {
        panic!("expected an error outcome, got {outcome:?}");
    };
    assert_eq!(failure["code"], "adoption");
    assert!(failure["message"].as_str().unwrap().contains("origin"));
}
