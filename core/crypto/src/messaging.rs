//! Established-message seal/open only. Pinned key material is supplied by the
//! client after verifying the ReleaseItem which binds it; never trust a bare digest.
use crate::{
    boxes::{self, Rejected, XWingSecret},
    framing,
};
use sigrelay_wire::{
    codec::{Boundary, Core, Kind, Object},
    contexts::{hpke_aad, MessageHeader},
    SelectedWireProfile as P,
};
use std::ops::Range;
use zeroize::Zeroizing;

const CONTENT_HEADER_LEN: usize = 60;
/// Independently provisioned direction A value; no revealing traits.
pub struct DirectionSecret(Zeroizing<[u8; 32]>);
impl DirectionSecret {
    pub fn from_bytes(value: Zeroizing<[u8; 32]>) -> Self {
        Self(value)
    }
}
/// Verified, pinned release-item/key binding. The host owns verification and
/// revocation/currentness, not this cryptographic wrapper.
pub struct MessageKey<'a> {
    pub context: [u8; 32],
    pub direction: u16,
    pub item: [u8; 48],
    pub key_id: [u8; 32],
    pub slot: u16,
    pub public_key: &'a [u8; 1216],
}
fn check(h: &MessageHeader, key: &MessageKey<'_>, b: Boundary<'_>) -> Result<(), Rejected> {
    h.encode(b).map_err(|_| Rejected)?;
    if h.context != key.context
        || h.direction != key.direction
        || h.item != key.item
        || h.key_id != key.key_id
        || h.slot != key.slot
    {
        return Err(Rejected);
    }
    Ok(())
}
/// Why an envelope did not open (store-history design §8.1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenError {
    /// Not authentic for this key: outer decode, kind, outer digest, header decode, header and
    /// key binding, or the AEAD open. Forgeable by anyone who can deliver bytes.
    Unauthenticated,
    /// A local key or provider failure. It says nothing about the envelope.
    Operational,
}
/// An authentic envelope. `NotChat` is authentic content that is not well-formed chat text
/// (wrong kind, bucket, schema or payload framing); it is quarantined inert (V2-MSG-020).
pub enum Opened {
    Chat(OpenedContent),
    NotChat { header: MessageHeader },
}
/// Bounded secret plaintext bytes. Payloads never expose Debug, Display or equality.
pub struct OpenedContent {
    bytes: Zeroizing<Vec<u8>>,
    pub header: MessageHeader,
    id: [u8; 32],
    schema: u16,
    text_range: Range<usize>,
}
impl OpenedContent {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// The decoded chat payload, with the schema read from the content body.
    #[allow(
        clippy::indexing_slicing,
        reason = "decode validates the range into bytes"
    )]
    pub fn payload(&self) -> Payload<'_> {
        Payload {
            id: self.id,
            schema: self.schema,
            text: &self.bytes[self.text_range.clone()],
        }
    }
    /// After a successful AEAD open: chat text, or `None` for NotChat. This holds the checks
    /// `open` made after decryption and the payload arithmetic `payload()` made before.
    fn decode(bytes: Zeroizing<Vec<u8>>, header: MessageHeader, b: Boundary<'_>) -> Option<Self> {
        let o = Object::decode(&bytes, b).ok()?;
        let body = o.core().body();
        if o.core().kind() != Kind::EncryptedContent
            || body.get(54..56) != Some(header.bucket.to_be_bytes().as_slice())
        {
            return None;
        }
        let schema = u16::from_be_bytes(body.get(8..10)?.try_into().ok()?);
        let id: [u8; 32] = body.get(10..42)?.try_into().ok()?;
        let len = u32::from_be_bytes(body.get(50..54)?.try_into().ok()?);
        let end = usize::try_from(len).ok()?.checked_add(CONTENT_HEADER_LEN)?;
        body.get(CONTENT_HEADER_LEN..end)?;
        // The decoded SRBE body is the suffix after the object prefix.
        let body_start = bytes.len().checked_sub(body.len())?;
        let text_range =
            body_start.checked_add(CONTENT_HEADER_LEN)?..body_start.checked_add(end)?;
        if schema != 0x8000 {
            return None;
        }
        Some(Self {
            bytes,
            header,
            id,
            schema,
            text_range,
        })
    }
}
pub struct Payload<'a> {
    pub id: [u8; 32],
    pub schema: u16,
    pub text: &'a [u8],
}
/// Domain-separated local content reconciliation digest (schema + exact payload).
/// This is local replay state, never added to a transmitted envelope.
pub fn payload_digest(schema: u16, text: &[u8]) -> [u8; 48] {
    use sha2::{Digest as _, Sha384};
    let mut d = Sha384::new();
    d.update(schema.to_be_bytes());
    d.update(text);
    d.finalize().into()
}
pub fn content(
    payload_id: &[u8; 32],
    created_at: u64,
    text: &str,
    b: Boundary<'_>,
) -> Result<Zeroizing<Vec<u8>>, Rejected> {
    let (size, tag) = content_bucket(text.len())?;
    let mut body = content_buffer(size)?;
    encode_content_body(&mut body, size, tag, payload_id, created_at, text)?;
    framing::object(Kind::EncryptedContent, &body, b)
}
fn content_bucket(len: usize) -> Result<(usize, u16), Rejected> {
    [
        (256, 0x8700u16),
        (1024, 0x8701),
        (4096, 0x8702),
        (8192, 0x8703),
        (16384, 0x8704),
    ]
    .into_iter()
    .find(|(n, _)| *n >= len)
    .ok_or(Rejected)
}
fn content_buffer(size: usize) -> Result<Zeroizing<Vec<u8>>, Rejected> {
    let len = CONTENT_HEADER_LEN.checked_add(size).ok_or(Rejected)?;
    Ok(Zeroizing::new(Vec::with_capacity(len)))
}
fn encode_content_body(
    body: &mut Zeroizing<Vec<u8>>,
    size: usize,
    tag: u16,
    payload_id: &[u8; 32],
    created_at: u64,
    text: &str,
) -> Result<(), Rejected> {
    body.extend(P::TUPLE);
    body.extend(0x8000u16.to_be_bytes());
    body.extend(payload_id);
    body.extend(created_at.to_be_bytes());
    body.extend(
        u32::try_from(text.len())
            .map_err(|_| Rejected)?
            .to_be_bytes(),
    );
    body.extend(tag.to_be_bytes());
    body.extend(u32::try_from(size).map_err(|_| Rejected)?.to_be_bytes());
    body.extend(text.as_bytes());
    body.resize(CONTENT_HEADER_LEN.checked_add(size).ok_or(Rejected)?, 0);
    Ok(())
}
pub fn seal(
    h: &MessageHeader,
    key: &MessageKey<'_>,
    a: &DirectionSecret,
    plaintext: &[u8],
    b: Boundary<'_>,
) -> Result<Vec<u8>, Rejected> {
    check(h, key, b)?;
    let p = Object::decode(plaintext, b).map_err(|_| Rejected)?;
    if p.core().kind() != Kind::EncryptedContent
        || p.core().body().get(54..56) != Some(h.bucket.to_be_bytes().as_slice())
    {
        return Err(Rejected);
    }
    let hb = h.encode(b).map_err(|_| Rejected)?;
    let core = Core::decode(Kind::MessageHeader, &hb, b).map_err(|_| Rejected)?;
    let info = h.info(&key.item, b).map_err(|_| Rejected)?;
    let aad = hpke_aad(&core, &framing::digest(&core)?).map_err(|_| Rejected)?;
    let id = h.psk_id(b).map_err(|_| Rejected)?;
    let (enc, ct) = boxes::seal(key.public_key, &info, &aad, plaintext, Some((&a.0, &id)))?;
    let mut body = hb.to_vec();
    body.extend(enc);
    body.extend(u32::try_from(ct.len()).map_err(|_| Rejected)?.to_be_bytes());
    body.extend(ct);
    body.extend([1; 48]);
    let mut out = framing::object(Kind::MessageEnvelope, &body, b)?;
    let end = out.len().checked_sub(48).ok_or(Rejected)?;
    let digest = framing::raw_digest(out.get(..end).ok_or(Rejected)?);
    out.get_mut(end..).ok_or(Rejected)?.copy_from_slice(&digest);
    Ok(out.to_vec())
}
pub fn open(
    bytes: &[u8],
    key: &MessageKey<'_>,
    private: &XWingSecret,
    a: &DirectionSecret,
    b: Boundary<'_>,
) -> Result<Opened, OpenError> {
    // A local key failure says nothing about the envelope, so it is checked first.
    let installed = private.public_key().map_err(|_| OpenError::Operational)?;
    if installed.as_slice() != key.public_key {
        return Err(OpenError::Operational);
    }
    let authentic = authenticate(bytes, key, private, a, b);
    let (h, plaintext) = authentic.map_err(|_| OpenError::Unauthenticated)?;
    Ok(match OpenedContent::decode(plaintext, h, b) {
        Some(content) => Opened::Chat(content),
        None => Opened::NotChat { header: h },
    })
}
/// Everything up to and including the AEAD open.
fn authenticate(
    bytes: &[u8],
    key: &MessageKey<'_>,
    private: &XWingSecret,
    a: &DirectionSecret,
    b: Boundary<'_>,
) -> Result<(MessageHeader, Zeroizing<Vec<u8>>), Rejected> {
    let object = Object::decode(bytes, b).map_err(|_| Rejected)?;
    if object.core().kind() != Kind::MessageEnvelope {
        return Err(Rejected);
    }
    let end = bytes.len().checked_sub(48).ok_or(Rejected)?;
    if !framing::equal(
        &framing::raw_digest(bytes.get(..end).ok_or(Rejected)?),
        bytes.get(end..).ok_or(Rejected)?,
    ) {
        return Err(Rejected);
    }
    let body = object.core().body();
    let hc = Core::decode(Kind::MessageHeader, body.get(..224).ok_or(Rejected)?, b)
        .map_err(|_| Rejected)?;
    let h = MessageHeader::decode(&hc).map_err(|_| Rejected)?;
    check(&h, key, b)?;
    let info = h.info(&key.item, b).map_err(|_| Rejected)?;
    let aad = hpke_aad(&hc, &framing::digest(&hc)?).map_err(|_| Rejected)?;
    let id = h.psk_id(b).map_err(|_| Rejected)?;
    let cipher_end = body.len().checked_sub(48).ok_or(Rejected)?;
    let plaintext = boxes::open(
        private,
        body.get(224..1344).ok_or(Rejected)?,
        &info,
        &aad,
        body.get(1348..cipher_end).ok_or(Rejected)?,
        Some((&a.0, &id)),
    )?;
    Ok((h, plaintext))
}
#[cfg(any(test, all(feature = "proto-fixtures", debug_assertions)))]
#[doc(hidden)]
pub mod fixtures;

#[cfg(test)]
mod tests;

/// Secret-safe equality for locally reconciled payload bytes.
pub fn payload_equal(a: &[u8], b: &[u8]) -> bool {
    framing::equal(a, b)
}
