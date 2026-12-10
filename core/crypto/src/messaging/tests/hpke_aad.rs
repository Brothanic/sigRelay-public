use super::*;
use crate::messaging::fixtures::seal_with_aad;
use crate::tests::aad_cases;

fn header(core: &[u8]) -> MessageHeader {
    let core = Core::decode(Kind::MessageHeader, core, b()).unwrap();
    MessageHeader::decode(&core).unwrap()
}

fn key<'a>(h: &MessageHeader, public_key: &'a [u8; 1216]) -> MessageKey<'a> {
    MessageKey {
        context: h.context,
        direction: h.direction,
        item: h.item,
        key_id: h.key_id,
        slot: h.slot,
        public_key,
    }
}

// V2-CRY-004, V2-MSG-010, V2-WIRE-005: read production ciphertext using the
// independent AAD verbatim. The other HPKE inputs are held constant.
#[test]
fn hpke_aad_message_send_matches_known_bytes() {
    let [canonical, changed, wrong] = aad_cases("message_send");
    let h = header(&canonical.core);
    let private = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let public = private.public_key().unwrap();
    let a = DirectionSecret::from_bytes(Zeroizing::new([8; 32]));
    let key = key(&h, &public);
    let p = content(&[6; 32], 1, "public fixture", b()).unwrap();
    let bytes = seal(&h, &key, &a, &p, b()).unwrap();
    let object = Object::decode(&bytes, b()).unwrap();
    let body = object.core().body();
    assert_eq!(&body[..224], canonical.core.as_slice());

    let info = h.info(&key.item, b()).unwrap();
    let id = h.psk_id(b()).unwrap();
    let open_with_aad = |aad: &[u8; 72]| {
        boxes::open(
            &private,
            &body[224..1344],
            &info,
            aad,
            &body[1348..body.len() - 48],
            Some((&a.0, &id)),
        )
    };
    let opened = open_with_aad(&canonical.aad).unwrap();
    assert!(framing::equal(&opened, &p));
    assert!(open_with_aad(&changed.aad).is_err());
    assert!(open_with_aad(&wrong.aad).is_err());
}

// V2-CRY-004, V2-CRY-011, V2-WIRE-005: seal with independent AAD bytes and
// a valid envelope digest. A deadline-only change keeps HPKE info unchanged.
#[test]
fn hpke_aad_message_open_matches_known_bytes() {
    let [canonical, changed, wrong] = aad_cases("message_open");
    let h = header(&canonical.core);
    let changed_header = header(&changed.core);
    let private = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let public = private.public_key().unwrap();
    let a = DirectionSecret::from_bytes(Zeroizing::new([8; 32]));
    let key = key(&h, &public);
    let p = content(&[6; 32], 1, "public fixture", b()).unwrap();

    for (header, case) in [(&h, &canonical), (&changed_header, &changed)] {
        let bytes = seal_with_aad(header, &key, &a, &p, &case.aad, b());
        let opened = chat(open(&bytes, &key, &private, &a, b())).unwrap();
        assert!(framing::equal(opened.bytes(), &p));
    }
    let stale = seal_with_aad(&changed_header, &key, &a, &p, &canonical.aad, b());
    let unframed = seal_with_aad(&h, &key, &a, &p, &wrong.aad, b());
    for bytes in [stale, unframed] {
        assert_eq!(kind(open(&bytes, &key, &private, &a, b())), UNAUTHENTICATED);
    }
}
