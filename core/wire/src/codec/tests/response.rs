use super::*;
fn fixture(name: &str) -> Vec<u8> {
    vectors().find(|(n, _)| *n == name).unwrap().1
}
#[test]
fn operation_requests_and_successful_responses_are_independently_pinned() {
    let b = boundary();
    for op in [
        0x9100, 0x9101, 0x9102, 0x9103, 0x9104, 0x9105, 0x9106, 0x9109, 0x910c, 0x910d, 0x910e,
        0x9110, 0x9113, 0x9114,
    ] {
        let request = fixture(&format!("request_{op:x}"));
        let object = Object::decode(&request, b).unwrap();
        assert!(object.validate_response_for(op, b).is_err());
        if matches!(op, 0x9109 | 0x9110 | 0x9113) {
            continue; // Requests have a codec. These successful response grammars are gated.
        }
        let response = fixture(&format!("response_{op:x}"));
        let object = Object::decode(&response, b).unwrap();
        assert!(
            object.validate_response_for(op, b).is_ok(),
            "operation {op:x}"
        );
        // A page/challenge cannot masquerade as a SUBMIT result; a SUBMIT result
        // cannot masquerade as any of the other supported successful responses.
        let wrong_op = if op == 0x9102 { 0x9100 } else { 0x9102 };
        assert!(object.validate_response_for(wrong_op, b).is_err());
    }
    let stale = fixture("response_submit_stale");
    assert!(Object::decode(&stale, b)
        .unwrap()
        .validate_response_for(0x9102, b)
        .is_ok());
    let core = fixture("settings");
    assert!(Object::decode(&core, b)
        .unwrap()
        .validate_response_for(0x910c, b)
        .is_err());
}
/// A.16, V2-RECV-004: STALE_REFRESH names a release marker, and marker positions start at 1.
/// Marker 1 is the accepted control; marker 0 must fail standalone and nested in a SUBMIT response.
#[test]
fn stale_refresh_marker_must_be_positive() {
    let b = boundary();
    let decode = |name: &str, bytes: &[u8]| {
        let object = Object::decode(bytes, b)?;
        if name.starts_with("response_") {
            object.validate_response_for(0x9102, b)?;
        }
        Ok::<(), Error>(())
    };
    for name in ["submit_stale", "response_submit_stale"] {
        let control = fixture(name);
        let n = control.len();
        assert_eq!(
            control[n - 8..],
            1u64.to_be_bytes(),
            "{name} ends with marker 1"
        );
        assert_eq!(decode(name, &control), Ok(()), "{name}");
        let mut zero = control;
        zero[n - 8..].copy_from_slice(&0u64.to_be_bytes());
        assert_eq!(decode(name, &zero), Err(BAD), "{name} with marker 0");
    }
}
#[test]
fn generic_failures_are_empty_and_request_ref_kinds_are_checked() {
    let b = boundary();
    for status in [0x9203_u16, 0x9204] {
        let response = fixture(&format!("response_failure_{status:x}"));
        let object = Object::decode(&response, b).unwrap();
        for op in [
            0x9100, 0x9101, 0x9102, 0x9103, 0x9104, 0x9105, 0x9106, 0x9109, 0x910c, 0x910d, 0x910e,
            0x9110, 0x9113, 0x9114,
        ] {
            assert!(object.validate_response_for(op, b).is_ok());
        }
        let mut nonempty = fixture("response_9100");
        nonempty[88..90].copy_from_slice(&status.to_be_bytes());
        assert!(Object::decode(&nonempty, b).is_err());
    }
    for op in [0x9100, 0x9102, 0x9106, 0x910e, 0x9114] {
        let mut request = fixture(&format!("request_{op:x}"));
        // A.15 header = 16 + 76, entry length = 4, Ref prefix = 16, Tup = 8.
        request[120..122].copy_from_slice(&0x9606_u16.to_be_bytes());
        assert!(Object::decode(&request, b).is_err());
    }
}

#[test]
fn capability_success_requires_both_objects_in_order() {
    let cap = fixture("invitation_capability");
    let target = fixture("request_seal_target");
    for entries in [
        vec![],
        vec![cap.clone()],
        vec![target.clone(), cap.clone()],
        vec![cap.clone(), target.clone(), target.clone()],
    ] {
        let bytes = container(Kind::RelayResponse, &entries);
        assert!(Object::decode(&bytes, boundary())
            .unwrap()
            .validate_response_for(0x910e, boundary())
            .is_err());
    }
    let bytes = container(Kind::RelayResponse, &[cap, target]);
    assert!(Object::decode(&bytes, boundary())
        .unwrap()
        .validate_response_for(0x910e, boundary())
        .is_ok());
}

#[test]
fn message_page_ignores_standalone_ordinal_context() {
    let bytes = fixture("response_9103");
    for flag in [false, true] {
        let b = Boundary {
            next_entry_is_envelope: flag,
            ..boundary()
        };
        let response = Object::decode(&bytes, b).unwrap();
        response.validate_response_for(0x9103, b).unwrap();
        response.validate_response_for(0x9104, b).unwrap();
        let page = response.fetch_page(0x9103).unwrap();
        let entries = page.positions().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(
            (page.count(), page.first_seq(), page.last_seq()),
            (1, Some(1), Some(1))
        );
        assert_eq!(entries[0].ordinal, Some(1));
        assert!(entries[0].object == fixture("envelope_256").as_slice());
    }
}

#[test]
fn bootstrap_companion_shares_the_marker_position() {
    for count in [1u16, 64] {
        let mut h = SelectedWireProfile::TUPLE.to_vec();
        h.extend([1; 32]);
        h.extend(1u64.to_be_bytes());
        h.extend(count.to_be_bytes());
        h.extend(1u16.to_be_bytes());
        let mut entries = vec![frame(Kind::PageHeader, &h)];
        let item = fixture("bootstrap_release");
        let mut marker = fixture("release_marker");
        for seq in 1..=u64::from(count) {
            let mut s = SelectedWireProfile::TUPLE.to_vec();
            s.extend(seq.to_be_bytes());
            s.extend(1u16.to_be_bytes());
            s.extend(2u64.to_be_bytes());
            marker[56..64].copy_from_slice(&seq.to_be_bytes());
            entries.extend([
                frame(Kind::SequencedEntry, &s),
                marker.clone(),
                item.clone(),
            ]);
        }
        let bytes = container(Kind::RelayResponse, &entries);
        let object = Object::decode(&bytes, boundary()).unwrap();
        let page = object.fetch_page(0x9104).unwrap();
        assert_eq!(page.count(), count);
        assert_eq!(page.last_seq(), Some(u64::from(count)));
        assert!(page.positions().all(|position| {
            let position = position.unwrap();
            position.ordinal.is_none() && position.companion == Some(item.as_slice())
        }));
    }
}

#[test]
fn mixed_page_retains_envelope_ordinals_and_the_marker_companion() {
    let mut h = SelectedWireProfile::TUPLE.to_vec();
    h.extend([1; 32]);
    h.extend(1u64.to_be_bytes());
    h.extend(2u16.to_be_bytes());
    h.extend(1u16.to_be_bytes());
    let mut marker_meta = SelectedWireProfile::TUPLE.to_vec();
    marker_meta.extend(2u64.to_be_bytes());
    marker_meta.extend(1u16.to_be_bytes());
    marker_meta.extend(2u64.to_be_bytes());
    let mut marker = fixture("release_marker");
    marker[56..64].copy_from_slice(&2u64.to_be_bytes());
    let item = fixture("bootstrap_release");
    let bytes = container(
        Kind::RelayResponse,
        &[
            frame(Kind::PageHeader, &h),
            fixture("sequenced_entry"),
            fixture("envelope_256"),
            frame(Kind::SequencedEntry, &marker_meta),
            marker,
            item.clone(),
        ],
    );
    let b = Boundary {
        next_entry_is_envelope: false,
        ..boundary()
    };
    let decoded = Object::decode(&bytes, b).unwrap();
    let page = decoded.fetch_page(0x9103).unwrap();
    let positions = page.positions().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(page.last_seq(), Some(2));
    assert_eq!(positions[0].ordinal, Some(1));
    assert_eq!(positions[1].ordinal, None);
    assert!(positions[1].companion == Some(item.as_slice()));
}

mod page_grammar;
