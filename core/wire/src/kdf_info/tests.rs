#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects,
    reason = "public vector fixtures and assertions"
)]
use super::*;
use crate::codec::Object;

const PURPOSES: [KdfPurpose; 11] = [
    KdfPurpose::AChainInit,
    KdfPurpose::AChainStep,
    KdfPurpose::ADirection,
    KdfPurpose::SeedReceive,
    KdfPurpose::SeedReserve,
    KdfPurpose::SeedATransport,
    KdfPurpose::SeedContribution,
    KdfPurpose::SeedControlReceive,
    KdfPurpose::SeedControlSender,
    KdfPurpose::Q8Delay,
    KdfPurpose::LcChunkKey,
];

fn boundary() -> Boundary<'static> {
    Boundary {
        environment_id: &Profile::ENVIRONMENT_ID,
        relationship_route: false,
        next_entry_is_envelope: false,
        relay_namespace: Profile::RELAY_NAMESPACE,
    }
}
fn hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
/// The independent corpus names the two relationship profiles "ordinary" and "proto".
fn selected(profile: &str) -> bool {
    match profile {
        "ordinary" => Profile::NAME == "V2_DEV_2",
        "proto" => Profile::NAME == "V2_DEV_2_PROTO",
        other => panic!("unknown vector profile {other}"),
    }
}
/// Rows of the independently authored corpus (test-vectors/v2_dev_2/README.md).
fn rows() -> impl Iterator<Item = Vec<&'static str>> {
    include_str!("../../../../test-vectors/v2_dev_2/kdf.tsv")
        .lines()
        .skip(1)
        .map(|row| row.split('\t').collect())
}
fn purpose(value: u16) -> KdfPurpose {
    *PURPOSES.iter().find(|p| **p as u16 == value).unwrap()
}

// V2-WIRE-018, V2-KDF-001: every independent derive row's info is exactly the typed
// encoding of its fields, read here at the A.17 offsets, and decodes as A.17.
#[test]
fn independent_info_rows_are_the_typed_encoding() {
    let mut checked = 0;
    for row in rows() {
        let info = hex(row[3]);
        if row[2] != "derive" {
            continue;
        }
        if !selected(row[1]) {
            // The other relationship profile's object never decodes here (V2-VER-002).
            assert!(Object::decode(&info, boundary()).is_err(), "{}", row[0]);
            continue;
        }
        let body = &info[16..];
        let typed = KdfInfo {
            purpose: purpose(u16::from_be_bytes(body[8..10].try_into().unwrap())),
            context: body[10..42].try_into().unwrap(),
            a: u64::from_be_bytes(body[42..50].try_into().unwrap()),
            b: u64::from_be_bytes(body[50..58].try_into().unwrap()),
        };
        assert!(typed.encode().unwrap().as_slice() == info, "{}", row[0]);
        let object = Object::decode(&info, boundary()).unwrap();
        assert!(object.core().kind() == Kind::KdfInfo && object.as_bytes() == info);
        checked += 1;
    }
    // 22 per profile since the A6 corpus refresh added the two A_CHAIN_STEP rows.
    assert_eq!(checked, 22);
}

// V2-ENC-006, V2-VER-002: each independent malformed info rejects before derivation.
#[test]
fn independent_reject_rows_never_decode() {
    let mut checked = 0;
    for row in rows().filter(|row| row[2] == "reject_info" && selected(row[1])) {
        assert!(
            Object::decode(&hex(row[3]), boundary()).is_err(),
            "{}",
            row[0]
        );
        checked += 1;
    }
    assert_eq!(checked, 17);
}

fn valid_indices(purpose: KdfPurpose) -> (u64, u64) {
    match purpose {
        KdfPurpose::ADirection => (u64::MAX, u64::MAX),
        KdfPurpose::SeedReceive | KdfPurpose::SeedContribution => (7, J_MAX),
        KdfPurpose::SeedReserve => (7, u64::MAX),
        KdfPurpose::AChainStep | KdfPurpose::SeedATransport => (1, 0),
        KdfPurpose::SeedControlReceive | KdfPurpose::SeedControlSender => (7, 0),
        _ => (0, 0),
    }
}

#[test]
fn every_purpose_has_its_appendix_b_value_and_length() {
    let values: Vec<u16> = PURPOSES.iter().map(|p| *p as u16).collect();
    assert_eq!(values, (0x9400..=0x940a).collect::<Vec<u16>>());
    for p in PURPOSES {
        let expected = match p {
            KdfPurpose::SeedControlReceive | KdfPurpose::SeedControlSender => 64,
            KdfPurpose::Q8Delay => 8,
            _ => 32,
        };
        assert_eq!(p.out_len(), expected);
        let (a, b) = valid_indices(p);
        let info = KdfInfo {
            purpose: p,
            context: [0x5a; 32],
            a,
            b,
        };
        let bytes = info.encode().unwrap();
        assert_eq!(bytes.len(), 16 + BODY_LEN);
        assert!(bytes[..4] == *b"SRB1" && bytes[6..10] == [0x81, 0x17, 0x81, 0x17]);
        assert!(bytes[24..26] == (p as u16).to_be_bytes());
        assert!(bytes[74..] == expected.to_be_bytes());
        assert!(Object::decode(&bytes, boundary()).is_ok());
    }
}

#[test]
fn all_zero_context_is_rejected() {
    for p in PURPOSES {
        let (a, b) = valid_indices(p);
        let info = KdfInfo {
            purpose: p,
            context: [0; 32],
            a,
            b,
        };
        assert!(info.encode().is_err());
    }
}
