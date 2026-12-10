#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "public vector parsing and boundary assertions in tests"
)]

use super::*;

#[test]
fn independent_public_vectors_accept_exactly_the_selected_profile() {
    let mut rows = 0;
    let mut accepted_rows = 0;
    for row in include_str!("../../../../../test-vectors/profiles/tuples.tsv").lines() {
        rows += 1;
        let columns: Vec<_> = row.split('\t').collect();
        let [_, hex, accepted]: [&str; 3] = columns.try_into().expect("three columns");
        let bytes: Vec<u8> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| {
                u8::from_str_radix(core::str::from_utf8(pair).expect("ASCII"), 16).expect("hex")
            })
            .collect();
        accepted_rows += usize::from(SelectedWireProfile::parse_tuple(&bytes).is_ok());
        assert_eq!(
            SelectedWireProfile::parse_tuple(&bytes).is_ok(),
            accepted == SelectedWireProfile::NAME
        );
    }
    assert_eq!(rows, 27);
    assert_eq!(accepted_rows, 1);
}

#[test]
fn tuple_length_is_exact_even_with_fixtures_enabled() {
    let bytes = SelectedWireProfile::TUPLE;
    for length in 0..8 {
        assert!(SelectedWireProfile::parse_tuple(&bytes[..length]).is_err());
    }
    let mut bytes = bytes.to_vec();
    bytes.push(0);
    assert!(SelectedWireProfile::parse_tuple(&bytes).is_err());
}

#[test]
fn environment_and_namespace_are_checked_independently_of_tuple() {
    type P = SelectedWireProfile;
    assert_eq!(
        P::validate_boundary(&P::TUPLE, &P::ENVIRONMENT_ID, P::RELAY_NAMESPACE),
        Ok(P::SELECTED)
    );
    for environment in [
        b"sigrelay-dev-2-proto------------".as_slice(),
        b"sigrelay-dev-2-main-------------".as_slice(),
        &[0; 32],
        &[],
    ] {
        assert_eq!(
            P::validate_boundary(&P::TUPLE, environment, P::RELAY_NAMESPACE).is_ok(),
            environment == P::ENVIRONMENT_ID
        );
    }
    for namespace in [
        "sigrelay-local-v2-dev-2-proto",
        "sigrelay-local-v2-dev-2",
        "SIGRELAY-LOCAL-V2-DEV-2",
        "sigrelay-local-v2-dev-2/",
        "",
    ] {
        assert_eq!(
            P::validate_boundary(&P::TUPLE, &P::ENVIRONMENT_ID, namespace).is_ok(),
            namespace == P::RELAY_NAMESPACE
        );
    }
    assert_eq!(
        P::validate_boundary(&[0; 8], &P::ENVIRONMENT_ID, P::RELAY_NAMESPACE),
        Err(ProfileError::Tuple)
    );
}
