#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]
//! Two connections of one device to the same peer, as a daemon and a command run beside it make.

mod p2p_harness;

use p2p_harness::{FOLDER, Node, assert_eventually, link, trust_all};

/// The command's connection takes the daemon's place while it lasts and gives it back when it ends.
#[tokio::test]
async fn a_peer_reads_from_a_daemon_again_once_a_command_beside_it_has_ended() {
    let daemon = Node::new("daemon");
    let command = daemon.also_in_folder("command", FOLDER);
    let mut peer = Node::new("peer");
    assert_eq!(daemon.id(), command.id());
    trust_all(&[&daemon, &peer]).await;
    trust_all(&[&command, &peer]).await;
    let _daemon_link = link(&daemon, &mut peer).await;
    daemon.put("before.txt", "from the daemon").await;
    assert_eventually("the peer to read from the daemon", || async {
        peer.read("before.txt").await.as_deref() == Some("from the daemon")
    })
    .await;

    let command_link = link(&command, &mut peer).await;
    command.put("during.txt", "from the command").await;
    assert_eventually("the peer to read from the command", || async {
        peer.read("during.txt").await.as_deref() == Some("from the command")
    })
    .await;
    drop(command_link);
    command.shut_down().await;

    daemon.put("after.txt", "from the daemon again").await;
    assert_eventually("the peer to read from the daemon again", || async {
        peer.read("after.txt").await.as_deref() == Some("from the daemon again")
    })
    .await;
}
