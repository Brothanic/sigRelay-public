#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "public framing fixtures"
)]
use super::*;
fn b() -> Boundary<'static> {
    Boundary {
        environment_id: &Profile::ENVIRONMENT_ID,
        relay_namespace: Profile::RELAY_NAMESPACE,
        relationship_route: true,
        next_entry_is_envelope: true,
    }
}
fn expected(name: &str) -> Vec<u8> {
    let row = include_str!("../../../../test-vectors/contexts.tsv")
        .lines()
        .find(|l| l.starts_with(&format!("{name}\t{}\t", Profile::NAME)))
        .unwrap();
    row.split('\t')
        .nth(2)
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
#[test]
fn independent_exact_info_aad_and_tbs() {
    // Header digests independently precomputed by Python; no Rust crypto in wire.
    for d in [0x8300, 0x8301] {
        let h = MessageHeader {
            context: [1; 32],
            direction: d,
            item: [2; 48],
            slot: 0,
            key_id: [3; 32],
            k_p0: 4,
            k_p1: 5,
            sender_generation: 6,
            logical_id: [7; 32],
            attempt_id: [8; 32],
            deadline: 9,
            bucket: 0x8700,
        };
        assert!(
            h.info(&[10; 48], b()).unwrap().as_slice() == expected(&format!("message_{d:x}_info"))
        );
        assert!(h.psk_id(b()).unwrap().as_slice() == expected(&format!("message_{d:x}_psk_id")));
        let bytes = h.encode(b()).unwrap();
        let core = Core::decode(Kind::MessageHeader, &bytes, b()).unwrap();
        assert!(MessageHeader::decode(&core).unwrap() == h);
        let a = expected(&format!("message_{d:x}_aad"));
        let digest = a[24..].try_into().unwrap();
        assert!(hpke_aad(&core, &digest).unwrap().as_slice() == a);
    }
    let h = LoginHeader {
        device: [1; 32],
        challenge: [2; 32],
        share_key_id: [3; 32],
        generation: 4,
        expires_at: 5,
    };
    assert!(h.info(&[10; 48], b()).unwrap().as_slice() == expected("login_info"));
    let h1 = LoginHeader { generation: 1, ..h };
    assert!(h1.info(&[10; 48], b()).unwrap().as_slice() == expected("login_gen1_info"));
    let bytes = h.encode(b()).unwrap();
    let core = Core::decode(Kind::LoginChallengeHeader, &bytes, b()).unwrap();
    assert!(LoginHeader::decode(&core).unwrap() == h);
    let a = expected("login_aad");
    let digest = a[24..].try_into().unwrap();
    assert!(hpke_aad(&core, &digest).unwrap().as_slice() == a);
    assert!(
        login_tbs(&[1; 32], &[6; 32], 7, &[8; 48])
            .unwrap()
            .as_slice()
            == expected("login_tbs")
    );
    assert!(
        rotation_tbs(&[1; 32], &[6; 32], 7, &[8; 48])
            .unwrap()
            .as_slice()
            == expected("rotation_tbs")
    );
    assert!(login_tbs(&[0; 32], &[6; 32], 7, &[8; 48]).is_err());
    assert!(login_tbs(&[1; 32], &[6; 32], 0, &[8; 48]).is_err());
    assert!(h.info(&[0; 48], b()).is_err());
}
