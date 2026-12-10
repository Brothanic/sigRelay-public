//! Keys, page digests and page encryption (design §1.7). Locked primitives only:
//! HMAC-SHA-384, SHA-384 and XChaCha20-Poly1305.
use super::format::{Domain, FileContext, Kind, SEAL_LEN};
use super::Error;
use chacha20poly1305::{
    aead::{AeadInOut, Buffer, KeyInit},
    Tag, XChaCha20Poly1305, XNonce,
};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha384};
use zeroize::Zeroizing;

/// Maps an identity's key data to its 16-byte entry key.
pub trait KeyFn {
    fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], Error>;
}

/// The production key function: the first 16 bytes of
/// HMAC-SHA-384(K_fp, ASCII domain name ‖ key data).
pub struct HmacKeys<'a>(pub &'a [u8; 32]);
impl KeyFn for HmacKeys<'_> {
    fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], Error> {
        let mut mac =
            <Hmac<Sha384> as hmac::KeyInit>::new_from_slice(self.0).map_err(|_| Error::Corrupt)?;
        mac.update(domain.name());
        mac.update(identity);
        let full = mac.finalize().into_bytes();
        prefix::<16>(&full)
    }
}

/// First 32 bytes of SHA-384(`"SRV2PAGE"` ‖ trie ‖ view ‖ `u32` generation ‖ `u64`
/// offset ‖ the whole frame). A view outside §1.1 is [`Error::Invalid`].
pub(super) fn page_digest(
    kind: Kind,
    context: &FileContext,
    generation: u32,
    offset: u64,
    frame: &[u8],
) -> Result<[u8; 32], Error> {
    let view = context.checked_view()?;
    let mut h = Sha384::new();
    h.update(b"SRV2PAGE");
    h.update([kind.byte(), view]);
    h.update(generation.to_be_bytes());
    h.update(offset.to_be_bytes());
    h.update(frame);
    prefix::<32>(&h.finalize())
}

fn prefix<const N: usize>(bytes: &[u8]) -> Result<[u8; N], Error> {
    bytes.first_chunk::<N>().copied().ok_or(Error::Corrupt)
}

/// AAD = generation header ‖ `u64` offset ‖ `u32` L.
fn aad(header: &[u8], offset: u64, length: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(header.len().saturating_add(12));
    out.extend(header);
    out.extend(offset.to_be_bytes());
    out.extend(length.to_be_bytes());
    out
}

/// Encrypt one page plaintext into its frame `u32 L ‖ nonce ‖ ciphertext ‖ tag`.
pub(super) fn seal(
    key: &[u8; 32],
    header: &[u8],
    offset: u64,
    nonce: [u8; 24],
    plain: &[u8],
) -> Result<Vec<u8>, Error> {
    let length = plain
        .len()
        .checked_add(SEAL_LEN)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(Error::Corrupt)?;
    // Sized exactly before the plaintext is copied in; encrypted in place.
    let mut body = Zeroizing::new(Vec::with_capacity(plain.len().saturating_add(16)));
    body.extend_from_slice(plain);
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| Error::Corrupt)?;
    let tag = cipher
        .encrypt_inout_detached(
            &XNonce::from(nonce),
            &aad(header, offset, length),
            body.as_mut_slice().into(),
        )
        .map_err(|_| Error::Corrupt)?;
    Buffer::extend_from_slice(&mut *body, &tag).map_err(|_| Error::Corrupt)?;
    let capacity = usize::try_from(length).map_err(|_| Error::Corrupt)?;
    let mut frame = Vec::with_capacity(capacity.saturating_add(4));
    frame.extend(length.to_be_bytes());
    frame.extend(nonce);
    frame.extend(body.iter());
    Ok(frame)
}

/// Decrypt a frame whose digest was already checked, into a zeroizing buffer.
pub(super) fn open(
    key: &[u8; 32],
    header: &[u8],
    offset: u64,
    frame: &[u8],
) -> Result<Zeroizing<Vec<u8>>, Error> {
    let (length, rest) = frame.split_first_chunk::<4>().ok_or(Error::Corrupt)?;
    let length = u32::from_be_bytes(*length);
    let (nonce, sealed) = rest.split_first_chunk::<24>().ok_or(Error::Corrupt)?;
    let split = sealed.len().checked_sub(16).ok_or(Error::Corrupt)?;
    let mut plain = Zeroizing::new(sealed.to_vec());
    let (body, tag) = plain.split_at_mut(split);
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| Error::Corrupt)?;
    cipher
        .decrypt_inout_detached(
            &XNonce::from(*nonce),
            &aad(header, offset, length),
            body.into(),
            <&Tag>::try_from(&*tag).map_err(|_| Error::Corrupt)?,
        )
        .map_err(|_| Error::Corrupt)?;
    plain.truncate(split);
    Ok(plain)
}
