//! Store-history §8.1 oracle (design round 4) for the receive transition on today's store.
//!
//! - **Normalized differential.** The reference is eae73ef9's frozen transition, normalized
//!   by its own `expire(floor)`. On inputs where it succeeds and today's `validate_successor`
//!   accepts its successor, the new plan applied to today's store must give the same outcome,
//!   floor and processed, and the same complete logical and replay lists, record by record
//!   (erasure included). The exceptions are the fixes in `Fix`, the `RejectClass` split,
//!   and current-key retention. For the latter, the frozen oracle classifies at custody
//!   end with the original live records, then expires the result at actual receiver time.
//! - **Frozen D1-opus-01 contract.** The inputs that fix changes are checked against this
//!   lane's own expected results (`FROZEN` and `d1_contract`), not against eae73ef9.
//! - **Today's store.** Every new plan, applied to the un-normalized state, is a valid
//!   successor.
//! - **Coverage.** 150,000 reproducible cases. Each decision, each required fix and each
//!   independent V2-RECV-010 index condition (`INDEX_COVER`) occurs at least 100 times.
use super::eae73ef9 as base;
use super::*;
use sigrelay_protocol::messaging::{
    receive, Admission, AuthenticatedContent, LogicalRecord, Outcome, Position, ReceivePlan,
    ReceiveState, RejectClass, ReplayRecord, DAY, SKEW,
};
/// The deliberate differences from eae73ef9.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Fix {
    /// D1-opus-01: seq > processed.seq with ordinal <= processed.ordinal is rejected inert
    /// before the expiry checks (eae73ef9 could propose a lower `processed`).
    RegressedOrdinal,
    /// CG-ASTRA-01 (V2-RECV-024): an envelope whose ordinal exceeds its seq, or an advance
    /// that adds more ordinals than seqs, is rejected inert before the expiry checks
    /// (eae73ef9 could process it or move `processed` to it).
    ImpossibleCount,
    /// D1-opus-01: a relay or peer time bound that overflows is discarded as expired
    /// (eae73ef9 returned an error).
    TimeOverflow,
    /// D2-opus-02: a Duplicate at a new seq whose pair is already live adds no second pair
    /// (eae73ef9's successor failed today's uniqueness check).
    LivePair,
    /// D2-opus-02, same rule: the live pair expires in this very transition, so eae73ef9's
    /// re-added pair was accepted while the new plan adds none. Needs a peer that reused an
    /// attempt id with another deadline (V2-RECV-037).
    LivePairExpiring,
}
/// The lane's frozen D1-opus-01 table: processed, position, admitted_at, deadline, clock,
/// then the expected outcome and processed. With deadline 2 days the horizon is 33 days,
/// custody (30 days from day 1) ends at day 31 and LATE is the first late admission.
type Row = ([u64; 2], [u64; 2], u64, u64, u64, Outcome, [u64; 2]);
const FROZEN: [Row; 8] = [
    ([10, 8], [11, 3], D, 2 * D, 33 * D + 1, POLICY, [10, 8]),
    ([10, 8], [11, 8], LATE, 2 * D, D, POLICY, [10, 8]),
    ([10, 8], [11, 3], D, 2 * D, 31 * D + 1, POLICY, [10, 8]),
    ([10, 8], [11, 3], M, 2 * D, D, POLICY, [10, 8]),
    ([10, 8], [11, 9], M, 2 * D, D, EXPIRED, [11, 9]),
    ([10, 8], [10, 8], M, 2 * D, D, EXPIRED, [10, 8]),
    ([0, 0], [1, 1], D, M - D, D, EXPIRED, [1, 1]),
    ([0, 0], [1, 1], D, M, D, EXPIRED, [1, 1]),
];
const D: u64 = DAY;
const M: u64 = u64::MAX;
const LATE: u64 = 2 * DAY + SKEW + 1;
const POLICY: Outcome = Outcome::Rejected(RejectClass::Policy);
const EXPIRED: Outcome = Outcome::Expired;
#[test]
fn frozen_d1_table_on_todays_store() {
    for (old, at, admitted, deadline, clock, outcome, new) in FROZEN {
        let mut s = ReceiveState::empty([1; 32], 0x8300).unwrap();
        s.processed = pos(old);
        let mut h = header(1, 1, 1);
        h.deadline = deadline;
        let mut a = admission(pos(at));
        a.admitted_at = admitted;
        let plan = receive(&s.core(), &s, &h, &content(1), a, clock, eq).unwrap();
        assert!(plan.outcome == outcome && plan.next.processed == pos(new));
        assert!(plan.add_logical.is_none() && plan.add_replay.is_none());
        let old = snapshot(s.clone());
        assert!(validate_successor(&old, &snapshot(s.apply(&plan).unwrap())).is_ok());
    }
}
#[test]
fn same_decisions_as_eae73ef9_apart_from_listed_fixes() {
    let mut rng = Rng(0x5eed_d1d2);
    let mut seen = std::collections::BTreeMap::new();
    let mut cover = std::collections::BTreeMap::new();
    for _ in 0..150_000 {
        let s = state(&mut rng);
        let (h, c, a, clock) = input(&mut rng, &s);
        let old = snapshot(s.clone());
        assert!(old.validate().is_ok());
        let plan = receive(&s.core(), &s, &h, &c, a, clock, eq).unwrap();
        // Today's store accepts every new plan, applied to the un-normalized state.
        let applied = s.apply(&plan).unwrap();
        assert!(validate_successor(&old, &snapshot(applied.clone())).is_ok());
        assert!(plan.next.floor == clock.max(s.floor) && plan.next.context == s.context);
        let label = match check(&s, &h, &c, a, clock, &plan, &applied, &mut cover) {
            Some(fix) => format!("{fix:?}"),
            None => format!("{:?}", plan.outcome),
        };
        *seen.entry(label).or_insert(0u32) += 1;
    }
    // Every decision and every listed fix is exercised.
    for label in [
        "Processed",
        "Duplicate",
        "Conflict",
        "Expired",
        "Rejected(Policy)",
        "Rejected(Content)",
        "RegressedOrdinal",
        "ImpossibleCount",
        "TimeOverflow",
        "LivePair",
    ] {
        let n = seen.get(label).copied().unwrap_or(0);
        assert!(n >= 100, "{label}: {seen:?}");
    }
    for label in INDEX_COVER
        .into_iter()
        .chain(["CurrentKeyPastCustody", "OldKeyPastRetention"])
    {
        let n = cover.get(label).copied().unwrap_or(0);
        assert!(n >= 100, "{label}: {cover:?}");
    }
    println!("decisions over 150,000 cases: {seen:?}");
    println!("index conditions: {cover:?}");
}
/// Compare one input with eae73ef9; return the fix that explains a difference.
#[allow(
    clippy::too_many_arguments,
    reason = "one differential case and its tallies"
)]
pub(crate) fn check(
    s: &ReceiveState,
    h: &MessageHeader,
    c: &AuthenticatedContent,
    a: Admission,
    clock: u64,
    plan: &ReceivePlan,
    applied: &ReceiveState,
    cover: &mut std::collections::BTreeMap<&'static str, u32>,
) -> Option<Fix> {
    // eae73ef9's own normalization and expiry, never the candidate's.
    let normalized = base::State::from(s).expire(s.floor).unwrap();
    let expired = normalized.expire(clock).unwrap();
    let p = s.processed;
    if a.position.seq > p.seq && a.position.ordinal <= p.ordinal {
        d1_contract(s, a, plan, applied, &expired, POLICY);
        return Some(Fix::RegressedOrdinal);
    }
    // Stated as marker counts (seq - ordinal), independently of the candidate's deltas: an
    // advance never has fewer markers in its prefix than `processed` has in its own.
    let at = a.position;
    if at.ordinal > at.seq || (at.seq > p.seq && at.seq - at.ordinal < p.seq - p.ordinal) {
        d1_contract(s, a, plan, applied, &expired, POLICY);
        return Some(Fix::ImpossibleCount);
    }
    let now = expired.floor;
    let custody_time = legacy_custody_time(h, a, now);
    let old_key = a.terminal_seq.is_some();
    let classify_at = if old_key { now } else { custody_time };
    let mut reference = normalized;
    // Lower the clock floor for this oracle call while keeping the pre-transition live lists.
    reference.floor = reference.floor.min(classify_at);
    let Ok(frozen) = reference.receive(h, c, a, classify_at, eq) else {
        // eae73ef9 failed only after its policy checks, at an overflowing time bound.
        assert!(overflows(h, a));
        d1_contract(s, a, plan, applied, &expired, EXPIRED);
        return Some(Fix::TimeOverflow);
    };
    if old_key && custody_time < now && frozen.outcome == base::Outcome::Expired {
        *cover.entry("OldKeyPastRetention").or_insert(0) += 1;
    }
    let next = if classify_at < now {
        if frozen.outcome != base::Outcome::Rejected {
            *cover.entry("CurrentKeyPastCustody").or_insert(0) += 1;
        }
        frozen.next.expire(now).unwrap()
    } else {
        frozen.next
    };
    assert!(same_outcome(frozen.outcome, plan.outcome));
    assert!(plan.next.floor == next.floor && plan.next.processed == next.processed);
    assert!(applied.floor == next.floor && applied.processed == next.processed);
    if let Outcome::Rejected(class) = plan.outcome {
        assert!(class == expected_class(&reference, h, c, a, classify_at));
    }
    for label in index_cover(&reference, h, c, a, classify_at, frozen.outcome) {
        *cover.entry(label).or_insert(0) += 1;
    }
    // D2-opus-02: eae73ef9 re-adds a pair that was live at the pre-transition floor; the new
    // plan must omit exactly that pair, even when the live one expires in this commit. A pair
    // absent at the pre-transition floor must be added as eae73ef9 adds it.
    let pushed_pair = next.replay.len() > expired.replay.len();
    let live_pair = pair_in(&reference.replay, h);
    reference.floor = s.floor;
    let today = validate_successor(&snapshot(reference.into()), &snapshot(next.clone().into()));
    let (fix, replay) = if pushed_pair && live_pair {
        assert!(plan.outcome == Outcome::Duplicate);
        let without = next.replay.get(..expired.replay.len()).unwrap();
        if today.is_ok() {
            assert!(!pair_in(&expired.replay, h));
            (Some(Fix::LivePairExpiring), without)
        } else {
            (Some(Fix::LivePair), without)
        }
    } else {
        assert!(today.is_ok());
        (None, next.replay.as_slice())
    };
    assert!(same_logicals(&applied.logical, &next.logical));
    assert!(same_replays(&applied.replay, replay));
    fix
}
/// Return the last time the frozen oracle would classify an otherwise expired custody
/// row, when the independent time rules still permit that row at actual receiver time.
fn legacy_custody_time(h: &MessageHeader, a: Admission, now: u64) -> u64 {
    let (Ok(horizon), Some(limit)) = (
        base::horizon(h.deadline),
        h.deadline.checked_add(base::SKEW),
    ) else {
        return now;
    };
    if now > horizon || a.admitted_at > limit {
        return now;
    }
    let custody = u64::from(a.retention_days) * base::DAY;
    now.min(a.admitted_at.saturating_add(custody))
}
/// D1-opus-01 frozen rule: `outcome`, no records added, and `processed` moves only for an
/// Expired entry at a new position. The lists are eae73ef9's expiry at the new floor.
fn d1_contract(
    s: &ReceiveState,
    a: Admission,
    plan: &ReceivePlan,
    applied: &ReceiveState,
    expired: &base::State,
    outcome: Outcome,
) {
    let advance = outcome == EXPIRED && a.position.seq > s.processed.seq;
    let processed = if advance { a.position } else { s.processed };
    assert!(plan.outcome == outcome && plan.next.processed == processed);
    assert!(plan.add_logical.is_none() && plan.add_replay.is_none());
    assert!(applied.floor == expired.floor && applied.processed == processed);
    assert!(same_logicals(&applied.logical, &expired.logical));
    assert!(same_replays(&applied.replay, &expired.replay));
}
fn overflows(h: &MessageHeader, a: Admission) -> bool {
    let custody = u64::from(a.retention_days) * base::DAY;
    base::horizon(h.deadline).is_err() || a.admitted_at.checked_add(custody).is_none()
}
/// The V2-RECV-010 index conditions that eae73ef9 decided for this input, each on its own.
pub(crate) const INDEX_COVER: [&str; 7] = [
    "P0MarkerAtBound",
    "P1MarkerAtBound",
    "ReleaseAtBound",
    "P0MarkerDecides",
    "P1MarkerDecides",
    "ReleaseDecides",
    "ReleaseSideDecides",
];
/// At bound: processed with the index equal to its positive minimum. Decides: rejected, and
/// relaxing only that condition changes eae73ef9's outcome. Side decides: the release check
/// rejects on the recipient side while the other side's index would pass.
fn index_cover(
    n: &base::State,
    h: &MessageHeader,
    c: &AuthenticatedContent,
    a: Admission,
    clock: u64,
    outcome: base::Outcome,
) -> Vec<&'static str> {
    let p0 = a.recipient_side == 0x8200;
    let (recipient, other) = if p0 {
        (h.k_p0, h.k_p1)
    } else {
        (h.k_p1, h.k_p0)
    };
    let mut cover = Vec::new();
    if outcome == base::Outcome::Processed {
        if h.k_p0 == a.required_k[0] && a.required_k[0] > 0 {
            cover.push("P0MarkerAtBound");
        }
        if h.k_p1 == a.required_k[1] && a.required_k[1] > 0 {
            cover.push("P1MarkerAtBound");
        }
        if recipient == a.key_release_index && a.key_release_index > 0 {
            cover.push("ReleaseAtBound");
        }
    }
    if outcome == base::Outcome::Rejected {
        let flips = |relaxed: Admission| {
            let r = n.receive(h, c, relaxed, clock, eq);
            r.is_ok_and(|p| p.outcome != base::Outcome::Rejected)
        };
        let (mut p0_free, mut p1_free, mut released) = (a, a, a);
        p0_free.required_k[0] = 0;
        p1_free.required_k[1] = 0;
        released.key_release_index = 0;
        if flips(p0_free) {
            cover.push("P0MarkerDecides");
        }
        if flips(p1_free) {
            cover.push("P1MarkerDecides");
        }
        if flips(released) {
            cover.push("ReleaseDecides");
            if other >= a.key_release_index {
                cover.push("ReleaseSideDecides");
            }
        }
    }
    cover
}
/// Content iff eae73ef9 processes the same input once its content is made valid.
fn expected_class(
    s: &base::State,
    h: &MessageHeader,
    c: &AuthenticatedContent,
    a: Admission,
    clock: u64,
) -> RejectClass {
    let mut valid = AuthenticatedContent {
        payload_id: c.payload_id,
        schema: 0x8000,
        digest: c.digest,
    };
    if valid.payload_id == [0; 32] {
        valid.payload_id = [0xee; 32];
    }
    if valid.digest == [0; 48] {
        valid.digest = [0xdd; 48];
    }
    let repaired = s.receive(h, &valid, a, clock, eq).unwrap();
    if repaired.outcome == base::Outcome::Processed {
        RejectClass::Content
    } else {
        RejectClass::Policy
    }
}
fn same_outcome(frozen: base::Outcome, new: Outcome) -> bool {
    use base::Outcome as B;
    match frozen {
        B::Processed => new == Outcome::Processed,
        B::Duplicate => new == Outcome::Duplicate,
        B::Conflict => new == Outcome::Conflict,
        B::Expired => new == Outcome::Expired,
        B::Rejected => matches!(new, Outcome::Rejected(_)),
    }
}
fn same_logical(x: &LogicalRecord, y: &LogicalRecord) -> bool {
    let ids = x.logical_id == y.logical_id && x.payload_id == y.payload_id;
    ids && x.schema == y.schema && x.payload_digest == y.payload_digest && x.deadline == y.deadline
}
fn same_logicals(x: &[LogicalRecord], y: &[LogicalRecord]) -> bool {
    x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_logical(x, y))
}
fn same_replays(x: &[ReplayRecord], y: &[ReplayRecord]) -> bool {
    x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_replay(x, y))
}
fn same_replay(x: &ReplayRecord, y: &ReplayRecord) -> bool {
    x.key_id == y.key_id && x.attempt_id == y.attempt_id && x.deadline == y.deadline
}
fn pair_in(replay: &[ReplayRecord], h: &MessageHeader) -> bool {
    replay
        .iter()
        .any(|r| r.key_id == h.key_id && r.attempt_id == h.attempt_id)
}
pub(crate) fn eq(x: &[u8; 48], y: &[u8; 48]) -> bool {
    x == y
}
fn pos([seq, ordinal]: [u64; 2]) -> Position {
    Position { seq, ordinal }
}
pub(crate) fn snapshot(receiver: ReceiveState) -> Snapshot {
    let mut s = Snapshot::empty(receiver.context, receiver.direction).unwrap();
    s.receiver = receiver;
    s
}
fn id(n: u64) -> [u8; 32] {
    [u8::try_from(n).unwrap(); 32]
}
fn content(payload: u64) -> AuthenticatedContent {
    AuthenticatedContent {
        payload_id: id(payload),
        schema: 0x8000,
        digest: [u8::try_from(payload + 10).unwrap(); 48],
    }
}
fn header(logical: u64, key: u64, attempt: u64) -> MessageHeader {
    MessageHeader {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        slot: 0,
        key_id: id(key),
        k_p0: 1,
        k_p1: 1,
        sender_generation: 1,
        logical_id: id(logical),
        attempt_id: id(attempt),
        deadline: 2 * DAY,
        bucket: 0x8700,
    }
}
fn admission(position: Position) -> Admission {
    Admission {
        position,
        admitted_at: DAY,
        retention_days: 30,
        required_k: [0, 0],
        sender_generation: 1,
        key_release_index: 0,
        recipient_side: 0x8201,
        terminal_seq: None,
        entitled: true,
        removed: false,
    }
}
const DEADLINES: [u64; 4] = [DAY, 2 * DAY, 10 * DAY, 30 * DAY];
/// A valid snapshot state. Some records may already be below the floor, as after a send.
pub(crate) fn state(r: &mut Rng) -> ReceiveState {
    let mut s = ReceiveState::empty([1; 32], 0x8300).unwrap();
    s.floor = r.pick(&[0, DAY, 5 * DAY, 40 * DAY]);
    let seq = r.below(6);
    let ordinal = if seq == 0 { 0 } else { 1 + r.below(seq) };
    s.processed = pos([seq, ordinal]);
    for logical in 1..=4 {
        if r.one_in(2) {
            let c = content(1 + r.below(3));
            s.logical.push(LogicalRecord {
                logical_id: id(logical),
                payload_id: c.payload_id,
                schema: c.schema,
                payload_digest: c.digest,
                deadline: r.pick(&DEADLINES),
            });
        }
    }
    for (key, attempt) in [(1, 1), (1, 2), (2, 3), (2, 4)] {
        if r.one_in(2) {
            s.replay.push(ReplayRecord {
                key_id: id(key),
                attempt_id: id(attempt),
                deadline: r.pick(&DEADLINES),
            });
        }
    }
    s
}
/// An authenticated header, content, admission and clock, biased towards the stored
/// records so that duplicates, conflicts and replayed pairs occur often.
pub(crate) type Input = (MessageHeader, AuthenticatedContent, Admission, u64);
pub(crate) fn input(r: &mut Rng, s: &ReceiveState) -> Input {
    let mut h = header(1 + r.below(4), 1 + r.below(2), 1 + r.below(4));
    h.deadline = r.pick(&DEADLINES);
    let mut c = content(1 + r.below(3));
    if let Some(l) = s.logical.get(usize::try_from(r.below(4)).unwrap()) {
        h.logical_id = l.logical_id;
        h.deadline = l.deadline;
        c.payload_id = l.payload_id;
        c.digest = l.payload_digest;
    }
    if let Some(p) = s.replay.get(usize::try_from(r.below(8)).unwrap()) {
        h.key_id = p.key_id;
        h.attempt_id = p.attempt_id;
    }
    match r.below(24) {
        0 => c.digest[0] ^= 1,
        1 => c.schema = 0x8001,
        2 => c.payload_id = [0; 32],
        3 => c.digest = [0; 48],
        4 => h.deadline = r.pick(&[u64::MAX - DAY, u64::MAX - 40 * DAY, u64::MAX]),
        5 => h.deadline += 1,
        6 => h.context = [9; 32],
        7 => h.sender_generation = 2,
        _ => {}
    }
    // Old, current and new positions, counted as V2-RECV-024 counts them: an advance adds
    // one or two envelopes and up to two markers, an old or current position lies in the
    // processed prefix. One advance in six regresses its ordinal (D1-opus-01) and one in six
    // adds more ordinals than seqs; one old position in six outpaces its own seq (CG-ASTRA-01).
    let p = s.processed;
    let (envelopes, markers, back) = (1 + r.below(2), r.below(3), r.below(2).min(p.seq));
    let new = p.seq + envelopes + markers;
    let (seq, ordinal) = match (r.one_in(2), r.below(6)) {
        (true, 0) => (new, p.ordinal.saturating_sub(r.below(2))),
        (true, 1) => (new, p.ordinal + envelopes + markers + 1),
        (true, _) => (new, p.ordinal + envelopes),
        (false, 0) => (p.seq - back, p.seq - back + 1),
        (false, _) => (p.seq - back, p.ordinal - r.below(back + 1).min(p.ordinal)),
    };
    let mut a = admission(pos([seq, ordinal]));
    a.admitted_at = r.pick(&[
        DAY,
        DAY,
        3 * DAY,
        h.deadline.saturating_add(SKEW),
        h.deadline.saturating_add(SKEW + 1),
        u64::MAX,
    ]);
    a.retention_days = r.pick(&[1, 3, 7, 14, 30, 30]);
    a.recipient_side = r.pick(&[0x8200, 0x8201]);
    // V2-RECV-010 (RT-SOL-03): both marker minima, both header indices and the release index
    // vary independently. An index lies below its minimum one time in six, else at it or one
    // above, so every bound is hit and either side alone can decide.
    a.required_k = [r.below(3), r.below(3)];
    h.k_p0 = index(r, a.required_k[0]);
    h.k_p1 = index(r, a.required_k[1]);
    let recipient = if a.recipient_side == 0x8200 {
        h.k_p0
    } else {
        h.k_p1
    };
    a.key_release_index = match r.below(6) {
        0 => recipient + 1,
        _ => recipient.saturating_sub(r.below(2)),
    };
    // One other policy mutation in five inputs.
    match r.below(30) {
        0 => a.retention_days = 2,
        1 => a.recipient_side = 0x8202,
        2 => a.entitled = false,
        3 => a.removed = true,
        4 => a.terminal_seq = Some(r.below(8)),
        5 => a.sender_generation = 2,
        _ => {}
    }
    let clock = r.pick(&[0, DAY, 2 * DAY, 3 * DAY, 35 * DAY, 70 * DAY]);
    (h, c, a, clock)
}
/// A header index for marker minimum `min`: below it one time in six (when it can be), else
/// at it or one above.
fn index(r: &mut Rng, min: u64) -> u64 {
    if r.one_in(6) {
        min.saturating_sub(1)
    } else {
        min + r.below(2)
    }
}
/// SplitMix64: a fixed, reproducible case stream.
pub(crate) struct Rng(pub(crate) u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[usize::try_from(self.below(items.len() as u64)).unwrap()]
    }
}
