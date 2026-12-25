//! Dialling a relay over TLS as the first thing a process does with TLS.
//!
//! One test, so that nothing else in the process has chosen a cryptography provider before it. It is in this crate because its dependencies enable two of them, `ring` and `aws-lc-rs`, and rustls then refuses to pick one by itself.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use cascade_backend_p2p::discovery::announce::SHARED_SECRET_LEN;
use cascade_backend_p2p::relay::RelayClient;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

#[tokio::test]
async fn the_first_use_of_tls_may_be_a_relay() {
    /// The first byte of a TLS record that holds a handshake message.
    const HANDSHAKE_RECORD: u8 = 22;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let relay = format!("wss://{}", listener.local_addr().unwrap());
    let secret = [7; SHARED_SECRET_LEN];
    let dial = RelayClient::connect_with_secret(&relay, "session", "device", &secret);
    let hear = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        stream.read_u8().await.unwrap()
    };

    let (dialled, first_byte) = tokio::join!(dial, hear);
    assert_eq!(first_byte, HANDSHAKE_RECORD);
    assert!(dialled.is_err(), "the listener hung up");
}
