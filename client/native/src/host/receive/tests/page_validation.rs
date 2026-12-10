//! RECV unit 2 · whole-page, request-bound validation (V2-RECV-028/029/042/044/051).
//! The independently authored malformed-page and fault fixtures F01-F03 keep a valid
//! prefix and fault only a later entry, a binding or the stream, then compare the
//! receive state and relay effects with the state before the fetch.
#![allow(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "public synthetic fixtures with fixed offsets"
)]
use super::*;
use sha2::{Digest, Sha384};
use sigrelay_store::InMemory;
use sigrelay_wire::codec::{Boundary, Core};

type Fixed = NativeHost<CursorFault, InMemory>;
/// A named change applied to the served positions.
type Fault = (&'static str, fn(&mut Vec<Pos>));

fn host() -> Fixed {
    reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap()
}

/// Everything a refused page must leave untouched: receive revision, history,
/// quarantine, local cursor and accepted anchor, published cursor, CURSOR
/// exchanges, queued events and the active stream.
#[derive(Debug, PartialEq)]
struct Observed {
    revision: u64,
    history: usize,
    quarantine: usize,
    cursor: (u64, u64),
    processed: (u64, u64),
    published: Option<(u64, u64)>,
    cursors: usize,
    events: usize,
    streaming: bool,
}
fn observe(h: &Fixed) -> Observed {
    let s = h.receiver.snapshot().unwrap();
    Observed {
        revision: s.revision,
        history: s.history.len(),
        quarantine: s.quarantine.len(),
        cursor: (s.cursor.seq, s.cursor.ordinal),
        processed: (s.receiver.processed.seq, s.receiver.processed.ordinal),
        published: h.published_cursor.map(|p| (p.seq, p.ordinal)),
        cursors: h.port.cursors,
        events: h.events.len(),
        streaming: h.stream.is_some(),
    }
}

#[derive(Clone)]
struct Pos {
    seq: u64,
    ordinal: Option<u64>,
    admitted: u64,
    object: Vec<u8>,
    companion: Option<Vec<u8>>,
}
fn meta(seq: u64, ordinal: Option<u64>, admitted: u64) -> Vec<u8> {
    let mut body = P::TUPLE.to_vec();
    body.extend(seq.to_be_bytes());
    match ordinal {
        Some(value) => {
            body.extend(2u16.to_be_bytes());
            body.extend(value.to_be_bytes());
        }
        None => body.extend(1u16.to_be_bytes()),
    }
    body.extend(admitted.to_be_bytes());
    let b = Boundary {
        next_entry_is_envelope: ordinal.is_some(),
        ..boundary()
    };
    let core = Core::decode(Kind::SequencedEntry, &body, b).unwrap();
    let mut out = vec![0; body.len() + 16];
    core.encode_into(&mut out).unwrap();
    out
}
fn page_bytes(id: [u8; 32], queue: [u8; 32], positions: &[Pos], more: bool) -> Vec<u8> {
    let mut h = P::TUPLE.to_vec();
    h.extend(queue);
    h.extend(positions.first().map_or(0, |p| p.seq).to_be_bytes());
    h.extend(u16::try_from(positions.len()).unwrap().to_be_bytes());
    h.extend(if more { 2u16 } else { 1u16 }.to_be_bytes());
    let mut entries = vec![object(Kind::PageHeader, &h).unwrap()];
    for p in positions {
        entries.push(meta(p.seq, p.ordinal, p.admitted));
        entries.push(p.object.clone());
        entries.extend(p.companion.clone());
    }
    let refs: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
    container(Kind::RelayResponse, id, 0x9200, &refs).unwrap()
}
fn positions_of(response: &[u8]) -> Vec<Pos> {
    let o = Object::decode(response, boundary()).unwrap();
    let page = o.fetch_page(Operation::Fetch as u16).unwrap();
    page.positions()
        .map(|p| {
            let p = p.unwrap();
            Pos {
                seq: p.seq,
                ordinal: p.ordinal,
                admitted: p.admitted_at,
                object: p.object.to_vec(),
                companion: p.companion.map(<[u8]>::to_vec),
            }
        })
        .collect()
}
/// Two real envelopes at seq 1 and 2, as the reference relay serves them.
fn two_envelopes(h: &mut Fixed) -> Vec<Pos> {
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    let (request, _) = issued(h, 0, page::PAGE_POSITIONS);
    let r = h
        .port
        .inner
        .exchange(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    let served = positions_of(r.as_bytes());
    assert_eq!(served.len(), 2);
    served
}
/// Rewrite the next FETCH answer to carry `positions` for the same request and queue.
fn serve(h: &mut Fixed, positions: Vec<Pos>) {
    h.port.rewrite_fetch = Some(Box::new(move |bytes: Vec<u8>| {
        let id: [u8; 32] = bytes[56..88].try_into().unwrap();
        page_bytes(id, QUEUE_OF_FIXTURE, &positions, false)
    }));
}
const QUEUE_OF_FIXTURE: [u8; 32] = sigrelay_relay_conformance::reference::QUEUE;

/// A BOOTSTRAP ReleaseItem with a correct final digest, and the content digest of its core.
fn bootstrap_item() -> (Vec<u8>, [u8; 48]) {
    let mut item = fixture("bootstrap_release");
    reseal(&mut item);
    let digest = item_content_digest(&item);
    (item, digest)
}
fn item_content_digest(item: &[u8]) -> [u8; 48] {
    let core_end = item.len() - 48 - 3377;
    let core = Core::decode(Kind::ReleaseItemCore, &item[16..core_end], boundary()).unwrap();
    let mut frame = vec![0; core.body().len() + 28];
    core.encode_digest_into(&mut frame).unwrap();
    Sha384::digest(&frame).into()
}
fn marker(context: [u8; 32], seq: u64, released: &[u8; 48]) -> Vec<u8> {
    let mut m = P::TUPLE.to_vec();
    m.extend(context);
    m.extend(seq.to_be_bytes());
    m.extend(0x9010u16.to_be_bytes());
    m.extend(0x8200u16.to_be_bytes());
    m.extend(released);
    m.extend(0u64.to_be_bytes());
    m.extend(100u64.to_be_bytes());
    object(Kind::ReleaseMarker, &m).unwrap()
}
fn marker_position(context: [u8; 32], seq: u64, companion: Vec<u8>, released: [u8; 48]) -> Pos {
    Pos {
        seq,
        ordinal: None,
        admitted: 100,
        object: marker(context, seq, &released),
        companion: Some(companion),
    }
}

fn fixture(name: &str) -> Vec<u8> {
    vector(name, "ACCEPT")
}
fn vector(name: &str, outcome: &str) -> Vec<u8> {
    let vectors = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../test-vectors/codecs/objects.tsv"
    ));
    let hex = vectors
        .lines()
        .find_map(|line| {
            let mut columns = line.split('\t');
            if columns.next()? == name && columns.next()? == P::NAME && columns.next()? == outcome {
                columns.next()
            } else {
                None
            }
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

// ---- Positive controls (draft, kept) ----

#[test]
fn complete_fetch_and_repair_share_request_validation() {
    let mut h = host();
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    let authority = h.receive_authority().unwrap();
    let (bytes, intake_scope) = issued(&h, 0, 2);
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    // V2-RECV-051: a repair probe asks for one entry with zero wait.
    assert!(matches!(
        Scope::from_request(&request, authority, Purpose::Repair),
        Err(E::Rejected)
    ));
    let response = h.port.exchange(request).unwrap();
    let before = observe(&h);
    let page = page::validate(&response, intake_scope, authority).unwrap();
    let intake = page.into_intake().unwrap();
    let (encoded, _, interval) = intake.journal_input();
    assert!(encoded == response.as_bytes());
    assert_eq!(interval, Some((0, 2)));

    let fetch = h.fetch_object(0, 1).unwrap();
    let probe = request_bytes(&fetch);
    let probe = Request::decode(MESSAGES, &probe).unwrap();
    let repair_scope = Scope::from_request(&probe, authority, Purpose::Repair).unwrap();
    let answer = h.port.exchange(probe).unwrap();
    let repair = page::validate(&answer, repair_scope, authority).unwrap();
    assert_eq!(
        repair.positions().iter().map(|p| p.seq).collect::<Vec<_>>(),
        [1]
    );
    assert!(matches!(repair.into_intake(), Err(E::Rejected)));
    assert_eq!(observe(&h), before);
}
fn request_bytes(fetch: &[u8]) -> Vec<u8> {
    request(Operation::Fetch, &[fetch]).unwrap()
}

/// RU2-ASTRA-02: the wait alone decides. One entry with a nonzero wait is a valid FETCH
/// for intake and never a repair probe; with a zero wait it may be either.
#[test]
fn a_repair_probe_never_waits() {
    let h = host();
    let authority = h.receive_authority().unwrap();
    for (wait, repair) in [(0u32, true), (1, false), (1_000, false)] {
        let mut b = P::TUPLE.to_vec();
        b.extend(h.config.queue);
        b.extend(0u64.to_be_bytes());
        b.extend(1u16.to_be_bytes());
        b.extend(wait.to_be_bytes());
        let bytes = request_bytes(&object(Kind::Fetch, &b).unwrap());
        let r = Request::decode(MESSAGES, &bytes).unwrap();
        assert!(Scope::from_request(&r, authority, Purpose::Intake).is_ok());
        assert_eq!(
            Scope::from_request(&r, authority, Purpose::Repair).is_ok(),
            repair,
            "wait {wait}"
        );
    }
}

#[test]
fn empty_fetch_has_no_interval_or_cursor_effect() {
    for more in [false, true] {
        let mut h = host();
        let before = observe(&h);
        let (bytes, scope) = issued(&h, 0, 1);
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        let response = empty_page_more(&h.config.queue, &request, more);
        let page = intake(&response, scope, h.receive_authority().unwrap());
        assert!(page.positions().is_empty());
        assert!(page.journal_input().2.is_none());
        assert!(h.commit_page(page).unwrap().is_none());
        assert_eq!(observe(&h), before);
        // Through the host: no CURSOR for the origin cursor, no write, an Idle event.
        h.port.rewrite_fetch = Some(Box::new(move |bytes: Vec<u8>| {
            let mut bytes = bytes;
            // Reference header-only page; set `more` (container 92 + 4 + 16 + 8 + 32 + 8 + 2).
            bytes[162..164].copy_from_slice(&(if more { 2u16 } else { 1u16 }).to_be_bytes());
            bytes
        }));
        let idle = h.execute(Command::Fetch).unwrap();
        assert!(event_is(&idle, EventKind::Idle, Outcome::None));
        assert_eq!(observe(&h), before);
    }
}

/// The A.4 released digest is the content digest of the A.2 core (V2-RELAY-038):
/// pinned against the codec corpus's independent ObjectDigestFrame of the same core.
#[test]
fn released_digest_is_the_independent_core_content_digest() {
    let (item, digest) = bootstrap_item();
    let frame = vector("bootstrap_release_core_digest", "ACCEPT_DIGEST");
    let independent: [u8; 48] = Sha384::digest(&frame).into();
    assert_eq!(digest, independent);
    let terminal: [u8; 48] = item[item.len() - 48..].try_into().unwrap();
    assert_ne!(digest, terminal);
}

#[test]
fn marker_only_page_retains_its_bootstrap_companion() {
    let h = host();
    let authority = h.receive_authority().unwrap();
    let (bytes, scope) = issued(&h, 0, 1);
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    let (item, digest) = bootstrap_item();
    let position = marker_position(authority.direction_context, 1, item.clone(), digest);
    let response = page_bytes(
        request.id,
        authority.queue,
        std::slice::from_ref(&position),
        false,
    );
    let response = Response::decode(&request, response).unwrap();
    let page = page::validate(&response, scope, authority).unwrap();
    assert_eq!(page.positions().len(), 1);
    let p = page.positions().first().unwrap();
    assert_eq!((p.seq, p.ordinal), (1, None));
    assert!(p.object == position.object && p.companion == Some(item.as_slice()));
    assert_eq!(h.receiver.snapshot().unwrap().cursor.seq, 0);
}

// ---- F01 · whole-page cryptographic validation ----

/// The last envelope's final digest is wrong, or its direction differs under a
/// recomputed digest; the unchanged corrupt-tail fault is the same regression.
/// The valid first envelope is not processed: zero effects, then a clean fetch.
#[test]
fn last_envelope_digest_or_direction_rejects_the_page_before_any_mutation() {
    let digest = |positions: &mut Vec<Pos>| {
        let last = positions.last_mut().unwrap();
        let end = last.object.len() - 1;
        last.object[end] ^= 0x80; // Still nonzero: a wrong, not absent, digest.
    };
    let direction = |positions: &mut Vec<Pos>| {
        let last = positions.last_mut().unwrap();
        last.object[24] ^= 1;
        reseal(&mut last.object);
    };
    let cases: [Fault; 2] = [("digest", digest), ("direction", direction)];
    for (name, fault) in cases {
        let mut h = host();
        let mut served = two_envelopes(&mut h);
        fault(&mut served);
        let before = observe(&h);
        serve(&mut h, served);
        assert!(
            matches!(h.execute(Command::Fetch), Err(E::Rejected)),
            "{name}"
        );
        assert_eq!(observe(&h), before, "{name}");
        // The genuine page still commits both entries afterwards.
        h.execute(Command::Fetch).unwrap();
        assert_eq!(h.receiver.snapshot().unwrap().history.len(), 2, "{name}");
    }
    let mut h = host();
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    let before = observe(&h);
    h.port.corrupt_page_tail = true;
    assert!(matches!(h.execute(Command::Fetch), Err(E::Rejected)));
    assert_eq!(observe(&h), before);
}

/// A terminal marker whose companion is another legal item, whose A.4 digest
/// names the wrapper's terminal digest instead of the core's content digest, or
/// whose signed wrapper has a bad final digest. The matching companion passes.
#[test]
fn bad_last_companion_rejects_the_page_and_leaves_the_prefix_untouched() {
    let mut h = host();
    let authority = h.receive_authority().unwrap();
    let served = two_envelopes(&mut h);
    let first = served[0].clone();
    let context = authority.direction_context;
    let (item, digest) = bootstrap_item();
    let terminal: [u8; 48] = item[item.len() - 48..].try_into().unwrap();
    let mut other = item.clone();
    other[200] ^= 1; // Inside the receive public key: another structurally legal item.
    reseal(&mut other);
    let mut bad_wrapper = item.clone();
    let end = bad_wrapper.len() - 1;
    bad_wrapper[end] ^= 1;
    let cases = [
        ("matching", item.clone(), digest, true),
        ("other item", other, digest, false),
        ("terminal digest", item.clone(), terminal, false),
        ("bad wrapper digest", bad_wrapper, digest, false),
    ];
    for (name, companion, released, valid) in cases {
        let page = vec![
            first.clone(),
            marker_position(context, 2, companion, released),
        ];
        let (bytes, scope) = issued(&h, 0, page::PAGE_POSITIONS);
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        let response = page_bytes(request.id, authority.queue, &page, false);
        let response = Response::decode(&request, response).unwrap();
        let result = page::validate(&response, scope, authority);
        assert_eq!(result.is_ok(), valid, "{name}");
        // Through the host: nothing of the page is processed. (The fixed-key driver
        // also refuses a valid marker page whole; the validator decides the others.)
        let before = observe(&h);
        serve(&mut h, page);
        assert!(h.execute(Command::Fetch).is_err(), "{name}");
        assert_eq!(observe(&h), before, "{name}");
    }
}

// ---- F02 · request, queue, bound and entitlement binding ----

#[test]
fn response_binds_request_queue_bound_and_count() {
    let mut h = host();
    let authority = h.receive_authority().unwrap();
    let served = two_envelopes(&mut h);
    let (a_bytes, a_scope) = issued(&h, 0, page::PAGE_POSITIONS);
    // Request B is only ever named through its scope: it must not accept A's answer.
    let (_b_bytes, b_scope) = issued(&h, 0, page::PAGE_POSITIONS);
    let a = Request::decode(MESSAGES, &a_bytes).unwrap();
    let answer = |r: &Request<'_>, queue: [u8; 32], p: &[Pos]| {
        Response::decode(r, page_bytes(r.id, queue, p, false)).unwrap()
    };
    let good = answer(&a, authority.queue, &served);
    assert!(page::validate(&good, a_scope, authority).is_ok());
    // A response to request A presented for request B.
    assert!(matches!(
        page::validate(&good, b_scope, authority),
        Err(E::Rejected)
    ));
    // A page naming another queue.
    let other_queue = answer(&a, [0x55; 32], &served);
    assert!(matches!(
        page::validate(&other_queue, a_scope, authority),
        Err(E::Rejected)
    ));
    // The served page starts at seq 1: equal to the exclusive bound 1, below bound 2.
    // Above it (bound 0) is the positive control.
    for (after, valid) in [(0u64, true), (1, false), (2, false)] {
        let (bytes, scope) = issued(&h, after, page::PAGE_POSITIONS);
        let r = Request::decode(MESSAGES, &bytes).unwrap();
        let page = answer(&r, authority.queue, &served);
        assert_eq!(
            page::validate(&page, scope, authority).is_ok(),
            valid,
            "bound {after}"
        );
    }
    // Two positions for max_entries 1, through intake and repair alike.
    let (one_bytes, one_scope) = issued(&h, 0, 1);
    let one = Request::decode(MESSAGES, &one_bytes).unwrap();
    let repair_scope = Scope::from_request(&one, authority, Purpose::Repair).unwrap();
    let two = answer(&one, authority.queue, &served);
    for scope in [one_scope, repair_scope] {
        assert!(matches!(
            page::validate(&two, scope, authority),
            Err(E::Rejected)
        ));
    }
    // The same bad binding through the repair scope.
    assert!(matches!(
        page::validate(&good, repair_scope, authority),
        Err(E::Rejected)
    ));
    // A TRY_LATER for another request is a refusal, not this request's Unavailable.
    let later = container(Kind::RelayResponse, a.id, 0x9203, &[]).unwrap();
    let later = Response::decode(&a, later).unwrap();
    assert!(matches!(
        page::validate(&later, b_scope, authority),
        Err(E::Rejected)
    ));
    assert!(matches!(
        page::validate(&later, a_scope, authority),
        Err(E::Unavailable)
    ));
    // The host fetch commits both entries. A new request over the same range gets its
    // own relay answer, validates against its own bound and commits nothing further.
    h.execute(Command::Fetch).unwrap();
    h.events.clear();
    let s = h.receiver.snapshot().unwrap();
    assert_eq!((s.history.len(), s.cursor.seq), (2, 2));
    let (bytes, scope) = issued(&h, 0, page::PAGE_POSITIONS);
    let again = h
        .port
        .exchange(Request::decode(MESSAGES, &bytes).unwrap())
        .unwrap();
    assert!(again.as_bytes() != good.as_bytes());
    let overlap = intake(&again, scope, authority);
    assert_eq!(overlap.last_seq(), Some(2));
    assert!(h.commit_page(overlap).unwrap().is_none());
    let after = h.receiver.snapshot().unwrap();
    assert_eq!(after.revision, s.revision);
    assert_eq!((after.history.len(), after.cursor.seq), (2, 2));
}

#[test]
fn entitlement_floor_and_current_authority_are_rechecked() {
    let mut h = host();
    let authority = h.receive_authority().unwrap();
    let served = two_envelopes(&mut h);
    let (bytes, scope) = issued(&h, 0, page::PAGE_POSITIONS);
    let r = Request::decode(MESSAGES, &bytes).unwrap();
    let response = Response::decode(&r, page_bytes(r.id, authority.queue, &served, false)).unwrap();
    // An otherwise valid server result below the verified enrollment floor, under a
    // scope issued with that floor; the same page above the floor passes.
    let floored = page::Authority {
        entitled_after: 1,
        ..authority
    };
    let floored_scope = Scope::from_request(&r, floored, Purpose::Intake).unwrap();
    assert!(matches!(
        page::validate(&response, floored_scope, floored),
        Err(E::Rejected)
    ));
    let above =
        Response::decode(&r, page_bytes(r.id, authority.queue, &served[1..], false)).unwrap();
    assert!(page::validate(&above, floored_scope, floored).is_ok());
    // A changed device generation is a different current authority.
    let rotated = page::Authority {
        generation: authority.generation + 1,
        ..authority
    };
    assert!(matches!(
        page::validate(&response, scope, rotated),
        Err(E::Rejected)
    ));
    // Withdrawn or removed entitlement refuses the whole FETCH before any exchange.
    for removed in [false, true] {
        let mut h = host();
        h.execute(Command::Send("synthetic text")).unwrap();
        if removed {
            h.config.incoming.policy.removed = true;
        } else {
            h.config.incoming.policy.entitled = false;
        }
        let before = observe(&h);
        let fetches = h.port.fetches;
        assert!(matches!(h.execute(Command::Fetch), Err(E::Rejected)));
        assert_eq!(observe(&h), before);
        assert_eq!(h.port.fetches, fetches);
    }
}

// ---- Empty FETCH and cursor recovery (independent review finding 3) ----

/// History committed, the local cursor commit failed, then the relay expired the
/// row: the next (empty) FETCH repairs and publishes the owed cursor.
#[test]
fn empty_fetch_repairs_an_owed_cursor_after_the_row_expired() {
    for more in [false, true] {
        let mut h = host();
        h.execute(Command::Send("synthetic text")).unwrap();
        let (request, scope) = issued(&h, 0, page::PAGE_POSITIONS);
        let authority = h.receive_authority().unwrap();
        let response = h
            .port
            .exchange(Request::decode(MESSAGES, &request).unwrap())
            .unwrap();
        h.process_page(intake(&response, scope, authority)).unwrap();
        h.events.clear();
        let s = h.receiver.snapshot().unwrap();
        assert!(s.cursor.seq == 0 && s.receiver.processed.seq == 1);
        // The relay row expires before the next fetch.
        h.port.inner.0.memory.lock().unwrap().clock = 100 + 86_400_001;
        h.port.rewrite_fetch = Some(Box::new(move |mut bytes: Vec<u8>| {
            bytes[162..164].copy_from_slice(&(if more { 2u16 } else { 1u16 }).to_be_bytes());
            bytes
        }));
        let idle = h.execute(Command::Fetch).unwrap();
        assert!(event_is(&idle, EventKind::Idle, Outcome::None));
        let s = h.receiver.snapshot().unwrap();
        assert_eq!((s.cursor.seq, s.cursor.ordinal), (1, 1));
        assert_eq!(h.published_cursor.map(|p| (p.seq, p.ordinal)), Some((1, 1)));
        assert_eq!(h.port.cursors, 1);
        // A further empty FETCH is write-free and sends no CURSOR.
        let before = observe(&h);
        h.execute(Command::Fetch).unwrap();
        assert_eq!(observe(&h), before);
    }
}

/// The local cursor committed but its CURSOR failed; the row then expired. The
/// empty FETCH retries publication of the saved cursor without a store write.
#[test]
fn empty_fetch_retries_an_unpublished_saved_cursor() {
    for more in [false, true] {
        let mut h = host();
        h.execute(Command::Send("synthetic text")).unwrap();
        h.port.cursor_fault = true;
        assert!(h.execute(Command::Fetch).is_err());
        let s = h.receiver.snapshot().unwrap();
        assert_eq!((s.cursor.seq, s.history.len()), (1, 1));
        assert!(h.published_cursor.is_none() && h.events.is_empty());
        h.port.inner.0.memory.lock().unwrap().clock = 100 + 86_400_001;
        h.port.rewrite_fetch = Some(Box::new(move |mut bytes: Vec<u8>| {
            bytes[162..164].copy_from_slice(&(if more { 2u16 } else { 1u16 }).to_be_bytes());
            bytes
        }));
        let revision = s.revision;
        log_in_again(&mut h);
        let idle = h.execute(Command::Fetch).unwrap();
        assert!(event_is(&idle, EventKind::Idle, Outcome::None), "{more}");
        assert_eq!(h.receiver.snapshot().unwrap().revision, revision);
        assert_eq!(h.published_cursor.map(|p| (p.seq, p.ordinal)), Some((1, 1)));
        assert_eq!(h.port.cursors, 2);
    }
}

// ---- Subscribe straight after a restart (RU2-ASTRA-01, V2-RECV-045) ----

type Streamed<S> = NativeHost<CursorFault, S>;
/// A new session before a retry. With NATIVE-FIX-1 a refused CURSOR ends the session;
/// on this base it does not, and the retry must work either way.
fn log_in_again<S: Store + Send>(h: &mut Streamed<S>) {
    h.execute(Command::Reconnect).unwrap();
    h.authenticated = true; // The reference fixture's synthetic re-authentication.
}
/// History and the accepted position at 1, the saved cursor still at 0.
fn owe_cursor<S: Store + Send>(h: &mut Streamed<S>) {
    h.execute(Command::Send("synthetic text")).unwrap();
    let (request, scope) = issued(h, 0, page::PAGE_POSITIONS);
    let authority = h.receive_authority().unwrap();
    let response = h
        .port
        .exchange(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    h.process_page(intake(&response, scope, authority)).unwrap();
    h.events.clear();
    let s = h.receiver.snapshot().unwrap();
    assert_eq!((s.history.len(), s.receiver.processed.seq), (1, 1));
    assert_eq!(s.cursor.seq, 0);
}
fn expire_rows<S: Store>(h: &mut Streamed<S>) {
    h.port.inner.0.memory.lock().unwrap().clock = 100 + 86_400_001;
}
/// A new connection and session over the reopened receive store.
fn restart<S: Store + Send>(h: &mut Streamed<S>, store: S) {
    h.receiver = Client::new(store).unwrap();
    log_in_again(h);
    assert!(h.published_cursor.is_none() && h.port.subscription.is_none());
}
fn cursor_of<S: Store>(h: &Streamed<S>) -> (u64, u64) {
    let cursor = h.receiver.snapshot().unwrap().cursor;
    (cursor.seq, cursor.ordinal)
}
fn published<S: Store>(h: &Streamed<S>) -> Option<(u64, u64)> {
    h.published_cursor.map(|p| (p.seq, p.ordinal))
}

#[test]
fn subscribe_after_restart_settles_the_owed_cursor_before_the_stream_opens() {
    let mut h = host();
    owe_cursor(&mut h);
    expire_rows(&mut h);
    let store = h.receiver.store.restart().unwrap();
    restart(&mut h, store);
    h.execute(Command::Subscribe).unwrap();
    assert_eq!(requested_after(&h), 1);
    assert_eq!(cursor_of(&h), (1, 1));
    assert_eq!((published(&h), h.port.cursors), (Some((1, 1)), 1));
    // The relay has nothing left to push: idle polls write and publish nothing.
    let before = observe(&h);
    assert!(before.streaming);
    for _ in 0..3 {
        let idle = h.execute(Command::Next).unwrap();
        assert!(event_is(&idle, EventKind::Idle, Outcome::None));
        assert_eq!(observe(&h), before);
    }
}

/// The local cursor commit fails, for certain or with an unknown result: no CURSOR and
/// no SUBSCRIBE leave the device, and a later Subscribe finishes the work.
#[test]
fn subscribe_with_a_failed_cursor_commit_opens_nothing_and_retries() {
    #[derive(Clone, Copy, Debug)]
    enum Fault {
        StorageFull,
        UnknownNotInstalled,
        UnknownInstalled,
    }
    for fault in [
        Fault::StorageFull,
        Fault::UnknownNotInstalled,
        Fault::UnknownInstalled,
    ] {
        let mut h =
            reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap();
        owe_cursor(&mut h);
        expire_rows(&mut h);
        let store = CommitFault::new(h.receiver.store.inner.restart().unwrap());
        restart(&mut h, store);
        let revision = h.receiver.snapshot().unwrap().revision;
        match fault {
            Fault::StorageFull => h.receiver.store.storage_full = true,
            Fault::UnknownNotInstalled => {
                h.receiver.store.fail_revision = Some(revision);
                h.receiver.store.install_failed_commit = false;
            }
            Fault::UnknownInstalled => h.receiver.store.fail_revision = Some(revision),
        }
        assert!(h.execute(Command::Subscribe).is_err(), "{fault:?}");
        if !matches!(fault, Fault::StorageFull) {
            // Still unknown: the host does not go on until the store has settled.
            assert!(matches!(
                h.execute(Command::Subscribe),
                Err(E::Indeterminate)
            ));
            h.receiver.store.barrier_ready = true;
        }
        assert!(
            h.stream.is_none() && h.port.subscription.is_none(),
            "{fault:?}"
        );
        assert_eq!((published(&h), h.port.cursors), (None, 0), "{fault:?}");
        h.execute(Command::Subscribe).unwrap();
        assert_eq!(requested_after(&h), 1, "{fault:?}");
        assert_eq!(cursor_of(&h), (1, 1), "{fault:?}");
        assert_eq!(
            (published(&h), h.port.cursors),
            (Some((1, 1)), 1),
            "{fault:?}"
        );
        assert_eq!(h.receiver.snapshot().unwrap().history.len(), 1, "{fault:?}");
    }
}

/// The local commit succeeds and the relay refuses the CURSOR: the saved cursor stays,
/// no stream opens, and the retry publishes it without another store write.
#[test]
fn subscribe_with_a_failed_publication_keeps_the_cursor_and_retries_without_a_write() {
    let mut h = host();
    owe_cursor(&mut h);
    expire_rows(&mut h);
    let store = h.receiver.store.restart().unwrap();
    restart(&mut h, store);
    h.port.cursor_fault = true;
    assert!(matches!(h.execute(Command::Subscribe), Err(E::Rejected)));
    assert!(h.stream.is_none() && h.port.subscription.is_none());
    assert_eq!(cursor_of(&h), (1, 1));
    assert_eq!((published(&h), h.port.cursors), (None, 1));
    let revision = h.receiver.snapshot().unwrap().revision;
    log_in_again(&mut h);
    h.execute(Command::Subscribe).unwrap();
    assert_eq!(h.receiver.snapshot().unwrap().revision, revision);
    assert_eq!(requested_after(&h), 1);
    assert_eq!((published(&h), h.port.cursors), (Some((1, 1)), 2));
}

/// Nothing owed, nothing written: at the origin, in the session that published, and
/// after a restart (which republishes once, without a store write). Without current
/// entitlement, or on a malformed page, an owed cursor stays exactly as it was.
#[test]
fn settlement_writes_only_owed_work_under_current_authority() {
    let mut h = host();
    let before = observe(&h);
    h.execute(Command::Subscribe).unwrap();
    assert_eq!(requested_after(&h), 0);
    let opened = Observed {
        streaming: true,
        ..before
    };
    assert_eq!(observe(&h), opened);

    let mut h = host();
    h.execute(Command::Send("synthetic text")).unwrap();
    h.execute(Command::Fetch).unwrap();
    let before = observe(&h);
    assert_eq!((before.published, before.cursors), (Some((1, 1)), 1));
    h.execute(Command::Subscribe).unwrap();
    assert_eq!(requested_after(&h), 1);
    let opened = Observed {
        streaming: true,
        ..before
    };
    assert_eq!(observe(&h), opened);

    let mut h = host();
    h.execute(Command::Send("synthetic text")).unwrap();
    h.execute(Command::Fetch).unwrap();
    let revision = h.receiver.snapshot().unwrap().revision;
    let store = h.receiver.store.restart().unwrap();
    restart(&mut h, store);
    h.execute(Command::Subscribe).unwrap();
    assert_eq!(h.receiver.snapshot().unwrap().revision, revision);
    assert_eq!((published(&h), h.port.cursors), (Some((1, 1)), 2));

    let mut h = host();
    owe_cursor(&mut h);
    h.config.incoming.policy.entitled = false;
    let before = observe(&h);
    assert!(matches!(h.execute(Command::Subscribe), Err(E::Rejected)));
    assert_eq!(observe(&h), before);
    assert!(h.port.subscription.is_none());
    h.config.incoming.policy.entitled = true;
    h.port.corrupt_page_tail = true;
    assert!(matches!(h.execute(Command::Fetch), Err(E::Rejected)));
    assert_eq!(observe(&h), before);
}

// ---- F03 · subscription continuity ----

/// Poll until a push yields an event (the reference relay pushes nothing while idle).
fn next_message<S: Store + Send>(h: &mut Streamed<S>) -> Zeroizing<Vec<u8>> {
    (0..8)
        .find_map(|_| {
            let event = h.execute(Command::Next).unwrap();
            (!event_is(&event, EventKind::Idle, Outcome::None)).then_some(event)
        })
        .unwrap()
}
fn resume<S: Store + Send>(h: &mut Streamed<S>) {
    log_in_again(h);
    h.execute(Command::Subscribe).unwrap();
}
fn requested_after<S: Store>(h: &Streamed<S>) -> u64 {
    let bytes = h.port.subscription.as_ref().unwrap();
    u64::from_be_bytes(bytes[152..160].try_into().unwrap())
}

#[test]
fn stream_faults_end_the_stream_keep_durable_intake_and_resume_at_the_cursor() {
    #[derive(Clone, Copy, Debug)]
    enum Fault {
        Loss,
        Replay,
        Authority,
        Intake,
    }
    for fault in [Fault::Loss, Fault::Replay, Fault::Authority, Fault::Intake] {
        let mut h =
            reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap();
        // Send refuses while streaming: queue both, and let the relay push one per page.
        h.execute(Command::Send("first synthetic text")).unwrap();
        h.execute(Command::Send("second synthetic text")).unwrap();
        h.port.push_limit = Some(1);
        h.execute(Command::Subscribe).unwrap();
        assert_eq!(requested_after(&h), 0);
        let first = next_message(&mut h);
        assert!(event_is(&first, EventKind::Message, Outcome::Processed));
        let old = h.stream.unwrap();
        let history = h.receiver.snapshot().unwrap().history.len();
        assert_eq!(history, 1, "{fault:?}");
        match fault {
            Fault::Loss => h.port.push_fault = PushFault::Loss,
            Fault::Replay => h.port.push_fault = PushFault::Replay,
            Fault::Authority => h.config.incoming.policy.entitled = false,
            Fault::Intake => h.receiver.store.storage_full = true,
        }
        assert!(h.execute(Command::Next).is_err(), "{fault:?}");
        assert!(h.stream.is_none(), "{fault:?}");
        let s = h.receiver.snapshot().unwrap();
        assert_eq!(s.history.len(), history, "{fault:?}");
        assert_eq!((s.cursor.seq, s.cursor.ordinal), (1, 1), "{fault:?}");
        // Later input for the old stream is refused.
        assert!(h.port.inner.next_page(old.id).is_err(), "{fault:?}");
        // A fresh authorized subscription resumes at the durable cursor.
        h.config.incoming.policy.entitled = true;
        resume(&mut h);
        assert_eq!(requested_after(&h), 1, "{fault:?}");
        let second = next_message(&mut h);
        assert!(
            event_is(&second, EventKind::Message, Outcome::Processed),
            "{fault:?}"
        );
        assert_eq!(h.receiver.snapshot().unwrap().history.len(), 2, "{fault:?}");
    }
}

/// Pushes chain: the first push starts above the requested bound, each later push
/// above the previous intaken end. A gap between pushes is legal on this wire.
#[test]
fn successive_pushes_bind_to_the_previous_intaken_end() {
    let mut h = host();
    let authority = h.receive_authority().unwrap();
    let served = two_envelopes(&mut h);
    let fetch = h.fetch_object(0, page::PAGE_POSITIONS).unwrap();
    let bytes = request(Operation::Subscribe, &[&fetch]).unwrap();
    let r = Request::decode(MESSAGES, &bytes).unwrap();
    let mut scope = Scope::from_request(&r, authority, Purpose::Intake).unwrap();
    let push = |p: &[Pos]| Response::decode(&r, page_bytes(r.id, authority.queue, p, false));
    // An empty push is refused by the SUBSCRIBE grammar itself.
    assert!(push(&[]).is_err());
    let first = push(&served[..1]).unwrap();
    assert!(page::validate(&first, scope, authority).is_ok());
    scope.push_intaken(1);
    // A repeated push, then one that starts at the previous end.
    assert!(matches!(
        page::validate(&first, scope, authority),
        Err(E::Rejected)
    ));
    // seq 2 directly after 1, and a later push with a gap (the reference cannot
    // produce one; the relay may leave out entries it no longer retains).
    let second = push(&served[1..]).unwrap();
    assert!(page::validate(&second, scope, authority).is_ok());
    let mut gap = served[1].clone();
    gap.seq = 5;
    let gapped = push(&[gap]).unwrap();
    assert!(page::validate(&gapped, scope, authority).is_ok());
    // A repair scope can never be built for SUBSCRIBE.
    assert!(matches!(
        Scope::from_request(&r, authority, Purpose::Repair),
        Err(E::Rejected)
    ));
}
