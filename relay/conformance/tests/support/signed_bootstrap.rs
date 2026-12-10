//! Shared ordinary test data. Only the test peer holds the signing and receive keys.
use ed25519_dalek::{Signer, SigningKey};
use ml_dsa::{MlDsa65, Seed, SigningKey as MlSigningKey};
use rand::{rngs::StdRng, SeedableRng};
use sigrelay_crypto::{
    login::provisioning::key_commitment,
    messaging::{self, DirectionSecret, MessageKey},
    XWingSecret,
};
use sigrelay_relay_conformance::{reference::MIRROR_CONTEXT, suite};
use sigrelay_relay_interface::{boundary, object, storage};
use sigrelay_wire::{
    codec::{Core, Kind},
    contexts::MessageHeader,
    SelectedWireProfile as P,
};
use zeroize::Zeroizing;

#[path = "bootstrap_pin.rs"]
mod pin;
#[path = "bootstrap_reader.rs"]
pub mod reader;

pub const RELEASED_AT: u64 = 100;
pub const END: u64 = RELEASED_AT + 31 * 86_400_000;
pub const CONTEXT: [u8; 32] = [5; 32];
pub const KEY_ID: [u8; 32] = [7; 32];

#[derive(Clone, Copy)]
struct Publisher {
    role: u16,
    context: [u8; 32],
    direction: u16,
    key_id: [u8; 32],
    control_id: [u8; 32],
    seed: u8,
}

const P1: Publisher = Publisher {
    role: 0x8201,
    context: CONTEXT,
    direction: 0x8300,
    key_id: KEY_ID,
    control_id: [25; 32],
    seed: 40,
};
const P0: Publisher = Publisher {
    role: 0x8200,
    context: MIRROR_CONTEXT,
    direction: 0x8301,
    key_id: [15; 32],
    control_id: [26; 32],
    seed: 90,
};

pub struct Signed {
    pub item: Vec<u8>,
    pub markers: [Vec<u8>; 2],
    pub digest: [u8; 48],
    publisher: Publisher,
    released_at: u64,
    receive_public: [u8; 1216],
}

fn xwing(seed: u8) -> [u8; 1216] {
    XWingSecret::from_seed(Zeroizing::new([seed; 32]))
        .public_key()
        .unwrap()
}

fn signature(publisher: Publisher, digest: [u8; 48]) -> Vec<u8> {
    let mut tbs = b"SRB1".to_vec();
    for field in [
        1,
        2,
        Kind::ReleaseItemCore as u16,
        Kind::ReleaseItemCore.schema(),
    ] {
        tbs.extend(field.to_be_bytes());
    }
    tbs.extend(136u32.to_be_bytes());
    tbs.extend(&P::TUPLE[..6]);
    for field in [0x8000u16, 0x840e, 0x8003] {
        tbs.extend(field.to_be_bytes());
    }
    tbs.extend(publisher.context);
    tbs.extend(publisher.direction.to_be_bytes());
    tbs.extend(0x8502u16.to_be_bytes());
    tbs.extend(publisher.control_id);
    tbs.extend(1u64.to_be_bytes());
    tbs.extend(digest);
    assert_eq!(tbs.len(), 152);
    let ed = SigningKey::from_bytes(&[publisher.seed; 32]);
    let ml = MlSigningKey::<MlDsa65>::from_seed(&Seed::from([publisher.seed + 1; 32]));
    let ed_sig = ed.sign(&tbs);
    // Fixed public test coins for reproducibility across backends. Use randomized
    // ML-DSA-65 with empty context, as the peer does for a release.
    let mut coins = StdRng::from_seed([publisher.seed + 2; 32]);
    let ml_sig = ml
        .expanded_key()
        .sign_randomized(&tbs, b"", &mut coins)
        .unwrap();
    let mut proof = 1u16.to_be_bytes().to_vec();
    proof.extend(ed_sig.to_bytes());
    proof.extend(2u16.to_be_bytes());
    proof.extend(ml_sig.encode().as_slice());
    proof
}

fn marker(context: [u8; 32], seq: u64, role: u16, digest: [u8; 48], released_at: u64) -> Vec<u8> {
    let mut b = P::TUPLE.to_vec();
    b.extend(context);
    b.extend(seq.to_be_bytes());
    b.extend(0x9010u16.to_be_bytes());
    b.extend(role.to_be_bytes());
    b.extend(digest);
    b.extend(0u64.to_be_bytes());
    b.extend(released_at.to_be_bytes());
    object(Kind::ReleaseMarker, &b).unwrap()
}

impl Signed {
    pub fn new() -> Self {
        Self::build(P1, [1, 1], RELEASED_AT)
    }

    pub fn other_side(positions: [u64; 2], released_at: u64) -> Self {
        Self::build(P0, positions, released_at)
    }

    fn build(publisher: Publisher, positions: [u64; 2], released_at: u64) -> Self {
        let seed = publisher.seed;
        let receive_public = xwing(seed + 13);
        let mut b = P::TUPLE.to_vec();
        b.extend(publisher.context);
        b.extend(publisher.role.to_be_bytes());
        b.extend(0x9000u16.to_be_bytes()); // BOOTSTRAP
        for n in [0, 0, released_at] {
            b.extend(n.to_be_bytes());
        }
        b.extend(1u16.to_be_bytes()); // no predecessor
        b.extend(1u64.to_be_bytes()); // receiver-control generation
        b.extend(publisher.key_id);
        b.extend(receive_public);
        for i in 0..3 {
            let id = [seed + 21 + i; 32];
            let public = xwing(seed + 31 + i);
            b.extend(key_commitment(0x8a00, &id, &public, boundary()).unwrap());
        }
        for _ in 0..3 {
            b.extend(1u16.to_be_bytes()); // absent transport, contribution and rotation
        }
        b.extend([seed + 36; 32]);
        let core = Core::decode(Kind::ReleaseItemCore, &b, boundary()).unwrap();
        let mut framed = vec![0; b.len() + 28];
        assert_eq!(core.encode_digest_into(&mut framed).unwrap(), framed.len());
        let digest = storage::final_digest(&framed);
        b.extend(signature(publisher, digest));
        b.extend([1; 48]);
        let item = suite::sealed(object(Kind::ReleaseItem, &b).unwrap());
        pin::verify(&item, publisher.role);
        Self {
            item,
            markers: [
                marker(CONTEXT, positions[0], publisher.role, digest, released_at),
                marker(
                    MIRROR_CONTEXT,
                    positions[1],
                    publisher.role,
                    digest,
                    released_at,
                ),
            ],
            digest,
            publisher,
            released_at,
            receive_public,
        }
    }

    pub fn envelope(&self, id: u8, text: &str, bucket: u16) -> Vec<u8> {
        let header = MessageHeader {
            context: self.publisher.context,
            direction: self.publisher.direction,
            item: self.digest,
            slot: 0,
            key_id: self.publisher.key_id,
            k_p0: 0,
            k_p1: 0,
            sender_generation: 2,
            logical_id: [id; 32],
            attempt_id: [id + 1; 32],
            deadline: self.released_at + 86_400_000,
            bucket,
        };
        let key = MessageKey {
            context: self.publisher.context,
            direction: self.publisher.direction,
            item: self.digest,
            key_id: self.publisher.key_id,
            slot: 0,
            public_key: &self.receive_public,
        };
        let secret = DirectionSecret::from_bytes(Zeroizing::new([80; 32]));
        let content =
            messaging::content(&[id + 2; 32], self.released_at, text, boundary()).unwrap();
        messaging::seal(&header, &key, &secret, &content, boundary()).unwrap()
    }
}
