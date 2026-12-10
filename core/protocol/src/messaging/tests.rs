#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic protocol fixtures"
)]
use super::*;
fn h() -> MessageHeader {
    MessageHeader {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        slot: 0,
        key_id: [3; 32],
        k_p0: 2,
        k_p1: 3,
        sender_generation: 1,
        logical_id: [4; 32],
        attempt_id: [5; 32],
        deadline: 2 * DAY,
        bucket: 0x8700,
    }
}
fn content() -> AuthenticatedContent {
    AuthenticatedContent {
        payload_id: [6; 32],
        schema: 0x8000,
        digest: [7; 48],
    }
}
fn a() -> Admission {
    Admission {
        position: Position { seq: 1, ordinal: 1 },
        admitted_at: DAY,
        retention_days: 30,
        required_k: [2, 3],
        sender_generation: 1,
        key_release_index: 3,
        recipient_side: 0x8201,
        terminal_seq: None,
        entitled: true,
        removed: false,
    }
}
const POLICY: Outcome = Outcome::Rejected(RejectClass::Policy);
fn state() -> ReceiveState {
    ReceiveState::empty([1; 32], 0x8300).unwrap()
}
#[test]
fn replay_refresh_conflict_and_payload_reuse() {
    let h = h();
    let c = content();
    let s = state();
    let p = s.receive(&h, &c, a(), DAY, equal).unwrap();
    assert!(p.outcome == Outcome::Processed);
    assert!(p.next.receive(&h, &c, a(), DAY, equal).unwrap().outcome == Outcome::Duplicate);
    let mut fresh = h;
    fresh.attempt_id = [8; 32];
    let mut a = a();
    a.position = Position { seq: 2, ordinal: 2 };
    assert!(p.next.receive(&fresh, &c, a, DAY, equal).unwrap().outcome == Outcome::Duplicate);
    fresh.deadline += 1;
    assert!(p.next.receive(&fresh, &c, a, DAY, equal).unwrap().outcome == Outcome::Conflict);
    fresh.deadline = h.deadline;
    let mut changed = content();
    changed.digest = [9; 48];
    assert!(
        p.next
            .receive(&fresh, &changed, a, DAY, equal)
            .unwrap()
            .outcome
            == Outcome::Conflict
    );
    fresh.logical_id = [10; 32];
    assert!(
        p.next
            .receive(&fresh, &changed, a, DAY, equal)
            .unwrap()
            .outcome
            == Outcome::Conflict
    );
}
#[test]
fn current_key_first_delivery_at_horizon() {
    let (h, c, a) = (h(), content(), a());
    let end = horizon(h.deadline).unwrap();
    for clock in [end, end - 1] {
        let plan = state().receive(&h, &c, a, clock, equal).unwrap();
        assert_eq!(plan.outcome, Outcome::Processed);
    }
    let plan = state().receive(&h, &c, a, end + 1, equal).unwrap();
    assert_eq!(plan.outcome, Outcome::Expired);
}
#[test]
fn refreshed_current_key_attempt_at_horizon_is_duplicate() {
    // V2-VEC-005: B has a fresh attempt and stream position, but the same logical send.
    let (h, c, mut a) = (h(), content(), a());
    let end = horizon(h.deadline).unwrap();
    let first = state().receive(&h, &c, a, DAY, equal).unwrap();
    assert_eq!(first.outcome, Outcome::Processed);
    let mut retry = h;
    retry.attempt_id = [9; 32];
    a.position = pos(2, 2);

    for clock in [end, end - 1] {
        let at = first.next.expire(clock).unwrap();
        assert!(at.logical.len() == 1);
        let duplicate = at.receive(&retry, &c, a, clock, equal).unwrap();
        assert_eq!(duplicate.outcome, Outcome::Duplicate);
        assert!(duplicate.next.logical.len() == 1);
    }
    let expired = first.next.receive(&retry, &c, a, end + 1, equal).unwrap();
    assert_eq!(expired.outcome, Outcome::Expired);
    let erased = first.next.expire(end + 1).unwrap();
    assert!(erased.logical.is_empty() && erased.floor == end + 1);
    let rolled_back = erased.receive(&retry, &c, a, 0, equal).unwrap();
    assert_eq!(rolled_back.outcome, Outcome::Expired);
    assert!(rolled_back.next.floor == end + 1 && rolled_back.next.logical.is_empty());
}
#[test]
fn receiver_checks_position_indices_and_entitlement() {
    for mutation in 0..10 {
        let mut a = a();
        let mut h = h();
        match mutation {
            0 => a.removed = true,
            1 => a.entitled = false,
            2 => a.terminal_seq = Some(1),
            3 => a.required_k = [3, 3],
            4 => a.key_release_index = 4,
            5 => a.position.seq = 0,
            6 => a.position.ordinal = 0,
            7 => h.context = [9; 32],
            8 => h.direction = 0x8301,
            _ => a.retention_days = 2,
        };
        assert!(
            state()
                .receive(&h, &content(), a, DAY, equal)
                .unwrap()
                .outcome
                == POLICY
        );
    }
}
#[test]
fn late_admission_cutoff_for_current_key() {
    let (h, c, mut a) = (h(), content(), a());
    let limit = h.deadline + SKEW;
    // Even the latest admission has passed custody, while the horizon is still ahead.
    let clock = limit + u64::from(a.retention_days) * DAY + 1;
    for admitted_at in [limit - 1, limit] {
        a.admitted_at = admitted_at;
        let plan = state().receive(&h, &c, a, clock, equal).unwrap();
        assert_eq!(plan.outcome, Outcome::Processed);
    }
    a.admitted_at = limit + 1;
    let plan = state().receive(&h, &c, a, clock, equal).unwrap();
    assert_eq!(plan.outcome, Outcome::Expired);
}
#[test]
fn old_key_still_obeys_retention() {
    let (h, c, mut a) = (h(), content(), a());
    a.terminal_seq = Some(2);
    let end = a.admitted_at + u64::from(a.retention_days) * DAY;
    for clock in [end - 1, end] {
        let plan = state().receive(&h, &c, a, clock, equal).unwrap();
        assert_eq!(plan.outcome, Outcome::Processed);
    }
    let plan = state().receive(&h, &c, a, end + 1, equal).unwrap();
    assert_eq!(plan.outcome, Outcome::Expired);
    assert!(plan.next.logical.is_empty() && plan.next.replay.is_empty());
}
#[test]
fn checked_sender_deadline_and_replay_horizon_arithmetic() {
    let s = SendIdentity::new([1; 32], [2; 32], 10).unwrap();
    assert!(s.deadline == 10 + DAY);
    assert!(s.may_emit(s.deadline));
    assert!(!s.may_emit(s.deadline + 1));
    assert!(SendIdentity::new([1; 32], [2; 32], u64::MAX).is_err());
    assert!(horizon(u64::MAX).is_err());
}

fn equal(a: &[u8; 48], b: &[u8; 48]) -> bool {
    a == b
} // Public synthetic fingerprints only.
/// D1-opus-01: a new position whose ordinal does not increase is rejected before any
/// expiry branch, so an Expired outcome can never move `processed` backwards.
#[test]
fn expired_entry_never_regresses_the_processed_ordinal() {
    let c = content();
    let mut s = state();
    s.floor = DAY;
    s.processed = pos(10, 8);
    // Horizon (V2-RECV-040), late admission (V2-RECV-039) and old-key retention (V2-RECV-011).
    for (admitted_at, clock, terminal_seq) in [
        (DAY, horizon(h().deadline).unwrap() + 1, None),
        (h().deadline + SKEW + 1, DAY, None),
        (DAY, 31 * DAY + 1, Some(12)),
    ] {
        let mut a = a();
        a.admitted_at = admitted_at;
        a.terminal_seq = terminal_seq;
        for ordinal in [3, 8] {
            a.position = pos(11, ordinal);
            let p = s.receive(&h(), &c, a, clock, equal).unwrap();
            assert!(p.outcome == POLICY);
            assert!(p.next.processed == s.processed);
            assert!(p.next.logical.is_empty() && p.next.replay.is_empty());
        }
        // An increasing ordinal still expires and advances as before.
        a.position = pos(11, 9);
        let p = s.receive(&h(), &c, a, clock, equal).unwrap();
        assert!(p.outcome == Outcome::Expired && p.next.processed == a.position);
    }
}
/// D1-opus-01: relay- or peer-supplied times that overflow are discarded (V2-RECV-039/040)
/// and the receive continues; they are never an error and never store a record.
#[test]
fn relay_and_peer_time_overflow_is_discarded_not_an_error() {
    let mut late = a();
    late.admitted_at = u64::MAX;
    let mut far = h();
    far.deadline = u64::MAX - DAY;
    for (h, a) in [(h(), late), (far, a())] {
        let p = state().receive(&h, &content(), a, DAY, equal).unwrap();
        assert!(p.outcome == Outcome::Expired);
        assert!(p.next.processed == a.position);
        assert!(p.next.logical.is_empty() && p.next.replay.is_empty());
    }
    // The ordinal rule still applies first.
    let mut s = state();
    s.processed = pos(10, 8);
    late.position = pos(11, 3);
    let p = s.receive(&h(), &content(), late, DAY, equal).unwrap();
    assert!(p.outcome == POLICY && p.next.processed == s.processed);
}
/// D2-opus-02: the same verified envelope re-served at a later position is acknowledged
/// (V2-RECV-035/040): Duplicate, `processed` advances, and its replay pair is not added twice.
#[test]
fn duplicate_at_a_later_position_keeps_one_replay_pair() {
    let (h, c) = (h(), content());
    let first = state().receive(&h, &c, a(), DAY, equal).unwrap();
    assert!(first.outcome == Outcome::Processed && first.next.replay.len() == 1);
    let mut later = a();
    later.position = pos(2, 2);
    let p = first.next.receive(&h, &c, later, DAY, equal).unwrap();
    assert!(p.outcome == Outcome::Duplicate);
    assert!(p.next.processed == later.position);
    assert!(p.next.logical.len() == 1 && p.next.replay.len() == 1);
    // A refreshed attempt (new pair) at a later position still records its pair.
    let mut fresh = h;
    fresh.attempt_id = [8; 32];
    later.position = pos(3, 3);
    let q = p.next.receive(&fresh, &c, later, DAY, equal).unwrap();
    assert!(q.outcome == Outcome::Duplicate && q.next.replay.len() == 2);
}
/// CG-ASTRA-01: an impossible count (V2-RECV-024) is rejected inert. At the core's own
/// floor the plan is the unchanged core; past the horizon only expiry moves the floor, and
/// neither `processed` nor the lists change (the expiry branch would advance `processed`).
fn assert_inert(processed: Position, at: Position) {
    let mut s = state();
    s.processed = processed;
    let mut a = a();
    a.position = at;
    for clock in [s.floor, 40 * DAY] {
        let core = s.core();
        let plan = receive(&core, &s, &h(), &content(), a, clock, equal).unwrap();
        assert!(plan.outcome == POLICY && plan.next == expire(&core, clock));
        assert!(plan.add_logical.is_none() && plan.add_replay.is_none());
        let t = s.receive(&h(), &content(), a, clock, equal).unwrap();
        assert!(t.outcome == POLICY && t.next.processed == processed);
        assert!(t.next.logical.is_empty() && t.next.replay.is_empty());
    }
    assert!(expire(&s.core(), s.floor) == s.core());
}
#[test]
fn first_envelope_cannot_outpace_sequence() {
    assert_inert(pos(0, 0), pos(1, 2));
}
#[test]
fn advancing_envelope_cannot_outpace_sequence_delta() {
    // Both positions have ordinal <= seq; only their difference is impossible.
    assert_inert(pos(10, 4), pos(11, 6));
    assert_inert(pos(10, 4), pos(12, 7));
}
#[test]
fn replayed_envelope_cannot_outpace_its_own_sequence() {
    // At or below `processed` (otherwise a Duplicate), the pair alone is impossible.
    assert_inert(pos(10, 4), pos(2, 3));
}
#[test]
fn impossible_processed_core_is_rejected() {
    let mut s = state();
    s.processed = pos(1, 2);
    let result = receive(&s.core(), &s, &h(), &content(), a(), DAY, equal);
    assert!(matches!(result, Err(ReceiveError::Rejected)));
}
/// Positive control: sequence slots spent on markers (seq advances, ordinal does not) and
/// the exact one-to-one bound stay valid.
#[test]
fn advancing_envelope_accepts_sequence_slots_spent_on_markers() {
    let mut s = state();
    s.processed = pos(10, 4);
    for at in [pos(11, 5), pos(12, 6), pos(12, 5), pos(14, 6), pos(20, 5)] {
        let mut a = a();
        a.position = at;
        let plan = receive(&s.core(), &s, &h(), &content(), a, DAY, equal).unwrap();
        assert!(plan.outcome == Outcome::Processed && plan.next.processed == at);
        assert!(plan.add_logical.is_some() && plan.add_replay.is_some());
    }
    let mut a = a();
    a.position = pos(5, 5);
    let first = state().receive(&h(), &content(), a, DAY, equal).unwrap();
    assert!(first.outcome == Outcome::Processed && first.next.processed == pos(5, 5));
}
fn pos(seq: u64, ordinal: u64) -> Position {
    Position { seq, ordinal }
}
/// A lookup backend that fails one lookup (0 logical, 1 replay, 2 payload) with the given
/// cause and knows at most one logical record.
struct Faulty(u8, Option<LogicalRecord>, Fault);
impl Faulty {
    fn check(&self, lookup: u8) -> Result<(), Fault> {
        (self.0 != lookup).then_some(()).ok_or(self.2)
    }
}
impl ReceiveRecords for Faulty {
    fn logical(&self, _: &[u8; 32]) -> Result<Option<LogicalRecord>, Fault> {
        self.check(0).map(|()| self.1.clone())
    }
    fn replay_used(&self, _: &[u8; 32], _: &[u8; 32]) -> Result<bool, Fault> {
        self.check(1).map(|()| false)
    }
    fn payload(&self, _: &[u8; 32]) -> Result<Option<(u16, [u8; 48])>, Fault> {
        self.check(2).map(|()| None)
    }
}
/// Store-history §8.1: a failed lookup makes `receive` fail, never classify.
#[test]
fn a_lookup_fault_is_never_a_classification() {
    let (core, h, c) = (state().core(), h(), content());
    // STORE API freeze §3: the cause is preserved through classify and receive.
    for cause in [Fault::Io, Fault::Corrupt] {
        for lookup in 0..3 {
            let r = receive(&core, &Faulty(lookup, None, cause), &h, &c, a(), DAY, equal);
            assert!(matches!(r, Err(ReceiveError::Fault(f)) if f == cause));
        }
    }
    let p = receive(&core, &Faulty(3, None, Fault::Io), &h, &c, a(), DAY, equal).unwrap();
    assert!(p.outcome == Outcome::Processed && p.next.processed == a().position);
    assert!(p.add_logical.is_some() && p.add_replay.is_some());
    // A Duplicate at a new position looks its pair up before recording it (D2-opus-02).
    let first = state().receive(&h, &c, a(), DAY, equal).unwrap();
    let record = first.next.logical.first().cloned();
    let (fails, works) = (
        Faulty(1, record.clone(), Fault::Io),
        Faulty(3, record.clone(), Fault::Io),
    );
    let mut later = a();
    later.position = pos(2, 2);
    let r = receive(&core, &fails, &h, &c, later, DAY, equal);
    assert!(matches!(r, Err(ReceiveError::Fault(Fault::Io))));
    let p = receive(&core, &works, &h, &c, later, DAY, equal).unwrap();
    assert!(p.outcome == Outcome::Duplicate && p.add_replay.is_some());
    assert!(p.add_logical.is_none() && p.next.processed == later.position);
    // A lookup that returns a record for a different id is corrupt, inside classify.
    let mut other = record.unwrap();
    other.logical_id = [9; 32];
    let wrong = Faulty(3, Some(other), Fault::Io);
    let r = receive(&core, &wrong, &h, &c, later, DAY, equal);
    assert!(matches!(r, Err(ReceiveError::Fault(Fault::Corrupt))));
}
/// STORE API freeze §3: a stored deadline whose horizon overflows is `Fault::Corrupt`.
#[test]
fn an_overflowing_stored_horizon_is_corrupt() {
    let (h, c) = (h(), content());
    let mut s = state().receive(&h, &c, a(), DAY, equal).unwrap().next;
    s.logical[0].deadline = u64::MAX;
    s.replay[0].deadline = u64::MAX;
    assert_eq!(s.logical(&h.logical_id).err(), Some(Fault::Corrupt));
    let used = s.replay_used(&h.key_id, &h.attempt_id);
    assert_eq!(used.err(), Some(Fault::Corrupt));
    assert_eq!(s.payload(&c.payload_id).err(), Some(Fault::Corrupt));
}
/// Store-history §8.1: content rejections are separate from policy rejections, and a policy
/// rejection is decided first.
#[test]
fn rejections_split_into_policy_and_content() {
    for mutation in 0..3 {
        let mut c = content();
        match mutation {
            0 => c.schema = 0x8001,
            1 => c.payload_id = [0; 32],
            _ => c.digest = [0; 48],
        };
        let p = state().receive(&h(), &c, a(), DAY, equal).unwrap();
        assert!(p.outcome == Outcome::Rejected(RejectClass::Content));
        assert!(p.next.processed == state().processed && p.next.logical.is_empty());
        let mut removed = a();
        removed.removed = true;
        let p = state().receive(&h(), &c, removed, DAY, equal).unwrap();
        assert!(p.outcome == POLICY);
    }
}
/// Lookups see only records live under the state's floor. A send raises the floor without
/// erasing, so a record below it can still be in today's lists: it is neither found nor
/// kept, as after an erasing commit.
#[test]
fn records_below_the_floor_are_not_live() {
    let (h, c) = (h(), content());
    let first = state().receive(&h, &c, a(), DAY, equal).unwrap().next;
    assert!(first.logical(&h.logical_id).unwrap().is_some());
    let mut s = first.clone();
    s.floor = horizon(h.deadline).unwrap() + 1;
    assert!(s.logical(&h.logical_id).unwrap().is_none());
    assert!(!s.replay_used(&h.key_id, &h.attempt_id).unwrap());
    assert!(s.payload(&c.payload_id).unwrap().is_none());
    let mut later = h;
    later.deadline = s.floor;
    later.attempt_id = [8; 32];
    let mut at = a();
    at.position = pos(2, 2);
    at.admitted_at = s.floor;
    let p = s.receive(&later, &c, at, s.floor, equal).unwrap();
    assert!(p.outcome == Outcome::Processed);
    assert!(p.next.logical.len() == 1 && p.next.replay.len() == 1);
    assert!(p.next.logical[0].deadline == later.deadline);
}
/// Today's store applies a plan only to the state it was made from.
#[test]
fn a_plan_applies_only_to_its_own_direction() {
    let s = state();
    let p = receive(&s.core(), &s, &h(), &content(), a(), DAY, equal).unwrap();
    let applied = s.apply(&p).unwrap();
    assert!(applied.processed == a().position && applied.floor == DAY);
    assert!(applied.logical.len() == 1 && applied.replay.len() == 1);
    let other = ReceiveState::empty([1; 32], 0x8301).unwrap();
    assert!(other.apply(&p).is_err());
    let mut invalid = state().core();
    invalid.processed = pos(1, 0);
    let r = receive(&invalid, &state(), &h(), &content(), a(), DAY, equal);
    assert!(matches!(r, Err(ReceiveError::Rejected)));
}
