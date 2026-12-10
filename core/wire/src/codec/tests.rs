#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "public codec fixtures and assertions"
)]
use super::*;

fn boundary() -> Boundary<'static> {
    Boundary {
        relationship_route: true,
        next_entry_is_envelope: true,
        environment_id: &SelectedWireProfile::ENVIRONMENT_ID,
        relay_namespace: SelectedWireProfile::RELAY_NAMESPACE,
    }
}
fn hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
fn vectors() -> impl Iterator<Item = (&'static str, Vec<u8>)> {
    include_str!("../../../../test-vectors/codecs/objects.tsv")
        .lines()
        .filter_map(|row| {
            let columns: Vec<_> = row.split('\t').collect();
            if columns[1] == SelectedWireProfile::NAME && columns[2] == "ACCEPT" {
                Some((columns[0], hex(columns[3])))
            } else {
                None
            }
        })
}
#[test]
fn independent_canonical_and_negative_vectors() {
    let mut accepted = 0;
    let mut rejected = 0;
    for row in include_str!("../../../../test-vectors/codecs/objects.tsv").lines() {
        let columns: Vec<_> = row.split('\t').collect();
        let input = hex(columns[3]);
        // W core 1 has neither tuple nor environment: its transmitted bytes
        // are shared; its digest frame still binds the selected profile.
        let expected = (columns[1] == SelectedWireProfile::NAME
            || columns[0] == "request_seal_target")
            && columns[2].starts_with("ACCEPT");
        let digest = columns[2].ends_with("_DIGEST");
        let decoded = if digest {
            DigestFrame::decode(&input, boundary()).map(|frame| frame.0)
        } else {
            Object::decode(&input, boundary())
        };
        assert!(
            decoded.is_ok() == expected,
            "vector {} profile {}",
            columns[0],
            columns[1]
        );
        if let Ok(object) = decoded {
            accepted += 1;
            let mut encoded = vec![0; input.len()];
            let n = if digest {
                object.core.encode_digest_into(&mut encoded).unwrap()
            } else {
                object.core.encode_into(&mut encoded).unwrap()
            };
            assert!(
                n == input.len() && encoded == input,
                "canonical vector {}",
                columns[0]
            );
        } else {
            rejected += 1;
        }
    }
    assert!(accepted >= 50 && rejected > accepted);
}
#[test]
fn every_complete_object_truncation_and_extension_rejects() {
    for (name, input) in vectors() {
        for end in 0..input.len() {
            assert!(
                Object::decode(&input[..end], boundary()).is_err(),
                "truncation {name} at {end}"
            );
        }
        let mut trailing = input;
        trailing.push(0);
        assert!(
            Object::decode(&trailing, boundary()).is_err(),
            "trailing {name}"
        );
    }
}
#[test]
fn every_decoder_checks_tuple_environment_and_namespace() {
    for (name, input) in vectors() {
        let object = Object::decode(&input, boundary()).unwrap();
        for b in [
            Boundary {
                environment_id: &[0; 32],
                ..boundary()
            },
            Boundary {
                relay_namespace: "wrong",
                ..boundary()
            },
        ] {
            assert!(Object::decode(&input, b).is_err(), "object boundary {name}");
            assert!(
                Core::decode(object.core.kind, object.core.body, b).is_err(),
                "core boundary {name}"
            );
        }
        if matches!(
            object.core.kind,
            Kind::RequestSealTarget | Kind::InvitationCapability
        ) {
            continue; // Retained W cores have no body tuple.
        }
        let mut wrong = input.clone();
        wrong[16..24].fill(0);
        assert!(Object::decode(&wrong, boundary()).is_err(), "tuple {name}");
    }
}
#[test]
fn writers_reject_short_output_before_mutation() {
    for (_, input) in vectors() {
        let object = Object::decode(&input, boundary()).unwrap();
        let mut output = vec![0x5a; input.len() - 1];
        assert_eq!(
            object.core.encode_into(&mut output),
            Err(Error::WrongLength {
                expected: input.len(),
                actual: input.len() - 1,
            })
        );
        assert!(output.iter().all(|byte| *byte == 0x5a));
    }
}
#[test]
fn message_and_container_caps_are_exact() {
    for (name, input) in vectors() {
        if name == "envelope_256" {
            assert!(input.len() == 1760);
        }
        if name == "envelope_16384" {
            assert!(input.len() == MAX_ENVELOPE);
        }
    }
    for n in [MAX_OBJECT + 1, MAX_CONTAINER + 1, MAX_CONTAINER + 65536] {
        assert!(Object::decode(&vec![0; n], boundary()).is_err());
    }
    assert_eq!(MAX_OBJECT, 32768);
    assert_eq!(MAX_CONTAINER, 2097152);
}
#[test]
fn submission_ordinal_requires_request_context() {
    let (_, input) = vectors()
        .find(|(name, _)| *name == "submit_admitted")
        .unwrap();
    let object = Object::decode(&input, boundary()).unwrap();
    assert!(object.validate_submission(true).is_ok());
    assert!(object.validate_submission(false).is_err());
    assert!(Object::decode(
        &input,
        Boundary {
            relationship_route: false,
            ..boundary()
        }
    )
    .is_err());
    let mut body = SelectedWireProfile::TUPLE.to_vec();
    body.extend(0x9201u16.to_be_bytes());
    body.extend(2u16.to_be_bytes());
    body.extend(1u64.to_be_bytes());
    body.extend(1u16.to_be_bytes());
    body.extend(1u16.to_be_bytes());
    let input = frame(Kind::SubmitResult, &body);
    assert!(Object::decode(
        &input,
        Boundary {
            relationship_route: false,
            ..boundary()
        }
    )
    .is_ok());
    assert!(Object::decode(&input, boundary()).is_err());
}
#[test]
fn dependent_bootstrap_sizes_preserve_the_signed_field_layout() {
    let responder = 8 + 4 * 32 + 8 + 1988 + 2 * 32 + 8 + 1988 + 2 + 32 + 8 + 1216 + 32;
    assert_eq!(responder, 5482);
    let reply = 72 + 48 + responder + 48 + 2 + 32 + 8 + 1216 + 32 + 32 + 32 + 1216 + 3921;
    assert_eq!(reply, 12141);
    let plaintext_object = 16 + reply;
    assert_eq!(plaintext_object, 12157);
    let envelope = 16 + 222 + 1120 + 4 + (16384 + 16) + 48 + 48;
    assert_eq!(envelope, 17858);
    assert!(envelope <= MAX_OBJECT);
    assert!(8192 < plaintext_object && plaintext_object <= 16384);
    let row = include_str!("../../../../test-vectors/codecs/objects.tsv")
        .lines()
        .find(|row| {
            row.starts_with("responder_seed_digest\t") && row.contains(SelectedWireProfile::NAME)
        })
        .unwrap();
    let input = hex(row.split('\t').nth(3).unwrap());
    assert_eq!(
        DigestFrame::decode(&input, boundary())
            .unwrap()
            .core()
            .body()
            .len(),
        responder
    );
}
fn frame(kind: Kind, body: &[u8]) -> Vec<u8> {
    let mut out = b"SRB1".to_vec();
    out.extend(1u16.to_be_bytes());
    out.extend((kind as u16).to_be_bytes());
    out.extend((kind as u16).to_be_bytes());
    out.extend(kind.schema().to_be_bytes());
    out.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
    out.extend(body);
    out
}
fn container(kind: Kind, entries: &[Vec<u8>]) -> Vec<u8> {
    let mut body = SelectedWireProfile::TUPLE.to_vec();
    body.extend(SelectedWireProfile::ENVIRONMENT_ID);
    body.extend([1; 32]);
    body.extend(
        (if kind == Kind::RelayRequest {
            0x9102u16
        } else {
            0x9200u16
        })
        .to_be_bytes(),
    );
    body.extend(u16::try_from(entries.len()).unwrap().to_be_bytes());
    for entry in entries {
        body.extend(u32::try_from(entry.len()).unwrap().to_be_bytes());
        body.extend(entry);
    }
    frame(kind, &body)
}
fn vector(name: &str) -> Vec<u8> {
    vectors().find(|(n, _)| *n == name).unwrap().1
}
fn page(n: usize, envelope: Vec<u8>) -> Vec<u8> {
    let mut h = SelectedWireProfile::TUPLE.to_vec();
    h.extend([1; 32]);
    h.extend(1u64.to_be_bytes());
    h.extend(u16::try_from(n).unwrap().to_be_bytes());
    h.extend(1u16.to_be_bytes());
    let mut entries = vec![frame(Kind::PageHeader, &h)];
    for seq in 1..=n {
        let mut s = SelectedWireProfile::TUPLE.to_vec();
        s.extend(u64::try_from(seq).unwrap().to_be_bytes());
        s.extend(2u16.to_be_bytes());
        s.extend(u64::try_from(seq).unwrap().to_be_bytes());
        s.extend(1u64.to_be_bytes());
        entries.push(frame(Kind::SequencedEntry, &s));
        entries.push(envelope.clone());
    }
    container(Kind::RelayResponse, &entries)
}
#[test]
fn relay_container_size_count_and_entry_limits() {
    // 92-byte header + 117*(17888+4) + 3*(58+4) + 117*(26+4) = 2 MiB.
    let mut entries = vec![vector("envelope_16384"); 117];
    entries.extend(vec![vector("ref"); 3]);
    entries.extend(vec![vector("settings"); 117]);
    let exact = container(Kind::RelayRequest, &entries);
    assert_eq!(exact.len(), MAX_CONTAINER);
    // A cap-sized object with a wrong operation shape must still reject.
    assert!(Object::decode(&exact, boundary()).is_err());
    entries.push(vector("settings"));
    assert!(Object::decode(&container(Kind::RelayRequest, &entries), boundary()).is_err());
    let entries = vec![vector("settings"); 1024];
    assert!(Object::decode(&container(Kind::RelayRequest, &entries), boundary()).is_err());
    let entries = vec![vector("settings"); 1025];
    assert!(Object::decode(&container(Kind::RelayRequest, &entries), boundary()).is_err());
    let entries = vec![vec![0; MAX_OBJECT + 1]];
    assert!(Object::decode(&container(Kind::RelayRequest, &entries), boundary()).is_err());
}
#[test]
fn fetch_page_limits_and_pairing() {
    assert!(Object::decode(&page(64, vector("envelope_256")), boundary()).is_ok());
    assert!(Object::decode(&page(65, vector("envelope_256")), boundary()).is_err());
    let below = page(58, vector("envelope_16384"));
    let above = page(59, vector("envelope_16384"));
    assert!(below.len() <= MAX_FETCH_BYTES && above.len() > MAX_FETCH_BYTES);
    assert!(Object::decode(&below, boundary()).is_ok());
    assert!(Object::decode(&above, boundary()).is_err());
    let mut wrong = page(1, vector("envelope_256"));
    // Header is 16+76 bytes; first Bytes length is 4; PageHeader object is 68.
    // The sequenced entry starts at 164 + length prefix 4 + object prefix 16.
    let seq_start = 92 + 4 + 68 + 4 + 16;
    wrong[seq_start + 16..seq_start + 18].copy_from_slice(&1u16.to_be_bytes());
    assert!(Object::decode(&wrong, boundary()).is_err());
    let entries = vec![vector("page_header"), vector("sequenced_entry")];
    assert!(Object::decode(&container(Kind::RelayResponse, &entries), boundary()).is_err());
}

#[test]
fn page_derives_ordinal_presence_from_the_following_object() {
    let mut metadata = SelectedWireProfile::TUPLE.to_vec();
    metadata.extend(1u64.to_be_bytes());
    metadata.extend(1u16.to_be_bytes());
    metadata.extend(1u64.to_be_bytes());
    let sequenced = frame(Kind::SequencedEntry, &metadata);
    assert!(Object::decode(
        &sequenced,
        Boundary {
            next_entry_is_envelope: false,
            ..boundary()
        }
    )
    .is_ok());
    assert!(Object::decode(&sequenced, boundary()).is_err());
    let entries = vec![
        vector("page_header"),
        sequenced.clone(),
        vector("release_marker"),
        vector("bootstrap_release"),
    ];
    assert!(Object::decode(&container(Kind::RelayResponse, &entries), boundary()).is_ok());
    let entries = vec![vector("page_header"), sequenced, vector("envelope_256")];
    assert!(Object::decode(&container(Kind::RelayResponse, &entries), boundary()).is_err());
}

// V2-ENC-004/007: field negatives must reach body validation, independently of framing.
#[test]
fn independent_field_negatives_reject_at_both_object_and_core_boundaries() {
    let mut checked = 0;
    for row in include_str!("../../../../test-vectors/codecs/objects.tsv").lines() {
        let columns: Vec<_> = row.split('\t').collect();
        if columns[1] != SelectedWireProfile::NAME || !columns[0].starts_with("field_") {
            continue;
        }
        let input = hex(columns[3]);
        let kind = Kind::try_from(u16::from_be_bytes(input[8..10].try_into().unwrap())).unwrap();
        // Hash-only cores' mutants are digest frames (WA-ASTRA-03); their body follows
        // the 12-octet digest context.
        let digest = columns[2] == "REJECT_DIGEST";
        assert!(digest || columns[2] == "REJECT", "{}", columns[0]);
        assert!(
            Object::decode(&input, boundary()).is_err(),
            "object {}",
            columns[0]
        );
        assert!(
            DigestFrame::decode(&input, boundary()).is_err(),
            "digest {}",
            columns[0]
        );
        assert!(
            Core::decode(kind, &input[if digest { 28 } else { 16 }..], boundary()).is_err(),
            "body {}",
            columns[0]
        );
        checked += 1;
    }
    assert!(checked >= 200);
}

// CC-OPUS-05: every remaining Appendix A object type is a known Kind that still
// rejects in every framing until its codec lands.
#[test]
fn registered_appendix_a_kinds_without_codecs_reject() {
    let pending: [u16; 22] = [
        0x8102, 0x8103, 0x8108, 0x8109, 0x810a, 0x810b, 0x810e, 0x810f, 0x8110, 0x8111, 0x8115,
        0x8116, 0x811c, 0x811d, 0x8130, 0x8131, 0x8132, 0x8133, 0x8134, 0x8135, 0x8136, 0x8137,
    ];
    let lengths = [0, 7, 8, 60, 116, 530, 4084, MAX_OBJECT - 28];
    for value in pending {
        let kind = Kind::try_from(value).unwrap();
        assert_eq!(kind as u16, value);
        assert_eq!(kind.schema(), 0x8000);
        let hash_only = matches!(
            value,
            0x8102
                | 0x8108
                | 0x810a
                | 0x810e
                | 0x810f
                | 0x8115
                | 0x8116
                | 0x811c
                | 0x8133
                | 0x8136
                | 0x8137
        );
        assert_eq!(kind.hash_only(), hash_only);
        assert_eq!(kind.supports_digest_frame(), hash_only || value == 0x8103);
        assert!(!kind.is_container());
        for len in lengths {
            for fill in [0x00, 0x01, 0xff] {
                let mut body = SelectedWireProfile::TUPLE.to_vec();
                body.resize(len.max(8), fill);
                body.truncate(len);
                assert!(Core::decode(kind, &body, boundary()).is_err());
                assert!(Object::decode(&frame(kind, &body), boundary()).is_err());
                let mut digest = b"SRB1".to_vec();
                digest.extend([0, 1, 0, 1]);
                digest.extend(value.to_be_bytes());
                digest.extend(0x8000u16.to_be_bytes());
                digest.extend(u32::try_from(len + 12).unwrap().to_be_bytes());
                digest.extend(&SelectedWireProfile::TUPLE[..6]);
                digest.extend(value.to_be_bytes());
                digest.extend(u32::try_from(len).unwrap().to_be_bytes());
                digest.extend(&body);
                assert!(DigestFrame::decode(&digest, boundary()).is_err());
            }
        }
    }
    for value in [0x8139, 0x812e, 0x812f, 0x81ff, 0x8213] {
        assert!(Kind::try_from(value).is_err(), "{value:#06x}");
    }
}

#[test]
fn transmitted_and_digest_frames_are_distinct_and_writers_are_atomic() {
    for (name, input) in vectors() {
        let object = Object::decode(&input, boundary()).unwrap();
        assert!(DigestFrame::decode(&input, boundary()).is_err());
        let mut encoded = vec![0x5a; input.len() + 12];
        let dual = matches!(
            name,
            "request_seal_target"
                | "invitation_capability"
                | "public_xwing"
                | "public_hybrid"
                | "release_marker"
        );
        if !dual {
            assert!(object.core.encode_digest_into(&mut encoded).is_err());
            assert!(encoded.iter().all(|byte| *byte == 0x5a));
            continue;
        }
        let n = object.core.encode_digest_into(&mut encoded).unwrap();
        assert_eq!(n, encoded.len());
        assert!(Object::decode(&encoded, boundary()).is_err());
        let digest = DigestFrame::decode(&encoded, boundary()).unwrap();
        assert!(digest.as_bytes() == encoded && digest.core().body() == object.core.body());
        let mut short = vec![0x5a; n - 1];
        assert_eq!(
            object.core.encode_digest_into(&mut short),
            Err(Error::WrongLength {
                expected: n,
                actual: n - 1,
            })
        );
        assert!(short.iter().all(|byte| *byte == 0x5a));
        let entry = container(Kind::RelayRequest, &[encoded]);
        assert!(Object::decode(&entry, boundary()).is_err());
    }
}

#[test]
fn request_message_and_seal_target_use_their_own_tuple_families() {
    let request = [0x80, 0x01, 0x80, 0x01, 0x80, 0x03, 0x00, 0x01];
    for kind in [
        Kind::RequestMessageHeader,
        Kind::RequestMessage,
        Kind::RequestMessageEnvelope,
    ] {
        assert_eq!(kind.tuple(), &request);
    }
    assert_eq!(Kind::RequestSealTarget.tuple(), &SelectedWireProfile::TUPLE);

    let input = vector("request_seal_target");
    let object = Object::decode(&input, boundary()).unwrap();
    let mut digest = vec![0; input.len() + 12];
    assert_eq!(
        object.core().encode_digest_into(&mut digest),
        Ok(digest.len())
    );
    assert_eq!(digest[16..22], SelectedWireProfile::TUPLE[..6]);
}

#[test]
fn signed_wrappers_borrow_their_exact_core() {
    for (name, kind, len) in [
        ("bootstrap_release", Kind::ReleaseItemCore, 1508),
        ("rotation_cert", Kind::DeviceRotationCore, 3342),
        ("login_proof", Kind::LoginProofCore, 184),
    ] {
        let input = vector(name);
        let object = Object::decode(&input, boundary()).unwrap();
        let core = object.signed_core().unwrap();
        assert_eq!(core.kind(), kind);
        assert!(core.body() == &input[16..16 + len]);
        assert!(std::ptr::eq(core.body().as_ptr(), input[16..].as_ptr()));
        let mut encoded = vec![0; len + 28];
        assert_eq!(core.encode_digest_into(&mut encoded), Ok(len + 28));
        let frame = DigestFrame::decode(&encoded, boundary()).unwrap();
        assert_eq!(frame.core().kind(), kind);
        assert!(frame.core().body() == core.body());
    }
}

mod response;

mod login_a6;

mod contribution_index;

mod field_controls;

mod content_ref;
