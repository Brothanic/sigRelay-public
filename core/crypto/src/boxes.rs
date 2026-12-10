//! Fixed-suite one-shot HPKE. Raw operations are crate-private; public callers use
//! the closed messaging/login contexts. No streaming context or Auth mode escapes.
#[cfg(any(feature = "client", feature = "relay-login"))]
use crate::bundle5_provider::{validate_xwing_encapsulation, validate_xwing_public_key};
#[cfg(feature = "client")]
use hpke::OpModeR;
#[cfg(any(feature = "client", feature = "relay-login"))]
use hpke::{
    aead::ChaCha20Poly1305, kdf::HkdfSha256, kem::XWing, Deserializable, Kem, OpModeS, PskBundle,
    Serializable,
};
#[cfg(any(feature = "client", feature = "relay-login"))]
use ml_dsa::signature::rand_core::{TryCryptoRng, TryRng};
#[cfg(any(feature = "client", feature = "relay-login"))]
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug)]
pub struct Rejected;
/// A single role's X-Wing seed; never implements revealing formatting or equality.
#[cfg(feature = "client")]
pub struct XWingSecret(Zeroizing<[u8; 32]>);
#[cfg(feature = "client")]
impl XWingSecret {
    pub fn generate() -> Result<Self, Rejected> {
        crate::private_os_random::xwing_key_generation_randomness()
            .map(|r| Self(r.into_seed()))
            .map_err(|_| Rejected)
    }
    /// Import is a client-local store/provisioning boundary, never a relay API.
    pub fn from_seed(seed: Zeroizing<[u8; 32]>) -> Self {
        Self(seed)
    }
    pub fn public_key(&self) -> Result<[u8; 1216], Rejected> {
        let sk = <XWing as Kem>::PrivateKey::from_bytes(self.0.as_ref()).map_err(|_| Rejected)?;
        let pk = XWing::sk_to_pk(&sk).to_bytes();
        validate_xwing_public_key(pk.as_slice()).map_err(|_| Rejected)?;
        pk.as_slice().try_into().map_err(|_| Rejected)
    }
}
/// One use of the exact pinned provider's 64-byte request. Invalid request shapes
/// mark failure; no output from such a setup is ever returned to the caller.
#[cfg(any(feature = "client", feature = "relay-login"))]
struct EncapsulationDraw {
    bytes: Zeroizing<[u8; 64]>,
    consumed: bool,
    invalid: bool,
}
#[cfg(any(feature = "client", feature = "relay-login"))]
impl TryRng for EncapsulationDraw {
    type Error = core::convert::Infallible;
    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        self.invalid = true;
        Ok(0)
    }
    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        self.invalid = true;
        Ok(0)
    }
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        if self.consumed || dst.len() != 64 {
            self.invalid = true;
            dst.fill(0);
        } else {
            dst.copy_from_slice(self.bytes.as_ref());
            self.consumed = true;
        }
        Ok(())
    }
}
#[cfg(any(feature = "client", feature = "relay-login"))]
impl TryCryptoRng for EncapsulationDraw {}

#[cfg(any(feature = "client", feature = "relay-login"))]
pub(crate) fn seal(
    pk: &[u8],
    info: &[u8; 182],
    aad: &[u8; 72],
    plaintext: &[u8],
    psk: Option<(&[u8; 32], &[u8; 72])>,
) -> Result<([u8; 1120], Vec<u8>), Rejected> {
    let draw = crate::private_os_random::encapsulation_randomness().map_err(|_| Rejected)?;
    draw.consume(|bytes| seal_with_draw(pk, info, aad, plaintext, psk, Zeroizing::new(*bytes)))
}
#[cfg(any(feature = "client", feature = "relay-login"))]
fn seal_with_draw(
    pk: &[u8],
    info: &[u8; 182],
    aad: &[u8; 72],
    plaintext: &[u8],
    psk: Option<(&[u8; 32], &[u8; 72])>,
    bytes: Zeroizing<[u8; 64]>,
) -> Result<([u8; 1120], Vec<u8>), Rejected> {
    validate_xwing_public_key(pk).map_err(|_| Rejected)?;
    let pk = <XWing as Kem>::PublicKey::from_bytes(pk).map_err(|_| Rejected)?;
    let mode = match psk {
        Some((p, id)) => OpModeS::Psk(PskBundle::new(p, id).map_err(|_| Rejected)?),
        None => OpModeS::Base,
    };
    let mut rng = EncapsulationDraw {
        bytes,
        consumed: false,
        invalid: false,
    };
    let (enc, mut ctx) = hpke::setup_sender_with_rng::<ChaCha20Poly1305, HkdfSha256, XWing>(
        &mode, &pk, info, &mut rng,
    )
    .map_err(|_| Rejected)?;
    if rng.invalid || !rng.consumed {
        return Err(Rejected);
    }
    let enc: [u8; 1120] = enc.to_bytes().as_slice().try_into().map_err(|_| Rejected)?;
    validate_xwing_encapsulation(&enc).map_err(|_| Rejected)?;
    let ciphertext = ctx.seal(plaintext, aad).map_err(|_| Rejected)?;
    Ok((enc, ciphertext))
}
#[cfg(feature = "client")]
pub(crate) fn open(
    key: &XWingSecret,
    enc: &[u8],
    info: &[u8; 182],
    aad: &[u8; 72],
    ciphertext: &[u8],
    psk: Option<(&[u8; 32], &[u8; 72])>,
) -> Result<Zeroizing<Vec<u8>>, Rejected> {
    validate_xwing_encapsulation(enc).map_err(|_| Rejected)?;
    let sk = <XWing as Kem>::PrivateKey::from_bytes(key.0.as_ref()).map_err(|_| Rejected)?;
    let enc = <XWing as Kem>::EncappedKey::from_bytes(enc).map_err(|_| Rejected)?;
    let mode = match psk {
        Some((p, id)) => OpModeR::Psk(PskBundle::new(p, id).map_err(|_| Rejected)?),
        None => OpModeR::Base,
    };
    hpke::single_shot_open::<ChaCha20Poly1305, HkdfSha256, XWing>(
        &mode, &sk, &enc, info, ciphertext, aad,
    )
    .map(Zeroizing::new)
    .map_err(|_| Rejected)
}
#[cfg(all(test, feature = "client"))]
mod tests;
