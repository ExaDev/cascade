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
    assert_eq!(parse_macos_major_minor("15.4.1"), (15, 4));
    // FSKit serves block devices only before macOS 26.0.
    assert_eq!(
        select_macos_backend(15, 4, true, true),
        MacOsFsBackend::FileProvider
    );
    assert_eq!(
        select_macos_backend(26, 0, true, true),
        MacOsFsBackend::FsKit
    );
    assert_eq!(
        select_macos_backend(26, 0, false, true),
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
#[test]
fn the_probe_finds_what_this_mac_offers() {
    use cascade_presenter_fskit::native_macos::probe_macos_fs_capabilities;

    let found = probe_macos_fs_capabilities();
    assert!(found.is_macos);
    assert!(found.file_provider_framework_present);
    assert!(found.apfs_fullfsync_supported);
    let expected = select_macos_backend(
        found.version().major,
        found.version().minor,
        found.fskit_framework_present,
        true,
    );
    assert_eq!(found.selected_backend, expected);
}
