#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Mounts directories that the reference bridge adopted.
//!
//! The tests need what `linux_dataplane.rs` needs, and the same CI job runs them. The exception is the one named `ringless_`, which needs a kernel that offers no FUSE over `io_uring`.

mod common;

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use cascade_presenter_fuse::adopted_mount::AdoptedMount;
use common::{HANG, is_mounted, run};
use ed25519_dalek::SigningKey;
use fabric_adopt::{ADOPTION_GRANT_AAD, AdoptionGrant, FabricAdoptBridge};
use fabric_schema::clock::BootTime;
use fabric_schema::cose::CoseSign1Envelope;
use fabric_schema::identity::HostId;
use fabric_traits::{AdoptionPosture, FabricError, HostAdoptionBridge, PreemptReason};

/// A directory of the owner, a mount point beside it, and the bridge that the owner's consent goes to.
struct Adoption {
    _dir: tempfile::TempDir,
    host: PathBuf,
    mount_point: PathBuf,
    bridge: Arc<FabricAdoptBridge>,
}

impl Adoption {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (host, mount_point) = (dir.path().join("host"), dir.path().join("mount"));
        fs::create_dir_all(host.join("nested")).unwrap();
        fs::create_dir(&mount_point).unwrap();
        fs::write(host.join("nested/file"), b"before").unwrap();
        Self {
            _dir: dir,
            host,
            mount_point,
            bridge: Arc::default(),
        }
    }

    fn consent(&self) {
        let key = SigningKey::from_bytes(&[7; 32]);
        let now = BootTime::now();
        let grant = AdoptionGrant {
            path_or_socket: self.host.display().to_string(),
            allow_socket: false,
            issued_at_boot: now,
            expires_at_boot: now.saturating_add_ms(HANG.as_secs() * 2_000),
        };
        let owner = HostId(key.verifying_key().to_bytes());
        let payload = minicbor::to_vec(&grant).unwrap();
        let envelope =
            CoseSign1Envelope::sign_ed25519(&key, owner, None, payload, ADOPTION_GRANT_AAD);
        self.bridge
            .authorize_grant(&envelope.unwrap(), &key.verifying_key(), now)
            .unwrap();
    }

    async fn open(&self, posture: AdoptionPosture) -> Result<AdoptedMount, FabricError> {
        let bridge: Arc<dyn HostAdoptionBridge> = self.bridge.clone();
        let paths = [&self.host, &self.mount_point].map(|path| path.to_str().unwrap());
        AdoptedMount::open(bridge, paths[0], paths[1], posture).await
    }
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn an_adopted_directory_and_its_mount_stay_in_step() {
    run(async {
        let adoption = Adoption::new();
        adoption.consent();
        let adopted = adoption
            .open(AdoptionPosture::StrictLockstep)
            .await
            .unwrap();
        assert!(adopted.mount().negotiated().io_uring);
        let [host, mount] =
            [&adoption.host, &adoption.mount_point].map(|root| root.join("nested/file"));

        let mut open = File::open(&mount).unwrap();
        let mut content = String::new();
        open.read_to_string(&mut content).unwrap();
        assert_eq!(content, "before");
        assert_eq!(adopted.poll().await.unwrap(), None);

        // The owner changes the file in place, and leaves its size and its times as they were, so that nothing but the bridge tells of it.
        let modified = fs::metadata(&host).unwrap().modified().unwrap();
        let mut owner = OpenOptions::new().write(true).open(&host).unwrap();
        owner.write_all(b"after!").unwrap();
        owner.set_modified(modified).unwrap();
        assert_eq!(adopted.poll().await.unwrap(), None);
        open.seek(SeekFrom::Start(0)).unwrap();
        content.clear();
        open.read_to_string(&mut content).unwrap();
        assert_eq!(content, "after!");

        // What the workload does reaches the owner at once.
        fs::write(&mount, b"from the workload").unwrap();
        assert_eq!(fs::read(&host).unwrap(), b"from the workload");
        fs::write(adoption.host.join("added"), b"by the owner").unwrap();
        let added = fs::read(adoption.mount_point.join("added")).unwrap();
        assert_eq!(added, b"by the owner");

        adopted.unmount().await.unwrap();
        assert!(!is_mounted(&adoption.mount_point));
    });
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn nothing_is_mounted_against_the_bridge() {
    run(async {
        let adoption = Adoption::new();
        let without_consent = adoption.open(AdoptionPosture::StrictLockstep).await;
        assert!(
            matches!(without_consent, Err(FabricError::Denied(_))),
            "{without_consent:?}"
        );
        adoption.consent();
        // The bridge adopts a snapshot, and then refuses lockstep with it.
        let snapshot = adoption.open(AdoptionPosture::ReadOnlySnapshot).await;
        assert!(
            matches!(snapshot, Err(FabricError::Denied(_))),
            "{snapshot:?}"
        );
        assert!(!is_mounted(&adoption.mount_point));
    });
}

#[test]
#[ignore = "needs a kernel whose fuse.enable_uring is off"]
fn ringless_nothing_is_mounted_without_a_ring() {
    run(async {
        let adoption = Adoption::new();
        adoption.consent();
        let refused = adoption.open(AdoptionPosture::StrictLockstep).await;
        assert!(
            matches!(refused, Err(FabricError::Unsupported(_))),
            "{refused:?}"
        );
        assert!(!is_mounted(&adoption.mount_point));
    });
}

#[test]
#[ignore = "mounts FUSE over io_uring; see the module documentation"]
fn the_owner_takes_the_directory_back() {
    run(async {
        let every = Duration::from_millis(10);
        let adoption = Adoption::new();
        adoption.consent();
        let adopted = adoption
            .open(AdoptionPosture::StrictLockstep)
            .await
            .unwrap();
        // A workload that keeps a file open cannot keep the directory.
        let mut open = File::open(adoption.mount_point.join("nested/file")).unwrap();
        let supervisor = tokio::spawn(adopted.supervise(every));
        tokio::time::sleep(every * 5).await;
        assert!(!supervisor.is_finished());
        assert!(is_mounted(&adoption.mount_point));
        adoption
            .bridge
            .push_owner_preempt_signal(PreemptReason::ExplicitYield)
            .unwrap();
        let reason = supervisor.await.unwrap().unwrap();
        assert_eq!(reason, PreemptReason::ExplicitYield);
        assert!(!is_mounted(&adoption.mount_point));
        open.read(&mut [0; 4]).unwrap_err();

        // A bridge that fails can no longer speak for the owner.
        let adopted = adoption
            .open(AdoptionPosture::StrictLockstep)
            .await
            .unwrap();
        fs::rename(&adoption.host, adoption.host.with_extension("gone")).unwrap();
        let ended = adopted.supervise(every).await;
        assert!(matches!(ended, Err(FabricError::NotFound(_))), "{ended:?}");
        assert!(!is_mounted(&adoption.mount_point));
    });
}
