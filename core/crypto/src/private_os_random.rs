#[cfg(feature = "client")]
use core::fmt;
#[cfg(feature = "client")]
use ml_dsa::signature::rand_core::{TryCryptoRng, TryRng};
use zeroize::Zeroizing;
#[cfg(feature = "client")]
pub(crate) const XWING_KEY_GENERATION_RANDOMNESS_LEN: usize = 32;
#[cfg(feature = "client")]
pub(crate) const HYBRID_SIGNING_KEY_GENERATION_RANDOMNESS_LEN: usize = 64;
#[cfg(feature = "client")]
pub(crate) const ML_DSA_SIGNING_RANDOMNESS_LEN: usize = 32;
pub(crate) const ENCAPSULATION_RANDOMNESS_LEN: usize = 64;

pub(crate) struct Unavailable;
struct SecretRandomness<const N: usize> {
    bytes: Zeroizing<[u8; N]>,
}

#[cfg(feature = "client")]
pub(crate) struct XWingKeyGenerationRandomness(
    SecretRandomness<XWING_KEY_GENERATION_RANDOMNESS_LEN>,
);
#[cfg(feature = "client")]
pub(crate) struct HybridSigningKeyGenerationRandomness(
    SecretRandomness<HYBRID_SIGNING_KEY_GENERATION_RANDOMNESS_LEN>,
);
#[cfg(feature = "client")]
pub(crate) struct MlDsaSigningRandomness(SecretRandomness<ML_DSA_SIGNING_RANDOMNESS_LEN>);
pub(crate) struct EncapsulationRandomness(SecretRandomness<ENCAPSULATION_RANDOMNESS_LEN>);
#[cfg(feature = "client")]
impl XWingKeyGenerationRandomness {
    pub(crate) fn into_seed(self) -> Zeroizing<[u8; 32]> {
        self.0.bytes
    }
}
#[cfg(feature = "client")]
impl HybridSigningKeyGenerationRandomness {
    pub(crate) fn derive_provider_keypair(
        &self,
    ) -> Result<crate::bundle5_provider::HybridSigningPrivateKey, crate::bundle5_provider::Rejected>
    {
        let ed25519_seed = self
            .0
            .bytes
            .get(..32)
            .ok_or(crate::bundle5_provider::Rejected)?
            .try_into()
            .map_err(|_| crate::bundle5_provider::Rejected)?;
        let ml_dsa_65_seed = self
            .0
            .bytes
            .get(32..)
            .ok_or(crate::bundle5_provider::Rejected)?
            .try_into()
            .map_err(|_| crate::bundle5_provider::Rejected)?;
        crate::bundle5_provider::derive_hybrid_signing_keypair_from_seeds(
            ed25519_seed,
            ml_dsa_65_seed,
        )
    }
}
#[cfg(feature = "client")]
impl MlDsaSigningRandomness {
    pub(crate) fn into_one_shot_randomizer(self) -> OneShotRandomizer {
        OneShotRandomizer {
            randomness: self,
            consumed: false,
        }
    }
}

impl EncapsulationRandomness {
    pub(crate) fn consume<R>(self, consume: impl FnOnce(&[u8; 64]) -> R) -> R {
        consume(&self.0.bytes)
    }
}
#[cfg(feature = "client")]
pub(crate) struct OneShotRandomizer {
    randomness: MlDsaSigningRandomness,
    consumed: bool,
}

#[cfg(feature = "client")]
pub(crate) struct OneShotRandomizerError;

#[cfg(feature = "client")]
impl fmt::Debug for OneShotRandomizerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("one-shot randomizer rejected request")
    }
}

#[cfg(feature = "client")]
impl fmt::Display for OneShotRandomizerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("one-shot randomizer rejected request")
    }
}

#[cfg(feature = "client")]
impl core::error::Error for OneShotRandomizerError {}

#[cfg(feature = "client")]
impl TryRng for OneShotRandomizer {
    type Error = OneShotRandomizerError;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Err(OneShotRandomizerError)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Err(OneShotRandomizerError)
    }

    fn try_fill_bytes(&mut self, destination: &mut [u8]) -> Result<(), Self::Error> {
        if self.consumed || destination.len() != ML_DSA_SIGNING_RANDOMNESS_LEN {
            return Err(OneShotRandomizerError);
        }
        destination.copy_from_slice(&self.randomness.0.bytes[..]);
        self.consumed = true;
        Ok(())
    }
}

#[cfg(feature = "client")]
impl TryCryptoRng for OneShotRandomizer {}

#[cfg(feature = "client")]
pub(crate) fn ml_dsa_signing_randomness() -> Result<MlDsaSigningRandomness, Unavailable> {
    fill_os_random().map(MlDsaSigningRandomness)
}

pub(crate) fn encapsulation_randomness() -> Result<EncapsulationRandomness, Unavailable> {
    fill_os_random().map(EncapsulationRandomness)
}

fn fill_os_random<const N: usize>() -> Result<SecretRandomness<N>, Unavailable> {
    fill_with(|destination| getrandom::fill(destination).map_err(|_| Unavailable))
}

fn fill_with<const N: usize>(
    fill: impl FnOnce(&mut [u8]) -> Result<(), Unavailable>,
) -> Result<SecretRandomness<N>, Unavailable> {
    let mut randomness = Zeroizing::new([0; N]);
    fill(randomness.as_mut())?;
    Ok(SecretRandomness { bytes: randomness })
}

#[cfg(all(test, feature = "client"))]
pub(crate) mod tests;

#[cfg(feature = "client")]
pub(crate) fn xwing_key_generation_randomness() -> Result<XWingKeyGenerationRandomness, Unavailable>
{
    fill_os_random().map(XWingKeyGenerationRandomness)
}
#[cfg(feature = "client")]
pub(crate) fn hybrid_signing_key_generation_randomness(
) -> Result<HybridSigningKeyGenerationRandomness, Unavailable> {
    fill_os_random().map(HybridSigningKeyGenerationRandomness)
}
#[cfg(feature = "relay-login")]
pub(crate) fn login_challenge_randomness() -> Result<[u8; 32], Unavailable> {
    fill_os_random::<32>().map(|r| *r.bytes)
}
#[cfg(feature = "relay-login")]
pub(crate) fn login_secret_randomness() -> Result<Zeroizing<[u8; 32]>, Unavailable> {
    fill_os_random::<32>().map(|r| r.bytes)
}
