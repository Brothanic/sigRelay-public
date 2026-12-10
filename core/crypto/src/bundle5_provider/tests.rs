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
use crate::private_os_random::tests::{
    hybrid_signing_key_generation_randomness_for_test, ml_dsa_signing_randomness_for_test,
    xwing_key_generation_randomness_for_test,
};
use crate::private_os_random::{
    HybridSigningKeyGenerationRandomness, HYBRID_SIGNING_KEY_GENERATION_RANDOMNESS_LEN,
    ML_DSA_SIGNING_RANDOMNESS_LEN, XWING_KEY_GENERATION_RANDOMNESS_LEN,
};
use core::cell::Cell;
use hpke::Kem as _;
use ml_dsa::signature::rand_core::TryRng as _;

const ACCEPTED_PUBLIC_KEY: &[u8; XWING_PUBLIC_KEY_LEN] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-vectors/qualification/m8_022_application_suite_requalification_v6/artifacts/vectors/",
    "hpke/receive_key_possession/p0_to_p1/recipient_public_key.bin"
));
const ACCEPTED_ENCAPSULATION: &[u8; XWING_ENCAPSULATION_LEN] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-vectors/qualification/m8_022_application_suite_requalification_v6/artifacts/vectors/",
    "hpke/receive_key_possession/p0_to_p1/encapsulation.bin"
));
const ACCEPTED_RECIPIENT_IKM: &[u8; XWING_KEY_GENERATION_RANDOMNESS_LEN] =
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../test-vectors/qualification/m8_022_application_suite_requalification_v6/artifacts/vectors/",
        "hpke/receive_key_possession/p0_to_p1/recipient_ikm.bin"
    ));

fn fixed_hybrid_key() -> HybridSigningPrivateKey {
    let randomness = hybrid_signing_key_generation_randomness_for_test(|destination| {
        for (index, byte) in destination.iter_mut().enumerate() {
            *byte = u8::try_from(index).map_err(|_| Unavailable)?;
        }
        Ok(())
    });
    match generate_hybrid_signing_private_key_with_randomness(randomness) {
        Ok(key) => key,
        Err(_) => panic!("fixed hybrid key generation succeeds"),
    }
}

fn fixed_signing_randomness() -> Result<MlDsaSigningRandomness, Unavailable> {
    ml_dsa_signing_randomness_for_test(|destination| {
        destination.fill(0xa5);
        Ok(())
    })
}

#[test]
fn m8_023_b5_c1_exact_primitive_tuple_is_frozen() {
    assert_eq!(<ExactKem as hpke::Kem>::KEM_ID, 0x647a);
    assert_eq!(<ExactKdf as hpke::kdf::Kdf>::KDF_ID, 0x0001);
    assert_eq!(<ExactAead as hpke::aead::Aead>::AEAD_ID, 0x0003);
}

#[test]
fn m8_023_b5_c1_retained_xwing_inputs_validate() {
    assert!(validate_xwing_public_key(ACCEPTED_PUBLIC_KEY).is_ok());
    assert!(validate_xwing_encapsulation(ACCEPTED_ENCAPSULATION).is_ok());
}

#[test]
fn m8_023_b5_c1_wrong_widths_reject() {
    assert!(validate_xwing_public_key(&ACCEPTED_PUBLIC_KEY[..1_215]).is_err());
    assert!(validate_xwing_encapsulation(&ACCEPTED_ENCAPSULATION[..1_119]).is_err());
}

#[test]
fn m8_023_b5_c1_x25519_high_bit_and_modulus_reject() {
    let mut high_bit = ACCEPTED_PUBLIC_KEY.to_vec();
    high_bit[XWING_PUBLIC_X25519_OFFSET + 31] |= 0x80;
    assert!(validate_xwing_public_key(&high_bit).is_err());

    let mut modulus = ACCEPTED_PUBLIC_KEY.to_vec();
    modulus[XWING_PUBLIC_X25519_OFFSET..XWING_PUBLIC_X25519_OFFSET + X25519_COMPONENT_LEN]
        .fill(0xff);
    modulus[XWING_PUBLIC_X25519_OFFSET] = 0xed;
    modulus[XWING_PUBLIC_X25519_OFFSET + 31] = 0x7f;
    assert!(validate_xwing_public_key(&modulus).is_err());

    let mut high_bit = ACCEPTED_ENCAPSULATION.to_vec();
    high_bit[XWING_ENCAPSULATION_X25519_OFFSET + 31] |= 0x80;
    assert!(validate_xwing_encapsulation(&high_bit).is_err());

    let mut modulus = ACCEPTED_ENCAPSULATION.to_vec();
    modulus[XWING_ENCAPSULATION_X25519_OFFSET
        ..XWING_ENCAPSULATION_X25519_OFFSET + X25519_COMPONENT_LEN]
        .fill(0xff);
    modulus[XWING_ENCAPSULATION_X25519_OFFSET] = 0xed;
    modulus[XWING_ENCAPSULATION_X25519_OFFSET + 31] = 0x7f;
    assert!(validate_xwing_encapsulation(&modulus).is_err());
}

#[test]
fn m8_023_b5_c1_x25519_low_order_rejects() {
    let mut public_key = ACCEPTED_PUBLIC_KEY.to_vec();
    public_key[XWING_PUBLIC_X25519_OFFSET..].fill(0);
    assert!(validate_xwing_public_key(&public_key).is_err());

    let mut encapsulation = ACCEPTED_ENCAPSULATION.to_vec();
    encapsulation[XWING_ENCAPSULATION_X25519_OFFSET..].fill(0);
    assert!(validate_xwing_encapsulation(&encapsulation).is_err());
}

#[test]
fn m8_023_b5_c1_mlkem_public_key_decode_rejects_noncanonical_modulus() {
    let mut public_key = ACCEPTED_PUBLIC_KEY.to_vec();
    public_key[0] = 0xff;
    public_key[1] = (public_key[1] & 0xf0) | 0x0f;
    assert!(validate_xwing_public_key(&public_key).is_err());
}

#[test]
fn m8_023_b5_c2_xwing_exact_seed_derivation_matches_retained_public_key() {
    let fill_calls = Cell::new(0);
    let randomness = xwing_key_generation_randomness_for_test(|destination| {
        fill_calls.set(fill_calls.get() + 1);
        assert_eq!(destination.len(), XWING_KEY_GENERATION_RANDOMNESS_LEN);
        destination.copy_from_slice(ACCEPTED_RECIPIENT_IKM);
        Ok(())
    });
    let generated =
        match randomness.and_then(|r| r.derive_provider_keypair().map_err(|_| Unavailable)) {
            Ok(generated) => generated,
            Err(_) => panic!("retained X-Wing derivation succeeds"),
        };
    assert_eq!(fill_calls.get(), 1);
    assert_eq!(&generated.public_key.encode(), ACCEPTED_PUBLIC_KEY);
    assert!(validate_xwing_public_key(&generated.public_key.encode()).is_ok());
}

#[test]
fn m8_023_b6a_xwing_state_seed_is_derivation_ikm_not_private_serialization() {
    let derived = match derive_xwing_public_from_state_seed(ACCEPTED_RECIPIENT_IKM) {
        Ok(public_key) => public_key,
        Err(_) => panic!("retained X-Wing IKM derives complete public material"),
    };
    assert_eq!(derived, *ACCEPTED_PUBLIC_KEY);
    assert_ne!(derived[..32], ACCEPTED_RECIPIENT_IKM[..]);
}

#[test]
fn m8_023_b5_c2_hybrid_generation_is_one_atomic_fill_and_public_codec_roundtrips() {
    let fill_calls = Cell::new(0);
    let randomness = hybrid_signing_key_generation_randomness_for_test(|destination| {
        fill_calls.set(fill_calls.get() + 1);
        assert_eq!(
            destination.len(),
            HYBRID_SIGNING_KEY_GENERATION_RANDOMNESS_LEN
        );
        for (index, byte) in destination.iter_mut().enumerate() {
            *byte = u8::try_from(index).map_err(|_| Unavailable)?;
        }
        Ok(())
    });
    let generated = match generate_hybrid_signing_private_key_with_randomness(randomness) {
        Ok(key) => key,
        Err(_) => panic!("fixed hybrid key generation succeeds"),
    };
    assert_eq!(fill_calls.get(), 1);
    let encoded = generated.public_key().encode();
    assert_eq!(
        HybridSigningPublicKey::parse_exact(&encoded),
        HybridSigningPublicKey::parse_exact(&generated.public_key().encode())
    );
}

#[test]
fn m8_023_b6a_hybrid_state_seed_order_is_ed25519_then_ml_dsa_65() {
    let mut ed25519_seed = [0u8; 32];
    let mut ml_dsa_65_seed = [0u8; 32];
    for (index, byte) in ed25519_seed.iter_mut().enumerate() {
        *byte = u8::try_from(index).expect("bounded seed index");
    }
    for (index, byte) in ml_dsa_65_seed.iter_mut().enumerate() {
        *byte = u8::try_from(index + 32).expect("bounded seed index");
    }
    let expected = fixed_hybrid_key().public_key().encode();
    let ordered = match derive_hybrid_public_from_state_seeds(&ed25519_seed, &ml_dsa_65_seed) {
        Ok(public_key) => public_key,
        Err(_) => panic!("ordered hybrid seeds derive complete public material"),
    };
    let swapped = match derive_hybrid_public_from_state_seeds(&ml_dsa_65_seed, &ed25519_seed) {
        Ok(public_key) => public_key,
        Err(_) => panic!("swapped hybrid seeds remain provider-valid"),
    };
    assert_eq!(ordered, expected);
    assert_ne!(swapped, expected);
}

#[test]
fn m8_023_b5_c2_randomized_hybrid_signature_passes_existing_strict_and_verifier() {
    let key = fixed_hybrid_key();
    let tbs = [0x3c; 152];
    let fill_calls = Cell::new(0);
    let randomness = ml_dsa_signing_randomness_for_test(|destination| {
        fill_calls.set(fill_calls.get() + 1);
        assert_eq!(destination.len(), ML_DSA_SIGNING_RANDOMNESS_LEN);
        destination.fill(0xa5);
        Ok(())
    });
    let signature = match key.sign_tbs_with_randomness(&tbs, randomness) {
        Ok(signature) => signature,
        Err(_) => panic!("fixed randomized hybrid signature succeeds"),
    };
    assert_eq!(fill_calls.get(), 1);
    assert!(key
        .public_key()
        .verify_signature_tbs(&tbs, &signature)
        .is_ok());

    let wrong_tbs = [0x3d; 152];
    assert!(key
        .public_key()
        .verify_signature_tbs(&wrong_tbs, &signature)
        .is_err());
    let mut wrong_component = signature.encode();
    wrong_component[2] ^= 1;
    let wrong_component = HybridSignatureSet::parse_exact(&wrong_component)
        .expect("component mutation preserves structural tags");
    assert!(key
        .public_key()
        .verify_signature_tbs(&tbs, &wrong_component)
        .is_err());
}

#[test]
fn m8_023_b5_c2_partial_entropy_and_provider_failure_publish_no_output() {
    let xwing_failure = xwing_key_generation_randomness_for_test(|destination| {
        destination[..7].fill(0x11);
        Err(Unavailable)
    });
    assert!(xwing_failure.is_err());

    let hybrid_failure = hybrid_signing_key_generation_randomness_for_test(|destination| {
        destination[..19].fill(0x22);
        Err(Unavailable)
    });
    assert!(hybrid_failure.is_err());

    let key = fixed_hybrid_key();
    let tbs = [0x7d; 152];
    let signing_failure = ml_dsa_signing_randomness_for_test(|destination| {
        destination[..13].fill(0x33);
        Err(Unavailable)
    });
    assert!(key.sign_tbs_with_randomness(&tbs, signing_failure).is_err());

    let mut consumed = match fixed_signing_randomness() {
        Ok(randomness) => randomness.into_one_shot_randomizer(),
        Err(_) => panic!("fixed signing randomness succeeds"),
    };
    let mut discarded = [0; ML_DSA_SIGNING_RANDOMNESS_LEN];
    assert!(consumed.try_fill_bytes(&mut discarded).is_ok());
    assert!(key.sign_tbs_with_randomizer(&tbs, &mut consumed).is_err());
}

fn generate_hybrid_signing_private_key_with_randomness(
    randomness: Result<HybridSigningKeyGenerationRandomness, Unavailable>,
) -> Result<HybridSigningPrivateKey, Unavailable> {
    let randomness = randomness?;
    randomness
        .derive_provider_keypair()
        .map_err(|_| Unavailable)
}

type ExactPrivateKey = <ExactKem as hpke::Kem>::PrivateKey;

pub(super) struct XWingPrivateKey {
    _key: ExactPrivateKey,
}

pub(crate) struct DerivedXWingKeypair {
    _private_key: XWingPrivateKey,
    public_key: ValidatedXWingPublicKey,
}

impl ValidatedXWingPublicKey {
    fn encode(&self) -> [u8; XWING_PUBLIC_KEY_LEN] {
        let encoded = self.0.to_bytes();
        let mut bytes = [0; XWING_PUBLIC_KEY_LEN];
        bytes.copy_from_slice(encoded.as_slice());
        bytes
    }
}

pub(crate) fn derive_xwing_keypair_from_seed(
    seed: &[u8; 32],
) -> Result<DerivedXWingKeypair, Rejected> {
    let (private_key, public_key) = ExactKem::derive_keypair(seed);
    let encoded_public_key = public_key.to_bytes();
    let public_key = validate_xwing_public_key(encoded_public_key.as_slice())?;
    Ok(DerivedXWingKeypair {
        _private_key: XWingPrivateKey { _key: private_key },
        public_key,
    })
}

pub(super) fn derive_xwing_public_from_state_seed(
    seed: &[u8; 32],
) -> Result<[u8; XWING_PUBLIC_KEY_LEN], Rejected> {
    let keypair = derive_xwing_keypair_from_seed(seed)?;
    let public_key = keypair.public_key.encode();
    drop(keypair);
    Ok(public_key)
}

pub(super) fn derive_hybrid_public_from_state_seeds(
    ed25519_seed: &[u8; 32],
    ml_dsa_65_seed: &[u8; 32],
) -> Result<[u8; 1_988], Rejected> {
    let keypair = derive_hybrid_signing_keypair_from_seeds(ed25519_seed, ml_dsa_65_seed)?;
    let public_key = keypair.public_key.encode();
    drop(keypair);
    Ok(public_key)
}
