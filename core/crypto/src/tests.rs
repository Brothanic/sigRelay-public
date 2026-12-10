#![allow(
    clippy::unwrap_used,
    reason = "malformed public fixtures must fail the test"
)]

use sigrelay_wire::SelectedWireProfile;

pub(crate) struct AadCase {
    pub core: Vec<u8>,
    pub aad: [u8; 72],
}

pub(crate) fn aad_cases(call_site: &str) -> [AadCase; 3] {
    let version = if cfg!(feature = "v2-dev-2-proto") {
        "8004"
    } else {
        "0003"
    };
    let vectors = include_str!("../../../test-vectors/v2_dev_2/hpke_aad.tsv");
    let mut rows = vectors.lines().skip(1).filter_map(|row| {
        let mut columns = row.split('\t');
        (columns.next() == Some(version) && columns.next() == Some(call_site)).then_some(columns)
    });
    let cases = ["canonical", "changed_core", "wrong_digest"].map(|name| {
        let mut columns = rows.next().unwrap();
        assert_eq!(columns.next(), Some(name));
        let core = hex(columns.next().unwrap());
        let aad = hex(columns.next().unwrap()).try_into().unwrap();
        assert!(columns.next().is_none());
        assert!(core.starts_with(&SelectedWireProfile::TUPLE));
        AadCase { core, aad }
    });
    assert!(rows.next().is_none());
    let [canonical, changed, wrong] = &cases;
    assert_eq!(canonical.core.len(), changed.core.len());
    assert_eq!(
        canonical
            .core
            .iter()
            .zip(&changed.core)
            .filter(|(a, b)| a != b)
            .count(),
        1
    );
    assert_eq!(canonical.core, wrong.core);
    // Only the 48-byte digest at the end of the AAD changes in either row.
    let (prefix, _) = canonical.aad.split_at(24);
    let (changed_prefix, _) = changed.aad.split_at(24);
    let (wrong_prefix, wrong_digest) = wrong.aad.split_at(24);
    assert_eq!(changed_prefix, prefix);
    assert_eq!(wrong_prefix, prefix);
    assert_ne!(wrong.aad, canonical.aad);
    assert_eq!(wrong_digest, crate::framing::raw_digest(&wrong.core));
    cases
}

fn hex(value: &str) -> Vec<u8> {
    assert!(value.is_ascii() && value.len().is_multiple_of(2));
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|bytes| u8::from_str_radix(std::str::from_utf8(bytes).unwrap(), 16).unwrap())
        .collect()
}
