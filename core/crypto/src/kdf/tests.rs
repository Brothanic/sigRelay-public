#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "public vector fixtures and assertions"
)]
use super::*;
use sigrelay_wire::SelectedWireProfile as Profile;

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

fn hex(value: &str) -> Vec<u8> {
    if value == "-" {
        return Vec::new();
    }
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
/// A.17 fields of an independent info object, read at their fixed offsets.
fn typed(info: &[u8]) -> KdfInfo {
    let body = &info[16..];
    let value = u16::from_be_bytes(body[8..10].try_into().unwrap());
    KdfInfo {
        purpose: *PURPOSES.iter().find(|p| **p as u16 == value).unwrap(),
        context: body[10..42].try_into().unwrap(),
        a: u64::from_be_bytes(body[42..50].try_into().unwrap()),
        b: u64::from_be_bytes(body[50..58].try_into().unwrap()),
    }
}
/// Runs `check` on the borrowed derived octets; nothing is copied out of `KdfOutput`.
fn with_output<R>(info: &KdfInfo, salt: &[u8], ikm: &[u8], check: impl FnOnce(&[u8]) -> R) -> R {
    match info.purpose.out_len() {
        8 => check(derive::<8>(info, salt, ikm).unwrap().expose()),
        32 => check(derive::<32>(info, salt, ikm).unwrap().expose()),
        64 => check(derive::<64>(info, salt, ikm).unwrap().expose()),
        other => panic!("no A.17 length {other}"),
    }
}
fn same_output(info: &KdfInfo, salt: (&[u8], &[u8]), ikm: &[u8]) -> bool {
    with_output(info, salt.0, ikm, |x| {
        with_output(info, salt.1, ikm, |y| x == y)
    })
}

// V2-KDF-001..006, V2-SINK-002, V2-LC-002: every derive row of the independent
// independently authored corpus (test-vectors/v2_dev_2/kdf.tsv, consumed unchanged) for the
// selected profile, byte for byte, including the Ed25519-first split and Q8 delay.
#[test]
fn independent_hkdf_sha384_vectors_match_byte_for_byte() {
    let mut checked = Vec::new();
    for row in include_str!("../../../../test-vectors/v2_dev_2/kdf.tsv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = row.split('\t').collect();
        if f[2] != "derive" || !selected(f[1]) {
            continue;
        }
        let info = typed(&hex(f[3]));
        assert!(
            info.encode().unwrap().as_slice() == hex(f[3]),
            "{} info",
            f[0]
        );
        with_output(&info, &hex(f[4]), &hex(f[5]), |okm| {
            assert!(okm == hex(f[6]), "{} okm", f[0]);
            if okm.len() == 64 {
                assert!(
                    okm[..32] == hex(f[7])[..] && okm[32..] == hex(f[8])[..],
                    "{}",
                    f[0]
                );
            } else {
                assert!(f[7] == "-" && f[8] == "-", "{}", f[0]);
            }
            if info.purpose == KdfPurpose::Q8Delay {
                let days = 30 + u64::from_be_bytes(okm.try_into().unwrap()) % 153;
                assert_eq!(days.to_string(), f[9], "{}", f[0]);
            } else {
                assert_eq!(f[9], "-", "{}", f[0]);
            }
        });
        checked.push(info.purpose);
    }
    assert_eq!(checked.len(), 22);
    // Every pinned label is exercised, A_CHAIN_STEP (V2-KDF-003, A6) included.
    for p in PURPOSES {
        assert!(checked.contains(&p), "{p:?}");
    }
}

fn valid_info(purpose: KdfPurpose) -> KdfInfo {
    let (a, b) = match purpose {
        KdfPurpose::AChainInit | KdfPurpose::Q8Delay | KdfPurpose::LcChunkKey => (0, 0),
        KdfPurpose::ADirection
        | KdfPurpose::SeedReceive
        | KdfPurpose::SeedReserve
        | KdfPurpose::SeedContribution => (7, 2),
        _ => (7, 0),
    };
    KdfInfo {
        purpose,
        context: [0x31; 32],
        a,
        b,
    }
}

// V2-KDF-001: an empty salt and 48 explicit zero octets are the same HKDF key. HMAC
// zero-pads any key shorter than its 128-octet block (RFC 2104), so every all-zero salt
// of at most 128 octets is that key too; a nonzero salt is not.
#[test]
fn empty_salt_is_48_zero_octets() {
    for p in PURPOSES {
        let info = valid_info(p);
        let ikm = [0x47; 64];
        assert!(same_output(&info, (&[], &[0; 48]), &ikm));
        assert!(same_output(&info, (&[], &[0; 32]), &ikm));
        assert!(!same_output(&info, (&[], &[1; 48]), &ikm));
    }
}

#[test]
fn wrong_output_length_and_zero_context_reject() {
    for p in PURPOSES {
        let info = valid_info(p);
        let len = p.out_len();
        assert!(derive::<0>(&info, &[], &[1]).is_err());
        assert_eq!(derive::<8>(&info, &[], &[1]).is_ok(), len == 8);
        assert!(derive::<31>(&info, &[], &[1]).is_err());
        assert_eq!(derive::<32>(&info, &[], &[1]).is_ok(), len == 32);
        assert!(derive::<48>(&info, &[], &[1]).is_err());
        assert_eq!(derive::<64>(&info, &[], &[1]).is_ok(), len == 64);
        let zero = KdfInfo {
            context: [0; 32],
            ..info
        };
        assert!(derive::<8>(&zero, &[], &[1]).is_err());
        assert!(derive::<32>(&zero, &[], &[1]).is_err());
        assert!(derive::<64>(&zero, &[], &[1]).is_err());
    }
}

// Hold salt and IKM fixed while varying purpose, context, and indices in each
// purpose's domain. Fixed parameters stay fixed when the purpose has no alternate.
#[test]
fn labels_and_parameters_separate_outputs() {
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for p in PURPOSES {
        let info = valid_info(p);
        let indices = match p {
            KdfPurpose::ADirection
            | KdfPurpose::SeedReceive
            | KdfPurpose::SeedReserve
            | KdfPurpose::SeedContribution => [(8, 2), (7, 3)],
            KdfPurpose::AChainStep | KdfPurpose::SeedATransport => [(8, 0), (9, 0)],
            KdfPurpose::SeedControlReceive | KdfPurpose::SeedControlSender => [(14, 0), (21, 0)],
            KdfPurpose::AChainInit | KdfPurpose::Q8Delay | KdfPurpose::LcChunkKey => [(0, 0); 2],
        };
        let [first, second] = indices;
        let variant = |(a, b), context| KdfInfo {
            a,
            b,
            context: if (a, b) == (info.a, info.b) {
                [context; 32]
            } else {
                info.context
            },
            ..info
        };
        let variants = [
            info,
            KdfInfo {
                context: [0x21; 32],
                ..info
            },
            variant(first, 0x22),
            variant(second, 0x23),
        ];
        for v in variants {
            // Synthetic public inputs; only an 8-octet prefix is kept for the comparison.
            let prefix = with_output(&v, &[], &[0x60; 32], |okm| okm[..8].to_vec());
            assert!(!seen.contains(&prefix), "{p:?}");
            seen.push(prefix);
        }
    }
    assert_eq!(seen.len(), 44);
}

// V2-CRY-040: a successful derivation formats only as the fixed redaction, including
// inside `Result`, for every output length.
#[test]
fn debug_output_is_only_the_fixed_redaction() {
    for p in PURPOSES {
        let info = valid_info(p);
        let ikm = [0x47; 32];
        let shown = match p.out_len() {
            8 => [
                format!("{:?}", derive::<8>(&info, &[], &ikm).unwrap()),
                format!("{:?}", derive::<8>(&info, &[], &ikm)),
                format!("{:#?}", derive::<8>(&info, &[], &ikm).unwrap()),
            ],
            32 => [
                format!("{:?}", derive::<32>(&info, &[], &ikm).unwrap()),
                format!("{:?}", derive::<32>(&info, &[], &ikm)),
                format!("{:#?}", derive::<32>(&info, &[], &ikm).unwrap()),
            ],
            _ => [
                format!("{:?}", derive::<64>(&info, &[], &ikm).unwrap()),
                format!("{:?}", derive::<64>(&info, &[], &ikm)),
                format!("{:#?}", derive::<64>(&info, &[], &ikm).unwrap()),
            ],
        };
        assert_eq!(
            shown,
            ["[redacted]", "Ok([redacted])", "[redacted]"],
            "{p:?}"
        );
    }
}

// V2-CRY-040 compile-time regression: the item lookup below becomes ambiguous, and this
// test module stops compiling, if `KdfOutput` ever implements one of these traits.
trait AmbiguousIfImplemented<Marker> {
    fn check() {}
}
impl<T: ?Sized> AmbiguousIfImplemented<()> for T {}
macro_rules! not_implemented {
    ($($marker:ident: $bound:path),+ $(,)?) => {
        $(
            struct $marker;
            impl<T: ?Sized + $bound> AmbiguousIfImplemented<$marker> for T {}
        )+
    };
}
not_implemented!(
    ImplementsPartialEq: PartialEq,
    ImplementsEq: Eq,
    ImplementsClone: Clone,
    ImplementsCopy: Copy,
    ImplementsDisplay: core::fmt::Display,
    ImplementsHash: core::hash::Hash,
);
#[test]
fn output_has_no_equality_clone_or_display() {
    <KdfOutput<8> as AmbiguousIfImplemented<_>>::check();
    <KdfOutput<32> as AmbiguousIfImplemented<_>>::check();
    <KdfOutput<64> as AmbiguousIfImplemented<_>>::check();
}

// V2-CRY-040: the output is zeroize-on-drop, and its wipe, the same routine its
// `Zeroizing` field runs on drop, leaves only zero octets.
#[test]
fn output_wipes_on_request_and_is_zeroize_on_drop() {
    fn zeroize_on_drop<T: ZeroizeOnDrop>() {}
    fn field_zeroizes_on_drop<T: ZeroizeOnDrop>(_: &T) {}
    zeroize_on_drop::<KdfOutput<8>>();
    zeroize_on_drop::<KdfOutput<32>>();
    zeroize_on_drop::<KdfOutput<64>>();
    let info = KdfInfo {
        purpose: KdfPurpose::SeedControlReceive,
        context: [0x31; 32],
        a: 7,
        b: 0,
    };
    let mut out = derive::<64>(&info, &[], &[0x47; 32]).unwrap();
    // The marker on KdfOutput alone cannot establish that its storage is wiped.
    field_zeroizes_on_drop(&out.0);
    assert!(out.expose().iter().any(|b| *b != 0));
    out.zeroize();
    assert!(out.expose().iter().all(|b| *b == 0));
}
