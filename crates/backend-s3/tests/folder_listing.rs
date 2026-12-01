//! Integration tests for S3 folder listing: `Backend::list_children` pages
//! through `ListObjectsV2` with a `/` delimiter, and `Backend::metadata`
//! resolves a key prefix with no object of its own as a directory, so a
//! presenter can list any folder rather than an empty one.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use std::fmt::Write as _;
use std::path::Path;

use cascade_backend_s3::create_backend;
use mockito::Matcher;

const BUCKET: &str = "test-bucket";

/// Build a backend pointing at the given mock endpoint.
fn backend(endpoint: &str) -> Box<dyn cascade_engine::backend::Backend> {
    let mut table = toml::map::Map::new();
    table.insert(
        "endpoint".to_string(),
        toml::Value::String(endpoint.to_string()),
    );
    table.insert(
        "bucket".to_string(),
        toml::Value::String(BUCKET.to_string()),
    );
    table.insert(
        "region".to_string(),
        toml::Value::String("us-east-1".to_string()),
    );
    table.insert(
        "access_key_id".to_string(),
        toml::Value::String("AKIAIOSFODNN7EXAMPLE".to_string()),
    );
    table.insert(
        "secret_access_key".to_string(),
        toml::Value::String("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string()),
    );
    create_backend(&toml::Value::Table(table)).unwrap()
}

fn list_xml(contents: &[(&str, u64)], prefixes: &[&str], next: Option<&str>) -> String {
    let mut xml = String::from("<ListBucketResult>");
    let count = contents.len() + prefixes.len();
    write!(xml, "<KeyCount>{count}</KeyCount>").unwrap();
    for (key, size) in contents {
        write!(
            xml,
            "<Contents><Key>{key}</Key><Size>{size}</Size></Contents>"
        )
        .unwrap();
    }
    for prefix in prefixes {
        write!(
            xml,
            "<CommonPrefixes><Prefix>{prefix}</Prefix></CommonPrefixes>"
        )
        .unwrap();
    }
    if let Some(token) = next {
        write!(
            xml,
            "<IsTruncated>true</IsTruncated><NextContinuationToken>{token}</NextContinuationToken>"
        )
        .unwrap();
    }
    xml.push_str("</ListBucketResult>");
    xml
}

fn bucket_path() -> String {
    format!("/{BUCKET}")
}

#[tokio::test]
async fn list_children_of_the_root_pages_through_every_listing_page() {
    let mut server = mockito::Server::new_async().await;
    let first = server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex(
            "^delimiter=%2F&list-type=2&prefix=$".to_string(),
        ))
        .with_body(list_xml(&[("a.txt", 3)], &["photos/"], Some("page-2")))
        .create_async()
        .await;
    let second = server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("^continuation-token=page-2&".to_string()))
        .with_body(list_xml(&[("b.txt", 5)], &[], None))
        .create_async()
        .await;

    let backend = backend(&server.url());
    let mut children = backend.list_children("/").await.unwrap();
    children.sort_by(|a, b| a.name.cmp(&b.name));
    let summary: Vec<(String, bool, Option<u64>, String)> = children
        .iter()
        .map(|e| {
            (
                e.name.clone(),
                e.is_dir,
                e.size,
                e.id.native_id().to_string(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            ("a.txt".to_string(), false, Some(3), "a.txt".to_string()),
            ("b.txt".to_string(), false, Some(5), "b.txt".to_string()),
            ("photos".to_string(), true, None, "photos/".to_string()),
        ]
    );
    first.assert_async().await;
    second.assert_async().await;
}

#[tokio::test]
async fn a_folder_resolves_by_path_and_lists_its_children() {
    let mut server = mockito::Server::new_async().await;
    let head = server
        .mock("HEAD", format!("/{BUCKET}/photos").as_str())
        .with_status(404)
        .create_async()
        .await;
    let probe = server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("max-keys=1&prefix=photos%2F$".to_string()))
        .with_body(list_xml(&[("photos/a.jpg", 7)], &[], None))
        .create_async()
        .await;
    let listing = server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex(
            "^delimiter=%2F&list-type=2&prefix=photos%2F$".to_string(),
        ))
        .with_body(list_xml(&[("photos/a.jpg", 7)], &[], None))
        .create_async()
        .await;

    let backend = backend(&server.url());
    let folder = backend.metadata(Path::new("photos")).await.unwrap();
    assert!(folder.is_dir);
    assert_eq!(folder.id.native_id(), "photos/");

    let children = backend.list_children(folder.id.native_id()).await.unwrap();
    let names: Vec<(&str, Option<u64>)> =
        children.iter().map(|e| (e.name.as_str(), e.size)).collect();
    assert_eq!(names, vec![("a.jpg", Some(7))]);
    head.assert_async().await;
    probe.assert_async().await;
    listing.assert_async().await;
}

#[tokio::test]
async fn a_path_with_no_object_and_no_children_is_not_found() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("HEAD", format!("/{BUCKET}/missing").as_str())
        .with_status(404)
        .create_async()
        .await;
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("max-keys=1&prefix=missing%2F$".to_string()))
        .with_body(list_xml(&[], &[], None))
        .create_async()
        .await;

    let backend = backend(&server.url());
    assert!(backend.metadata(Path::new("missing")).await.is_err());
}

#[tokio::test]
async fn listing_an_object_key_is_an_error_not_an_empty_folder() {
    let server = mockito::Server::new_async().await;
    let backend = backend(&server.url());
    assert!(backend.list_children("a.txt").await.is_err());
}

fn folder_entry(prefix: &str) -> cascade_engine::types::FileEntry {
    cascade_engine::types::FileEntry::dir(
        cascade_engine::types::ItemId::new("s3", prefix),
        cascade_engine::types::ItemId::new("s3", "/"),
        prefix.trim_end_matches('/').to_string(),
    )
}

/// `delete` is never recursive: a folder with keys under it is refused and
/// nothing is deleted.
#[tokio::test]
async fn deleting_a_non_empty_folder_is_refused_and_deletes_nothing() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("^list-type=2&prefix=photos%2F$".to_string()))
        .with_body(list_xml(&[("photos/", 0), ("photos/a.jpg", 7)], &[], None))
        .create_async()
        .await;
    let deletes = server
        .mock("DELETE", Matcher::Any)
        .expect(0)
        .create_async()
        .await;

    let backend = backend(&server.url());
    let err = backend.delete(&folder_entry("photos/")).await.unwrap_err();
    assert!(
        matches!(
            err.downcast_ref::<cascade_engine::backend::BackendError>(),
            Some(cascade_engine::backend::BackendError::Conflict(_))
        ),
        "got {err}"
    );
    deletes.assert_async().await;
}

#[tokio::test]
async fn deleting_an_empty_folder_removes_its_marker() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("^list-type=2&prefix=photos%2F$".to_string()))
        .with_body(list_xml(&[("photos/", 0)], &[], None))
        .create_async()
        .await;
    let marker = server
        .mock("DELETE", format!("/{BUCKET}/photos/").as_str())
        .with_status(204)
        .create_async()
        .await;

    let backend = backend(&server.url());
    backend.delete(&folder_entry("photos/")).await.unwrap();
    marker.assert_async().await;
}

/// A folder moves key by key: every key is copied and checked before any
/// source key is deleted.
#[tokio::test]
async fn moving_a_folder_moves_every_key_under_it() {
    let mut server = mockito::Server::new_async().await;
    for name in ["photos", "albums"] {
        server
            .mock("HEAD", format!("/{BUCKET}/{name}").as_str())
            .with_status(404)
            .create_async()
            .await;
    }
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("max-keys=1&prefix=photos%2F$".to_string()))
        .with_body(list_xml(&[("photos/a.jpg", 7)], &[], None))
        .create_async()
        .await;
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("max-keys=1&prefix=albums%2F$".to_string()))
        .with_body(list_xml(&[], &[], None))
        .create_async()
        .await;
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex("^list-type=2&prefix=photos%2F$".to_string()))
        .with_body(list_xml(&[("photos/a.jpg", 7)], &[], Some("more")))
        .create_async()
        .await;
    server
        .mock("GET", bucket_path().as_str())
        .match_query(Matcher::Regex(
            "^continuation-token=more&list-type=2&prefix=photos%2F$".to_string(),
        ))
        .with_body(list_xml(&[("photos/sub/b.jpg", 4)], &[], None))
        .create_async()
        .await;
    let mut copies = Vec::new();
    for (key, size) in [("albums/a.jpg", 7_usize), ("albums/sub/b.jpg", 4)] {
        copies.push(
            server
                .mock("PUT", format!("/{BUCKET}/{key}").as_str())
                .match_header("x-amz-copy-source", Matcher::Any)
                .create_async()
                .await,
        );
        server
            .mock("HEAD", format!("/{BUCKET}/{key}").as_str())
            .with_header("content-length", &size.to_string())
            .create_async()
            .await;
    }
    let mut deletes = Vec::new();
    for key in ["photos/a.jpg", "photos/sub/b.jpg"] {
        deletes.push(
            server
                .mock("DELETE", format!("/{BUCKET}/{key}").as_str())
                .with_status(204)
                .create_async()
                .await,
        );
    }

    let backend = backend(&server.url());
    let moved = backend
        .move_entry(Path::new("photos"), Path::new("albums"))
        .await
        .unwrap();
    assert!(moved.is_dir);
    assert_eq!(moved.id.native_id(), "albums/");
    for mock in copies.iter().chain(deletes.iter()) {
        mock.assert_async().await;
    }
}
