use super::*;
use sigrelay_relay_interface::boundary;
use sigrelay_wire::{codec::Object, HybridSignatureSet};
#[test]
fn descriptor_and_record_rejection_matrix() {
    let a = generate(setup()).unwrap();
    let p = network::public(&a).unwrap();
    let encoded = p.encode().unwrap();
    let d = p.incoming.encode().unwrap();
    for n in 0..d.len() {
        assert!(sigrelay_session_public::Descriptor::decode(&d[..n]).is_err());
    }
    let mut extra = d.clone();
    extra.push(0);
    assert!(sigrelay_session_public::Descriptor::decode(&extra).is_err());
    for (start, end) in [(0, 32), (32, 34), (34, 82), (82, 114)] {
        let mut bad = d.clone();
        bad[start..end].fill(0);
        assert!(sigrelay_session_public::Descriptor::decode(&bad).is_err());
    }
    let mut bad = d.clone();
    bad[115] = 1;
    assert!(sigrelay_session_public::Descriptor::decode(&bad).is_err());
    // Nonzero predecessor mutation, certificate framing, all record identifiers,
    // invalid receive encoding, descriptor direction and slot via Record::decode.
    for (start, end) in [
        (50, 82),
        (82, 114),
        (125, 157),
        (2145, 2149),
        (12309, 12341),
        (12341, 12343),
        (12343, 12391),
        (12391, 12423),
        (13641, 13673),
        (13673, 13705),
    ] {
        let mut bad = encoded.clone();
        bad[start..end].fill(0);
        assert!(Record::decode(&bad).is_err());
    }
    for i in [157, 2148, 12424] {
        let mut bad = encoded.clone();
        bad[i] ^= 1;
        assert!(Record::decode(&bad).is_err());
    }
    let mut bad = encoded.clone();
    bad[12425..13641].fill(0xff);
    assert!(Record::decode(&bad).is_err());
}
#[test]
fn each_signature_component_fails_after_recomputing_digest() {
    use sha2::{Digest, Sha384};
    let a = generate(setup()).unwrap();
    let encoded = network::public(&a).unwrap().encode().unwrap();
    // Certificate header 16 + revision-2 core 3342; component payloads, not tags.
    let signatures = 16 + 3342;
    for offset in [
        signatures + 2,
        signatures + 68,
        signatures + 3377 + 2,
        signatures + 3377 + 68,
    ] {
        let mut p = Record::decode(&encoded).unwrap();
        let cert = &mut p.certificate;
        cert[offset] ^= 1;
        let end = cert.len() - 48;
        let digest = Sha384::digest(&cert[..end]);
        cert[end..].copy_from_slice(&digest);
        // Framing, digest and both signature-set encodings still pass.
        assert!(Object::decode(cert, boundary()).is_ok());
        for start in [signatures, signatures + 3377] {
            assert!(HybridSignatureSet::parse_exact(&cert[start..start + 3377]).is_ok());
        }
        assert!(
            sigrelay_crypto::login::rotation::verify(cert, &p.predecessor, 1, boundary()).is_err()
        );
        // Encode validates too; build the record manually to exercise decode.
        let mut bad = encoded.clone();
        bad[2149..12309].copy_from_slice(cert);
        assert!(Record::decode(&bad).is_err());
    }
}
#[test]
fn frozen_pair_rejects_each_overlap_and_wrong_role() {
    let mut a = generate(setup()).unwrap();
    let b = generate(peer_setup()).unwrap();
    let p = network::public(&a).unwrap().encode().unwrap();
    let q = network::public(&b).unwrap().encode().unwrap();
    assert!(Pair::new(Record::decode(&q).unwrap(), Record::decode(&p).unwrap()).is_err());
    // Same device with a changed account (a valid individually signed fixture).
    let mut duplicate = Record::decode(&p).unwrap();
    duplicate.account = b.account;
    let distinct = Record::decode(&q).unwrap();
    duplicate.incoming = distinct.incoming;
    duplicate.receive_public = distinct.receive_public;
    duplicate.route = distinct.route;
    duplicate.queue = distinct.queue;
    assert!(duplicate.pins().is_ok());
    assert!(Pair::new(Record::decode(&p).unwrap(), duplicate).is_err());
    for condition in 0..11 {
        let mut x = Record::decode(&p).unwrap();
        let mut y = Record::decode(&q).unwrap();
        match condition {
            0 => y.account = x.account,
            1 => y.route = x.route,
            2 => y.queue = x.queue,
            3 => x.route = x.queue,
            4 => y.route = y.queue,
            5 => x.incoming.direction = 0x8300,
            6 => y.incoming.direction = 0x8301,
            7 => y.incoming.context = x.incoming.context,
            8 => y.incoming.item = x.incoming.item,
            9 => y.incoming.key_id = x.incoming.key_id,
            _ => y.receive_public = x.receive_public,
        }
        assert!(x.pins().is_ok() && y.pins().is_ok());
        assert!(Pair::new(x, y).is_err());
    }
    for condition in 0..5 {
        let mut peer = Record::decode(&q).unwrap();
        match condition {
            0 => peer.account = a.account,
            1 => peer.device = a.device,
            2 => peer.route = a.route,
            3 => peer.queue = a.queue,
            _ => peer.control = false,
        }
        assert!(network::check_peer(&a, &peer).is_err());
    }
    a.peer_receive_public = Some(Record::decode(&q).unwrap().receive_public);
    let mut peer = Record::decode(&q).unwrap();
    peer.receive_public = Record::decode(&p).unwrap().receive_public;
    assert!(network::check_peer(&a, &peer).is_err());
    assert!(Record::read(&mut &16385u32.to_be_bytes()[..]).is_err());
    // A record claiming a different device cannot keep the original certificate.
    let mut wrong = Record::decode(&p).unwrap();
    wrong.device = b.device;
    wrong.predecessor.device = b.device;
    assert!(wrong.pins().is_err());
    let pair = Pair::new(Record::decode(&p).unwrap(), Record::decode(&q).unwrap()).unwrap();
    // The static pair records contain no entry for this device.
    let mut principal = pair.records()[0].principal();
    principal.device = [99; 32];
    assert!(pair.admit(principal, pair.records()[0].route).is_err());
    for mutation in 0..4 {
        let mut peer = Record::decode(&q).unwrap();
        match mutation {
            0 => peer.incoming.context = [99; 32],
            1 => peer.incoming.item = [99; 48],
            2 => peer.incoming.key_id = [99; 32],
            _ => peer.incoming.direction = 0x8301,
        }
        assert!(network::check_peer(&a, &peer).is_err());
    }
}
#[test]
#[ignore = "numeric-only request cost experiment; run explicitly by worker"]
fn request_pin_cost() {
    let a = generate(setup()).unwrap();
    let b = generate(peer_setup()).unwrap();
    let pair = Pair::new(network::public(&a).unwrap(), network::public(&b).unwrap()).unwrap();
    let count = 100;
    let start = std::time::Instant::now();
    for _ in 0..count {
        std::hint::black_box(pair.records()[0].pins().unwrap());
    }
    let before = start.elapsed().as_nanos() / count;
    let start = std::time::Instant::now();
    for _ in 0..count {
        std::hint::black_box(pair.current(a.device).unwrap());
    }
    let after = start.elapsed().as_nanos() / count;
    println!("pin_lookup_before_ns={before} pin_lookup_after_ns={after} iterations={count}");
}
