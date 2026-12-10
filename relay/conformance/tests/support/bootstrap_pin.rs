//! Expected receiver-control authorization, independent of the test signer.
//! Read the proof and its signed core back from the final transmitted A.2.
use ed25519_dalek::{Signature, SigningKey};
use ml_dsa::{
    EncodedSignature, MlDsa65, Seed, Signature as MlSignature, SigningKey as MlSigningKey,
};
use sigrelay_relay_interface::{boundary, storage};
use sigrelay_wire::codec::{Core, Kind};

pub(super) fn verify(item: &[u8], side: u16) {
    assert_eq!(item.len(), 4949);
    assert!(storage::final_digest_matches(item));
    let core = Core::decode(Kind::ReleaseItemCore, &item[16..1524], boundary()).unwrap();
    let mut framed = [0; 1536]; // 1,508 core bytes and 28 digest-frame bytes
    assert_eq!(core.encode_digest_into(&mut framed).unwrap(), framed.len());

    // Appendix A SignatureTbsFrame: release core, selected profile, release-item
    // purpose, relationship-direction scope, incoming direction, receiver-control
    // role, keyset and generation. All expected bytes come from the fixture pin.
    let mut expected = [0u8; 152];
    expected[..16].copy_from_slice(b"SRB1\x00\x01\x00\x02\x81\x00\x80\x00\x00\x00\x00\x88");
    #[cfg(feature = "v2-dev-2-proto")]
    expected[16..22].copy_from_slice(&[0, 1, 0x80, 4, 0x80, 3]);
    #[cfg(not(feature = "v2-dev-2-proto"))]
    expected[16..22].copy_from_slice(&[0, 1, 0, 3, 0x80, 3]);
    expected[22..28].copy_from_slice(&[0x80, 0, 0x84, 0x0e, 0x80, 3]);
    let (context, direction, keyset, ed_seed, ml_seed) = match side {
        0x8201 => (5, 0, 25, 40, 41),
        0x8200 => (12, 1, 26, 90, 91),
        _ => panic!("unexpected fixture publisher"),
    };
    expected[28..60].fill(context);
    expected[60..64].copy_from_slice(&[0x83, direction, 0x85, 2]);
    expected[64..96].fill(keyset);
    expected[96..104].copy_from_slice(&1u64.to_be_bytes());
    expected[104..].copy_from_slice(&storage::final_digest(&framed));

    let proof = &item[1524..item.len() - 48];
    assert_eq!(&proof[..2], &1u16.to_be_bytes());
    assert_eq!(&proof[66..68], &2u16.to_be_bytes());
    let ed = SigningKey::from_bytes(&[ed_seed; 32]).verifying_key();
    let ed_signature = Signature::from_bytes(proof[2..66].try_into().unwrap());
    ed.verify_strict(&expected, &ed_signature).unwrap();
    let ml = MlSigningKey::<MlDsa65>::from_seed(&Seed::from([ml_seed; 32]));
    let encoded = EncodedSignature::<MlDsa65>::try_from(&proof[68..]).unwrap();
    let signature = MlSignature::<MlDsa65>::decode(&encoded).unwrap();
    assert!(ml.as_ref().verify_with_context(&expected, b"", &signature));
}
