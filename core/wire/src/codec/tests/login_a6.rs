//! LOGIN-A6 (V2-WIRE-015, V2-VER-004, Appendix B): `LoginChallengeCore` 0x8112 takes
//! schema 0x8001 with the exact 1,336-octet body (object 1,352) and no share key
//! selectors; the earlier schema-0x8000 1,392-octet layout rejects. The separate
//! `LoginChallengeHeaderCore` 0x811F keeps both selectors and schema 0x8000.
use super::*;

/// Tup, environment, device_ref, challenge, then `selectors` (share_key_id,
/// share_generation) when building the pre-A6 body, expires_at and the seal.
fn body(selectors: bool, len: usize) -> Vec<u8> {
    let mut body = SelectedWireProfile::TUPLE.to_vec();
    body.extend(SelectedWireProfile::ENVIRONMENT_ID);
    body.extend([2; 32]);
    body.extend([3; 32]);
    if selectors {
        body.extend([4; 32]);
        body.extend(1u64.to_be_bytes());
    }
    body.extend(60_000u64.to_be_bytes());
    body.resize(len, 9);
    body
}
fn with_schema(mut object: Vec<u8>, schema: u16) -> Vec<u8> {
    object[10..12].copy_from_slice(&schema.to_be_bytes());
    object
}
fn response(entry: Vec<u8>) -> Vec<u8> {
    container(Kind::RelayResponse, &[entry])
}

#[test]
fn login_challenge_is_schema_8001_with_the_exact_a6_body() {
    assert_eq!(Kind::LoginChallenge.schema(), 0x8001);
    assert_eq!(Kind::LoginChallengeHeader.schema(), 0x8000);
    let object = frame(Kind::LoginChallenge, &body(false, 1336));
    assert_eq!(object.len(), 1352);
    assert_eq!(object[10..16], [0x80, 0x01, 0, 0, 0x05, 0x38]);
    let decoded = Object::decode(&object, boundary()).unwrap();
    let mut encoded = vec![0; object.len()];
    assert_eq!(decoded.core.encode_into(&mut encoded).unwrap(), 1352);
    assert!(encoded == object);
    for schema in [0x8000, 0x8002, 0x0001] {
        assert!(Object::decode(&with_schema(object.clone(), schema), boundary()).is_err());
    }
    for len in [1335, 1337, 1376] {
        let other = body(false, len);
        assert!(Core::decode(Kind::LoginChallenge, &other, boundary()).is_err());
        assert!(Object::decode(&frame(Kind::LoginChallenge, &other), boundary()).is_err());
    }
    for offset in [40, 72] {
        let mut zero = body(false, 1336);
        zero[offset..offset + 32].fill(0);
        assert!(Core::decode(Kind::LoginChallenge, &zero, boundary()).is_err());
    }
    // A.14a fixes no rule for expires_at beyond u64; the relay chooses it.
    let mut edge = body(false, 1336);
    edge[104..112].copy_from_slice(&u64::MAX.to_be_bytes());
    assert!(Core::decode(Kind::LoginChallenge, &edge, boundary()).is_ok());
}

#[test]
fn the_pre_a6_schema_8000_layout_rejects_under_either_schema() {
    let old = body(true, 1376);
    assert!(Core::decode(Kind::LoginChallenge, &old, boundary()).is_err());
    let framed = frame(Kind::LoginChallenge, &old);
    for schema in [0x8000, 0x8001] {
        let object = with_schema(framed.clone(), schema);
        assert_eq!(object.len(), 1392);
        assert!(Object::decode(&object, boundary()).is_err());
        assert!(Object::decode(&response(object), boundary()).is_err());
    }
    // The hashed HPKE header core is unchanged: it keeps both selectors.
    let header = old[..152].to_vec();
    assert!(Core::decode(Kind::LoginChallengeHeader, &header, boundary()).is_ok());
}

#[test]
fn login_challenge_response_carries_only_the_a6_object() {
    let b = boundary();
    let bytes = response(frame(Kind::LoginChallenge, &body(false, 1336)));
    let ok = Object::decode(&bytes, b).unwrap();
    assert!(ok.validate_response_for(0x9100, b).is_ok());
    assert!(ok.validate_response_for(0x9102, b).is_err());
}
