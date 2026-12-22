#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Conditional commits on the S3 backend against a mock S3 endpoint: the
//! backend offers them only when configured as talking to a store that
//! honours `If-None-Match` and `If-Match`, sends those headers, maps a refused
//! condition to a failed precondition, and never offers fencing.

use std::path::Path;

use cascade_backend_s3::create_backend;
use cascade_engine::backend::Backend;
use cascade_engine::commit::{
    Commit, CommitError, ContentVersion, Fence, FencingToken, Precondition,
};
use cascade_engine::content::Content;

const BUCKET: &str = "test-bucket";
const OBJECT: &str = "/test-bucket/doc.txt";

fn backend(endpoint: &str, conditional_writes: Option<bool>) -> Box<dyn Backend> {
    let mut table = toml::map::Map::new();
    for (key, value) in [
        ("endpoint", endpoint),
        ("bucket", BUCKET),
        ("region", "us-east-1"),
        ("access_key_id", "AKIAIOSFODNN7EXAMPLE"),
        (
            "secret_access_key",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        ),
    ] {
        table.insert(key.to_owned(), toml::Value::String(value.to_owned()));
    }
    if let Some(flag) = conditional_writes {
        table.insert("conditional_writes".to_owned(), toml::Value::Boolean(flag));
    }
    create_backend(&toml::Value::Table(table)).unwrap()
}

fn commit(precondition: Precondition) -> Commit<'static> {
    Commit {
        path: Path::new("doc.txt"),
        content: Content::Bytes(b"body"),
        precondition,
        fence: None,
        block_size: None,
    }
}

fn commit_error(error: &anyhow::Error) -> &CommitError {
    error
        .downcast_ref::<CommitError>()
        .unwrap_or_else(|| panic!("not a commit error: {error:#}"))
}

/// Without the flag (or with it false) the backend makes no request and
/// refuses: it cannot know the store would not silently overwrite.
#[tokio::test]
async fn commits_are_refused_unless_the_store_is_declared_to_honour_conditions() {
    let mut server = mockito::Server::new_async().await;
    let mut untouched = Vec::new();
    for method in ["PUT", "HEAD", "GET", "POST"] {
        untouched.push(
            server
                .mock(method, mockito::Matcher::Any)
                .expect(0)
                .create_async()
                .await,
        );
    }
    for flag in [None, Some(false)] {
        let s3 = backend(&server.url(), flag);
        let error = s3
            .commit(&commit(Precondition::CreateIfAbsent))
            .await
            .unwrap_err();
        assert!(matches!(
            commit_error(&error),
            CommitError::Unsupported { .. }
        ));
        let error = s3
            .committed_version(Path::new("doc.txt"))
            .await
            .unwrap_err();
        assert!(matches!(
            commit_error(&error),
            CommitError::Unsupported { .. }
        ));
    }
    for mock in untouched {
        mock.assert_async().await;
    }
}

#[tokio::test]
async fn create_if_absent_sends_if_none_match_and_returns_the_etag() {
    let mut server = mockito::Server::new_async().await;
    let put = server
        .mock("PUT", OBJECT)
        .match_header("if-none-match", "*")
        .with_status(200)
        .with_header("etag", "\"e1\"")
        .create_async()
        .await;
    let committed = backend(&server.url(), Some(true))
        .commit(&commit(Precondition::CreateIfAbsent))
        .await
        .unwrap();
    assert_eq!(committed.version, ContentVersion::new("\"e1\""));
    put.assert_async().await;
}

#[tokio::test]
async fn a_refused_condition_is_a_failed_precondition_naming_the_current_etag() {
    let mut server = mockito::Server::new_async().await;
    let put = server
        .mock("PUT", OBJECT)
        .match_header("if-match", "\"old\"")
        .with_status(412)
        .create_async()
        .await;
    let head = server
        .mock("HEAD", OBJECT)
        .with_status(200)
        .with_header("etag", "\"new\"")
        .create_async()
        .await;
    let error = backend(&server.url(), Some(true))
        .commit(&commit(Precondition::ReplaceIfVersion(
            ContentVersion::new("\"old\""),
        )))
        .await
        .unwrap_err();
    assert_eq!(
        commit_error(&error),
        &CommitError::PreconditionFailed {
            path: "doc.txt".into(),
            expected: Some(ContentVersion::new("\"old\"")),
            actual: Some(ContentVersion::new("\"new\"")),
        }
    );
    put.assert_async().await;
    head.assert_async().await;
}

/// `If-Match` on a missing object: some stores answer 404 rather than 412.
#[tokio::test]
async fn if_match_on_a_missing_object_is_a_failed_precondition() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("PUT", OBJECT)
        .with_status(404)
        .create_async()
        .await;
    server
        .mock("HEAD", OBJECT)
        .with_status(404)
        .create_async()
        .await;
    let error = backend(&server.url(), Some(true))
        .commit(&commit(Precondition::ReplaceIfVersion(
            ContentVersion::new("\"old\""),
        )))
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::PreconditionFailed { actual: None, .. }
    ));
}

/// Under `If-None-Match` a 404 means a missing bucket or prefix, not a file
/// that changed: it is an error, never a failed precondition.
#[tokio::test]
async fn a_404_on_create_is_an_error_not_a_precondition() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("PUT", OBJECT)
        .with_status(404)
        .with_body("NoSuchBucket")
        .create_async()
        .await;
    let error = backend(&server.url(), Some(true))
        .commit(&commit(Precondition::CreateIfAbsent))
        .await
        .unwrap_err();
    assert!(error.downcast_ref::<CommitError>().is_none(), "{error:#}");
    assert!(error.to_string().contains("404"), "{error:#}");
}

#[tokio::test]
async fn fencing_is_never_offered() {
    let mut server = mockito::Server::new_async().await;
    let mut untouched = Vec::new();
    for method in ["PUT", "HEAD", "GET", "POST"] {
        untouched.push(
            server
                .mock(method, mockito::Matcher::Any)
                .expect(0)
                .create_async()
                .await,
        );
    }
    let s3 = backend(&server.url(), Some(true));
    let fence = Fence {
        scope: "doc.txt".into(),
        token: FencingToken(1),
    };
    let error = s3
        .commit(&Commit {
            fence: Some(fence.clone()),
            ..commit(Precondition::CreateIfAbsent)
        })
        .await
        .unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::Unsupported {
            operation: "fencing",
            ..
        }
    ));
    let error = s3.advance_fence(&fence).await.unwrap_err();
    assert!(matches!(
        commit_error(&error),
        CommitError::Unsupported { .. }
    ));
    for mock in untouched {
        mock.assert_async().await;
    }
}

#[tokio::test]
async fn committed_version_reads_the_etag() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("HEAD", OBJECT)
        .with_status(200)
        .with_header("etag", "\"e7\"")
        .create_async()
        .await;
    let version = backend(&server.url(), Some(true))
        .committed_version(Path::new("doc.txt"))
        .await
        .unwrap();
    assert_eq!(version, Some(ContentVersion::new("\"e7\"")));
}

#[tokio::test]
async fn a_non_boolean_flag_is_a_config_error() {
    let mut table = toml::map::Map::new();
    for (key, value) in [
        ("endpoint", "http://localhost"),
        ("bucket", BUCKET),
        ("region", "us-east-1"),
        ("access_key_id", "AKIAIOSFODNN7EXAMPLE"),
        (
            "secret_access_key",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        ),
        ("conditional_writes", "yes"),
    ] {
        table.insert(key.to_owned(), toml::Value::String(value.to_owned()));
    }
    assert!(create_backend(&toml::Value::Table(table)).is_err());
}
