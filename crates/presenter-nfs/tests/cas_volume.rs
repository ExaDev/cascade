//! Volumes whose durable copy is in a store, without a client in front of them.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

mod common;

use std::fs;
use std::path::Path;

use cascade_presenter_nfs::cas::presenter::VolumeTerms;
use cascade_presenter_nfs::cas::volume::CasVolume;
use cascade_presenter_nfs::host_adoption::SharedAccess;
use cascade_presenter_nfs::nfs::volume::{AttributeChange, Stability, Volume, VolumeError};
use common::{Fixture, MODE, artifact, held, lease, presenter, terms};
use fabric_schema::lease::{Digest32, FencingToken, LeaseRecord, TargetKind};
use fabric_schema::runtime::{MediaType, StatePresenterKind};
use fabric_traits::{CasLeaseStore, FabricError, StatePresenter};

fn try_open(
    fixture: &Fixture,
    base: Digest32,
    lease: LeaseRecord,
) -> Result<CasVolume, FabricError> {
    fixture.runtime.block_on(CasVolume::open(
        fixture.store.clone(),
        base,
        lease,
        &fixture.directory.path().join("volume"),
    ))
}

fn open(fixture: &Fixture, base: Digest32) -> CasVolume {
    try_open(fixture, base, fixture.renewed(held(1))).unwrap()
}

fn content(volume: &CasVolume, path: &str) -> Vec<u8> {
    volume.read(path, 0, u32::MAX).unwrap()
}

fn names(volume: &CasVolume, path: &str) -> Vec<String> {
    let mut names = volume.list(path).unwrap();
    names.sort_unstable();
    names
}

/// Whether an NFS server accepts connections at the address in `hint`.
fn serves(hint: &str) -> bool {
    let address = hint
        .strip_prefix("nfs4://")
        .and_then(|rest| rest.strip_suffix('/'))
        .unwrap();
    std::net::TcpStream::connect(address).is_ok()
}

#[test]
fn a_volume_starts_as_its_snapshot_and_ends_as_another() {
    let fixture = Fixture::new();
    let base = fixture.snapshot(&[("dir/file", b"first"), ("gone", b"x")]);
    let volume = open(&fixture, base);
    assert_eq!(names(&volume, "/"), ["dir", "gone"]);
    volume.write("/dir/file", 5, b" second", false).unwrap();
    volume.remove("/gone").unwrap();
    let root = volume.snapshot().unwrap();
    let target = fixture.directory.path().join("target");
    fixture
        .runtime
        .block_on(fixture.store.materialise_tree(root, &target))
        .unwrap();
    assert_eq!(fs::read(target.join("dir/file")).unwrap(), b"first second");
    assert!(!target.join("gone").exists());
}

/// The reply to COMMIT, and so the return of `fsync(2)`, follows a commit of the store.
#[test]
fn a_commit_advances_the_epoch_of_the_store_and_a_plain_write_does_not() {
    let fixture = Fixture::new();
    let volume = open(&fixture, fixture.snapshot(&[("file", b"")]));
    let before = fixture.epoch();
    let stability = volume.write("/file", 0, b"data", false).unwrap();
    assert_eq!(stability, Stability::Unstable);
    assert_eq!(fixture.epoch(), before);
    volume.commit("/file").unwrap();
    assert_eq!(fixture.epoch(), before + 1);
    let stability = volume.write("/file", 4, b"more", true).unwrap();
    assert_eq!(stability, Stability::Durable);
    assert_eq!(fixture.epoch(), before + 2);
}

#[test]
fn a_volume_that_opens_again_has_what_was_committed_and_nothing_else() {
    let fixture = Fixture::new();
    let base = fixture.snapshot(&[("one", b"one"), ("two", b"two")]);
    let volume = open(&fixture, base);
    let long: Vec<u8> = (0_u32..50_000).flat_map(u32::to_be_bytes).collect();
    volume.create_dir("/dir").unwrap();
    volume.create_dir("/empty").unwrap();
    volume.create_file("/dir/long").unwrap();
    volume.write("/dir/long", 0, &long, false).unwrap();
    volume.commit("/dir/long").unwrap();
    volume.write("/dir/long", 9_000, b"replaced", true).unwrap();
    volume.rename("/dir", "/moved").unwrap();
    volume.remove("/two").unwrap();
    let change = AttributeChange {
        size: Some(100_001),
        executable: Some(true),
        modified: None,
    };
    volume.set_attributes("/moved/long", &change).unwrap();
    let attributes = volume.attributes("/moved/long").unwrap();
    volume.write("/one", 0, b"not committed", false).unwrap();
    drop(volume);

    let volume = open(&fixture, base);
    assert_eq!(names(&volume, "/"), ["empty", "moved", "one"]);
    assert_eq!(names(&volume, "/empty"), Vec::<String>::new());
    assert_eq!(content(&volume, "/one"), b"one");
    let mut expected = long[..100_001].to_vec();
    expected[9_000..9_008].copy_from_slice(b"replaced");
    assert_eq!(content(&volume, "/moved/long"), expected);
    let again = volume.attributes("/moved/long").unwrap();
    assert!(again.executable);
    assert_eq!(again.modified, attributes.modified);
}

/// A file that is written behind its end has zeros in between, also where it had data before it was cut.
#[test]
fn a_gap_is_stored_as_zeros() {
    let fixture = Fixture::new();
    let base = fixture.snapshot(&[("file", &[7; 10_000])]);
    let volume = open(&fixture, base);
    let cut = AttributeChange {
        size: Some(10),
        ..AttributeChange::default()
    };
    volume.set_attributes("/file", &cut).unwrap();
    volume.write("/file", 20_000, b"end", false).unwrap();
    volume.commit("/file").unwrap();
    drop(volume);
    let mut expected = vec![7; 10];
    expected.resize(20_000, 0);
    expected.extend_from_slice(b"end");
    assert_eq!(content(&open(&fixture, base), "/file"), expected);
}

#[test]
fn nothing_is_durable_without_the_lease_and_a_renewal_commits_what_was_left() {
    let fixture = Fixture::new();
    let base = fixture.snapshot(&[("file", b"old")]);
    let volume = open(&fixture, base);
    volume.renew(lease(1, 0)).unwrap();
    volume.write("/file", 0, b"new", false).unwrap();
    assert_eq!(volume.commit("/file"), Err(VolumeError::Io));
    assert_eq!(volume.write("/file", 0, b"new", true), Err(VolumeError::Io));
    assert_eq!(volume.create_dir("/dir"), Err(VolumeError::Io));

    assert!(matches!(volume.renew(held(2)), Err(FabricError::Denied(_))));
    volume.renew(held(1)).unwrap();
    volume.commit("/file").unwrap();
    drop(volume);
    let volume = open(&fixture, base);
    assert_eq!(content(&volume, "/file"), b"new");
    assert_eq!(names(&volume, "/"), ["dir", "file"]);
}

/// The holder of a lease that was granted again elsewhere must not write any more.
#[test]
fn a_volume_whose_lease_went_to_another_holder_cannot_commit() {
    let fixture = Fixture::new();
    let base = fixture.snapshot(&[("file", b"old")]);
    let volume = open(&fixture, base);
    fixture
        .runtime
        .block_on(
            fixture
                .store
                .advance_fence([1; 16], FencingToken::new(1_000, 1)),
        )
        .unwrap();
    volume.write("/file", 0, b"new", false).unwrap();
    assert_eq!(volume.commit("/file"), Err(VolumeError::Io));
    assert!(volume.snapshot().is_err());
    drop(volume);
    assert!(try_open(&fixture, base, held(1)).is_err());
}

#[test]
fn a_presented_volume_is_served_until_it_is_quiesced() {
    let fixture = Fixture::new();
    let presenter = presenter(&fixture);
    let base = fixture.snapshot(&[("file", b"content")]);
    let artifact = artifact(base, MediaType::RAW_CAS_DIR);
    let session = base.0[..16].try_into().unwrap();
    fixture.runtime.block_on(async {
        for (lease, read_only) in [(Some(held(1)), false), (None, true)] {
            presenter.admit(&artifact, terms(lease)).await.unwrap();
            let state = presenter.present(&artifact, MODE, read_only).await.unwrap();
            assert_eq!(state.presenter_kind, MODE);
            assert_eq!(state.read_only, read_only);
            assert!(serves(&state.mount_or_fd_hint));
            let again = presenter.present(&artifact, MODE, read_only).await;
            assert!(matches!(again, Err(FabricError::AlreadyExists(_))));
            let root = presenter.quiesce(session).await.unwrap();
            assert_eq!(root, (!read_only).then_some(base));
            assert!(!serves(&state.mount_or_fd_hint));
            let gone = presenter.quiesce_mount(session).await;
            assert!(matches!(gone, Err(FabricError::NotFound(_))));
        }
    });
}

#[test]
fn a_volume_is_presented_only_on_terms_that_the_host_can_keep() {
    let fixture = Fixture::new();
    let presenter = presenter(&fixture);
    let base = fixture.snapshot(&[("file", b"content")]);
    let directory = artifact(base, MediaType::RAW_CAS_DIR);
    fixture.runtime.block_on(async {
        let refused = async |artifact, mode| {
            let result = presenter.present(artifact, mode, false).await;
            result.unwrap_err()
        };
        assert!(matches!(
            refused(&directory, MODE).await,
            FabricError::Denied(_)
        ));
        for access in [
            SharedAccess {
                coherent_open_files: true,
                ..SharedAccess::default()
            },
            SharedAccess {
                coherent_shared_mappings: true,
                ..SharedAccess::default()
            },
        ] {
            let terms = VolumeTerms {
                access,
                ..terms(Some(held(1)))
            };
            let result = presenter.admit(&directory, terms).await;
            assert!(matches!(result, Err(FabricError::Unsupported(_))));
            assert!(matches!(
                refused(&directory, MODE).await,
                FabricError::Denied(_)
            ));
        }

        presenter.admit(&directory, terms(None)).await.unwrap();
        assert!(matches!(
            refused(&directory, MODE).await,
            FabricError::Denied(_)
        ));
        let other = LeaseRecord {
            target_kind: TargetKind::DeviceLease,
            ..held(1)
        };
        presenter
            .admit(&directory, terms(Some(other)))
            .await
            .unwrap();
        assert!(matches!(
            refused(&directory, MODE).await,
            FabricError::Denied(_)
        ));

        presenter
            .admit(&directory, terms(Some(held(1))))
            .await
            .unwrap();
        assert!(matches!(
            refused(&directory, StatePresenterKind::CasDirect).await,
            FabricError::Unsupported(_)
        ));
        assert!(matches!(
            refused(&artifact(base, "application/octet-stream"), MODE).await,
            FabricError::Unsupported(_)
        ));
        presenter.present(&directory, MODE, false).await.unwrap();
    });
}

/// A renewed lease reaches the volume: with the expired one its last snapshot could not be made.
#[test]
fn a_presented_volume_goes_on_under_a_renewed_lease() {
    let fixture = Fixture::new();
    let presenter = presenter(&fixture);
    let base = fixture.snapshot(&[]);
    let artifact = artifact(base, MediaType::RAW_CAS_DIR);
    let session = base.0[..16].try_into().unwrap();
    fixture.runtime.block_on(async {
        presenter
            .admit(&artifact, terms(Some(held(1))))
            .await
            .unwrap();
        let state = presenter.present(&artifact, MODE, false).await.unwrap();
        presenter.renew_lease(session, lease(1, 0)).await.unwrap();
        assert!(presenter.quiesce(session).await.is_err());
        assert!(serves(&state.mount_or_fd_hint));
        presenter.renew_lease(session, held(1)).await.unwrap();
        presenter.quiesce_mount(session).await.unwrap();
    });
}

/// The names that the presenter gives to the directories of its volumes stay apart.
#[test]
fn volumes_with_different_leases_do_not_share_files() {
    let fixture = Fixture::new();
    let base = fixture.snapshot(&[("file", b"base")]);
    let open_as = |id: u8, path: &Path| {
        fixture
            .runtime
            .block_on(CasVolume::open(fixture.store.clone(), base, held(id), path))
            .unwrap()
    };
    let one = open_as(1, &fixture.directory.path().join("one"));
    let two = open_as(2, &fixture.directory.path().join("two"));
    one.write("/file", 0, b"ONE!", true).unwrap();
    assert_eq!(content(&two, "/file"), b"base");
    two.commit("/file").unwrap();
    drop(one);
    let mut renewed = held(1);
    renewed.fencing_token = FencingToken::new(9, 1);
    let one = fixture
        .runtime
        .block_on(CasVolume::open(
            fixture.store.clone(),
            base,
            renewed,
            &fixture.directory.path().join("one"),
        ))
        .unwrap();
    assert_eq!(content(&one, "/file"), b"ONE!");
}
