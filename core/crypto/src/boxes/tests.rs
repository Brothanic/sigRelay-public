#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test fixtures"
)]
use super::*;
#[test]
fn psk_and_base_fail_closed_on_changed_inputs() {
    let key = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let wrong = XWingSecret::from_seed(Zeroizing::new([8; 32]));
    let pk = key.public_key().unwrap();
    let info = [1; 182];
    let aad = [2; 72];
    let psk = [3; 32];
    let id = [4; 72];
    for mode in [None, Some((&psk, &id))] {
        let (enc, ct) = seal_with_draw(
            &pk,
            &info,
            &aad,
            b"public synthetic fixture",
            mode,
            Zeroizing::new([5; 64]),
        )
        .unwrap();
        assert!(
            open(&key, &enc, &info, &aad, &ct, mode).unwrap().as_slice()
                == b"public synthetic fixture"
        );
        assert!(open(&wrong, &enc, &info, &aad, &ct, mode).is_err());
        for n in 0..aad.len() {
            let mut bad = aad;
            bad[n] ^= 1;
            assert!(open(&key, &enc, &info, &bad, &ct, mode).is_err());
        }
        for n in 0..info.len() {
            let mut bad = info;
            bad[n] ^= 1;
            assert!(open(&key, &enc, &bad, &aad, &ct, mode).is_err());
        }
        for n in 0..ct.len() {
            let mut bad = ct.clone();
            bad[n] ^= 1;
            assert!(open(&key, &enc, &info, &aad, &bad, mode).is_err());
        }
        let other = if mode.is_some() {
            None
        } else {
            Some((&psk, &id))
        };
        assert!(open(&key, &enc, &info, &aad, &ct, other).is_err());
        if mode.is_some() {
            assert!(open(&key, &enc, &info, &aad, &ct, Some((&[9; 32], &id))).is_err());
            assert!(open(&key, &enc, &info, &aad, &ct, Some((&psk, &[9; 72]))).is_err());
        }
    }
}
fn draw_fixture() -> EncapsulationDraw {
    EncapsulationDraw {
        bytes: Zeroizing::new([1; 64]),
        consumed: false,
        invalid: false,
    }
}

#[test]
fn unexpected_draw_never_qualifies() {
    let mut rng = draw_fixture();
    let mut short = [2; 63];
    rng.try_fill_bytes(&mut short).unwrap();
    assert!(rng.invalid && short == [0; 63]);

    let mut rng = draw_fixture();
    assert!(rng.try_next_u32().unwrap() == 0 && rng.invalid);
    let mut rng = draw_fixture();
    assert!(rng.try_next_u64().unwrap() == 0 && rng.invalid);
}

#[test]
fn repeated_full_width_draw_never_qualifies() {
    let mut rng = draw_fixture();
    let mut output = [0; 64];
    rng.try_fill_bytes(&mut output).unwrap();
    assert!(!rng.invalid && output == [1; 64]);
    rng.try_fill_bytes(&mut output).unwrap();
    assert!(rng.invalid && output == [0; 64]);
}
fn from_hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
#[test]
fn independent_circl_rfc9180_vectors_match_psk_and_base() {
    use sigrelay_wire::SelectedWireProfile as P;
    for row in include_str!("../../../../test-vectors/hpke-u3.tsv").lines() {
        let f: Vec<_> = row.split('\t').collect();
        if f[1] != P::NAME {
            continue;
        }
        let context = |suffix: &str| -> Vec<u8> {
            let name = format!("{}_{}\t{}\t", f[0], suffix, P::NAME);
            let r = include_str!("../../../../test-vectors/contexts.tsv")
                .lines()
                .find(|r| r.starts_with(&name))
                .unwrap();
            from_hex(r.split('\t').nth(2).unwrap())
        };
        let info: [u8; 182] = context("info").try_into().unwrap();
        let aad: [u8; 72] = context("aad").try_into().unwrap();
        let key = XWingSecret::from_seed(Zeroizing::new([7; 32]));
        let pk = key.public_key().unwrap();
        assert!(pk.as_slice() == from_hex(f[2]));
        let mut id = [0; 72];
        let mut body = P::TUPLE.to_vec();
        body.extend([1; 32]);
        body.extend(4u64.to_be_bytes());
        body.extend(5u64.to_be_bytes());
        let b = sigrelay_wire::codec::Boundary {
            environment_id: &P::ENVIRONMENT_ID,
            relay_namespace: P::RELAY_NAMESPACE,
            relationship_route: true,
            next_entry_is_envelope: true,
        };
        sigrelay_wire::codec::Core::decode(sigrelay_wire::codec::Kind::PskId, &body, b)
            .unwrap()
            .encode_into(&mut id)
            .unwrap();
        let psk = [3; 32];
        let mode = if f[0].starts_with("login") {
            None
        } else {
            Some((&psk, &id))
        };
        let (enc, ct) = seal_with_draw(
            &pk,
            &info,
            &aad,
            b"public HPKE fixture",
            mode,
            Zeroizing::new([5; 64]),
        )
        .unwrap();
        assert!(enc.as_slice() == from_hex(f[3]), "independent KEM");
        assert!(ct == from_hex(f[4]), "independent key schedule and AEAD");
        assert!(
            open(&key, &enc, &info, &aad, &ct, mode).unwrap().as_slice() == b"public HPKE fixture"
        );
    }
}
