//! WA-ASTRA-03: a field mutant tests its field only if everything the decoder reads
//! before that field is accepted. Each row of field-controls.tsv names an accepted
//! control row and the one body range the mutant changes. The frame header and every
//! other body octet equal the control's, so restoring the range restores acceptance and
//! the mutant's refusal comes from that field, not from earlier framing.
use super::*;

/// (outcome, bytes) of one objects.tsv row in the selected profile.
fn row(name: &str) -> (&'static str, Vec<u8>) {
    include_str!("../../../../../test-vectors/codecs/objects.tsv")
        .lines()
        .map(|row| row.split('\t').collect::<Vec<_>>())
        .find(|columns| columns[0] == name && columns[1] == SelectedWireProfile::NAME)
        .map(|columns| (columns[2], hex(columns[3])))
        .unwrap_or_else(|| panic!("missing row {name}"))
}
fn decode(digest: bool, input: &[u8]) -> Result<Object<'_>, Error> {
    if digest {
        DigestFrame::decode(input, boundary()).map(|frame| frame.0)
    } else {
        Object::decode(input, boundary())
    }
}
fn length(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap().to_be_bytes()
}

#[test]
fn field_mutants_differ_from_an_accepted_control_only_in_their_field() {
    let mut checked = Vec::new();
    for line in include_str!("../../../../../test-vectors/codecs/field-controls.tsv").lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c[1] != SelectedWireProfile::NAME {
            continue;
        }
        let (name, control) = (c[0], c[2]);
        let [offset, old, new] = [c[3], c[4], c[5]].map(|v| v.parse::<usize>().unwrap());
        let (outcome, mutant) = row(name);
        let (accepted, original) = row(control);
        let digest = accepted == "ACCEPT_DIGEST";
        assert!(
            digest || accepted == "ACCEPT",
            "control {control} of {name}"
        );
        assert_eq!(
            outcome,
            if digest { "REJECT_DIGEST" } else { "REJECT" },
            "{name}"
        );
        let head = if digest { 28 } else { 16 };
        // Same magic, version, frame type, kind and schema (and digest-frame tuple and
        // purpose); each length is the mutant's own remaining length.
        assert!(mutant[..12] == original[..12], "frame {name}");
        assert!(
            !digest || mutant[16..24] == original[16..24],
            "frame {name}"
        );
        assert!(mutant[12..16] == length(mutant.len() - 16), "length {name}");
        assert!(
            mutant[head - 4..head] == length(mutant.len() - head),
            "length {name}"
        );
        let (body, base) = (&mutant[head..], &original[head..]);
        assert_eq!(body.len() + old, base.len() + new, "{name}");
        assert!(body[..offset] == base[..offset], "before field {name}");
        assert!(
            body[offset + new..] == base[offset + old..],
            "after field {name}"
        );
        assert!(
            body[offset..offset + new] != base[offset..offset + old],
            "{name}"
        );
        // Restoring the field restores the accepted control.
        let mut restored = mutant[..head].to_vec();
        restored.extend(&body[..offset]);
        restored.extend(&base[offset..offset + old]);
        restored.extend(&body[offset + new..]);
        let total = restored.len();
        restored[12..16].copy_from_slice(&length(total - 16));
        restored[head - 4..head].copy_from_slice(&length(total - head));
        assert!(restored == original, "restored {name}");
        assert!(decode(digest, &restored).is_ok(), "control {control}");
        assert!(decode(digest, &mutant).is_err(), "mutant {name}");
        checked.push((name, digest));
    }
    // Every field_ row of a hash-only kind is recorded and sent as a digest frame.
    let mut hash_only = 0;
    for line in include_str!("../../../../../test-vectors/codecs/objects.tsv").lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c[1] != SelectedWireProfile::NAME || !c[0].starts_with("field_") {
            continue;
        }
        let input = hex(c[3]);
        let kind = Kind::try_from(u16::from_be_bytes([input[8], input[9]])).unwrap();
        if kind.hash_only() {
            assert!(
                checked.contains(&(c[0], true)),
                "hash-only field row {}",
                c[0]
            );
            hash_only += 1;
        }
    }
    // 93 audited WA-ASTRA-03 rows per profile, plus the A.22 J_max + 1 header.
    assert_eq!(hash_only, 94);
    assert!(checked.len() > 250);
}
