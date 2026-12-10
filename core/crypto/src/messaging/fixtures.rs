#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic message fixtures"
)]
use super::*;

/// `seal` without its plaintext checks, to build authentic envelopes around any content.
pub(super) fn seal_any(
    h: &MessageHeader,
    key: &MessageKey<'_>,
    a: &DirectionSecret,
    p: &[u8],
    b: Boundary<'_>,
) -> Vec<u8> {
    let hb = h.encode(b).unwrap();
    let core = Core::decode(Kind::MessageHeader, &hb, b).unwrap();
    let aad = hpke_aad(&core, &framing::digest(&core).unwrap()).unwrap();
    seal_with_aad(h, key, a, p, &aad, b)
}

pub(super) fn seal_with_aad(
    h: &MessageHeader,
    key: &MessageKey<'_>,
    a: &DirectionSecret,
    p: &[u8],
    aad: &[u8; 72],
    b: Boundary<'_>,
) -> Vec<u8> {
    let hb = h.encode(b).unwrap();
    let info = h.info(&key.item, b).unwrap();
    let id = h.psk_id(b).unwrap();
    let (enc, ct) = boxes::seal(key.public_key, &info, aad, p, Some((&a.0, &id))).unwrap();
    let mut body = hb.to_vec();
    body.extend(enc);
    body.extend(u32::try_from(ct.len()).unwrap().to_be_bytes());
    body.extend(ct);
    body.extend([1; 48]);
    let mut out = framing::object(Kind::MessageEnvelope, &body, b).unwrap();
    let end = out.len() - 48;
    let digest = framing::raw_digest(&out[..end]);
    out[end..].copy_from_slice(&digest);
    out.to_vec()
}
/// Seals synthetic content with an unsupported schema for native receive tests.
#[cfg(all(feature = "proto-fixtures", debug_assertions))]
pub fn seal_non_chat(
    header: &MessageHeader,
    key: &MessageKey<'_>,
    secret: &DirectionSecret,
    b: Boundary<'_>,
) -> Vec<u8> {
    let mut plaintext = content(&[6; 32], 100, "synthetic fixture", b).unwrap();
    // EncryptedContent starts with the 16-byte object prefix, then the 8-byte profile tuple.
    plaintext[24..26].copy_from_slice(&0x8001u16.to_be_bytes());
    seal_any(header, key, secret, &plaintext, b)
}
