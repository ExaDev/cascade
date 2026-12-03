#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Blocks must be fetchable in both directions of a session with the daemon's data-plane gate installed on both sides, a failed fetch must name its cause, and concurrent edits must converge with the gate installed.

mod p2p_harness;

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use cascade_engine::backend::Backend;
use cascade_engine::manage::{DataAccess, DataAuthority, DeviceId};
use p2p_harness::{Node, assert_eventually, cut, link, trust_all};

const DOC: &str = "doc.txt";

/// The daemon always installs a data-plane authority; with no grants on the
/// node it answers full access for a verified peer, as this one does.
#[derive(Debug)]
struct OpenAuthority;

#[async_trait]
impl DataAuthority for OpenAuthority {
    async fn data_access(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _presented_token: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<DataAccess> {
        Ok(DataAccess {
            read: true,
            write: true,
        })
    }

    async fn quarantine_received(
        &self,
        _peer: &DeviceId,
        _folder: &str,
        _path: &str,
        _file_json: &str,
        _observed_at: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

async fn install_authority(nodes: &[&Node]) {
    for node in nodes {
        node.backend
            .sync()
            .set_data_authority(Arc::new(OpenAuthority))
            .await;
    }
}

/// With the data-plane authority installed on both nodes, as the daemon
/// does, the dialling side fetches a block only the listener holds and the
/// listening side fetches a block only the dialler holds.
#[tokio::test]
async fn blocks_fetch_both_ways_with_the_authority_installed() {
    let dialler = Node::new("dialler");
    let mut listener = Node::new("listener");
    trust_all(&[&dialler, &listener]).await;
    install_authority(&[&dialler, &listener]).await;
    let _link = link(&dialler, &mut listener).await;

    listener
        .put("from-listener.txt", "held by the listener")
        .await;
    dialler.put("from-dialler.txt", "held by the dialler").await;
    assert_eventually("the dialler to read the listener's file", || async {
        dialler.read("from-listener.txt").await.as_deref() == Some("held by the listener")
    })
    .await;
    assert_eventually("the listener to read the dialler's file", || async {
        listener.read("from-dialler.txt").await.as_deref() == Some("held by the dialler")
    })
    .await;
}

/// A block missing locally with no peer connected fails with an error that
/// says so, rather than one that blames the peers.
#[tokio::test]
async fn download_with_no_peer_connected_says_so() {
    let a = Node::new("a");
    let mut b = Node::new("b");
    trust_all(&[&a, &b]).await;
    let session = link(&a, &mut b).await;
    a.put(DOC, "only on a").await;
    assert_eventually("b to receive doc.txt", || async { b.has(DOC).await }).await;
    cut(&a, &b, session).await;

    let entry = b.backend.metadata(Path::new(DOC)).await.unwrap();
    let error = b.backend.download(&entry).await.unwrap_err();
    assert!(
        format!("{error:#}").contains("no peer is connected"),
        "the error must name the cause, got: {error:#}",
    );
}

/// Ten rounds of two connected peers writing [`DOC`] at the same moment, with
/// the authority installed on both, each converge: both peers hold the same
/// readable files. Either the writes were concurrent, and one payload is at
/// the path with the other as a conflict copy, or one write landed after the
/// other had arrived, and its version vector shows it superseded the other.
/// A write carries no expected prior version, so the second case is an
/// overwrite rather than a conflict.
#[tokio::test]
async fn live_concurrent_edits_converge_ten_of_ten_with_the_authority_installed() {
    for round in 0..10 {
        let a = Node::new("a");
        let mut b = Node::new("b");
        trust_all(&[&a, &b]).await;
        install_authority(&[&a, &b]).await;
        let _link = link(&a, &mut b).await;
        let (from_a, from_b) = (format!("A{round}"), format!("B{round}"));
        tokio::join!(a.put(DOC, &from_a), b.put(DOC, &from_b));
        assert_eventually(&format!("round {round} to converge"), || async {
            let (names_a, names_b) = (a.names().await, b.names().await);
            if names_a != names_b || a.version(DOC) != b.version(DOC) {
                return false;
            }
            let mut bodies = Vec::new();
            for name in &names_a {
                let (body_a, body_b) = (a.read(name).await, b.read(name).await);
                if body_a.is_none() || body_a != body_b {
                    return false;
                }
                bodies.extend(body_a);
            }
            bodies.sort();
            let superseded = a.version(DOC).is_some_and(|version| version.len() == 2);
            bodies == vec![from_a.clone(), from_b.clone()]
                || (superseded && (bodies == [from_a.clone()] || bodies == [from_b.clone()]))
        })
        .await;
    }
}
