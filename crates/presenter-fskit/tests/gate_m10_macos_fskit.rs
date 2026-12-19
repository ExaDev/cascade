#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use cascade_presenter_fskit::native_macos::{
    MacOsFsBackend, VirtioFsCasProjector, parse_macos_major_minor, select_macos_backend,
};

#[test]
fn select_macos_backend_handles_fskit_and_file_provider_fallbacks() {
    assert_eq!(
        parse_macos_major_minor("15.4.1"),
        (15, 4)
    );
    assert_eq!(
        select_macos_backend(15, 4, true, true),
        MacOsFsBackend::FsKit
    );
    assert_eq!(
        select_macos_backend(26, 0, true, true),
        MacOsFsBackend::FsKit
    );
    assert_eq!(
        select_macos_backend(15, 3, true, true),
        MacOsFsBackend::FileProvider
    );
    assert_eq!(
        select_macos_backend(14, 5, false, true),
        MacOsFsBackend::FileProvider
    );
    assert_eq!(
        select_macos_backend(13, 6, false, true),
        MacOsFsBackend::UnsupportedNonMacOs
    );
}

#[test]
fn virtiofs_cas_projector_writes_deterministic_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let projector = VirtioFsCasProjector::new(dir.path());

    projector
        .project_file("layer/model.bin", b"model-weights-v1")
        .unwrap();
    projector
        .project_file("config.toml", b"runtime = \"core.vz\"\n")
        .unwrap();

    let m1 = projector.manifest().unwrap();
    assert_eq!(m1.file_count, 2);

    projector
        .project_file("layer/model.bin", b"model-weights-v2")
        .unwrap();
    let m2 = projector.manifest().unwrap();
    assert_eq!(m2.file_count, 2);
    assert_ne!(m1.merkle_root, m2.merkle_root);

    projector.remove_file("layer/model.bin").unwrap();
    let m3 = projector.manifest().unwrap();
    assert_eq!(m3.file_count, 1);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn live_macos_fskit_probe_and_unix_bridge_roundtrip() {
    use cascade_engine::presenter::VfsPresenter;
    use cascade_engine::types::{CacheState, ItemId, VfsItem};
    use cascade_presenter_fskit::FSKitPresenter;
    use cascade_presenter_fskit::native_macos::{
        FSKitLocalBridgeServer, probe_macos_fs_capabilities,
    };

    let caps = probe_macos_fs_capabilities();
    assert!(caps.is_macos);
    assert!(caps.fskit_framework_present);
    assert!(caps.file_provider_framework_present);
    assert_eq!(caps.selected_backend, MacOsFsBackend::FsKit);
    assert!(caps.apfs_fullfsync_supported);

    let dir = tempfile::tempdir().unwrap();
    let sock_path = dir.path().join("fskit.sock");
    let proj_dir = dir.path().join("virtiofs-root");
    let mount_dir = dir.path().join("mount");

    let server = FSKitLocalBridgeServer::bind(&sock_path, &proj_dir).unwrap();
    let presenter = FSKitPresenter::new(server.socket_path()).with_mount_point(&mount_dir);

    presenter.start(&mount_dir).await.unwrap();

    let id = ItemId::new("cas", "item1");
    let item = VfsItem {
        id: id.clone(),
        parent_id: ItemId::new("cas", "root"),
        path: "hello.cas".to_string(),
        name: "hello.cas".to_string(),
        is_dir: false,
        size: Some(21),
        mod_time: None,
        cache_state: CacheState::Cached,
        mime_type: Some("application/octet-stream".to_string()),
    };
    presenter.upsert_item(item).await.unwrap();
    presenter
        .update_state(&id, CacheState::Pinned)
        .await
        .unwrap();

    let fetched = presenter.fetch_contents(&id).await.unwrap();
    assert!(fetched.exists());
    let manifest = server.projector().manifest().unwrap();
    assert_eq!(manifest.file_count, 1);

    presenter.evict_item(&id).await.unwrap();
    assert!(!fetched.exists());

    presenter.delete_item(&id).await.unwrap();
    presenter.stop().await.unwrap();
    server.shutdown();
}
