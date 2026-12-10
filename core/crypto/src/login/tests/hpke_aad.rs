use super::*;
use crate::tests::aad_cases;

// V2-CRY-004, V2-CRY-011, V2-WIRE-015: both login directions use context()
// to derive the AAD from the header and the verified share pin.
#[test]
fn hpke_aad_login_context_matches_known_bytes() {
    let [canonical, changed, wrong] = aad_cases("login");
    let (_, mut share, _, _) = fixtures();
    let login_aad = |bytes: &[u8], share: &mut SharePin| {
        let core = Core::decode(Kind::LoginChallengeHeader, bytes, b()).unwrap();
        let header = LoginHeader::decode(&core).unwrap();
        share.device = header.device;
        share.key_id = header.share_key_id;
        share.generation = header.generation;
        let (_, aad) = context(&header, share, b()).unwrap();
        aad
    };
    let expected = login_aad(&canonical.core, &mut share);
    assert_eq!(expected, canonical.aad);
    assert_eq!(login_aad(&changed.core, &mut share), changed.aad);
    assert_ne!(expected, changed.aad);
    assert_ne!(login_aad(&wrong.core, &mut share), wrong.aad);
}
