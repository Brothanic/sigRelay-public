use super::{bounded_input, bounded_length, cover_widths, MAX_INPUT};
use crate::{ProfileError, SelectedWireProfile as Profile};

// V2-VER-001/002 tuples and the development boundary pinned in docs/decisions.md.
const STANDARD: ([u8; 8], [u8; 32], &str) = (
    [0, 1, 0, 3, 128, 3, 0, 1],
    *b"sigrelay-dev-2-main-------------",
    "sigrelay-local-v2-dev-2",
);
const PROTO: ([u8; 8], [u8; 32], &str) = (
    [0, 1, 128, 4, 128, 3, 0, 1],
    *b"sigrelay-dev-2-proto------------",
    "sigrelay-local-v2-dev-2-proto",
);

#[cfg(feature = "v2-dev-2-proto")]
const ACTIVE: ([u8; 8], [u8; 32], &str) = PROTO;
#[cfg(feature = "v2-dev-2-proto")]
const OTHER: ([u8; 8], [u8; 32], &str) = STANDARD;
#[cfg(feature = "v2-dev-2")]
const ACTIVE: ([u8; 8], [u8; 32], &str) = STANDARD;
#[cfg(feature = "v2-dev-2")]
const OTHER: ([u8; 8], [u8; 32], &str) = PROTO;

#[kani::proof]
#[kani::unwind(9)]
fn parse_tuple() {
    let bytes: [u8; MAX_INPUT] = kani::any();
    let input = bounded_input(&bytes);
    let result = Profile::parse_tuple(input);
    assert_eq!(
        result,
        if input == ACTIVE.0 {
            Ok(Profile::SELECTED)
        } else {
            Err(ProfileError::Tuple)
        }
    );
    if result.is_ok() {
        assert!(input == Profile::TUPLE);
    }
    cover_widths::<8>(input.len(), result.is_ok());
    kani::cover!(result.is_ok(), "selected tuple accepted");
    kani::cover!(
        input.len() == 8 && input != ACTIVE.0 && result.is_err(),
        "same-width tuple mismatch rejected"
    );
    kani::cover!(
        input == OTHER.0 && result.is_err(),
        "other profile tuple rejected"
    );
    assert_eq!(Profile::TUPLE, ACTIVE.0);
    assert!(Profile::parse_tuple(&Profile::TUPLE) == Ok(Profile::SELECTED));
}

const MAX_SYMBOLIC_NAMESPACE: usize = 32;
const ASCII_NAMESPACE: &str = match core::str::from_utf8(&[b'x'; MAX_INPUT]) {
    Ok(namespace) => namespace,
    Err(_) => panic!("namespace filler must be valid ASCII"),
};

fn namespace_input(bytes: &[u8; MAX_SYMBOLIC_NAMESPACE]) -> &str {
    if kani::any() {
        // Exercise every length through N with a representative ASCII string.
        &ASCII_NAMESPACE[..bounded_length(MAX_INPUT)]
    } else {
        // Valid UTF-8 appears unchanged as the first chunk. An invalid
        // candidate contributes only its valid prefix, also a valid &str.
        bounded_input(bytes)
            .utf8_chunks()
            .next()
            .map_or("", |chunk| chunk.valid())
    }
}

// Partition only by widths. Every proof still varies the independent inputs
// in its domain, including the fields that the decoder should ignore.
#[kani::proof]
#[kani::unwind(34)]
fn validate_boundary_wrong_tuple_width() {
    let tuple_bytes: [u8; MAX_INPUT] = kani::any();
    let tuple = bounded_input(&tuple_bytes);
    if tuple.len() != 8 {
        let environment_bytes: [u8; MAX_INPUT] = kani::any();
        let namespace_bytes = kani::any();
        let result = Profile::validate_boundary(
            tuple,
            bounded_input(&environment_bytes),
            namespace_input(&namespace_bytes),
        );
        assert_eq!(result, Err(ProfileError::Tuple));
        cover_widths::<8>(tuple.len(), result.is_ok());
    }
}

#[kani::proof]
#[kani::unwind(34)]
fn validate_boundary_wrong_environment_width() {
    let environment_bytes: [u8; MAX_INPUT] = kani::any();
    let environment = bounded_input(&environment_bytes);
    if environment.len() != 32 {
        let tuple: [u8; 8] = kani::any();
        let namespace_bytes = kani::any();
        let result =
            Profile::validate_boundary(&tuple, environment, namespace_input(&namespace_bytes));
        assert_eq!(
            result,
            if tuple == ACTIVE.0 {
                Err(ProfileError::Environment)
            } else {
                Err(ProfileError::Tuple)
            }
        );
        let rejected = result == Err(ProfileError::Environment);
        kani::cover!(
            rejected && environment.len() < 32,
            "short environment rejected"
        );
        kani::cover!(
            rejected && environment.len() > 32,
            "long environment rejected"
        );
        kani::cover!(
            rejected && environment.len() == MAX_INPUT,
            "maximum-length environment rejected"
        );
    }
}

#[kani::proof]
#[kani::unwind(34)]
fn validate_boundary() {
    let tuple: [u8; 8] = kani::any();
    let environment: [u8; 32] = kani::any();
    let namespace_bytes = kani::any();
    let namespace = namespace_input(&namespace_bytes);
    let tuple_ok = tuple == ACTIVE.0;
    let environment_ok = environment == ACTIVE.1;
    let namespace_ok = namespace == ACTIVE.2;
    let result = Profile::validate_boundary(&tuple, &environment, namespace);
    let expected = if !tuple_ok {
        Err(ProfileError::Tuple)
    } else if !environment_ok {
        Err(ProfileError::Environment)
    } else if !namespace_ok {
        Err(ProfileError::RelayNamespace)
    } else {
        Ok(Profile::SELECTED)
    };
    assert_eq!(result, expected);
    if result.is_ok() {
        assert!(tuple == Profile::TUPLE);
        assert!(environment == Profile::ENVIRONMENT_ID);
        assert!(namespace == Profile::RELAY_NAMESPACE);
    }
    kani::cover!(result.is_ok(), "selected boundary accepted");
    kani::cover!(
        tuple == OTHER.0 && environment_ok && namespace_ok && result == Err(ProfileError::Tuple),
        "other tuple rejected independently"
    );
    let environment_rejected = tuple_ok && namespace_ok && result == Err(ProfileError::Environment);
    kani::cover!(
        environment_rejected && environment == OTHER.1,
        "other environment rejected independently"
    );
    let namespace_rejected =
        tuple_ok && environment_ok && result == Err(ProfileError::RelayNamespace);
    kani::cover!(
        namespace_rejected && namespace == OTHER.2,
        "other namespace rejected independently"
    );
    kani::cover!(
        namespace_rejected && namespace.len() < ACTIVE.2.len(),
        "short namespace rejected"
    );
    kani::cover!(
        namespace_rejected && namespace.len() > ACTIVE.2.len(),
        "long namespace rejected"
    );
    kani::cover!(
        namespace_rejected && namespace.len() == MAX_INPUT,
        "maximum-length ASCII namespace rejected"
    );
    kani::cover!(
        namespace_rejected && namespace.len() == ACTIVE.2.len(),
        "same-width namespace mismatch rejected"
    );
    kani::cover!(
        namespace_rejected && namespace == "é",
        "valid non-ASCII namespace rejected"
    );
    assert_eq!(Profile::ENVIRONMENT_ID, ACTIVE.1);
    assert_eq!(Profile::RELAY_NAMESPACE, ACTIVE.2);
    assert!(
        Profile::validate_boundary(
            &Profile::TUPLE,
            &Profile::ENVIRONMENT_ID,
            Profile::RELAY_NAMESPACE,
        ) == Ok(Profile::SELECTED)
    );
}
