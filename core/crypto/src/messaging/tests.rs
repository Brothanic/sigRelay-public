#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic message fixtures"
)]
use super::{fixtures::seal_any, *};
fn b() -> Boundary<'static> {
    Boundary {
        environment_id: &P::ENVIRONMENT_ID,
        relay_namespace: P::RELAY_NAMESPACE,
        relationship_route: true,
        next_entry_is_envelope: true,
    }
}
const UNAUTHENTICATED: Result<bool, OpenError> = Err(OpenError::Unauthenticated);
/// Ok(true) for chat, Ok(false) for authentic content that is not chat, Err otherwise.
fn kind(opened: Result<Opened, OpenError>) -> Result<bool, OpenError> {
    opened.map(|o| matches!(o, Opened::Chat(_)))
}
fn chat(opened: Result<Opened, OpenError>) -> Option<OpenedContent> {
    match opened {
        Ok(Opened::Chat(content)) => Some(content),
        _ => None,
    }
}
#[test]
fn content_body_keeps_its_initial_allocation() {
    for len in [1, 24, 25, 255, 256, 257, 1025, 4097, 8193, 16383, 16384] {
        let (size, tag) = content_bucket(len).unwrap();
        let mut body = content_buffer(size).unwrap();
        let allocation = (body.as_ptr(), body.capacity());
        let text = "x".repeat(len);
        encode_content_body(&mut body, size, tag, &[6; 32], 1, &text).unwrap();
        assert_eq!(body.len(), CONTENT_HEADER_LEN + size);
        assert!(allocation == (body.as_ptr(), body.capacity()));
    }
}
#[test]
fn both_directions_and_all_buckets_authenticate_exact_bytes() {
    for direction in [0x8300, 0x8301] {
        let private = XWingSecret::from_seed(Zeroizing::new([7; 32]));
        let public = private.public_key().unwrap();
        let a = DirectionSecret::from_bytes(Zeroizing::new([8; 32]));
        let key = MessageKey {
            context: [1; 32],
            direction,
            item: [2; 48],
            key_id: [3; 32],
            slot: 0,
            public_key: &public,
        };
        for (size, bucket) in [
            (1, 0x8700),
            (257, 0x8701),
            (1025, 0x8702),
            (4097, 0x8703),
            (8193, 0x8704),
            (16384, 0x8704),
        ] {
            let h = MessageHeader {
                context: key.context,
                direction,
                item: key.item,
                slot: 0,
                key_id: key.key_id,
                k_p0: 0,
                k_p1: 0,
                sender_generation: 1,
                logical_id: [4; 32],
                attempt_id: [5; 32],
                deadline: 99,
                bucket,
            };
            let text = "x".repeat(size);
            let p = content(&[6; 32], 1, &text, b()).unwrap();
            let bytes = seal(&h, &key, &a, &p, b()).unwrap();
            let opened = chat(open(&bytes, &key, &private, &a, b())).unwrap();
            assert!(opened.bytes() == p.as_slice());
            let payload = opened.payload();
            assert!(payload.text == text.as_bytes());
            assert!(std::ptr::eq(
                payload.text,
                &opened.bytes()[16 + CONTENT_HEADER_LEN..16 + CONTENT_HEADER_LEN + size]
            ));
            assert!(payload.schema == 0x8000 && payload.id == [6; 32]);
            let mut altered = bytes.clone();
            altered[200] ^= 1;
            assert!(kind(open(&altered, &key, &private, &a, b())) == UNAUTHENTICATED);
            // Even with a recomputed unkeyed final digest, header tampering fails HPKE.
            let end = altered.len() - 48;
            let digest = framing::raw_digest(&altered[..end]);
            altered[end..].copy_from_slice(&digest);
            assert!(kind(open(&altered, &key, &private, &a, b())) == UNAUTHENTICATED);
            let wrong = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
            assert!(kind(open(&bytes, &key, &private, &wrong, b())) == UNAUTHENTICATED);
        }
    }
}
#[test]
fn rejects_key_binding_and_content_bucket_mismatch() {
    let private = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let public = private.public_key().unwrap();
    let key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let a = DirectionSecret::from_bytes(Zeroizing::new([8; 32]));
    let mut h = MessageHeader {
        context: key.context,
        direction: 0x8300,
        item: key.item,
        slot: 0,
        key_id: key.key_id,
        k_p0: 0,
        k_p1: 0,
        sender_generation: 1,
        logical_id: [4; 32],
        attempt_id: [5; 32],
        deadline: 99,
        bucket: 0x8701,
    };
    let p = content(&[6; 32], 1, "fixture", b()).unwrap();
    assert!(seal(&h, &key, &a, &p, b()).is_err());
    h.bucket = 0x8700;
    h.item = [11; 48];
    assert!(seal(&h, &key, &a, &p, b()).is_err());
    assert!(content(&[6; 32], 1, "", b()).is_err());
    assert!(content(&[6; 32], 1, &"x".repeat(16385), b()).is_err());
}
/// Store-history §8.1 open boundary: authentic content that is not well-formed chat text is
/// NotChat with its authenticated header (V2-MSG-020), forgeries are Unauthenticated, and a
/// local key mismatch is Operational whatever the envelope.
#[test]
fn open_separates_not_chat_unauthenticated_and_operational() {
    let private = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let public = private.public_key().unwrap();
    let mut key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let a = DirectionSecret::from_bytes(Zeroizing::new([8; 32]));
    let h = MessageHeader {
        context: key.context,
        direction: 0x8300,
        item: key.item,
        slot: 0,
        key_id: key.key_id,
        k_p0: 0,
        k_p1: 0,
        sender_generation: 1,
        logical_id: [4; 32],
        attempt_id: [5; 32],
        deadline: 99,
        bucket: 0x8700,
    };
    let text = content(&[6; 32], 1, "fixture", b()).unwrap();
    let sealed = seal_any(&h, &key, &a, &text, b());
    assert!(kind(open(&sealed, &key, &private, &a, b())) == Ok(true));
    // The body starts after the object prefix: 60 octets of fields, then the 256 bucket.
    let at = text.len() - 316;
    let mut schema = text.to_vec();
    schema[at + 8..at + 10].copy_from_slice(&0x8001u16.to_be_bytes());
    let mut utf8 = text.to_vec();
    utf8[at + 60] = 0xff;
    for plaintext in [schema, utf8, vec![0; text.len()]] {
        let bytes = seal_any(&h, &key, &a, &plaintext, b());
        let header = match open(&bytes, &key, &private, &a, b()) {
            Ok(Opened::NotChat { header }) => Some(header),
            _ => None,
        };
        assert!(header.is_some_and(|header| header.logical_id == h.logical_id));
        let mut forged = bytes.clone();
        forged[300] ^= 1;
        assert!(kind(open(&forged, &key, &private, &a, b())) == UNAUTHENTICATED);
    }
    let other = XWingSecret::from_seed(Zeroizing::new([9; 32]));
    let other_public = other.public_key().unwrap();
    let bytes = seal_any(&h, &key, &a, &text, b());
    key.public_key = &other_public;
    let operational = Err(OpenError::Operational);
    assert!(kind(open(&bytes, &key, &private, &a, b())) == operational);
    assert!(kind(open(&[0; 8], &key, &private, &a, b())) == operational);
}

mod hpke_aad;
