//! The SRV2ENC v3/v4 envelope of the root (design §1.2, §1.9, §1.15): the unchanged header and
//! wrap context, `K_root` from HKDF-SHA-384, and the H and S AEAD sections.
//!
//! Layout: header (context ‖ `u32` wrapped length ‖ wrapped R) ‖ H nonce ‖ `u32` H length ‖ H
//! ciphertext and tag ‖ S nonce ‖ `u32` S length ‖ S ciphertext and tag.
//! AAD_H = header ‖ `"H"` ‖ H nonce ‖ H length; AAD_S = header ‖ `"S"` ‖ S nonce ‖ S length.
//! H holds SHA-384 of the S frame as stored (S nonce ‖ S length ‖ S ciphertext and tag).
use super::{decode_h, decode_s, encode_h, encode_s, Account, Profile, MAX_H, MAX_S};
use crate::keys::{KeyError, PlatformKeys};
use crate::protected::Random;
use crate::reader::Reader;
use crate::{log, trie, Error, P};
use chacha20poly1305::{
    aead::{AeadInOut, Buffer, KeyInit},
    Tag, XChaCha20Poly1305, XNonce,
};
use sha2::{Digest, Sha384};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"SRV2ENC\0";
const CONTEXT_LEN: usize = 114;
const MAX_WRAPPED: usize = 4096;
/// The largest root any build writes: header, H and S frames at their caps.
pub(super) const MAX_ROOT: usize =
    CONTEXT_LEN + 4 + MAX_WRAPPED + 2 * (24 + 4 + 16) + MAX_H + MAX_S;

/// The wrap context: magic, version, tuple, environment, namespace, incarnation.
pub(super) fn context(profile: Profile, namespace: &[u8; 32], incarnation: &[u8; 32]) -> Vec<u8> {
    let mut v = Vec::with_capacity(CONTEXT_LEN);
    v.extend(MAGIC);
    v.extend(profile.version().to_be_bytes());
    v.extend(P::TUPLE);
    v.extend(P::ENVIRONMENT_ID);
    v.extend(namespace);
    v.extend(incarnation);
    v
}

/// The 82-byte guard `state.next`: `SRV2GRD\0`, `u16(1)`, tuple, environment, namespace.
pub fn guard(namespace: &[u8; 32]) -> Vec<u8> {
    let mut v = Vec::with_capacity(82);
    v.extend(b"SRV2GRD\0");
    v.extend(1u16.to_be_bytes());
    v.extend(P::TUPLE);
    v.extend(P::ENVIRONMENT_ID);
    v.extend(namespace);
    v
}

/// The HKDF-SHA-384 subkeys of one account (design §1.9): ikm R, salt the incarnation, info
/// `"SRV2STORE v3 "` ‖ label ‖ namespace, 32 bytes each. A label's kind is the ASCII file letter
/// and its view the numeric byte, as in every header and digest preimage (§1.15).
pub struct Subkeys<'a> {
    pub root: &'a [u8; 32],
    pub incarnation: [u8; 32],
    pub namespace: [u8; 32],
}
impl Subkeys<'_> {
    fn derive(&self, label: &[u8]) -> Result<Zeroizing<[u8; 32]>, Error> {
        let mut info = Vec::new();
        info.extend(b"SRV2STORE v3 ");
        info.extend(label);
        info.extend(self.namespace);
        let mut out = Zeroizing::new([0u8; 32]);
        hkdf::Hkdf::<Sha384>::new(Some(&self.incarnation), self.root)
            .expand(&info, out.as_mut_slice())
            .map_err(|_| Error::Rejected)?;
        Ok(out)
    }
    fn view(view: u8) -> Result<u8, Error> {
        (view <= log::MAX_VIEW)
            .then_some(view)
            .ok_or(Error::Rejected)
    }
    /// `K_root`, which seals H and S.
    pub fn root_key(&self) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.derive(b"root")
    }
    /// `log-` ‖ K ‖ V.
    pub fn log(&self, kind: log::Kind, view: u8) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.derive(&[b'l', b'o', b'g', b'-', kind.letter(), Self::view(view)?])
    }
    /// `idx-x` ‖ V or `idx-y` ‖ V.
    pub fn idx(&self, kind: trie::Kind, view: u8) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.derive(&[b'i', b'd', b'x', b'-', kind.byte(), Self::view(view)?])
    }
    /// `pnd` ‖ V.
    pub fn pending(&self, view: u8) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.derive(&[b'p', b'n', b'd', Self::view(view)?])
    }
    /// `fp` ‖ V, the trie key-function key.
    pub fn fp(&self, view: u8) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.derive(&[b'f', b'p', Self::view(view)?])
    }
}

/// The bounded header fields and the two sections of a root, before any key use.
pub(super) struct Parsed<'a> {
    pub incarnation: [u8; 32],
    pub wrapped: &'a [u8],
    header: &'a [u8],
    h: Section<'a>,
    s: Section<'a>,
    s_frame: &'a [u8],
}
struct Section<'a> {
    nonce: [u8; 24],
    length: [u8; 4],
    ciphertext: &'a [u8],
}

/// Bounded format recognition before any key use or mutation (API freeze §6, revision §2
/// item 2). The magic, version, tuple, environment and namespace come first. With a bound common
/// prefix, a version above 4 and this profile's exactly framed retired root (SRV2ENC v1 for
/// reference, v2 for network) are [`Error::FormatResetRequired`]. Version 0, the other profile's
/// supported or retired version, a different tuple, environment or namespace, another magic (a
/// bare SRV2MSG snapshot names no namespace to check), and any malformed length or trailing byte
/// are [`Error::Rejected`].
pub fn recognize(bytes: &[u8], namespace: &[u8; 32], profile: Profile) -> Result<(), Error> {
    parse(bytes, namespace, profile).map(|_| ())
}

pub(super) const BINDING_LEN: usize = 82;
pub(super) const WRAP_LENGTH_AT: usize = CONTEXT_LEN;

pub(super) enum Layout {
    Supported,
    Retired,
}

/// Classify only the common binding. A retired match still needs exact framing.
pub(super) fn layout(
    prefix: &[u8],
    size: u64,
    namespace: &[u8; 32],
    profile: Profile,
) -> Result<Layout, Error> {
    let mut r = Reader::new(prefix);
    if r.take(8)? != MAGIC {
        return Err(Error::Rejected);
    }
    let version = r.u16()?;
    if r.take(8)? != P::TUPLE || r.take(32)? != P::ENVIRONMENT_ID || r.take(32)? != namespace {
        return Err(Error::Rejected);
    }
    if version == profile.version() {
        return Ok(Layout::Supported);
    }
    if version > 4 {
        return Err(Error::FormatResetRequired);
    }
    let retired = match profile {
        Profile::Reference => 1,
        Profile::Network => 2,
    };
    if version != retired || size > crate::protected::MAX_BLOB as u64 {
        return Err(Error::Rejected);
    }
    Ok(Layout::Retired)
}

/// The ciphertext length word follows wrapped R and a 24-byte nonce.
pub(super) fn retired_length_at(wrapped: [u8; 4]) -> Result<usize, Error> {
    let n = usize::try_from(u32::from_be_bytes(wrapped)).map_err(|_| Error::Rejected)?;
    if !(1..=MAX_WRAPPED).contains(&n) {
        return Err(Error::Rejected);
    }
    WRAP_LENGTH_AT
        .checked_add(4 + 24)
        .and_then(|at| at.checked_add(n))
        .ok_or(Error::Rejected)
}

pub(super) fn retired_error(at: usize, length: [u8; 4], size: u64) -> Error {
    let length = u32::from_be_bytes(length);
    let end = (at as u64)
        .checked_add(4)
        .and_then(|n| n.checked_add(u64::from(length)));
    if length >= 16 && end == Some(size) {
        Error::FormatResetRequired
    } else {
        Error::Rejected
    }
}

pub(super) fn parse<'a>(
    bytes: &'a [u8],
    namespace: &[u8; 32],
    profile: Profile,
) -> Result<Parsed<'a>, Error> {
    let size = bytes.len() as u64;
    if let Layout::Retired = layout(bytes, size, namespace, profile)? {
        let word = |at| {
            bytes
                .get(at..)
                .and_then(|rest: &[u8]| rest.first_chunk::<4>())
                .copied()
                .ok_or(Error::Rejected)
        };
        let at = retired_length_at(word(WRAP_LENGTH_AT)?)?;
        return Err(retired_error(at, word(at)?, size));
    }
    let mut r = Reader::new(bytes);
    // `layout` checked the whole common binding.
    r.take(BINDING_LEN)?;
    if bytes.len() > MAX_ROOT {
        return Err(Error::Rejected);
    }
    let incarnation = r.array()?;
    let n = r.count(MAX_WRAPPED, 1)?;
    if n == 0 {
        return Err(Error::Rejected);
    }
    let wrapped = r.take(n)?;
    let header_len = bytes
        .len()
        .checked_sub(r.remaining().len())
        .ok_or(Error::Rejected)?;
    let header = bytes.get(..header_len).ok_or(Error::Rejected)?;
    let h = section(&mut r, MAX_H)?;
    let s_start = bytes
        .len()
        .checked_sub(r.remaining().len())
        .ok_or(Error::Rejected)?;
    let s_frame = bytes.get(s_start..).ok_or(Error::Rejected)?;
    let s = section(&mut r, MAX_S)?;
    if !r.remaining().is_empty() {
        return Err(Error::Rejected);
    }
    Ok(Parsed {
        incarnation,
        wrapped,
        header,
        h,
        s,
        s_frame,
    })
}

fn section<'a>(r: &mut Reader<'a>, cap: usize) -> Result<Section<'a>, Error> {
    let nonce = r.array()?;
    let length: [u8; 4] = r.array()?;
    let n = usize::try_from(u32::from_be_bytes(length)).map_err(|_| Error::Rejected)?;
    if n < 16 || n > cap.saturating_add(16) {
        return Err(Error::Rejected);
    }
    Ok(Section {
        nonce,
        length,
        ciphertext: r.take(n)?,
    })
}

pub(super) fn aad(header: &[u8], letter: u8, nonce: &[u8; 24], length: &[u8; 4]) -> Vec<u8> {
    let mut v = Vec::with_capacity(header.len().saturating_add(29));
    v.extend(header);
    v.push(letter);
    v.extend(nonce);
    v.extend(length);
    v
}

fn key_error(e: KeyError) -> Error {
    match e {
        KeyError::Missing => Error::KeyMissing,
        KeyError::Rejected => Error::KeyRecovery,
        KeyError::Unavailable => Error::Unavailable,
    }
}

/// An opened root: the account, its incarnation and R.
pub type Unsealed = (Account, [u8; 32], Zeroizing<[u8; 32]>);

/// Unwraps R, decrypts and decodes H, checks the S digest, decrypts and decodes S and validates
/// the account. Returns the account and R. A missing key is 12, a key the provider rejects is
/// 16, any authentication, bound or layout failure is 8, and an unsupported version is 18.
pub fn open<K: PlatformKeys>(
    bytes: &[u8],
    namespace: &[u8; 32],
    profile: Profile,
    keys: &mut K,
) -> Result<Unsealed, Error> {
    let p = parse(bytes, namespace, profile)?;
    let wrap = context(profile, namespace, &p.incarnation);
    let root = keys.open(namespace, &wrap, p.wrapped).map_err(key_error)?;
    let root: Zeroizing<[u8; 32]> =
        Zeroizing::new(root.as_slice().try_into().map_err(|_| Error::Rejected)?);
    let keys = Subkeys {
        root: &root,
        incarnation: p.incarnation,
        namespace: *namespace,
    };
    let k = keys.root_key()?;
    let h = decrypt(&k, &aad(p.header, b'H', &p.h.nonce, &p.h.length), &p.h)?;
    let (heads, digest) = decode_h(profile, &h)?;
    let actual = Sha384::digest(p.s_frame);
    if !bool::from(actual.as_slice().ct_eq(&digest)) {
        return Err(Error::Rejected);
    }
    let s = decrypt(&k, &aad(p.header, b'S', &p.s.nonce, &p.s.length), &p.s)?;
    let account = decode_s(profile, &s, heads)?;
    Ok((account, p.incarnation, root))
}

fn decrypt(key: &[u8; 32], aad: &[u8], s: &Section<'_>) -> Result<Zeroizing<Vec<u8>>, Error> {
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| Error::Rejected)?;
    let mut plain = Zeroizing::new(s.ciphertext.to_vec());
    let split = plain.len().checked_sub(16).ok_or(Error::Rejected)?;
    let (body, tag) = plain.split_at_mut(split);
    cipher
        .decrypt_inout_detached(
            &XNonce::from(s.nonce),
            aad,
            body.into(),
            <&Tag>::try_from(&*tag).map_err(|_| Error::Rejected)?,
        )
        .map_err(|_| Error::Rejected)?;
    plain.truncate(split);
    Ok(plain)
}

/// Seals `account` into root bytes under R and the existing wrapped R. Validates first; draws
/// one fresh nonce for S, then one for H.
pub fn seal(
    account: &Account,
    namespace: &[u8; 32],
    incarnation: &[u8; 32],
    wrapped: &[u8],
    root: &[u8; 32],
    random: &mut dyn Random,
) -> Result<Vec<u8>, Error> {
    account.validate()?;
    if wrapped.is_empty() || wrapped.len() > MAX_WRAPPED {
        return Err(Error::Rejected);
    }
    let k = Subkeys {
        root,
        incarnation: *incarnation,
        namespace: *namespace,
    }
    .root_key()?;
    let mut header = context(account.profile, namespace, incarnation);
    header.extend(
        u32::try_from(wrapped.len())
            .map_err(|_| Error::Rejected)?
            .to_be_bytes(),
    );
    header.extend(wrapped);
    let s_frame = encrypt(&k, &header, b'S', encode_s(account)?, random)?;
    let digest: [u8; 48] = Sha384::digest(&s_frame).into();
    let h_plain = Zeroizing::new(encode_h(account, &digest)?);
    let h_frame = encrypt(&k, &header, b'H', h_plain, random)?;
    let mut out = header;
    out.extend(h_frame);
    out.extend(s_frame);
    Ok(out)
}

/// One section frame: nonce ‖ `u32` length ‖ ciphertext and tag, encrypted in place.
pub(super) fn encrypt(
    key: &[u8; 32],
    header: &[u8],
    letter: u8,
    mut plain: Zeroizing<Vec<u8>>,
    random: &mut dyn Random,
) -> Result<Vec<u8>, Error> {
    let mut nonce = [0u8; 24];
    random.fill(&mut nonce)?;
    let length: [u8; 4] = u32::try_from(plain.len().checked_add(16).ok_or(Error::Rejected)?)
        .map_err(|_| Error::Rejected)?
        .to_be_bytes();
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| Error::Rejected)?;
    let tag = cipher
        .encrypt_inout_detached(
            &XNonce::from(nonce),
            &aad(header, letter, &nonce, &length),
            plain.as_mut_slice().into(),
        )
        .map_err(|_| Error::Rejected)?;
    Buffer::extend_from_slice(&mut *plain, &tag).map_err(|_| Error::Rejected)?;
    let mut out = Vec::with_capacity(plain.len().saturating_add(28));
    out.extend(nonce);
    out.extend(length);
    out.extend(plain.iter());
    Ok(out)
}

/// Creates the wrapped R for a fresh incarnation: `PlatformKeys::create`, then seal R under the
/// wrap context. Key errors keep their status (12, 16, 7).
pub(super) fn wrap<K: PlatformKeys>(
    keys: &mut K,
    profile: Profile,
    namespace: &[u8; 32],
    incarnation: &[u8; 32],
    root: &[u8; 32],
) -> Result<Vec<u8>, Error> {
    keys.create(namespace).map_err(key_error)?;
    keys.seal(namespace, &context(profile, namespace, incarnation), root)
        .map_err(key_error)
}
