use super::{Signed, RELEASED_AT};
use sigrelay_relay_conformance::{
    limits,
    reference::{FOREIGN_ROUTE, MIRROR_ACCOUNT, MIRROR_DEVICE, MIRROR_QUEUE, QUEUE, ROUTE},
    suite::{self, high_water},
};
use sigrelay_relay_interface::{
    boundary, rate::RouteQuota, storage::*, Operation, RelayPort, Request, Response, StreamId,
    MESSAGES,
};
use sigrelay_wire::codec::{FetchPage, Kind, Object};
use std::time::{Duration, Instant};

pub fn page(bytes: &[u8], op: Operation) -> FetchPage<'_> {
    Object::decode(bytes, boundary())
        .unwrap()
        .fetch_page(op as u16)
        .unwrap()
}

fn fetch(p: &mut impl RelayPort, after: u64, limit: u16) -> Vec<u8> {
    suite::exchange(p, &suite::fetch(Operation::Fetch, QUEUE, after, limit))
}

fn cursor(p: &mut impl RelayPort, seq: u64, ordinal: u64, expected: u16) {
    let response = suite::cursor(p, seq, ordinal);
    assert_eq!(&response[88..90], &expected.to_be_bytes());
    assert!(suite::entries(&response).is_empty());
}

fn check_page(
    raw: &[u8],
    op: Operation,
    signed: &Signed,
    envelope: &[u8],
    seqs: &[u64],
    more: bool,
) {
    let p = page(raw, op);
    assert_eq!(p.queue(), QUEUE);
    assert_eq!(p.count() as usize, seqs.len());
    assert_eq!(p.first_seq(), seqs.first().copied());
    assert_eq!(p.last_seq(), seqs.last().copied());
    assert_eq!(p.more(), more);
    for (pos, &seq) in p.positions().zip(seqs) {
        let pos = pos.unwrap();
        assert_eq!((pos.seq, pos.admitted_at), (seq, RELEASED_AT));
        if seq == 1 {
            assert_eq!(pos.kind, Kind::ReleaseMarker);
            assert_eq!(pos.ordinal, None);
            assert_eq!(pos.object, signed.markers[0].as_slice());
            assert_eq!(pos.companion, Some(signed.item.as_slice()));
        } else {
            assert_eq!(
                (seq, pos.kind, pos.ordinal),
                (2, Kind::MessageEnvelope, Some(1))
            );
            assert_eq!(pos.object, envelope);
            assert_eq!(pos.companion, None);
        }
    }
}

pub fn peer() -> Principal {
    Principal {
        account: MIRROR_ACCOUNT,
        device: MIRROR_DEVICE,
        generation: 2,
        enrollment: [0; 16],
    }
}

/// Inspect the other entitled recipient using the actual store, then submit over its outgoing route.
pub fn append_from_peer(
    store: &mut impl Storage,
    signed: &Signed,
    envelope: &[u8],
    peer: Principal,
) {
    let mirror = store
        .execute(Input::Fetch(Read {
            principal: peer,
            queue: MIRROR_QUEUE,
            after: 0,
            limit: 1,
        }))
        .unwrap();
    assert_eq!(mirror.len(), 4);
    assert_eq!(mirror[2], signed.markers[1]);
    assert_eq!(mirror[3], signed.item);
    assert_eq!(submit_from_peer(store, envelope, peer), 2);
}

pub fn submit_from_peer(store: &mut impl Storage, envelope: &[u8], peer: Principal) -> u64 {
    let ledger = limits::unmetered();
    let result = store
        .execute(Input::Submit(Admission {
            account: peer.account,
            device: peer.device,
            generation: peer.generation,
            enrollment: peer.enrollment,
            route: ROUTE,
            envelope,
            quota: RouteQuota::new(&ledger, ROUTE),
        }))
        .unwrap();
    assert_eq!(&result[0][24..26], &0x9201u16.to_be_bytes());
    assert_eq!(&result[0][26..28], &[0, 2]);
    assert_eq!(&result[0][36..38], &[0, 2]);
    assert_eq!(&result[0][46..], &[0, 1]);
    u64::from_be_bytes(result[0][28..36].try_into().unwrap())
}

fn check_pending_reverse_submit(port: &mut impl RelayPort) {
    let reverse = Signed::other_side([2, 2], RELEASED_AT);
    let envelope = reverse.envelope(71, "first reverse reply", 0x8700);
    let route = suite::reference(0x9600, FOREIGN_ROUTE);
    let request = suite::request(Operation::Submit, &[&route, &envelope]);
    let raw = suite::exchange(port, &request);
    assert_eq!(&raw[88..92], &[0x92, 0x00, 0, 1]);
    let entries = suite::entries(&raw);
    // TRY_LATER and three absent fields: seq, ordinal, newest_marker_seq.
    assert_eq!(&entries[0][24..], &[0x92, 0x03, 0, 1, 0, 1, 0, 1]);
}

fn next_push(port: &mut impl RelayPort, stream: StreamId) -> Response {
    let start = Instant::now();
    loop {
        if let Some(response) = port.next_page(stream).unwrap() {
            return response;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "missing push");
    }
}

/// The same black-box assertions for real TLS and for a preauthenticated storage port.
pub fn serve<P: RelayPort>(port: impl Fn() -> P, signed: &Signed, append: impl FnOnce(&[u8])) {
    let mut p = port();
    check_pending_reverse_submit(&mut p);
    let envelope = signed.envelope(1, "after the release", 0x8700);
    let check =
        |raw: &[u8], op, seqs: &[u64], more| check_page(raw, op, signed, &envelope, seqs, more);
    check(&fetch(&mut p, 0, 64), Operation::Fetch, &[1], false);
    let foreign = suite::exchange(&mut p, &suite::fetch(Operation::Fetch, MIRROR_QUEUE, 0, 1));
    assert_eq!(&foreign[88..90], &0x9204u16.to_be_bytes());
    assert!(suite::entries(&foreign).is_empty());
    assert_eq!(high_water(&mut p), [2, 0, 0, 0, 0]);

    let mut subscriber = port();
    let request = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = subscriber
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    check(
        next_push(&mut subscriber, stream).as_bytes(),
        Operation::Subscribe,
        &[1],
        false,
    );
    assert!(subscriber.next_page(stream).unwrap().is_none());
    cursor(&mut p, 0, 0, 0x9200);
    cursor(&mut p, 1, 0, 0x9204);
    assert_eq!(high_water(&mut p), [2, 0, 0, 0, 0]);
    check(&fetch(&mut p, 0, 1), Operation::Fetch, &[1], false);

    append(&envelope);
    check(
        next_push(&mut subscriber, stream).as_bytes(),
        Operation::Subscribe,
        &[2],
        false,
    );
    assert!(subscriber.next_page(stream).unwrap().is_none());
    subscriber.cancel(stream);
    check(&fetch(&mut p, 0, 64), Operation::Fetch, &[1, 2], false);
    check(&fetch(&mut p, 0, 1), Operation::Fetch, &[1], true);
    check(&fetch(&mut p, 1, 64), Operation::Fetch, &[2], false);
    check(&fetch(&mut p, 2, 64), Operation::Fetch, &[], false);
    check(&fetch(&mut p, u64::MAX, 64), Operation::Fetch, &[], false);
    cursor(&mut p, 1, 1, 0x9204);
    assert_eq!(high_water(&mut p), [3, 1, 0, 0, 1]);
    cursor(&mut p, 2, 1, 0x9200);
    cursor(&mut p, 2, 1, 0x9200);
    assert_eq!(high_water(&mut p), [3, 1, 2, 1, 0]);
    check(&fetch(&mut p, 0, 64), Operation::Fetch, &[1, 2], false);
}

fn release_at(signed: &Signed, seq: u64) -> sigrelay_relay_interface::page::Bootstrap {
    use sigrelay_relay_conformance::reference::MIRROR_CONTEXT;
    use sigrelay_relay_interface::page::{Bootstrap, Mirror};

    Bootstrap::decode(
        [
            Mirror {
                queue: QUEUE,
                seq,
                bytes: signed.markers[0].clone(),
            },
            Mirror {
                queue: MIRROR_QUEUE,
                seq: 1,
                bytes: signed.markers[1].clone(),
            },
        ],
        [super::CONTEXT, MIRROR_CONTEXT],
        signed.item.clone(),
        RELEASED_AT,
        None,
    )
    .unwrap()
}

#[test]
fn selector_counts_a_marker_and_its_companion_as_one_of_64_positions() {
    use sigrelay_relay_interface::{
        container,
        page::{select, Entry},
    };
    let signed = Signed::new();
    let other = Signed::other_side([64, 1], RELEASED_AT);
    let release = release_at(&other, 64);
    let messages: Vec<_> = (1..=64u8)
        .map(|ordinal| signed.envelope(ordinal, "short", 0x8700))
        .collect();
    let envelopes = messages.iter().zip(1u64..).map(|(bytes, ordinal)| {
        let seq = if ordinal == 64 { 65 } else { ordinal };
        Entry::envelope(seq, ordinal, RELEASED_AT, bytes)
    });
    let entries = select(
        QUEUE,
        64,
        envelopes,
        release.entry(&QUEUE).into_iter(),
        false,
    )
    .unwrap();
    let refs: Vec<_> = entries.iter().map(Vec::as_slice).collect();
    let raw = container(Kind::RelayResponse, [9; 32], 0x9200, &refs).unwrap();
    let p = page(&raw, Operation::Fetch);
    assert_eq!((p.count(), p.last_seq(), p.more()), (64, Some(64), true));
    let last = p.positions().last().unwrap().unwrap();
    assert_eq!(
        (last.ordinal, last.companion),
        (None, Some(other.item.as_slice()))
    );
}

/// Isolate the byte geometry from the store's topology. Each input object is complete.
#[test]
fn selector_defers_a_marker_when_only_its_attachment_would_overflow() {
    use sigrelay_relay_interface::{
        container,
        page::{select, Entry},
    };
    use sigrelay_wire::codec::MAX_FETCH_BYTES;
    let signed = Signed::new();
    let other = Signed::other_side([61, 1], RELEASED_AT);
    let release = release_at(&other, 61);
    let large = "x".repeat(16_384);
    let messages: Vec<_> = (1..=60)
        .map(|id| {
            if id <= 58 {
                signed.envelope(id, &large, 0x8704)
            } else {
                signed.envelope(id, "x", 0x8700)
            }
        })
        .collect();
    for (count, expect_marker) in [(58, true), (60, false)] {
        let envelopes = messages
            .iter()
            .take(count)
            .zip(1u64..)
            .map(|(bytes, seq)| Entry::envelope(seq, seq, RELEASED_AT, bytes));
        let entries = select(
            QUEUE,
            64,
            envelopes,
            release.entry(&QUEUE).into_iter(),
            false,
        )
        .unwrap();
        let refs: Vec<_> = entries.iter().map(Vec::as_slice).collect();
        let raw = container(Kind::RelayResponse, [9; 32], 0x9200, &refs).unwrap();
        let p = page(&raw, Operation::Fetch);
        assert!(raw.len() <= MAX_FETCH_BYTES);
        assert_eq!(p.more(), !expect_marker);
        assert_eq!(p.count() as usize, count + usize::from(expect_marker));
        let last = p.positions().last().unwrap().unwrap();
        if expect_marker {
            assert_eq!(
                (last.seq, last.ordinal, last.companion),
                (61, None, Some(other.item.as_slice()))
            );
        } else {
            assert_eq!(
                (last.seq, last.ordinal, last.companion),
                (60, Some(60), None)
            );
            let with_marker_metadata = raw.len() + (4 + 42) + (4 + 132);
            assert!(with_marker_metadata <= MAX_FETCH_BYTES);
            assert!(with_marker_metadata + 4 + other.item.len() > MAX_FETCH_BYTES);
        }
    }
}
