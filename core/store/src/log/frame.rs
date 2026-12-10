//! Record frames (§1.3): `u32 L ‖ nonce(24) ‖ ciphertext ‖ tag(16)`, XChaCha20-Poly1305 under the
//! log key, AAD = segment header ‖ `u64` record index ‖ `u32` offset ‖ `u32` L.
use super::{Error, Scope};
use chacha20poly1305::{
    aead::{AeadInOut, KeyInit},
    Tag, XChaCha20Poly1305, XNonce,
};
use zeroize::Zeroizing;

/// A view outside §1.1 is [`Error::Invalid`] (the segment header re-checks it).
pub(super) fn aad(
    scope: &Scope,
    segment: u32,
    index: u64,
    offset: u32,
    len: u32,
) -> Result<Vec<u8>, Error> {
    let mut v = scope.segment_header(segment)?;
    v.extend_from_slice(&index.to_be_bytes());
    v.extend_from_slice(&offset.to_be_bytes());
    v.extend_from_slice(&len.to_be_bytes());
    Ok(v)
}

/// The frame for `plaintext`; `aad` must carry its `L` (plaintext + 40).
pub(super) fn seal(
    key: &[u8; 32],
    aad: &[u8],
    plaintext: &[u8],
    nonce: [u8; 24],
) -> Result<Vec<u8>, Error> {
    let len = plaintext.len().checked_add(40).ok_or(Error::Invalid)?;
    let l = u32::try_from(len).map_err(|_| Error::Invalid)?;
    // Sized exactly before the plaintext is copied in, so nothing plaintext-bearing reallocates.
    let mut out = Zeroizing::new(Vec::with_capacity(
        len.checked_add(4).ok_or(Error::Invalid)?,
    ));
    out.extend_from_slice(&l.to_be_bytes());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(plaintext);
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| Error::Invalid)?;
    let body = out.get_mut(28..).ok_or(Error::Invalid)?;
    let tag = cipher
        .encrypt_inout_detached(&XNonce::from(nonce), aad, body.into())
        .map_err(|_| Error::Invalid)?;
    out.extend_from_slice(&tag);
    Ok(std::mem::take(&mut *out))
}

/// Authenticates and decrypts a whole frame into a zeroizing buffer.
pub(super) fn open(key: &[u8; 32], aad: &[u8], frame: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
    let end = frame.len().checked_sub(16).ok_or(Error::Corrupt)?;
    let len = u32::try_from(frame.len().saturating_sub(4)).map_err(|_| Error::Corrupt)?;
    if end <= 28 || frame.get(..4) != Some(&len.to_be_bytes()[..]) {
        return Err(Error::Corrupt);
    }
    let nonce = frame.get(4..28).ok_or(Error::Corrupt)?;
    let tag = frame.get(end..).ok_or(Error::Corrupt)?;
    let mut plain = Zeroizing::new(frame.get(28..end).ok_or(Error::Corrupt)?.to_vec());
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| Error::Corrupt)?;
    cipher
        .decrypt_inout_detached(
            <&XNonce>::try_from(nonce).map_err(|_| Error::Corrupt)?,
            aad,
            plain.as_mut_slice().into(),
            <&Tag>::try_from(tag).map_err(|_| Error::Corrupt)?,
        )
        .map_err(|_| Error::Corrupt)?;
    Ok(plain)
}
