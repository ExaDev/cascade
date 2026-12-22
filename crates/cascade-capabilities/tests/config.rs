#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod common;

use cascade_capabilities::LOCAL_OWNER;
use common::{call, node, run, succeeded};
use herald::Outcome;
use serde_json::json;
use tempfile::TempDir;

#[tokio::test]
async fn a_directorys_resolved_configuration_is_typed_and_a_missing_one_is_not_found() {
    let node_dir = TempDir::new().unwrap();
    let tree = TempDir::new().unwrap();
    std::fs::write(tree.path().join(".cascade"), "*.tmp\n!keep.tmp\nbuild/\n").unwrap();
    let node = node(node_dir.path());
    let shown = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "config.show",
                json!({"path": tree.path()}),
            ),
        )
        .await,
    );
    let patterns: Vec<_> = shown["ignores"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["pattern"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(patterns, ["*.tmp", "keep.tmp", "build/"]);
    assert_eq!(shown["ignores"][1]["negated"], json!(true));

    let missing = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "config.show",
            json!({"path": tree.path().join("nowhere")}),
        ),
    )
    .await;
    let Ok(Outcome::Error(failure)) = missing else {
        panic!("expected a failure, got {missing:?}");
    };
    assert_eq!(failure["code"], json!("not_found"));
}

#[tokio::test]
async fn validation_lists_the_directories_checked_and_fails_on_a_file_the_daemon_would_refuse() {
    let node_dir = TempDir::new().unwrap();
    let tree = TempDir::new().unwrap();
    std::fs::create_dir(tree.path().join("work")).unwrap();
    std::fs::write(
        tree.path().join("work/.cascade"),
        "*.tmp\n:policy class=sync\n",
    )
    .unwrap();
    let node = node(node_dir.path());
    let valid = succeeded(
        run(
            &node,
            call(
                None,
                LOCAL_OWNER,
                "config.validate",
                json!({"path": tree.path()}),
            ),
        )
        .await,
    );
    assert_eq!(valid["directories"].as_array().unwrap().len(), 1);

    std::fs::write(tree.path().join("work/.cascade"), ":policy class=volume\n").unwrap();
    let refused = run(
        &node,
        call(
            None,
            LOCAL_OWNER,
            "config.validate",
            json!({"path": tree.path()}),
        ),
    )
    .await;
    let Ok(Outcome::Error(failure)) = refused else {
        panic!("expected a failure, got {refused:?}");
    };
    assert_eq!(failure["code"], json!("invalid_config"));
    assert!(failure["message"].as_str().unwrap().contains("volume"));
}
