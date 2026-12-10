//! E2-opus-02 (V2-SCHED-028, V2-ENC-006, A.22): both contribution decoders reject an
//! item index above J_max = 2^62 - 1; interval and target_side_slot stay unbounded u64.
use super::*;

const J: u64 = (1 << 62) - 1;
/// ContributionPlaintextCore 0x8118: Tup, direction_context_id, interval, index, contribution.
fn plaintext(interval: u64, index: u64) -> Vec<u8> {
    let mut body = SelectedWireProfile::TUPLE.to_vec();
    body.extend([1; 32]);
    body.extend(interval.to_be_bytes());
    body.extend(index.to_be_bytes());
    body.extend([0; 32]);
    body
}
/// ContributionHeaderCore 0x8119: Tup, direction_context_id, side_role, interval, index,
/// target_side_slot, target_key_id, item_nonce.
fn header(interval: u64, index: u64, slot: u64) -> Vec<u8> {
    let mut body = SelectedWireProfile::TUPLE.to_vec();
    body.extend([1; 32]);
    body.extend(0x8200u16.to_be_bytes());
    body.extend(interval.to_be_bytes());
    body.extend(index.to_be_bytes());
    body.extend(slot.to_be_bytes());
    body.extend([2; 32]);
    body.extend([3; 32]);
    body
}
fn digest_frame(kind: Kind, body: &[u8]) -> Vec<u8> {
    let core = Core::decode(kind, body, boundary()).unwrap();
    let mut out = vec![0; body.len() + 28];
    core.encode_digest_into(&mut out).unwrap();
    out
}
/// The same digest frame, built without the decoder, so a rejecting body can be framed.
fn raw_digest_frame(kind: Kind, body: &[u8]) -> Vec<u8> {
    let mut out = b"SRB1".to_vec();
    out.extend([0, 1, 0, 1]);
    out.extend((kind as u16).to_be_bytes());
    out.extend(kind.schema().to_be_bytes());
    out.extend(u32::try_from(body.len() + 12).unwrap().to_be_bytes());
    out.extend(&SelectedWireProfile::TUPLE[..6]);
    out.extend((kind as u16).to_be_bytes());
    out.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
    out.extend(body);
    out
}

#[test]
fn contribution_indexes_stop_at_j_max_in_both_a22_decoders() {
    let b = boundary();
    // Accepted at the ceiling, and with every other u64 field at its maximum.
    let at = plaintext(u64::MAX, J);
    assert!(Core::decode(Kind::ContributionPlaintext, &at, b).is_ok());
    assert!(Object::decode(&frame(Kind::ContributionPlaintext, &at), b).is_ok());
    let at = header(u64::MAX, J, u64::MAX);
    assert!(Core::decode(Kind::ContributionHeader, &at, b).is_ok());
    let digest = digest_frame(Kind::ContributionHeader, &at);
    assert!(digest == raw_digest_frame(Kind::ContributionHeader, &at));
    assert!(DigestFrame::decode(&digest, b).is_ok());
    for index in [J + 1, 1 << 63, u64::MAX] {
        let above = plaintext(1, index);
        assert!(Core::decode(Kind::ContributionPlaintext, &above, b).is_err());
        assert!(Object::decode(&frame(Kind::ContributionPlaintext, &above), b).is_err());
        let above = header(1, index, 1);
        assert!(Core::decode(Kind::ContributionHeader, &above, b).is_err());
        let digest = raw_digest_frame(Kind::ContributionHeader, &above);
        assert!(DigestFrame::decode(&digest, b).is_err());
    }
}
