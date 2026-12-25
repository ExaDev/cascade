//! Direct connections between peers, on which both ends prove their device id.
//!
//! The transport is wire-mesh's: mutual TLS 1.3 over TCP whose only key exchange is X25519MLKEM768, so what a session carried cannot be read later by whoever recorded it and then has a quantum computer. Each end proves the key of the certificate it presents.
//!
//! wire-mesh names a device by the hash of its public key and Cascade by the hash of its whole certificate, so the handshake alone does not settle which Cascade device the peer is. [`ConnectionManager`] compares the certificate the peer proved with the devices it may be, before it hands the stream to anyone. A connection it returns therefore always leads to a device that was expected, and nothing is sent to any other.
//!
//! Direct connections only. A session through a relay is sealed by [`crate::sealed`].

use std::net::SocketAddr;

use anyhow::{Context, Result};
use tokio::net::TcpStream;
use wire_mesh_tokio::adapters::{AuthenticatedStream, TlsIdentity, TlsTransport};

use crate::discovery::DiscoveredPeer;
use cascade_engine::p2p::identity::{DeviceIdentity, derive_device_id};

/// Makes and accepts direct connections as one device.
///
/// Which peer to reach through a relay instead is decided one layer up, in the sync engine.
#[derive(Debug)]
pub struct ConnectionManager {
    /// Our device identity (certificate + key).
    identity: DeviceIdentity,
    /// Device IDs we accept connections from.
    trusted_device_ids: Vec<String>,
}

/// `identity` as wire-mesh takes one.
///
/// # Errors
///
/// The certificate or the key is not PEM of the kind [`DeviceIdentity::generate`] makes.
pub(crate) fn tls_identity(identity: &DeviceIdentity) -> Result<TlsIdentity> {
    TlsIdentity::from_pem(&identity.cert_pem, &identity.key_pem)
        .context("reading this device's certificate and key")
}

impl ConnectionManager {
    /// Create a connection manager with our identity and trusted peers.
    #[must_use]
    pub const fn new(identity: DeviceIdentity, trusted_device_ids: Vec<String>) -> Self {
        Self {
            identity,
            trusted_device_ids,
        }
    }

    /// Connect to `peer`, which must prove that it is the device named.
    ///
    /// Returns only the connection. A dial observes nothing useful about the peer's reachability: the address is the one just dialled, which the peer knows. Peer-as-`STUN` observations therefore come only from [`Self::accept`].
    ///
    /// # Errors
    ///
    /// Nobody answers at the address, or whoever does is not the device `peer` names.
    pub async fn connect(&self, peer: &DiscoveredPeer) -> Result<AuthenticatedStream> {
        let DiscoveredPeer { device_id, address } = peer;
        let stream = TlsTransport::new(tls_identity(&self.identity)?)
            .connect_unpinned(*address)
            .await
            .with_context(|| format!("connecting directly to peer {device_id} at {address}"))?;
        let answered = derive_device_id(stream.peer_certificate());
        anyhow::ensure!(
            answered == *device_id,
            "untrusted server device {answered} at {address}; expected {device_id}"
        );
        Ok(stream)
    }

    /// Accept an incoming connection from one of the trusted devices.
    ///
    /// Returns the device ID the peer proved, the source address this side saw it come from, and the connection. The address is that of the live socket, so behind a `NAT` it is the one the `NAT` mapped the peer to, which is what the peer can learn from it once it is echoed back.
    ///
    /// # Errors
    ///
    /// The handshake did not finish in time, the peer presented no certificate, or it proved a device that is not trusted. The peer of a refused connection has completed its side of the handshake, and finds the connection closed.
    pub async fn accept(
        &self,
        stream: TcpStream,
    ) -> Result<(String, SocketAddr, AuthenticatedStream)> {
        let observed_addr = stream
            .peer_addr()
            .context("reading observed peer address from accepted socket")?;
        let stream = TlsTransport::new(tls_identity(&self.identity)?)
            .authenticated_acceptor()
            .context("building the TLS acceptor")?
            .accept(stream)
            .await
            .context("TLS handshake with incoming peer")?;
        let device_id = derive_device_id(stream.peer_certificate());
        anyhow::ensure!(
            self.trusted_device_ids.contains(&device_id),
            "untrusted client device {device_id}"
        );
        Ok((device_id, observed_addr, stream))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::pki_types::PrivateKeyDer;
    use rustls::pki_types::pem::PemObject;
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsConnector;
    use tokio_rustls::rustls;

    /// Both ends of an attempt by `client` to reach, at an address where `server` listens, the device `expected`.
    async fn attempt(
        client: &ConnectionManager,
        server: &ConnectionManager,
        expected: &str,
    ) -> (
        Result<AuthenticatedStream>,
        Result<(String, SocketAddr, AuthenticatedStream)>,
    ) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let peer = DiscoveredPeer {
            device_id: expected.to_owned(),
            address: listener.local_addr().unwrap(),
        };
        tokio::join!(client.connect(&peer), async {
            let (stream, _) = listener.accept().await.unwrap();
            server.accept(stream).await
        })
    }

    fn device() -> DeviceIdentity {
        DeviceIdentity::generate().unwrap()
    }

    #[tokio::test]
    async fn two_devices_that_trust_each_other_connect_and_name_each_other() {
        let (a, b) = (device(), device());
        let client = ConnectionManager::new(a.clone(), vec![b.device_id.clone()]);
        let server = ConnectionManager::new(b.clone(), vec![a.device_id.clone()]);
        let (connected, accepted) = attempt(&client, &server, &b.device_id).await;
        let mut connected = connected.unwrap();
        let (device_id, observed, mut accepted) = accepted.unwrap();
        assert_eq!(device_id, a.device_id);
        assert!(observed.ip().is_loopback());

        connected.write_all(b"hello").await.unwrap();
        connected.flush().await.unwrap();
        let mut received = [0; 5];
        accepted.read_exact(&mut received).await.unwrap();
        assert_eq!(&received, b"hello");
    }

    #[tokio::test]
    async fn accept_rejects_untrusted_device_id() {
        let (attacker, victim) = (device(), device());
        let server = ConnectionManager::new(victim.clone(), vec!["TRUSTED-PEER".to_owned()]);
        let client = ConnectionManager::new(attacker.clone(), vec![victim.device_id.clone()]);
        let (connected, accepted) = attempt(&client, &server, &victim.device_id).await;
        let error = accepted
            .expect_err("expected accept to reject the untrusted peer")
            .to_string();
        assert!(error.contains(&attacker.device_id), "{error}");
        // The attacker learns nothing over the connection it believes it has.
        let mut received = Vec::new();
        let read = connected.unwrap().read_to_end(&mut received).await;
        assert!(read.is_err() || received.is_empty());
    }

    #[tokio::test]
    async fn connect_rejects_a_server_that_is_another_device() {
        let (client, server, expected) = (device(), device(), device());
        let trusted = vec![client.device_id.clone()];
        let server_id = server.device_id.clone();
        let (connected, _) = attempt(
            &ConnectionManager::new(client, vec![expected.device_id.clone()]),
            &ConnectionManager::new(server, trusted),
            &expected.device_id,
        )
        .await;
        let error = connected
            .expect_err("expected client to reject server with wrong device ID")
            .to_string();
        assert!(error.contains(&server_id), "{error}");
    }

    /// Takes whoever answers for the server, so that a test sees only what the server makes of its client.
    #[derive(Debug)]
    struct AnyServer;

    impl rustls::client::danger::ServerCertVerifier for AnyServer {
        fn verify_server_cert(
            &self,
            _: &rustls::pki_types::CertificateDer<'_>,
            _: &[rustls::pki_types::CertificateDer<'_>],
            _: &rustls::pki_types::ServerName<'_>,
            _: &[u8],
            _: rustls::pki_types::UnixTime,
        ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            _: &[u8],
            _: &rustls::pki_types::CertificateDer<'_>,
            _: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            Err(rustls::PeerIncompatible::Tls12NotOffered.into())
        }

        fn verify_tls13_signature(
            &self,
            _: &[u8],
            _: &rustls::pki_types::CertificateDer<'_>,
            _: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
        }

        fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
            vec![rustls::SignatureScheme::ECDSA_NISTP256_SHA256]
        }
    }

    /// Everybody can know a device's certificate. The device id in it is worth something only because the peer has to sign the handshake with its key.
    #[tokio::test]
    async fn a_client_without_the_key_of_the_certificate_it_presents_is_refused() {
        let (trusted, attacker) = (device(), device());
        let server = ConnectionManager::new(device(), vec![trusted.device_id.clone()]);
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        for (key_of, accepted) in [(&trusted, true), (&attacker, false)] {
            let key = PrivateKeyDer::from_pem_slice(key_of.key_pem.as_bytes()).unwrap();
            // Unlike the usual constructor, this one lets the certificate and the key differ.
            let certified = rustls::sign::CertifiedKey::new(
                vec![trusted.cert_der().unwrap().into()],
                provider.key_provider.load_private_key(key).unwrap(),
            );
            let config = rustls::ClientConfig::builder_with_provider(provider.clone())
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(AnyServer))
                .with_client_cert_resolver(Arc::new(rustls::sign::SingleCertAndKey::from(
                    certified,
                )));
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let (_client, result) = tokio::join!(
                async {
                    let stream = TcpStream::connect(address).await.unwrap();
                    TlsConnector::from(Arc::new(config))
                        .connect(address.ip().into(), stream)
                        .await
                },
                async {
                    let (stream, _) = listener.accept().await.unwrap();
                    server.accept(stream).await
                }
            );
            assert_eq!(result.is_ok(), accepted, "{result:?}");
        }
    }
}
