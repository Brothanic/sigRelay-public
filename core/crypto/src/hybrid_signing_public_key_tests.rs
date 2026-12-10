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
use crate::HYBRID_SIGNATURE_SET_LEN;
// Historical fixture width, not a current codec acceptance boundary.
const AUTHENTICATED_INVITATION_CAPABILITY_CORE_LEN: usize = 2190;
use crate::strict_ed25519::tests::{
    apply_mutation as apply_ed25519_oracle_case, decode_hex as decode_hex_vec, hex_encode,
    parse_oracle as parse_ed25519_oracle, ORACLE_BYTES as ED25519_ORACLE_BYTES,
};
use sha2::{Digest as _, Sha384};
use std::collections::BTreeSet;
const INVITATION_PUBLIC_KEY_OFFSET: usize = 32 + 32 + 48 + 32 + 8;
const EXPECTED_ACCEPTED_SHA384: [u8; 48] = [
    0x6d, 0xa0, 0x61, 0x0d, 0x97, 0x6f, 0xf4, 0x96, 0x4f, 0x99, 0xd4, 0xe8, 0x61, 0x58, 0x76, 0xeb,
    0x8e, 0x0e, 0xbf, 0xc6, 0x1e, 0x5f, 0x48, 0x2a, 0xda, 0x09, 0x29, 0xaf, 0xa9, 0x67, 0xc0, 0xc0,
    0xd8, 0x14, 0x5d, 0xb0, 0x25, 0x45, 0x30, 0x5a, 0xab, 0x83, 0x1b, 0xd6, 0xd6, 0xad, 0xcf, 0xd2,
];
const ML_DSA_65_ORACLE_BYTES: &[u8] =
    include_bytes!("../../../test-vectors/conformance/ml_dsa_65_parity/ml_dsa_65_oracle.txt");
const EXPECTED_ML_DSA_65_ORACLE_SHA384: &str =
    "c523f9e0d1d1e2e523248912628e4ef5fe23b390f70fbf25d8346fce60eb77512e8ce03997e4e464169377f3c1f0a826";
const INVITATION_HYBRID_CONTROL: &[u8; 5_517] = include_bytes!(
    "../../../test-vectors/conformance/ml_dsa_65_parity/invitation_hybrid_control.bin"
);
const CONTRIBUTION_HYBRID_CONTROL: &[u8; 5_517] = include_bytes!(
    "../../../test-vectors/conformance/ml_dsa_65_parity/contribution_hybrid_control.bin"
);
#[derive(Debug)]
struct MlDsa65OracleCase {
    id: String,
    expected_accept: bool,
    public_key: Vec<u8>,
    message: Vec<u8>,
    signature: Vec<u8>,
}

fn decode_hex<const N: usize>(hex: &str) -> [u8; N] {
    assert_eq!(hex.len(), N * 2);
    let mut output = [0_u8; N];
    for (index, byte) in output.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap();
    }
    output
}

fn accepted_bytes() -> [u8; HYBRID_SIGNING_PUBLIC_KEY_LEN] {
    let capability = decode_hex::<AUTHENTICATED_INVITATION_CAPABILITY_CORE_LEN>(
        ACCEPTED_AUTHENTICATED_INVITATION_CAPABILITY_CORE_HEX,
    );
    capability
        [INVITATION_PUBLIC_KEY_OFFSET..INVITATION_PUBLIC_KEY_OFFSET + HYBRID_SIGNING_PUBLIC_KEY_LEN]
        .try_into()
        .unwrap()
}

fn split_hybrid_control(
    control: &[u8; 5_517],
) -> (
    [u8; HYBRID_SIGNING_PUBLIC_KEY_LEN],
    [u8; 152],
    [u8; HYBRID_SIGNATURE_SET_LEN],
) {
    (
        control[..HYBRID_SIGNING_PUBLIC_KEY_LEN].try_into().unwrap(),
        control[HYBRID_SIGNING_PUBLIC_KEY_LEN..HYBRID_SIGNING_PUBLIC_KEY_LEN + 152]
            .try_into()
            .unwrap(),
        control[HYBRID_SIGNING_PUBLIC_KEY_LEN + 152..]
            .try_into()
            .unwrap(),
    )
}

fn parse_ml_dsa_65_oracle(bytes: &[u8]) -> Result<Vec<MlDsa65OracleCase>, String> {
    let actual_digest = hex_encode(&Sha384::digest(bytes));
    if actual_digest != EXPECTED_ML_DSA_65_ORACLE_SHA384 {
        return Err(format!("oracle SHA-384 mismatch: {actual_digest}"));
    }
    let text = core::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines();
    let headers = [
        "sigrelay.m8-023.ml-dsa-65-provider-parity-oracle.v1",
        "case-count:28",
        "nist-acvp-revision:2972def23bf9f3680c2c531561ed9bdd0f1086ad",
        "nist-siggen-prompt-sha256:447749d72817b211160d243311ce32302f3023e59c355b0f70be2bd3e9e7830d",
        "nist-siggen-expected-sha256:228d011bbe274aeb93e22eea1e0d57b78f43795cf6a64fb5ef1e626485a0bedb",
        "nist-sigver-prompt-sha256:aeba1135e5dbda1681369cc7a7598c3d53e492d1c9881098556ba4dbe067b376",
        "nist-sigver-expected-sha256:99c5b82abf37bdf6f7bd11c6976e4d8007d70f9953dc13566232404647865bb8",
        "nist-acvp-case:ML-DSA-65|internal|externalMu=false|tgId=10|tcId=136|testPassed=true",
        "nonempty-context-hex:73696772656c61792d736c69636532312d6e6f6e656d7074792d636f6e74657874",
    ];
    for expected in headers {
        if lines.next() != Some(expected) {
            return Err(format!("noncanonical oracle header: {expected}"));
        }
    }

    let mut cases = Vec::new();
    let mut ids = BTreeSet::new();
    for line in lines {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() != 5 {
            return Err("noncanonical oracle case field count".to_owned());
        }
        if fields[0].is_empty()
            || !fields[0]
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            || !ids.insert(fields[0].to_owned())
        {
            return Err("invalid or duplicate oracle case id".to_owned());
        }
        let expected_accept = match fields[1] {
            "accept" => true,
            "reject" => false,
            _ => return Err("unknown oracle expectation".to_owned()),
        };
        cases.push(MlDsa65OracleCase {
            id: fields[0].to_owned(),
            expected_accept,
            public_key: decode_hex_vec(fields[2])?,
            message: decode_hex_vec(fields[3])?,
            signature: decode_hex_vec(fields[4])?,
        });
    }
    if cases.len() != 28 {
        return Err("oracle case count mismatch".to_owned());
    }
    Ok(cases)
}

#[test]
fn shared_ml_dsa_65_oracle_matches_the_exact_empty_context_helper() {
    let cases = parse_ml_dsa_65_oracle(ML_DSA_65_ORACLE_BYTES).unwrap();
    for case in cases {
        assert_eq!(
            verify_ml_dsa_65_oracle_case(&case.public_key, &case.message, &case.signature),
            case.expected_accept,
            "case {}",
            case.id
        );
    }
}

#[test]
fn shared_nonempty_context_case_proves_the_exact_mode_separation_premise() {
    let cases = parse_ml_dsa_65_oracle(ML_DSA_65_ORACLE_BYTES).unwrap();
    let case = cases
        .iter()
        .find(|case| case.id == "nonempty-context")
        .expect("nonempty-context oracle case");
    assert!(verify_ml_dsa_65_nonempty_context_oracle_premise(
        &case.public_key,
        &case.message,
        &case.signature,
    ));
    assert!(!verify_ml_dsa_65_oracle_case(
        &case.public_key,
        &case.message,
        &case.signature,
    ));
    assert!(!case.expected_accept);
}

#[test]
fn shared_ml_dsa_65_oracle_digest_rejects_any_byte_change() {
    let mut changed = ML_DSA_65_ORACLE_BYTES.to_vec();
    changed[0] ^= 1;
    assert!(parse_ml_dsa_65_oracle(&changed).is_err());
}

#[test]
fn accepted_atomic_hybrid_control_verifies_with_strict_and_semantics() {
    let (key_bytes, tbs, signature_bytes) = split_hybrid_control(INVITATION_HYBRID_CONTROL);
    let key = HybridSigningPublicKey::parse_exact(&key_bytes).unwrap();
    let signatures = HybridSignatureSet::parse_exact(&signature_bytes).unwrap();
    assert_eq!(key.verify_signature_tbs(&tbs, &signatures), Ok(()));

    let mut ed_invalid = signature_bytes;
    ed_invalid[2] ^= 1;
    let mut ml_invalid = signature_bytes;
    ml_invalid[68] ^= 1;
    let mut both_invalid = ed_invalid;
    both_invalid[68] ^= 1;
    for rejected in [ed_invalid, ml_invalid, both_invalid] {
        let signatures = HybridSignatureSet::parse_exact(&rejected).unwrap();
        assert_eq!(
            key.verify_signature_tbs(&tbs, &signatures),
            Err(HybridAuthenticationFailure::Rejected)
        );
    }
}

#[test]
fn shared_tbs_mutations_and_cross_keyset_substitutions_reject() {
    let (key_bytes, tbs, signature_bytes) = split_hybrid_control(INVITATION_HYBRID_CONTROL);
    let (other_key_bytes, _, other_signature_bytes) =
        split_hybrid_control(CONTRIBUTION_HYBRID_CONTROL);
    let key = HybridSigningPublicKey::parse_exact(&key_bytes).unwrap();
    let signatures = HybridSignatureSet::parse_exact(&signature_bytes).unwrap();
    let other_key = HybridSigningPublicKey::parse_exact(&other_key_bytes).unwrap();
    let other_signatures = HybridSignatureSet::parse_exact(&other_signature_bytes).unwrap();

    for offset in [0, 8, 12, 104, 151] {
        let mut changed = tbs;
        changed[offset] ^= 1;
        assert_eq!(
            key.verify_signature_tbs(&changed, &signatures),
            Err(HybridAuthenticationFailure::Rejected)
        );
    }
    assert_eq!(
        other_key.verify_signature_tbs(&tbs, &signatures),
        Err(HybridAuthenticationFailure::Rejected)
    );
    assert_eq!(
        key.verify_signature_tbs(&tbs, &other_signatures),
        Err(HybridAuthenticationFailure::Rejected)
    );

    let mut ed_key_substitution = key_bytes;
    ed_key_substitution[2..34].copy_from_slice(&other_key_bytes[2..34]);
    let ed_key_substitution = HybridSigningPublicKey::parse_exact(&ed_key_substitution).unwrap();
    assert_eq!(
        ed_key_substitution.verify_signature_tbs(&tbs, &signatures),
        Err(HybridAuthenticationFailure::Rejected)
    );
    let mut ml_key_substitution = key_bytes;
    ml_key_substitution[36..].copy_from_slice(&other_key_bytes[36..]);
    let ml_key_substitution = HybridSigningPublicKey::parse_exact(&ml_key_substitution).unwrap();
    assert_eq!(
        ml_key_substitution.verify_signature_tbs(&tbs, &signatures),
        Err(HybridAuthenticationFailure::Rejected)
    );

    let mut ed_signature_substitution = signature_bytes;
    ed_signature_substitution[2..66].copy_from_slice(&other_signature_bytes[2..66]);
    let ed_signature_substitution =
        HybridSignatureSet::parse_exact(&ed_signature_substitution).unwrap();
    assert_eq!(
        key.verify_signature_tbs(&tbs, &ed_signature_substitution),
        Err(HybridAuthenticationFailure::Rejected)
    );

    let mut ml_signature_substitution = signature_bytes;
    ml_signature_substitution[68..].copy_from_slice(&other_signature_bytes[68..]);
    let ml_signature_substitution =
        HybridSignatureSet::parse_exact(&ml_signature_substitution).unwrap();
    assert_eq!(
        key.verify_signature_tbs(&tbs, &ml_signature_substitution),
        Err(HybridAuthenticationFailure::Rejected)
    );
}

#[test]
fn randomized_ml_dsa_signatures_verify_without_byte_determinism_assumption() {
    let cases = parse_ml_dsa_65_oracle(ML_DSA_65_ORACLE_BYTES).unwrap();
    let (key_bytes, tbs, base_signature_bytes) = split_hybrid_control(INVITATION_HYBRID_CONTROL);
    let key = HybridSigningPublicKey::parse_exact(&key_bytes).unwrap();
    let mut observed = Vec::new();
    for case in cases
        .iter()
        .filter(|case| case.id.starts_with("randomized-signature-"))
    {
        assert_eq!(case.public_key, key_bytes[36..]);
        assert_eq!(case.message, tbs);
        let mut signature_bytes = base_signature_bytes;
        signature_bytes[68..].copy_from_slice(&case.signature);
        let signatures = HybridSignatureSet::parse_exact(&signature_bytes).unwrap();
        assert_eq!(key.verify_signature_tbs(&tbs, &signatures), Ok(()));
        observed.push(case.signature.clone());
    }
    assert_eq!(observed.len(), 2);
    assert_ne!(observed[0], observed[1]);
}

#[test]
fn retained_strict_ed25519_corpus_runs_through_the_atomic_hybrid_boundary() {
    let (baseline, cases) = parse_ed25519_oracle(ED25519_ORACLE_BYTES).unwrap();
    let baseline_message: [u8; 152] = baseline.message.try_into().unwrap();
    let (base_key_bytes, base_tbs, base_signature_bytes) =
        split_hybrid_control(INVITATION_HYBRID_CONTROL);
    assert_eq!(baseline.public_key, base_key_bytes[2..34]);
    assert_eq!(baseline_message, base_tbs);
    assert_eq!(baseline.signature, base_signature_bytes[2..66]);
    assert_eq!(cases.len(), 47);

    for case in cases {
        let mut public_key = baseline.public_key;
        let mut message = baseline_message;
        let mut signature = baseline.signature;
        apply_ed25519_oracle_case(&case, &mut public_key, &mut message, &mut signature)
            .unwrap_or_else(|error| panic!("{}: {error}", case.id));

        let mut key_bytes = base_key_bytes;
        key_bytes[2..34].copy_from_slice(&public_key);
        let mut signature_bytes = base_signature_bytes;
        signature_bytes[2..66].copy_from_slice(&signature);
        let accepted = HybridSigningPublicKey::parse_exact(&key_bytes)
            .ok()
            .zip(HybridSignatureSet::parse_exact(&signature_bytes).ok())
            .is_some_and(|(key, signatures)| {
                key.verify_signature_tbs(&message, &signatures).is_ok()
            });
        assert_eq!(accepted, case.expected_accept, "case {}", case.id);
    }
}

#[test]
fn structurally_decodable_nonverifying_ml_public_key_rejects_without_panic() {
    let (mut key_bytes, tbs, signature_bytes) = split_hybrid_control(INVITATION_HYBRID_CONTROL);
    key_bytes[36..].fill(0xa5);
    let key = HybridSigningPublicKey::parse_exact(&key_bytes).unwrap();
    let signatures = HybridSignatureSet::parse_exact(&signature_bytes).unwrap();
    assert_eq!(
        key.verify_signature_tbs(&tbs, &signatures),
        Err(HybridAuthenticationFailure::Rejected)
    );
}

#[test]
fn accepted_v4_invitation_keyset_matches_hash_layout_and_round_trip() {
    let accepted = accepted_bytes();
    let parsed = HybridSigningPublicKey::parse_exact(&accepted).unwrap();

    assert_eq!(core::mem::size_of::<HybridSigningPublicKey>(), 1_988);
    assert_eq!(HybridSigningPublicKey::ENCODED_LEN, 1_988);
    assert_eq!(&accepted[..2], &0x0001_u16.to_be_bytes());
    assert_eq!(&accepted[34..36], &0x0002_u16.to_be_bytes());
    assert_eq!(accepted[2..34].len(), 32);
    assert_eq!(accepted[36..].len(), 1_952);
    assert_eq!(parsed.encode(), accepted);
    assert_eq!(
        Sha384::digest(accepted).as_slice(),
        EXPECTED_ACCEPTED_SHA384
    );
}

#[test]
fn every_non_exact_input_length_rejects() {
    let accepted = accepted_bytes();
    for input in [
        Vec::new(),
        accepted[..1_987].to_vec(),
        vec![0; 1_989],
        vec![0; 2 * HYBRID_SIGNING_PUBLIC_KEY_LEN],
    ] {
        assert_eq!(
            HybridSigningPublicKey::parse_exact(&input),
            Err(Error::WrongLength {
                expected: HYBRID_SIGNING_PUBLIC_KEY_LEN,
                actual: input.len(),
            })
        );
    }
}

#[test]
fn wrong_reversed_and_duplicated_component_tags_reject_atomically() {
    let accepted = accepted_bytes();

    for tag_offset in [0, ML_DSA_65_COMPONENT_TAG_OFFSET] {
        for replacement in [0x0000_u16, 0x1234, 0x8000, 0xffff] {
            let mut changed = accepted;
            changed[tag_offset..tag_offset + 2].copy_from_slice(&replacement.to_be_bytes());
            assert_eq!(
                HybridSigningPublicKey::parse_exact(&changed),
                Err(Error::NonCanonicalEncoding)
            );
        }
    }

    for (first, second) in [(0x0002_u16, 0x0001_u16), (0x0001, 0x0001), (0x0002, 0x0002)] {
        let mut changed = accepted;
        changed[..2].copy_from_slice(&first.to_be_bytes());
        changed[ML_DSA_65_COMPONENT_TAG_OFFSET..ML_DSA_65_COMPONENT_OFFSET]
            .copy_from_slice(&second.to_be_bytes());
        assert_eq!(
            HybridSigningPublicKey::parse_exact(&changed),
            Err(Error::NonCanonicalEncoding)
        );
    }
}

#[test]
fn strict_ed25519_rejections_apply_to_the_atomic_keyset() {
    let accepted = accepted_bytes();

    let mut all_zero = accepted;
    all_zero[ED25519_COMPONENT_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET].fill(0);

    let mut noncanonical_y = accepted;
    noncanonical_y[ED25519_COMPONENT_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET].fill(0xff);

    for changed in [all_zero, noncanonical_y] {
        assert_eq!(
            HybridSigningPublicKey::parse_exact(&changed),
            Err(Error::NonCanonicalEncoding)
        );
    }
}

#[test]
fn all_zero_ml_dsa_65_material_rejects() {
    let mut changed = accepted_bytes();
    changed[ML_DSA_65_COMPONENT_OFFSET..].fill(0);
    assert_eq!(
        HybridSigningPublicKey::parse_exact(&changed),
        Err(Error::NonCanonicalEncoding)
    );
}

#[test]
fn nonzero_exact_width_ml_dsa_codec_round_trip_is_not_a_validity_claim() {
    let mut structural = accepted_bytes();
    structural[ML_DSA_65_COMPONENT_OFFSET..].fill(0xa5);

    let parsed = HybridSigningPublicKey::parse_exact(&structural).unwrap();
    assert_eq!(parsed.encode(), structural);
}

fn verify_ml_dsa_65_oracle_case(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let public_key: &[u8; ML_DSA_65_PUBLIC_KEY_COMPONENT_LEN] = match public_key.try_into() {
        Ok(value) => value,
        Err(_) => return false,
    };
    let signature: &[u8; ML_DSA_65_SIGNATURE_COMPONENT_LEN] = match signature.try_into() {
        Ok(value) => value,
        Err(_) => return false,
    };
    verify_ml_dsa_65_empty_context(public_key, message, signature)
}

fn verify_ml_dsa_65_nonempty_context_oracle_premise(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> bool {
    const EXACT_NONEMPTY_CONTEXT: &[u8] = b"sigrelay-slice21-nonempty-context";

    let encoded_public_key = match EncodedVerifyingKey::<MlDsa65>::try_from(public_key) {
        Ok(encoded) => encoded,
        Err(_) => return false,
    };
    let verifying_key = MlDsaVerifyingKey::<MlDsa65>::decode(&encoded_public_key);
    let encoded_signature = match EncodedSignature::<MlDsa65>::try_from(signature) {
        Ok(encoded) => encoded,
        Err(_) => return false,
    };
    let decoded_signature = match MlDsaSignature::<MlDsa65>::decode(&encoded_signature) {
        Some(signature) => signature,
        None => return false,
    };
    if decoded_signature.encode().as_slice() != signature {
        return false;
    }

    verifying_key.verify_with_context(message, EXACT_NONEMPTY_CONTEXT, &decoded_signature)
}

use sigrelay_wire::test_fixtures::ACCEPTED_AUTHENTICATED_INVITATION_CAPABILITY_CORE_HEX;
