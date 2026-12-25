#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
//! When a linked peer is admitted: only while it is a member by records known to be current, whichever process of the node took them over.

mod pool;

use std::sync::Arc;
use std::time::Duration;

use cascade_engine::db::StateDb;
use cascade_engine::manage::{DeviceId, PeerMembership as _};
use cascade_engine::p2p::identity::DeviceIdentity;
use cascade_membership::{Import, Membership, MembershipError};
use pool::{ManualClock, Pool, WINDOW};
use wire_mesh_invite::{device_certificate_id, issue_device_certificate};
use wire_mesh_kernel::adapters::NodeIdentity;
use wire_mesh_kernel::domain::device_id_from_hex;
use wire_mesh_kernel::domain::mint::mint_revocation_entry;
use wire_mesh_kernel::ports::{Clock as _, Identity as _};

struct Fixture {
    dir: tempfile::TempDir,
    clock: Arc<ManualClock>,
    pool: Pool,
    group: String,
    peer: DeviceIdentity,
}

impl Fixture {
    async fn new() -> Self {
        let clock = ManualClock::new();
        let pool = Pool::new(Arc::clone(&clock)).await;
        Self {
            dir: tempfile::tempdir().unwrap(),
            group: pool.id().await,
            clock,
            pool,
            peer: DeviceIdentity::generate().unwrap(),
        }
    }

    /// The node's membership as one process of it opens it.
    fn process(&self) -> Membership {
        Membership::with_clock(self.dir.path(), self.clock.clone())
    }

    fn device(&self) -> DeviceId {
        DeviceId::new(self.peer.device_id.clone())
    }

    async fn admits(&self, node: &Membership) -> bool {
        node.admits(&self.device()).await.unwrap()
    }

    async fn import(&self, node: &Membership, import: Import) {
        let imported = node.import(&self.group, &import).await.unwrap();
        assert_eq!(imported.not_taken, []);
    }

    /// Links the peer by its own key, admits it and has the group say so.
    async fn admitted(&self, node: &Membership) -> String {
        let link = node
            .link(&self.peer.cert_pem, &self.group, None)
            .await
            .unwrap();
        self.pool.admit(&link.key_id).await;
        self.import(node, self.pool.records().await).await;
        self.import(node, self.pool.statement().await).await;
        assert!(self.admits(node).await);
        link.key_id
    }
}

#[tokio::test]
async fn a_linked_peer_is_admitted_once_it_is_a_member_by_current_records() {
    let fixture = Fixture::new().await;
    let node = fixture.process();
    // A peer that is linked to no group is not the group's to refuse.
    assert!(fixture.admits(&node).await);

    let link = node
        .link(&fixture.peer.cert_pem, &fixture.group, None)
        .await
        .unwrap();
    assert_eq!(link.peer, fixture.peer.device_id);
    assert!(link.refusal.is_some(), "no records yet");
    assert!(!fixture.admits(&node).await);

    fixture.import(&node, fixture.pool.records().await).await;
    fixture.import(&node, fixture.pool.statement().await).await;
    assert!(!fixture.admits(&node).await, "the group admitted nobody");

    let admission = fixture.pool.admit(&link.key_id).await;
    fixture.import(&node, admission).await;
    assert!(fixture.admits(&node).await);
    assert_eq!(node.links().await.unwrap()[0].refusal, None);
    let state = node.group(&fixture.group).await.unwrap().unwrap();
    assert_eq!(state.members, [link.key_id]);
    assert!(state.current_until.is_some());
}

#[tokio::test]
async fn records_without_a_statement_admit_nobody() {
    let fixture = Fixture::new().await;
    let node = fixture.process();
    let link = node
        .link(&fixture.peer.cert_pem, &fixture.group, None)
        .await
        .unwrap();
    fixture.pool.admit(&link.key_id).await;
    fixture.import(&node, fixture.pool.records().await).await;
    assert!(!fixture.admits(&node).await);
}

#[tokio::test]
async fn a_removal_that_another_process_took_over_counts_at_the_next_question_and_after_a_restart()
{
    let fixture = Fixture::new().await;
    let daemon = fixture.process();
    let member = fixture.admitted(&daemon).await;

    let removal = fixture.pool.remove(&member).await;
    fixture.import(&fixture.process(), removal).await;
    assert!(!fixture.admits(&daemon).await);
    assert!(!fixture.admits(&fixture.process()).await);

    // Nor does a statement about the records with the removal bring the peer back.
    fixture
        .import(&daemon, fixture.pool.statement().await)
        .await;
    assert!(!fixture.admits(&daemon).await);
}

#[tokio::test]
async fn a_node_that_hears_nothing_more_refuses_the_member_when_the_statement_ends() {
    let fixture = Fixture::new().await;
    let node = fixture.process();
    fixture.admitted(&node).await;
    // Removed, and nobody tells this node.
    fixture.clock.advance(WINDOW + Duration::from_millis(1));
    assert!(!fixture.admits(&node).await);
    fixture.import(&node, fixture.pool.statement().await).await;
    assert!(fixture.admits(&node).await);
}

#[tokio::test]
async fn a_device_certificate_makes_the_peer_its_members_until_it_ends_or_is_revoked() {
    let fixture = Fixture::new().await;
    let node = fixture.process();
    let person = NodeIdentity::generate_ed25519();
    let key_id = node
        .link(&fixture.peer.cert_pem, &fixture.group, None)
        .await
        .unwrap()
        .key_id;
    let device = device_id_from_hex(&key_id).unwrap();
    let member = wire_mesh_kernel::domain::device_id_to_hex(person.device_id());
    fixture.pool.admit(&member).await;
    fixture.import(&node, fixture.pool.records().await).await;
    fixture.import(&node, fixture.pool.statement().await).await;
    assert!(!fixture.admits(&node).await, "its own key is no member's");

    let short = WINDOW / 4;
    let certificate = async |device, lifetime| {
        issue_device_certificate(&person, &*fixture.clock, device, lifetime)
            .await
            .unwrap()
            .encode_to_vec()
    };
    let anothers = certificate(*person.device_id(), WINDOW).await;
    let refused = node
        .link(&fixture.peer.cert_pem, &fixture.group, Some(&anothers))
        .await;
    assert!(
        matches!(refused, Err(MembershipError::DeviceCertificate(_))),
        "{refused:?}"
    );

    let first = certificate(device, short).await;
    node.link(&fixture.peer.cert_pem, &fixture.group, Some(&first))
        .await
        .unwrap();
    assert!(fixture.admits(&node).await);
    fixture.clock.advance(short + Duration::from_millis(1));
    assert!(!fixture.admits(&node).await, "the certificate ended");

    let renewed = certificate(device, WINDOW).await;
    node.link(&fixture.peer.cert_pem, &fixture.group, Some(&renewed))
        .await
        .unwrap();
    assert!(fixture.admits(&node).await);
    let revocation = mint_revocation_entry(
        &person,
        device_certificate_id(person.device_id(), &device),
        fixture.clock.now_unix_ms(),
    )
    .await
    .unwrap();
    let revocations = vec![revocation.0.encode_to_vec()];
    fixture
        .import(
            &node,
            Import {
                revocations,
                ..Import::default()
            },
        )
        .await;
    assert!(!fixture.admits(&node).await, "the certificate was revoked");
}

#[tokio::test]
async fn an_import_needs_the_founding_record_and_names_what_it_did_not_take() {
    let fixture = Fixture::new().await;
    let node = fixture.process();
    let statement = fixture.pool.statement().await;
    assert_eq!(
        node.import(&fixture.group, &statement).await,
        Err(MembershipError::Unfounded(fixture.group.clone()))
    );
    assert_eq!(node.group(&fixture.group).await, Ok(None));
    let wrong = "not a group".to_owned();
    assert_eq!(
        node.import(&wrong, &statement).await,
        Err(MembershipError::Group(wrong))
    );

    let mut import = fixture.pool.records().await;
    import.records.insert(0, vec![0xff]);
    let imported = node.import(&fixture.group, &import).await.unwrap();
    assert_eq!(imported.not_taken.len(), 1);
    assert_eq!(
        (imported.not_taken[0].list, imported.not_taken[0].index),
        ("records", 0)
    );
    // Nothing is new the second time.
    import.records.remove(0);
    assert_eq!(node.import(&fixture.group, &import).await.unwrap().new, 0);
}

#[tokio::test]
async fn a_link_restricts_the_peer_and_leaves_it_restricted() {
    let fixture = Fixture::new().await;
    let node = fixture.process();
    node.link(&fixture.peer.cert_pem, &fixture.group, None)
        .await
        .unwrap();
    let db = StateDb::open(&fixture.dir.path().join("state.db")).unwrap();
    let peer = fixture.device();
    assert!(db.is_peer_restricted(peer.as_str()).unwrap());
    assert!(db.unrestrict_peer(peer.as_str()).is_err());

    assert!(node.unlink(peer.as_str()).await.unwrap());
    assert!(!node.unlink(peer.as_str()).await.unwrap());
    assert!(db.is_peer_restricted(peer.as_str()).unwrap());
    assert!(db.unrestrict_peer(peer.as_str()).unwrap());
}
