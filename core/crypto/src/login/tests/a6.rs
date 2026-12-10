//! LOGIN-A6: A.14a `LoginChallengeCore` at schema 0x8001 without the share key
//! selectors (V2-WIRE-015, V2-VER-004), old-layout rejection, and the client's
//! newest-then-previous candidate open.
use super::*;
use client::open_challenge_newest_then_previous;
use sigrelay_wire::codec::Object;

fn framed(schema: u16, body: &[u8]) -> Vec<u8> {
    let mut out = b"SRB1".to_vec();
    out.extend(1u16.to_be_bytes());
    out.extend(0x8112u16.to_be_bytes());
    out.extend(0x8112u16.to_be_bytes());
    out.extend(schema.to_be_bytes());
    out.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
    out.extend(body);
    out
}
/// One correct seal, laid out as the pre-A6 body (the whole 152-octet
/// `LoginChallengeHeaderCore`, 1,376 octets) and as the A6 body (1,336 octets).
fn old_and_new_bodies(share: &SharePin) -> (Vec<u8>, Vec<u8>) {
    let header = LoginHeader {
        device: share.device,
        challenge: [4; 32],
        share_key_id: share.key_id,
        generation: share.generation,
        expires_at: 60_100,
    };
    let (info, aad) = context(&header, share, b()).unwrap();
    let mut plaintext = Zeroizing::new(P::TUPLE.to_vec());
    plaintext.extend(header.challenge);
    plaintext.extend([6; 32]);
    let plaintext = framing::object(Kind::LoginSharePlaintext, &plaintext, b()).unwrap();
    let (enc, ct) = crate::boxes::seal(&share.public_key, &info, &aad, &plaintext, None).unwrap();
    let mut old = header.encode(b()).unwrap().to_vec();
    let mut new = header.challenge_fields(b()).unwrap().to_vec();
    for body in [&mut old, &mut new] {
        body.extend(enc);
        body.extend(&ct);
    }
    (old, new)
}
fn newer(device: [u8; 32]) -> (XWingSecret, SharePin) {
    let key = XWingSecret::from_seed(Zeroizing::new([12; 32]));
    let share = SharePin {
        device,
        key_id: [5; 32],
        generation: 3,
        public_key: key.public_key().unwrap(),
        binding_digest: [13; 48],
        initial_authority: None,
    };
    (key, share)
}

#[test]
fn issued_challenge_is_the_a6_object_and_names_no_share_key() {
    let (key, share, _, auth) = fixtures();
    let challenge = Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
    let bytes = challenge.bytes();
    assert_eq!(bytes.len(), 1352);
    assert_eq!(bytes[..16], framed(0x8001, &[0; 1336])[..16]);
    let body = &bytes[16..];
    assert!(body[..8] == P::TUPLE && body[8..40] == P::ENVIRONMENT_ID);
    assert!(body[40..72] == share.device);
    // expires_at directly follows the challenge id: no key id or generation between.
    assert!(body[104..112] == 60_100u64.to_be_bytes());
    assert!(!bytes.windows(32).any(|w| w == share.key_id));
    let object = Object::decode(bytes, b()).unwrap();
    assert!(object.core().kind() == Kind::LoginChallenge);
    assert_eq!(object.core().body().len(), 1336);
    assert_eq!(
        open_challenge(bytes, &share, &key, 101, b())
            .unwrap()
            .generation(),
        2
    );
}

#[test]
fn schema_8000_layout_and_mixed_framings_reject_at_codec_and_client() {
    let (key, share, _, _) = fixtures();
    let (old, new) = old_and_new_bodies(&share);
    assert_eq!((old.len(), new.len()), (1376, 1336));
    // Positive control: the same seal in the A6 layout decodes and opens.
    let accepted = framed(0x8001, &new);
    assert_eq!(accepted.len(), 1352);
    assert!(Object::decode(&accepted, b()).is_ok());
    assert!(open_challenge(&accepted, &share, &key, 0, b()).is_ok());
    assert!(Core::decode(Kind::LoginChallenge, &new, b()).is_ok());
    assert!(Core::decode(Kind::LoginChallenge, &old, b()).is_err());
    for rejected in [
        framed(0x8000, &old),
        framed(0x8001, &old),
        framed(0x8000, &new),
        framed(0x8002, &new),
    ] {
        assert!(Object::decode(&rejected, b()).is_err());
        assert!(open_challenge(&rejected, &share, &key, 0, b()).is_err());
    }
    for len in [1335, 1337] {
        let mut body = new.clone();
        body.resize(len, 9);
        assert!(Core::decode(Kind::LoginChallenge, &body, b()).is_err());
        assert!(Object::decode(&framed(0x8001, &body), b()).is_err());
    }
}

#[test]
fn client_rebuilds_the_header_only_from_its_own_candidate() {
    let (key, share, _, auth) = fixtures();
    let challenge = Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
    for change in 0..3 {
        let mut other = share.clone();
        match change {
            0 => other.key_id = [5; 32],
            1 => other.generation = 3,
            _ => other.device = [7; 32],
        }
        assert!(open_challenge(challenge.bytes(), &other, &key, 101, b()).is_err());
    }
    assert!(open_challenge(challenge.bytes(), &share, &key, 101, b()).is_ok());
}

#[test]
fn newest_then_previous_opens_at_most_twice_and_proves_with_the_opened_generation() {
    let (old_key, old_share, signer, old_auth) = fixtures();
    let (new_key, new_share) = newer(old_share.device);
    let new_auth = AuthPin {
        generation: 3,
        keyset_id: [14; 32],
        ..old_auth.clone()
    };
    // The relay still seals to generation 2, its newest certified generation.
    let mut challenge = Challenge::issue(
        &old_share,
        old_auth.clone(),
        Zeroizing::new([9; 32]),
        100,
        b(),
    )
    .unwrap();
    let open = |previous: Option<(&SharePin, &XWingSecret)>, budget: [u64; 2]| {
        let mut calls = 0;
        let opened = open_challenge_newest_then_previous(
            challenge.bytes(),
            (&new_share, &new_key),
            previous,
            || {
                calls += 1;
                Ok(budget[calls - 1])
            },
            b(),
        );
        (opened, calls)
    };
    let (opened, calls) = open(Some((&old_share, &old_key)), [101, 102]);
    let opened = opened.unwrap();
    assert!(calls == 2 && opened.generation() == 2);
    // A proof signed with the newer, not opened, generation's keyset never forms.
    assert!(opened
        .proof(&signer, &new_auth, &[9; 32], 102, b())
        .is_err());
    let (opened, _) = open(Some((&old_share, &old_key)), [101, 102]);
    let proof = opened
        .unwrap()
        .proof(&signer, &old_auth, &[9; 32], 102, b())
        .unwrap();
    // Without the previous key, with a non-predecessor, or past the budget: no second open.
    let mut gen_one = old_share.clone();
    gen_one.generation = 1;
    for (previous, budget, expected_calls) in [
        (None, [101, 102], 1),
        (Some((&gen_one, &old_key)), [101, 102], 1),
        (Some((&new_share, &new_key)), [101, 102], 1),
        (
            Some((&old_share, &old_key)),
            [101, CHALLENGE_LIFETIME_MS],
            2,
        ),
    ] {
        let (opened, calls) = open(previous, budget);
        assert!(opened.is_err() && calls == expected_calls);
    }
    assert!(challenge.verify(&proof, &[9; 32], 103, b()).is_ok());
    // A challenge sealed to the newest generation opens on the first try.
    let mut newest = Challenge::issue(
        &new_share,
        new_auth.clone(),
        Zeroizing::new([9; 32]),
        100,
        b(),
    )
    .unwrap();
    let mut calls = 0;
    let opened = open_challenge_newest_then_previous(
        newest.bytes(),
        (&new_share, &new_key),
        Some((&old_share, &old_key)),
        || {
            calls += 1;
            Ok(101)
        },
        b(),
    )
    .unwrap();
    assert!(calls == 1 && opened.generation() == 3);
    let proof = opened
        .proof(&signer, &new_auth, &[9; 32], 101, b())
        .unwrap();
    assert!(newest.verify(&proof, &[9; 32], 102, b()).is_ok());
}
