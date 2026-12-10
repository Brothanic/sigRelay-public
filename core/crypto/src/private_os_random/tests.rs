#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "production panic restrictions do not apply to test fixtures and assertions"
)]
use super::*;

#[test]
fn m8_023_b5_c2_rng_host_fixed_width_domain_separation() {
    let Ok(xwing) = xwing_key_generation_randomness() else {
        panic!("OS entropy is available");
    };
    let Ok(hybrid) = hybrid_signing_key_generation_randomness() else {
        panic!("OS entropy is available");
    };
    let Ok(signing) = ml_dsa_signing_randomness() else {
        panic!("OS entropy is available");
    };
    let Ok(encapsulation) = encapsulation_randomness() else {
        panic!("OS entropy is available");
    };

    assert!(xwing.derive_provider_keypair().is_ok());
    assert!(hybrid.derive_provider_keypair().is_ok());
    let mut one_shot = signing.into_one_shot_randomizer();
    let mut output = [0; ML_DSA_SIGNING_RANDOMNESS_LEN];
    assert!(one_shot.try_fill_bytes(&mut output).is_ok());
    encapsulation.consume(|bytes| assert_eq!(bytes.len(), ENCAPSULATION_RANDOMNESS_LEN));
}

#[test]
fn m8_023_b5_c2_rng_partial_fill_returns_no_secret_output() {
    let result = hybrid_signing_key_generation_randomness_for_test(|destination| {
        assert_eq!(
            destination.len(),
            HYBRID_SIGNING_KEY_GENERATION_RANDOMNESS_LEN
        );
        destination[..17].fill(0xa5);
        Err(Unavailable)
    });
    assert!(result.is_err());
}

#[test]
fn m8_023_b5_c2_one_shot_randomizer_rejects_wrong_and_repeated_requests() {
    let randomness = ml_dsa_signing_randomness_for_test(|destination| {
        destination.fill(0x5a);
        Ok(())
    });
    let randomness = match randomness {
        Ok(randomness) => randomness,
        Err(_) => panic!("fixed test fill succeeds"),
    };
    let mut randomizer = randomness.into_one_shot_randomizer();
    let mut wrong = [0; ML_DSA_SIGNING_RANDOMNESS_LEN - 1];
    assert!(randomizer.try_fill_bytes(&mut wrong).is_err());
    assert!(randomizer.try_next_u32().is_err());
    assert!(randomizer.try_next_u64().is_err());

    let mut exact = [0; ML_DSA_SIGNING_RANDOMNESS_LEN];
    assert!(randomizer.try_fill_bytes(&mut exact).is_ok());
    assert!(
        exact == [0x5a; ML_DSA_SIGNING_RANDOMNESS_LEN],
        "fixed randomness preserved"
    );
    assert!(randomizer.try_fill_bytes(&mut exact).is_err());
}

fn fill_for_test<const N: usize>(
    fill: impl FnOnce(&mut [u8]) -> Result<(), Unavailable>,
) -> Result<SecretRandomness<N>, Unavailable> {
    fill_with(fill)
}
pub(crate) fn xwing_key_generation_randomness_for_test(
    fill: impl FnOnce(&mut [u8]) -> Result<(), Unavailable>,
) -> Result<XWingKeyGenerationRandomness, Unavailable> {
    fill_for_test(fill).map(XWingKeyGenerationRandomness)
}
pub(crate) fn hybrid_signing_key_generation_randomness_for_test(
    fill: impl FnOnce(&mut [u8]) -> Result<(), Unavailable>,
) -> Result<HybridSigningKeyGenerationRandomness, Unavailable> {
    fill_for_test(fill).map(HybridSigningKeyGenerationRandomness)
}
pub(crate) fn ml_dsa_signing_randomness_for_test(
    fill: impl FnOnce(&mut [u8]) -> Result<(), Unavailable>,
) -> Result<MlDsaSigningRandomness, Unavailable> {
    fill_for_test(fill).map(MlDsaSigningRandomness)
}

#[test]
#[cfg(feature = "relay-login")]
fn login_randomness_and_client_generators_use_kept_entropy() {
    assert!(login_challenge_randomness().is_ok());
    assert!(login_secret_randomness().is_ok());
    assert!(crate::boxes::XWingSecret::generate().is_ok());
    assert!(crate::login::client::LoginSigner::generate().is_ok());
    for width in [32, 64] {
        let mut draws = 0;
        let mut fill = |destination: &mut [u8]| {
            draws += 1;
            assert_eq!(destination.len(), width);
            destination[..17].fill(0xa5);
            Err(Unavailable)
        };
        let rejected = if width == 32 {
            fill_with::<32>(&mut fill).is_err()
        } else {
            fill_with::<64>(&mut fill).is_err()
        };
        assert!(rejected);
        assert_eq!(draws, 1);
    }
}

impl XWingKeyGenerationRandomness {
    pub(crate) fn derive_provider_keypair(
        &self,
    ) -> Result<
        crate::bundle5_provider::tests::DerivedXWingKeypair,
        crate::bundle5_provider::Rejected,
    > {
        crate::bundle5_provider::tests::derive_xwing_keypair_from_seed(&self.0.bytes)
    }
}
