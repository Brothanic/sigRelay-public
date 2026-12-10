//! RELAY-A6B fixtures that run unchanged on every port and through both real TLS edges. Each one
//! holds a passing control beside its bad case.
use super::*;
use sigrelay_wire::codec::Core;

const TRY_LATER: Outcome = (0x9203, None, None, None);
const REJECTED: Outcome = (0x9204, None, None, None);
fn admitted(n: u64) -> Outcome {
    (0x9201, Some(n), Some(n), None)
}
/// What a refusal must leave alone: the complete FETCH page and HIGH_WATER.
fn custody(p: &mut impl RelayPort) -> (Vec<u8>, [u64; 5]) {
    let page = exchange(p, &fetch(Operation::Fetch, QUEUE, 0, 64));
    (page, high_water(p))
}

/// Two well-framed copies of `envelope` whose final digest is wrong (V2-WIRE-007): one changes the
/// digest itself, the other changes the last ciphertext octet below the old digest.
pub fn bad_digests(envelope: &[u8]) -> [Vec<u8>; 2] {
    let last = envelope.len() - 1;
    [last, last - 48].map(|at| {
        let mut raw = envelope.to_vec();
        raw[at] ^= 1;
        raw
    })
}

/// F1 (V2-RECV-032 step 1): a fresh send with a bad digest gets the empty outer REJECTED and changes
/// nothing. The fixture serves under `limits::route_limited(clock)`.
pub fn fresh_bad_digest<F: Fixture>(f: &F, clock: &ManualClock) {
    assert_eq!(ROUTE_MINUTE, 3);
    clock.set(1_000);
    let mut p = f.port();
    assert_eq!(outcome(&submit(&mut p, 1)), admitted(1));
    let before = custody(&mut p);
    let good = envelope(2);
    for bad in bad_digests(&good) {
        for _ in 0..2 {
            assert!(refused(&submit_envelope(&mut p, &bad)), "bad digest");
            assert!(custody(&mut p) == before, "a bad digest changed custody");
        }
    }
    // Control: the same message with its real digest takes the next position. Both route units
    // left after message 1 are still there, so the four refusals were not charged.
    assert_eq!(outcome(&submit_envelope(&mut p, &good)), admitted(2));
    assert_eq!(outcome(&submit(&mut p, 3)), admitted(3));
    assert_eq!(outcome(&submit(&mut p, 4)), TRY_LATER);
    // The digest is judged before the route limit too.
    let full = custody(&mut p);
    for bad in bad_digests(&envelope(4)) {
        assert!(refused(&submit_envelope(&mut p, &bad)), "at the ceiling");
    }
    assert!(custody(&mut p) == full);
}

/// `envelope(id)` for key slot `slot`, with a correct digest.
fn with_slot(id: u8, slot: u16) -> Vec<u8> {
    let mut raw = envelope(id);
    let core = Core::decode(Kind::MessageHeader, &raw[16..240], boundary()).unwrap();
    let mut header = MessageHeader::decode(&core).unwrap();
    header.slot = slot;
    let encoded = header.encode(boundary()).unwrap();
    raw[16..240].copy_from_slice(&encoded);
    sealed(raw)
}

/// F4 (V2-RECV-002 clause 5, V2-RECV-032 step 5): a fresh send for key slot 1, 2 or 3 gets inner
/// REJECTED without positions, below and at the route ceiling, and changes nothing. The fixture
/// serves under `limits::route_limited(clock)`.
pub fn fresh_wrong_slot<F: Fixture>(f: &F, clock: &ManualClock) {
    assert_eq!(ROUTE_MINUTE, 3);
    clock.set(1_000);
    let mut p = f.port();
    assert_eq!(outcome(&submit(&mut p, 1)), admitted(1));
    let before = custody(&mut p);
    for slot in 1..=3 {
        let wrong = submit_envelope(&mut p, &with_slot(2, slot));
        assert_eq!(outcome(&wrong), REJECTED, "slot {slot}");
        assert!(custody(&mut p) == before, "slot {slot} changed custody");
    }
    // Control: the same logical send for slot 0 takes the next position. Both route units left
    // after message 1 are still there, so the three refusals were not charged.
    assert_eq!(
        outcome(&submit_envelope(&mut p, &with_slot(2, 0))),
        admitted(2)
    );
    assert_eq!(outcome(&submit(&mut p, 3)), admitted(3));
    // At the ceiling the slot is judged first, and only a correct send gets TRY_LATER.
    let full = custody(&mut p);
    for slot in 1..=3 {
        let wrong = submit_envelope(&mut p, &with_slot(4, slot));
        assert_eq!(outcome(&wrong), REJECTED, "slot {slot} at the ceiling");
    }
    assert_eq!(outcome(&submit(&mut p, 4)), TRY_LATER);
    assert!(custody(&mut p) == full);
    clock.set(61_000);
    assert_eq!(outcome(&submit(&mut p, 4)), admitted(4));
}

/// Each pair is refused with the empty outer REJECTED and leaves HIGH_WATER, so the cursor, alone.
fn pairs_refused(p: &mut impl RelayPort, pairs: &[(u64, u64)]) {
    let before = high_water(p);
    for &(seq, ordinal) in pairs {
        assert!(
            refused(&cursor(p, seq, ordinal)),
            "CURSOR ({seq}, {ordinal})"
        );
        assert_eq!(high_water(p), before, "CURSOR ({seq}, {ordinal})");
    }
}

/// F6 (V2-RECV-025): invalid CURSOR pairs at head (2, 2), from cursor (0, 0) and from (1, 1).
pub fn cursor_pairs<F: Fixture>(f: &F) {
    let mut p = f.port();
    submit(&mut p, 1);
    submit(&mut p, 2);
    assert_eq!(high_water(&mut p), [3, 2, 0, 0, 2]);
    let max = (u64::MAX, u64::MAX);
    pairs_refused(&mut p, &[(1, 0), (0, 1), (1, 2), (3, 3), max]);
    // Control: a real advance and its exact repeat.
    for _ in 0..2 {
        assert_eq!(status(&cursor(&mut p, 1, 1)), 0x9200);
        assert_eq!(high_water(&mut p), [3, 2, 1, 1, 1]);
    }
    // One coordinate alone cannot advance, even up to the head. No pair goes back.
    pairs_refused(
        &mut p,
        &[(2, 1), (1, 2), (0, 0), (1, 0), (0, 1), (3, 3), max],
    );
    assert_eq!(status(&cursor(&mut p, 2, 2)), 0x9200);
    assert_eq!(high_water(&mut p), [3, 2, 2, 2, 0]);
}

/// F6 with N1: at head (3, 2), where one position holds no envelope. The adapter seeds that head,
/// because no port can append a release marker yet (RD-MARKER-STATE).
pub fn cursor_pairs_below_a_marker<F: Fixture>(f: &F) {
    let mut p = f.port();
    assert_eq!(high_water(&mut p), [4, 2, 0, 0, 0], "seeded head (3, 2)");
    // N1: no position would remain for the second envelope. Only `remaining_envelopes > remaining`
    // refuses this pair.
    pairs_refused(&mut p, &[(3, 1)]);
    // Control: (1, 1) leaves two positions for one envelope.
    assert_eq!(status(&cursor(&mut p, 1, 1)), 0x9200);
    assert_eq!(high_water(&mut p), [4, 2, 1, 1, 0]);
    // Here only `envelopes == 0` refuses (2, 1), and only `envelopes > positions` refuses (1, 2).
    pairs_refused(&mut p, &[(2, 1), (1, 2)]);
    assert_eq!(status(&cursor(&mut p, 3, 2)), 0x9200);
    assert_eq!(high_water(&mut p), [4, 2, 3, 2, 0]);
}
