//! Two ends of a sealed session with a relay between them that the test plays itself.

use crate::protocol::BepMessage;
use cascade_engine::p2p::identity::DeviceIdentity;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use super::*;
use crate::peer_relay::PeerRelayTransport;

/// One end's connection to the relay: what the relay receives from it and what it sends to it.
struct Leg {
    from_end: UnboundedReceiver<BepMessage>,
    to_end: UnboundedSender<Vec<u8>>,
}

fn leg() -> (PeerRelayTransport, Leg) {
    let (outbound, from_end) = mpsc::unbounded_channel();
    let (to_end, inbound) = mpsc::unbounded_channel();
    (
        PeerRelayTransport::new(outbound, inbound),
        Leg { from_end, to_end },
    )
}

/// Pass frames between `a` and `b` both ways, giving each to `alter` on its way, until an end is gone.
fn relay(a: Leg, b: Leg, alter: impl Fn(usize, Vec<u8>) -> Vec<u8> + Clone + Send + 'static) {
    for (mut from, to) in [(a.from_end, b.to_end), (b.from_end, a.to_end)] {
        let alter = alter.clone();
        tokio::spawn(async move {
            let mut count = 0;
            while let Some(BepMessage::RelayData { payload }) = from.recv().await {
                if to.send(alter(count, payload)).is_err() {
                    break;
                }
                count += 1;
            }
        });
    }
}

fn identity() -> DeviceIdentity {
    DeviceIdentity::generate().unwrap()
}

/// A frame of `len` body bytes, as `encode_message` lays one out.
fn frame(len: usize) -> Vec<u8> {
    let mut frame = u32::try_from(len).unwrap().to_be_bytes().to_vec();
    frame.extend((0..len).map(|i| u8::try_from(i % 251).unwrap()));
    frame
}

#[tokio::test]
async fn frames_larger_than_the_window_cross_both_ways_at_once_and_an_end_is_seen() {
    let (a, b) = (identity(), identity());
    let (carrier_a, leg_a) = leg();
    let (carrier_b, leg_b) = leg();
    relay(leg_a, leg_b, |_, payload| payload);
    let (at_a, at_b) = tokio::join!(
        SealedTransport::establish(carrier_a, &a, &b.device_id, None),
        SealedTransport::establish(carrier_b, &b, &a.device_id, None),
    );
    let (mut read_a, mut write_a) = at_a.unwrap().split();
    let (mut read_b, mut write_b) = at_b.unwrap().split();

    let large = frame(usize::try_from(WINDOW).unwrap() + 1);
    let small = frame(3);
    let (sent_a, sent_b, got_a, got_b) = tokio::join!(
        async {
            write_a.send_frame(&large).await?;
            write_a.send_frame(&small).await
        },
        write_b.send_frame(&large),
        read_a.recv_frame(),
        async { (read_b.recv_frame().await, read_b.recv_frame().await) },
    );
    sent_a.unwrap();
    sent_b.unwrap();
    assert!(got_a.unwrap().unwrap() == large);
    assert!(got_b.0.unwrap().unwrap() == large);
    assert_eq!(got_b.1.unwrap().unwrap(), small);

    write_a.shutdown().await.unwrap();
    assert_eq!(read_b.recv_frame().await.unwrap(), None);
}

/// Everybody can know a device's certificate, since the relay sees it. Showing it first gets another device no further, whichever end asks for the stream: the channel wants the key in it.
#[tokio::test]
async fn a_device_with_another_ones_certificate_is_refused() {
    let mut pair = [identity(), identity()];
    pair.sort_by(|a, b| a.device_id.cmp(&b.device_id));
    let [low, high] = pair;
    for (this, victim) in [(&low, &high), (&high, &low)] {
        let impostor = async |certificate: &DeviceIdentity,
                              own: &DeviceIdentity,
                              carrier: PeerRelayTransport| {
            let (mut reader, mut writer) = carrier.split();
            writer.send_frame(&certificate.cert_der().unwrap()).await?;
            let shown = reader.recv_frame().await?.unwrap();
            let peer = mesh_id_of(&shown, &this.device_id)?;
            SealedTransport::open(reader, writer, own, &this.device_id, peer, None).await
        };
        for (own, opens) in [(victim, true), (&identity(), false)] {
            let (carrier_a, leg_a) = leg();
            let (carrier_b, leg_b) = leg();
            relay(leg_a, leg_b, |_, payload| payload);
            // The impostor plays the victim's part, so that a channel is attempted.
            let own = DeviceIdentity {
                device_id: victim.device_id.clone(),
                ..own.clone()
            };
            let (at_this, _) = tokio::join!(
                SealedTransport::establish(carrier_a, this, &victim.device_id, None),
                tokio::time::timeout(HANDSHAKE_TIMEOUT, impostor(victim, &own, carrier_b)),
            );
            assert_eq!(at_this.is_ok(), opens);
        }
    }
}

/// The relay pairs whoever comes, itself included.
#[tokio::test]
async fn another_device_with_its_own_certificate_is_refused_by_name() {
    let (this, expected, other) = (identity(), identity(), identity());
    let (carrier_a, leg_a) = leg();
    let (carrier_b, leg_b) = leg();
    relay(leg_a, leg_b, |_, payload| payload);
    let (at_this, _) = tokio::join!(
        SealedTransport::establish(carrier_a, &this, &expected.device_id, None),
        SealedTransport::establish(carrier_b, &other, &this.device_id, None),
    );
    let error = at_this.err().unwrap().to_string();
    assert!(error.contains(&other.device_id), "{error}");
}

/// A peer from before sessions were sealed sends its first frame in the clear.
#[tokio::test]
async fn an_unsealed_session_is_refused() {
    let (this, expected) = (identity(), identity());
    let (carrier, leg) = leg();
    let opening = BepMessage::Handshake {
        protocol_version: crate::protocol::PROTOCOL_VERSION,
        domains: Vec::new(),
    };
    leg.to_end
        .send(crate::protocol::encode_message(&opening).unwrap())
        .unwrap();
    let refused = SealedTransport::establish(carrier, &this, &expected.device_id, None).await;
    assert!(refused.is_err());
}

/// A relay that changes a sealed frame ends the session: the frame is dropped, and nothing after it is taken for what should have come.
#[tokio::test]
async fn a_frame_the_relay_altered_is_never_returned() {
    let (a, b) = (identity(), identity());
    let (carrier_a, leg_a) = leg();
    let (carrier_b, leg_b) = leg();
    let altering = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let switch = Arc::clone(&altering);
    relay(leg_a, leg_b, move |_, mut payload| {
        if switch.swap(false, std::sync::atomic::Ordering::SeqCst)
            && let Some(last) = payload.last_mut()
        {
            *last ^= 1;
        }
        payload
    });
    let (at_a, at_b) = tokio::join!(
        SealedTransport::establish(carrier_a, &a, &b.device_id, None),
        SealedTransport::establish(carrier_b, &b, &a.device_id, None),
    );
    let (_read_a, mut write_a) = at_a.unwrap().split();
    let (mut read_b, _write_b) = at_b.unwrap().split();
    write_a.send_frame(&frame(10)).await.unwrap();
    assert_eq!(read_b.recv_frame().await.unwrap().unwrap(), frame(10));

    altering.store(true, std::sync::atomic::Ordering::SeqCst);
    // Either send may already find the session given up.
    let _ = write_a.send_frame(&frame(20)).await;
    let _ = write_a.send_frame(&frame(30)).await;
    let next = tokio::time::timeout(Duration::from_secs(10), read_b.recv_frame()).await;
    assert!(next.unwrap().is_err());
}
