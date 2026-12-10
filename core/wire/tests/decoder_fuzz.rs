#![allow(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    reason = "deterministic mutation fuzzing over public synthetic corpus"
)]
use sigrelay_wire::{
    codec::{Boundary, Core, DigestFrame, Kind, Object, MAX_CONTAINER, MAX_OBJECT},
    SelectedWireProfile as P,
};
fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state as usize
}
fn exercise(iterations: usize) {
    let b = Boundary {
        relationship_route: true,
        next_entry_is_envelope: true,
        environment_id: &P::ENVIRONMENT_ID,
        relay_namespace: P::RELAY_NAMESPACE,
    };
    let mut corpus: Vec<(bool, Vec<u8>)> = include_str!("../../../test-vectors/codecs/objects.tsv")
        .lines()
        .filter_map(|row| {
            let c: Vec<_> = row.split('\t').collect();
            if c[1] != P::NAME || !c[2].starts_with("ACCEPT") {
                return None;
            }
            Some((
                c[2].ends_with("_DIGEST"),
                c[3].as_bytes()
                    .chunks_exact(2)
                    .map(|pair| {
                        u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap()
                    })
                    .collect(),
            ))
        })
        .collect();
    if cfg!(feature = "v2-dev-2-proto") {
        corpus.push((false, large_content_ref_seed(b)));
    }
    assert!(corpus.len() >= 50);
    let mut state = 0x6a09e667f3bcc909u64;
    for round in 0..iterations {
        let (digest, original) = &corpus[next(&mut state) % corpus.len()];
        let (kind, body) = if *digest {
            let frame = DigestFrame::decode(original, b).unwrap();
            (frame.core().kind(), frame.core().body())
        } else {
            let object = Object::decode(original, b).unwrap();
            (object.core().kind(), object.core().body())
        };
        // Mutate both complete frames and bare bodies so each API accepts some
        // mutations and its canonicalization oracle is exercised.
        let mut bytes = if round % 2 == 0 {
            original.clone()
        } else {
            body.to_vec()
        };
        match round % 5 {
            0 => {
                let offset = next(&mut state) % bytes.len();
                bytes[offset] ^= next(&mut state) as u8;
            }
            1 => {
                bytes.truncate(next(&mut state) % bytes.len());
            }
            2 => {
                bytes.extend([0; 32]);
            }
            3 => {
                for byte in &mut bytes {
                    *byte = next(&mut state) as u8;
                }
            }
            _ => {
                let start = next(&mut state) % bytes.len();
                let end = start + (next(&mut state) % (bytes.len() - start));
                bytes.drain(start..end);
            }
        }
        oracle(&bytes, kind, b);
    }
    // Explicit beyond-N and beyond-container corpus cases; caps precede traversal.
    for length in [
        MAX_OBJECT - 1,
        MAX_OBJECT,
        MAX_OBJECT + 1,
        MAX_CONTAINER,
        MAX_CONTAINER + 1,
    ] {
        let bytes = vec![0xa5; length];
        assert!(Object::decode(&bytes, b).is_err());
        assert!(DigestFrame::decode(&bytes, b).is_err());
        assert!(Core::decode(Kind::EncryptedContent, &bytes, b).is_err());
    }
}
/// A PROTO A.6 object carrying a bare A.18 reference (V2-LC-005), so that mutations reach
/// the reference parser. The shared corpus has no such row yet.
fn large_content_ref_seed(b: Boundary<'_>) -> Vec<u8> {
    let mut reference = P::TUPLE.to_vec();
    reference.extend(0x9021u16.to_be_bytes());
    reference.extend([1; 32]); // Content id
    reference.extend([2; 32]); // Synthetic content key
    reference.extend([3; 48]); // Fingerprint
    reference.extend(123u64.to_be_bytes());
    reference.extend(65_536u32.to_be_bytes());
    reference.extend(1u32.to_be_bytes());
    reference.extend(10u32.to_be_bytes());
    reference.extend(b"text/plain");
    reference.extend(2u16.to_be_bytes());
    reference.extend(9u32.to_be_bytes());
    reference.extend(b"notes.txt");
    let mut body = P::TUPLE.to_vec();
    body.extend(0x8001u16.to_be_bytes());
    body.extend([4; 32]); // Logical payload id
    body.extend(0u64.to_be_bytes());
    body.extend(u32::try_from(reference.len()).unwrap().to_be_bytes());
    body.extend(0x8700u16.to_be_bytes());
    body.extend(256u32.to_be_bytes());
    reference.resize(256, 0);
    body.extend(reference);
    let core = Core::decode(Kind::EncryptedContent, &body, b).unwrap();
    let mut encoded = vec![0; body.len() + 16];
    assert!(core.encode_into(&mut encoded).unwrap() == encoded.len());
    assert!(Object::decode(&encoded, b).unwrap().core().body() == body.as_slice());
    encoded
}
// V2-ENC-007: every accepted mutation has exactly one canonical representation.
fn oracle(bytes: &[u8], kind: Kind, b: Boundary<'_>) {
    if let Ok(object) = Object::decode(bytes, b) {
        let mut encoded = vec![0; bytes.len()];
        assert!(object.core().encode_into(&mut encoded).unwrap() == bytes.len());
        assert!(encoded == bytes);
        let again = Object::decode(&encoded, b).unwrap();
        assert!(again.core().body() == object.core().body());
    }
    if let Ok(frame) = DigestFrame::decode(bytes, b) {
        let mut encoded = vec![0; bytes.len()];
        assert!(frame.core().encode_digest_into(&mut encoded).unwrap() == bytes.len());
        assert!(encoded == bytes);
        assert!(DigestFrame::decode(&encoded, b).unwrap().core().body() == frame.core().body());
    }
    if let Ok(core) = Core::decode(kind, bytes, b) {
        if kind.hash_only() {
            let mut encoded = vec![0; bytes.len() + 28];
            core.encode_digest_into(&mut encoded).unwrap();
            assert!(DigestFrame::decode(&encoded, b).unwrap().core().body() == bytes);
            assert!(Object::decode(&encoded, b).is_err());
            return;
        }
        let mut encoded = vec![0; bytes.len() + 16];
        let n = core.encode_into(&mut encoded).unwrap();
        assert!(n == encoded.len());
        let object = Object::decode(&encoded, b).unwrap();
        assert!(object.core().kind() == kind && object.core().body() == bytes);
    }
}
#[test]
fn decoder_mutation_fuzz_smoke() {
    exercise(2048);
}
#[test]
#[ignore = "registered Long decoder mutation run"]
fn decoder_mutation_fuzz_long() {
    exercise(65536);
}
