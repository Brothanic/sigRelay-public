#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
//! Black-box driver: adapters supply fresh fixture ports and explicit control-plane
//! mutation hooks. Assertions use only RelayPort responses, never storage internals.
use crate::{
    limits::{ManualClock, ROUTE_HOUR, ROUTE_MINUTE},
    reference::{ACCOUNT, DEVICE, QUEUE, ROUTE},
};
use sigrelay_relay_interface::*;
use sigrelay_wire::{
    codec::{Kind, Object},
    contexts::MessageHeader,
    SelectedWireProfile as P,
};
pub mod a6b;
mod fetch_bounds;

pub trait Fixture {
    type Port: RelayPort + Send + 'static;
    fn port(&self) -> Self::Port;
    fn login(&self, _port: &mut Self::Port) {}
    fn enabled(&self, value: bool);
    fn generation(&self, value: u64);
    fn enrolled_after(&self, seq: u64);
    fn eligible(&self, value: bool);
    fn currency(&self, indices: [u64; 2]);
    fn clock(&self, time: u64);
    /// The sending device's `messaging_participation` (V2-RECV-002 clause 3).
    fn messaging(&self, value: bool);
    /// A real direction whose sender is another account, with otherwise admissible header
    /// values (V2-RECV-002 clause 2), provisioned on first use; returns its route.
    fn foreign_route(&self) -> [u8; 32];
}
pub fn request(op: Operation, entries: &[&[u8]]) -> Vec<u8> {
    container(Kind::RelayRequest, [9; 32], op as u16, entries).unwrap()
}
pub fn reference(kind: u16, id: [u8; 32]) -> Vec<u8> {
    let mut b = P::TUPLE.to_vec();
    b.extend(kind.to_be_bytes());
    b.extend(id);
    object(Kind::Ref, &b).unwrap()
}
pub fn fetch(op: Operation, queue: [u8; 32], after: u64, limit: u16) -> Vec<u8> {
    let mut b = P::TUPLE.to_vec();
    b.extend(queue);
    b.extend(after.to_be_bytes());
    b.extend(limit.to_be_bytes());
    b.extend(0u32.to_be_bytes());
    request(op, &[&object(Kind::Fetch, &b).unwrap()])
}
pub fn envelope(id: u8) -> Vec<u8> {
    envelope_with(id, 100_000, 0)
}
/// `envelope(id)` with another send deadline and recipient-side key index `k_p0`.
pub fn envelope_with(id: u8, deadline: u64, k_p0: u64) -> Vec<u8> {
    envelope_parts(id, id, deadline, k_p0)
}
/// An envelope of logical send `logical`, attempt `attempt`, with send deadline `deadline` (QUOTA-2: a refreshed
/// attempt of an admitted send, an expired deadline).
pub fn envelope_attempt(logical: u8, attempt: u8, deadline: u64) -> Vec<u8> {
    envelope_parts(logical, attempt, deadline, 0)
}
fn envelope_parts(logical: u8, attempt: u8, deadline: u64, k_p0: u64) -> Vec<u8> {
    let h = MessageHeader {
        context: [5; 32],
        direction: 0x8300,
        item: [6; 48],
        slot: 0,
        key_id: [7; 32],
        k_p0,
        k_p1: 0,
        sender_generation: 2,
        logical_id: [logical; 32],
        attempt_id: [attempt; 32],
        deadline,
        bucket: 0x8700,
    };
    let mut b = h.encode(boundary()).unwrap().to_vec();
    b.extend([0; 1120]);
    b.extend(348u32.to_be_bytes());
    b.extend([0; 348]);
    b.extend([1; 48]); // placeholder; `sealed` writes the digest
    sealed(object(Kind::MessageEnvelope, &b).unwrap())
}
/// Write the final digest of a complete framed fixture envelope or signed release item.
pub fn sealed(mut raw: Vec<u8>) -> Vec<u8> {
    let end = raw.len() - 48;
    let digest = storage::final_digest(&raw[..end]);
    raw[end..].copy_from_slice(&digest);
    raw
}
pub fn exchange(p: &mut impl RelayPort, bytes: &[u8]) -> Vec<u8> {
    p.exchange(Request::decode(MESSAGES, bytes).unwrap())
        .unwrap()
        .as_bytes()
        .to_vec()
}
pub fn entries(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut tail = &bytes[92..];
    let mut out = Vec::new();
    while !tail.is_empty() {
        let n = u32::from_be_bytes(tail[..4].try_into().unwrap()) as usize;
        out.push(tail[4..4 + n].to_vec());
        tail = &tail[4 + n..];
    }
    out
}
fn body(entry: &[u8]) -> &[u8] {
    Object::decode(entry, boundary()).unwrap();
    &entry[16..]
}
pub fn submit(p: &mut impl RelayPort, id: u8) -> Vec<u8> {
    submit_envelope(p, &envelope(id))
}
fn submit_envelope(p: &mut impl RelayPort, envelope: &[u8]) -> Vec<u8> {
    exchange(
        p,
        &request(Operation::Submit, &[&reference(0x9600, ROUTE), envelope]),
    )
}
fn status(bytes: &[u8]) -> u16 {
    u16::from_be_bytes(bytes[88..90].try_into().unwrap())
}
/// HighWaterCore after the tuple and queue: next seq, lifetime message count `H`, cursor seq,
/// cursor ordinal `c`, `retained_above_cursor` (A.15, V2-RECV-025).
pub fn high_water(p: &mut impl RelayPort) -> [u64; 5] {
    let response = exchange(
        p,
        &request(Operation::HighWater, &[&reference(0x9601, QUEUE)]),
    );
    let high = entries(&response);
    let b = body(&high[0]);
    let field = |at: usize| u64::from_be_bytes(b[at..at + 8].try_into().unwrap());
    [field(40), field(48), field(56), field(64), field(72)]
}
fn lifetime_count(p: &mut impl RelayPort) -> u64 {
    high_water(p)[1]
}
pub fn cursor(p: &mut impl RelayPort, seq: u64, ordinal: u64) -> Vec<u8> {
    let mut cursor = P::TUPLE.to_vec();
    cursor.extend(QUEUE);
    cursor.extend(seq.to_be_bytes());
    cursor.extend(ordinal.to_be_bytes());
    exchange(
        p,
        &request(
            Operation::Cursor,
            &[&object(Kind::Cursor, &cursor).unwrap()],
        ),
    )
}
/// A refusal before processing: generic `REJECTED` with no entries (V2-RELAY-021/022).
fn refused(response: &[u8]) -> bool {
    status(response) == 0x9204 && entries(response).is_empty()
}
/// Each factory call MUST provision a fresh isolated database/namespace, not
/// reset an existing fixture whose ports may still be live.
pub fn run<F: Fixture>(factory: impl Fn() -> F) {
    empty_stream(&factory());
    fetch_wait(&factory());
    retained_above_cursor(&factory());
    fetch_bounds::authorized_fetch_bounds(&factory());
    ingress_ownership_and_messaging(&factory());
    unsigned_header_fields(&factory());
    stream_cursor(&factory());
    let f = factory();
    let mut p = f.port();
    let unknown = exchange(&mut p, &fetch(Operation::Fetch, [99; 32], 0, 64));
    let foreign = exchange(&mut p, &fetch(Operation::Fetch, [8; 32], 0, 64));
    assert!(unknown == foreign && status(&unknown) == 0x9204);
    // Exact retry and concurrent admission: one sequence/ordinal per logical id.
    let first = submit(&mut p, 1);
    assert!(first == submit(&mut p, 1));
    assert!(lifetime_count(&mut p) == 1);
    fetch_terminal_cursors(&mut p);
    let mut joins = Vec::new();
    for _ in 0..8 {
        let mut port = f.port();
        joins.push(std::thread::spawn(move || submit(&mut port, 2)));
    }
    let results: Vec<_> = joins.into_iter().map(|j| j.join().unwrap()).collect();
    assert!(results.windows(2).all(|w| w[0] == w[1]));
    assert!(lifetime_count(&mut p) == 2);
    // Replay before currency/deadline, after ingress.
    let read = fetch(Operation::Fetch, QUEUE, 0, 64);
    let custody = exchange(&mut p, &read);
    f.currency([1, 0]);
    assert!(submit(&mut p, 1) == first);
    // No backend has a release marker yet (RD-MARKER-STATE), so every fixture answers the
    // processed REJECTED without a marker, never STALE_REFRESH (A.16, V2-RECV-004).
    let stale = submit(&mut p, 3);
    assert_eq!(outcome(&stale), (0x9204, None, None, None));
    assert!(exchange(&mut p, &read) == custody);
    assert!(lifetime_count(&mut p) == 2);
    f.eligible(false);
    assert!(status(&submit(&mut p, 1)) == 0x9204);
    f.eligible(true);
    // V2-DEV-011, V2-RECV-002: a generation change invalidates LOGIN.
    f.generation(3);
    assert!(status(&exchange(&mut p, &fetch(Operation::Fetch, QUEUE, 0, 64))) == 0x9204);
    // Synthetic control-plane restore, not a permitted generation rollback.
    // V2-DEV-011, V2-RELAY-010/011: it cannot revive the old session.
    f.generation(2);
    assert!(status(&exchange(&mut p, &fetch(Operation::Fetch, QUEUE, 0, 64))) == 0x9204);
    f.login(&mut p);
    assert!(lifetime_count(&mut p) == 2);
    f.currency([0, 0]);
    f.enrolled_after(1);
    assert!(entries(&exchange(&mut p, &fetch(Operation::Fetch, QUEUE, 0, 64))).len() == 3);
    f.clock(200_000);
    assert!(submit(&mut p, 1) == first); // Replay survives the send deadline.
    let rejected = submit(&mut p, 4);
    assert!(status(&rejected) == 0x9200);
    assert!(u16::from_be_bytes(body(&entries(&rejected)[0])[8..10].try_into().unwrap()) == 0x9204);
    assert!(lifetime_count(&mut p) == 2);
    let sub = fetch(Operation::Subscribe, QUEUE, 0, 1);
    // All unsupported operation selectors and LIVE_STREAM fail at the same seam.
    for op in 0x9107u16..=0x9115 {
        let mut b = sub.clone();
        b[88..90].copy_from_slice(&op.to_be_bytes());
        assert!(matches!(
            Request::decode(MESSAGES, &b),
            Err(Error::Rejected)
        ));
    }
    assert!(matches!(
        Request::decode(LIVE_STREAM, &sub),
        Err(Error::Rejected)
    ));
    let fresh = factory();
    let mut large = fresh.port();
    for id in 1..=64 {
        let mut raw = envelope(id);
        // Public structural fixture, not authenticated content. Largest bucket.
        let mut b = raw[16..240].to_vec();
        b[222..224].copy_from_slice(&0x8704u16.to_be_bytes());
        b.extend([0; 1120]);
        b.extend(16476u32.to_be_bytes());
        b.extend(vec![0; 16476]);
        b.extend([1; 48]); // placeholder; `sealed` writes the digest
        raw = sealed(object(Kind::MessageEnvelope, &b).unwrap());
        exchange(
            &mut large,
            &request(Operation::Submit, &[&reference(0x9600, ROUTE), &raw]),
        );
    }
    let first = exchange(&mut large, &fetch(Operation::Fetch, QUEUE, 0, 64));
    assert!(first.len() <= 1_048_576);
    let pairs = (entries(&first).len() - 1) / 2;
    assert!(pairs > 0 && pairs < 64);
    let second = exchange(
        &mut large,
        &fetch(Operation::Fetch, QUEUE, pairs as u64, 64),
    );
    assert!((entries(&second).len() - 1) / 2 + pairs == 64);
    let _ = (ACCOUNT, DEVICE); // Public fixture identifiers used by all adapters.
}
/// A push may follow any number of `None` polls (each a bounded wake).
fn next_present(p: &mut impl RelayPort, id: StreamId) -> Result<Response, Error> {
    for _ in 0..50 {
        if let Some(page) = p.next_page(id)? {
            return Ok(page);
        }
    }
    Err(Error::Disconnected)
}
/// Amended under signed V2-RELAY-039 (A6b, 2026-11-21: "A page without entries has no interval ... A push always
/// carries at least one entry") by manager decision 2026-11-23 (RELAY-A6B, F2-opus-01: the signed spec wins). This
/// frozen case used to require the first push on an empty queue to be the empty `FETCH` page. Now: the empty `FETCH`
/// is still answered at once, the subscription pushes nothing while no entry is eligible, and its first push holds
/// the first eligible entry, as the `FETCH` from the same position would.
pub fn empty_stream<F: Fixture>(f: &F) {
    let empty_fixture = f;
    let mut empty = empty_fixture.port();
    let initial = exchange(&mut empty, &fetch(Operation::Fetch, QUEUE, 0, 64));
    assert!(status(&initial) == 0x9200 && entries(&initial).len() == 1);
    let sub = fetch(Operation::Subscribe, QUEUE, 0, 64);
    let id = empty
        .subscribe(Request::decode(MESSAGES, &sub).unwrap())
        .unwrap();
    assert!(empty.next_page(id).unwrap().is_none());
    assert!(empty.next_page(id).unwrap().is_none());
    let mut sender = f.port();
    submit(&mut sender, 1);
    let first = next_present(&mut empty, id).unwrap();
    let pairs = entries(first.as_bytes());
    assert!(status(first.as_bytes()) == 0x9200 && pairs.len() == 3);
    assert!(u64::from_be_bytes(body(&pairs[1])[8..16].try_into().unwrap()) == 1);
    assert!(first.as_bytes() == exchange(&mut sender, &fetch(Operation::Fetch, QUEUE, 0, 64)));
    empty.cancel(id);
}
/// V2-RECV-025 (D4-opus-02): `retained_above_cursor` is the number of retained custody rows with
/// ordinal above the device cursor, whatever the device's enrollment; enrollment bounds only what
/// FETCH serves (V2-RELAY-035). Checked before any CURSOR, after one, and after expiry, with the
/// device's gap count `missed = (H - c) - retained_above`.
pub fn retained_above_cursor<F: Fixture>(f: &F) {
    let mut p = f.port();
    let first = submit(&mut p, 1);
    assert_eq!(status(&first), 0x9200);
    assert!(submit(&mut p, 1) == first);
    assert_eq!(status(&submit(&mut p, 2)), 0x9200);
    f.enrolled_after(1);
    // FETCH serves only the entitled entry: page header plus one pair.
    assert_eq!(
        entries(&exchange(&mut p, &fetch(Operation::Fetch, QUEUE, 0, 64))).len(),
        3
    );
    let missed = |h: [u64; 5]| (h[1] - h[3]).checked_sub(h[4]);
    let before = high_water(&mut p);
    assert_eq!(before, [3, 2, 0, 0, 2], "before any CURSOR");
    assert_eq!(missed(before), Some(0));
    for (seq, ordinal) in [(1, 0), (0, 1)] {
        assert!(refused(&cursor(&mut p, seq, ordinal)));
        assert_eq!(high_water(&mut p), before);
    }
    assert_eq!(status(&cursor(&mut p, 1, 1)), 0x9200);
    let after = high_water(&mut p);
    assert_eq!(after, [3, 2, 1, 1, 1], "after CURSOR (1, 1)");
    assert_eq!(missed(after), Some(0));
    // Both messages' custody ends at admission + 1 day.
    f.clock(100 + 86_400_000 + 1);
    let expired = high_water(&mut p);
    assert_eq!(expired, [3, 2, 1, 1, 0], "after expiry");
    assert_eq!(missed(expired), Some(1));
}
/// V2-RECV-002 clauses 2 and 3, before the replay lookup (V2-RECV-032 step 2; D4-opus-03): a
/// submit on a real direction owned by another sender, and one from a device without messaging
/// participation, are refused before processing and change nothing; authorized submits behave as
/// before afterwards. Replay is route-scoped, so on the foreign route both ids are fresh (id 1 was
/// admitted on the owned route); the messaging case also covers an id with a live replay row.
pub fn ingress_ownership_and_messaging<F: Fixture>(f: &F) {
    let mut p = f.port();
    let first = submit(&mut p, 1);
    assert!(status(&first) == 0x9200);
    let foreign = f.foreign_route();
    assert!(foreign != ROUTE);
    for id in [1, 5] {
        let on_foreign = exchange(
            &mut p,
            &request(
                Operation::Submit,
                &[&reference(0x9600, foreign), &envelope(id)],
            ),
        );
        assert!(refused(&on_foreign), "foreign route, id {id}");
    }
    f.messaging(false);
    for id in [1, 5] {
        assert!(refused(&submit(&mut p, id)), "messaging disabled, id {id}");
    }
    let read = fetch(Operation::Fetch, QUEUE, 0, 1);
    assert!(refused(&exchange(&mut p, &read)));
    let high = request(Operation::HighWater, &[&reference(0x9601, QUEUE)]);
    assert!(refused(&exchange(&mut p, &high)));
    assert!(refused(&cursor(&mut p, 1, 1)));
    f.messaging(true);
    assert_eq!(high_water(&mut p), [2, 1, 0, 0, 1], "no state change");
    assert!(submit(&mut p, 1) == first);
    let fresh = submit(&mut p, 5);
    let fresh = entries(&fresh);
    let result = body(&fresh[0]);
    let admitted = u16::from_be_bytes(result[8..10].try_into().unwrap());
    let seq = u64::from_be_bytes(result[12..20].try_into().unwrap());
    assert_eq!((admitted, seq), (0x9201, 2), "a fresh id comes second");
    assert_eq!(lifetime_count(&mut p), 2);
}
/// V2-RECV-032 steps 4 and 5 compare the wire's unsigned fields (RWO-SOL-02): a fresh send whose
/// deadline lies beyond the signed range is refused inside OK (V2-RECV-038). A key index
/// mismatch is also refused inside OK because the fresh fixture has no release marker. Neither
/// refusal admits nor leaves a replay record, so the same ids are later admitted as new sends.
pub fn unsigned_header_fields<F: Fixture>(f: &F) {
    let mut p = f.port();
    let result = |response: &[u8]| {
        assert_eq!(status(response), 0x9200, "an outcome inside OK");
        let list = entries(response);
        let b = body(&list[0]);
        u16::from_be_bytes(b[8..10].try_into().unwrap())
    };
    let send = |p: &mut F::Port, raw: Vec<u8>| {
        exchange(
            p,
            &request(Operation::Submit, &[&reference(0x9600, ROUTE), &raw]),
        )
    };
    for deadline in [i64::MAX as u64 + 1, u64::MAX] {
        let far = send(&mut p, envelope_with(6, deadline, 0));
        assert_eq!(result(&far), 0x9204, "deadline {deadline}");
    }
    for index in [i64::MAX as u64 + 1, u64::MAX] {
        let stale = send(&mut p, envelope_with(7, 100_000, index));
        assert_eq!(result(&stale), 0x9204, "index {index}");
    }
    assert_eq!(high_water(&mut p), [1, 0, 0, 0, 0], "no state change");
    for (id, seq) in [(6, 1u64), (7, 2)] {
        let admitted = submit(&mut p, id);
        assert_eq!(result(&admitted), 0x9201);
        let list = entries(&admitted);
        let b = body(&list[0]);
        assert_eq!(u64::from_be_bytes(b[12..20].try_into().unwrap()), seq);
    }
}
/// A nonempty queue has no entries after a cursor near or beyond signed storage's upper bound.
fn fetch_terminal_cursors(p: &mut impl RelayPort) {
    let signed_max = i64::MAX as u64;
    let cursors = [signed_max - 1, signed_max, signed_max + 1, u64::MAX];
    for cursor in cursors {
        let foreign = exchange(p, &fetch(Operation::Fetch, [8; 32], cursor, 64));
        assert_eq!(status(&foreign), 0x9204, "foreign queue at cursor {cursor}");
    }
    let pages = cursors.map(|cursor| exchange(p, &fetch(Operation::Fetch, QUEUE, cursor, 64)));
    assert_eq!(pages.each_ref().map(|page| status(page)), [0x9200; 4]);
    for page in pages {
        let header = entries(&page);
        assert_eq!(header.len(), 1);
        // first_seq = 0, count = 0, more = false.
        assert_eq!(
            &body(&header[0])[40..52],
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }
}

/// Empty FETCH waits up to the advertised cap, but new data returns early.
pub fn fetch_wait<F: Fixture>(f: &F) {
    use std::time::{Duration, Instant};
    let mut p = f.port();
    let mut r = fetch(Operation::Fetch, QUEUE, 0, 64);
    let start = Instant::now();
    exchange(&mut p, &r);
    assert!(start.elapsed() < Duration::from_millis(500));
    r[162..166].copy_from_slice(&60_000u32.to_be_bytes());
    let start = Instant::now();
    exchange(&mut p, &r);
    assert!(start.elapsed() >= Duration::from_millis(u64::from(MAX_WAIT_MS) - 50));
    assert!(start.elapsed() < Duration::from_secs(3));
    let mut sender = f.port();
    let sender = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        submit(&mut sender, 1);
    });
    let start = Instant::now();
    let response = exchange(&mut p, &r);
    assert!(entries(&response).len() == 3);
    assert!(start.elapsed() < Duration::from_millis(900));
    sender.join().unwrap();
}
/// Shared stream/cursor obligations, also run through real edge + native TLS.
pub fn stream_cursor<F: Fixture>(f: &F) {
    let mut p = f.port();
    submit(&mut p, 1);
    submit(&mut p, 2);
    // FETCH/SUBSCRIBE byte-identical initial page; one outstanding stream.
    let page = exchange(&mut p, &fetch(Operation::Fetch, QUEUE, 0, 1));
    let sub = fetch(Operation::Subscribe, QUEUE, 0, 1);
    assert!(refused(&exchange(&mut p, &sub)));
    let stream = p
        .subscribe(Request::decode(MESSAGES, &sub).unwrap())
        .unwrap();
    assert!(p.subscribe(Request::decode(MESSAGES, &sub).unwrap()) == Err(Error::Backpressure));
    assert!(next_present(&mut p, stream).unwrap().as_bytes() == page);
    let second = next_present(&mut p, stream).unwrap();
    assert!(entries(second.as_bytes()).len() == 3);
    assert!(p.next_page(stream).unwrap().is_none());
    p.cancel(stream);
    p.reconnect().unwrap();
    f.login(&mut p);
    let ack = cursor(&mut p, 1, 1);
    assert!(status(&ack) == 0x9200);
    let high = exchange(
        &mut p,
        &request(Operation::HighWater, &[&reference(0x9601, QUEUE)]),
    );
    let high = entries(&high);
    let h = body(&high[0]);
    assert!(u64::from_be_bytes(h[40..48].try_into().unwrap()) == 3);
    assert!(u64::from_be_bytes(h[56..64].try_into().unwrap()) == 1);
    // Reconnect from committed cursor after a dropped uncommitted page. Dedup
    // display by sequence models the atomic host commit, not receiver crypto.
    let mut displayed = std::collections::BTreeSet::new();
    displayed.insert(1u64);
    p.disconnect();
    assert!(p
        .exchange(Request::decode(MESSAGES, &sub).unwrap())
        .is_err());
    p.reconnect().unwrap();
    f.login(&mut p);
    let s = p
        .subscribe(Request::decode(MESSAGES, &sub).unwrap())
        .unwrap();
    for _ in 0..2 {
        let page = next_present(&mut p, s).unwrap();
        let e = entries(page.as_bytes());
        let seq = u64::from_be_bytes(body(&e[1])[8..16].try_into().unwrap());
        displayed.insert(seq);
    }
    assert!(displayed.len() == 2);
    p.cancel(s);
    assert!(p.next_page(s).is_err());
    p.reconnect().unwrap();
    f.login(&mut p);
    // Removal rechecked even for an already-open subscription. From seq 1, so that its first push (seq 2) shows
    // the subscription is open: an idle one pushes nothing (V2-RELAY-039, RELAY-A6B).
    let sub = fetch(Operation::Subscribe, QUEUE, 1, 1);
    let s = p
        .subscribe(Request::decode(MESSAGES, &sub).unwrap())
        .unwrap();
    assert!(next_present(&mut p, s).is_ok());
    f.enabled(false);
    assert!(status(next_present(&mut p, s).unwrap().as_bytes()) == 0x9204);
    assert!(matches!(p.next_page(s), Err(Error::StreamEnded)));
    f.enabled(true);
    p.disconnect();
}
/// The `SubmitResultCore` of a processed `SUBMIT` (outer `OK`, one entry): status, seq, ordinal and newest marker.
type Outcome = (u16, Option<u64>, Option<u64>, Option<u64>);
fn outcome(bytes: &[u8]) -> Outcome {
    assert_eq!(status(bytes), 0x9200, "a processed SUBMIT answers outer OK");
    let e = entries(bytes);
    assert_eq!(e.len(), 1);
    let b = body(&e[0]);
    let mut at = 10;
    let mut field = || {
        let present = u16::from_be_bytes(b[at..at + 2].try_into().unwrap()) == 2;
        at += 2;
        if !present {
            return None;
        }
        at += 8;
        Some(u64::from_be_bytes(b[at - 8..at].try_into().unwrap()))
    };
    let (seq, ordinal, marker) = (field(), field(), field());
    let code = u16::from_be_bytes(b[8..10].try_into().unwrap());
    (code, seq, ordinal, marker)
}
/// QUOTA-2 (V2-META-012, V2-RECV-003/004/032/038, V2-RELAY-022): the established-route limit, black-box. The
/// fixture serves under `limits::route_limited(clock)`, and all its ports share that one ledger, as the
/// connections of one serving process do. Only a newly admitted send is charged, after replay, deadline and
/// currency. A refusal is inner `TRY_LATER` without positions inside outer `OK`, and admits nothing.
pub fn route_limits<F: Fixture>(f: &F, clock: &ManualClock) {
    assert_eq!((ROUTE_MINUTE, ROUTE_HOUR), (3, 5));
    const TRY_LATER: Outcome = (0x9203, None, None, None);
    const REJECTED: Outcome = (0x9204, None, None, None);
    let admitted = |n: u64| (0x9201, Some(n), Some(n), None);
    let expired = |id: u8| envelope_attempt(id, id, 50);
    clock.set(1_000);
    let (mut p, mut q) = (f.port(), f.port());
    let first = submit(&mut p, 1);
    assert_eq!(outcome(&first), admitted(1));
    let second = submit(&mut q, 2);
    assert_eq!(outcome(&second), admitted(2));
    // Not charged: an exact retry and a refreshed attempt of an admitted send (V2-RECV-032 step 3), a stale submit
    // (processed REJECTED without a marker while no backend has a release marker, as in `run`) and a deadline
    // refusal (V2-RECV-038).
    assert!(submit(&mut q, 1) == first);
    assert!(submit_envelope(&mut p, &envelope_attempt(1, 0xA1, 100_000)) == first);
    f.currency([1, 0]);
    assert_eq!(outcome(&submit(&mut p, 3)), REJECTED);
    f.currency([0, 0]);
    assert_eq!(outcome(&submit_envelope(&mut p, &expired(4))), REJECTED);
    // So the minute's last unit is still free.
    assert_eq!(outcome(&submit(&mut q, 5)), admitted(3));
    // At the limit, on either connection: inner TRY_LATER without positions, nothing admitted.
    assert_eq!(outcome(&submit(&mut p, 6)), TRY_LATER);
    assert_eq!(outcome(&submit(&mut q, 6)), TRY_LATER);
    // A saturated route still answers an admitted send with its original result, for any attempt id, and stale
    // and deadline refusals stay processed refusals, never TRY_LATER.
    assert!(submit_envelope(&mut q, &envelope_attempt(2, 0xA2, 100_000)) == second);
    f.currency([1, 0]);
    assert_eq!(outcome(&submit(&mut p, 7)), REJECTED);
    f.currency([0, 0]);
    assert_eq!(outcome(&submit_envelope(&mut p, &expired(8))), REJECTED);
    assert_eq!(lifetime_count(&mut p), 3);
    // The minute window is exact: still refused at t + 60 s - 1 ms, admitted at t + 60 s.
    clock.set(60_999);
    assert_eq!(outcome(&submit(&mut p, 6)), TRY_LATER);
    clock.set(61_000);
    assert_eq!(outcome(&submit(&mut p, 6)), admitted(4));
    assert_eq!(outcome(&submit(&mut q, 9)), admitted(5));
    // Five in the hour: the hour window refuses while the minute has room, until its oldest units age out.
    assert_eq!(outcome(&submit(&mut p, 10)), TRY_LATER);
    clock.set(3_600_999);
    assert_eq!(outcome(&submit(&mut p, 10)), TRY_LATER);
    clock.set(3_601_000);
    assert_eq!(outcome(&submit(&mut p, 10)), admitted(6));
    assert_eq!(lifetime_count(&mut p), 6);
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::{Memory, Reference};
    use sigrelay_relay_interface::storage::Principal;
    use std::sync::{Arc, Mutex};
    struct F(Arc<Mutex<Memory>>);
    impl Fixture for F {
        type Port = Reference;
        fn port(&self) -> Reference {
            Reference::new(
                self.0.clone(),
                Principal {
                    account: ACCOUNT,
                    device: DEVICE,
                    generation: 2,
                    enrollment: [0; 16],
                },
            )
        }
        fn login(&self, p: &mut Reference) {
            *p = self.port();
        }
        fn enabled(&self, v: bool) {
            self.0.lock().unwrap().enabled = v;
        }
        fn generation(&self, v: u64) {
            self.0.lock().unwrap().generation = v;
        }
        fn enrolled_after(&self, v: u64) {
            self.0.lock().unwrap().enrolled_after = v;
        }
        fn eligible(&self, v: bool) {
            self.0.lock().unwrap().eligible = v;
        }
        fn currency(&self, v: [u64; 2]) {
            self.0.lock().unwrap().current_indices = v;
        }
        fn clock(&self, v: u64) {
            self.0.lock().unwrap().set_clock(v);
        }
        fn messaging(&self, v: bool) {
            self.0.lock().unwrap().messaging = v;
        }
        fn foreign_route(&self) -> [u8; 32] {
            crate::reference::FOREIGN_ROUTE
        }
    }
    #[test]
    fn shared_black_box_reference() {
        run(|| F(Arc::new(Mutex::new(Memory::fixture().unwrap()))));
    }
    /// The route limit on the reference: every port of the fixture shares one route-limited ledger.
    struct Limited(F, Arc<sigrelay_relay_interface::rate::Ledger>);
    impl Fixture for Limited {
        type Port = Reference;
        fn port(&self) -> Reference {
            let principal = self.0.port().principal;
            Reference::with_limits(self.0 .0.clone(), principal, self.1.clone())
        }
        fn enabled(&self, v: bool) {
            self.0.enabled(v);
        }
        fn generation(&self, v: u64) {
            self.0.generation(v);
        }
        fn enrolled_after(&self, v: u64) {
            self.0.enrolled_after(v);
        }
        fn eligible(&self, v: bool) {
            self.0.eligible(v);
        }
        fn currency(&self, v: [u64; 2]) {
            self.0.currency(v);
        }
        fn clock(&self, v: u64) {
            self.0.clock(v);
        }
        fn messaging(&self, v: bool) {
            self.0.messaging(v);
        }
        fn foreign_route(&self) -> [u8; 32] {
            self.0.foreign_route()
        }
    }
    #[test]
    fn route_limits_reference() {
        let clock = ManualClock::default();
        let f = F(Arc::new(Mutex::new(Memory::fixture().unwrap())));
        route_limits(&Limited(f, crate::limits::route_limited(&clock)), &clock);
    }
    fn limited(clock: &ManualClock) -> Limited {
        let f = F(Arc::new(Mutex::new(Memory::fixture().unwrap())));
        Limited(f, crate::limits::route_limited(clock))
    }
    #[test]
    fn f1_fresh_bad_digest_reference() {
        let clock = ManualClock::default();
        a6b::fresh_bad_digest(&limited(&clock), &clock);
    }
    #[test]
    fn f4_fresh_wrong_slot_reference() {
        let clock = ManualClock::default();
        a6b::fresh_wrong_slot(&limited(&clock), &clock);
    }
    #[test]
    fn f6_cursor_pairs_reference() {
        a6b::cursor_pairs(&F(Arc::new(Mutex::new(Memory::fixture().unwrap()))));
        let marker = Memory::resume_fixture(3, 2).unwrap();
        a6b::cursor_pairs_below_a_marker(&F(Arc::new(Mutex::new(marker))));
    }
}
