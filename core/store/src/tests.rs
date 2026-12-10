#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic storage fixtures"
)]
use super::memory::InMemory;
use super::*;
/// Its case generators also drive the receive-log differential (`receive_log::tests`).
pub(crate) mod differential;
mod eae73ef9;
#[test]
fn versioned_snapshot_roundtrip_truncation_and_unknown_version() {
    let s = Snapshot::empty([1; 32], 0x8300).unwrap();
    let encoded = encode(&s).unwrap();
    let decoded = decode(&encoded).unwrap();
    assert!(encode(&decoded).unwrap().as_slice() == encoded.as_slice());
    for n in 0..encoded.len() {
        assert!(decode(&encoded[..n]).is_err());
    }
    let mut bad = encoded.clone();
    bad[9] = 2;
    assert!(decode(&bad).is_err());
    let mut trailing = encoded.clone();
    trailing.push(0);
    assert!(decode(&trailing).is_err());
    let mut other = encoded.clone();
    other[18] ^= 1;
    assert!(decode(&other).is_err());
}
#[test]
fn atomic_failure_stale_writes_and_floor_rollback() {
    let s = Snapshot::empty([1; 32], 0x8300).unwrap();
    let mut store = InMemory::new(s).unwrap();
    let mut next = store.load().unwrap();
    next.receiver.floor = 100;
    store.fail_next_commit();
    assert!(store.commit(0, next.clone()) == Err(Error::Unavailable));
    assert!(store.load().unwrap().receiver.floor == 0);
    assert!(store.commit(0, next.clone()).unwrap() == 1);
    assert!(store.commit(0, next) == Err(Error::Stale));
    let mut restarted = store.restart().unwrap();
    assert!(restarted.load().unwrap().receiver.floor == 100);
    let mut rollback = restarted.load().unwrap();
    rollback.receiver.floor = 99;
    assert!(restarted.commit(1, rollback) == Err(Error::Rejected));
    let mut s = restarted.load().unwrap();
    s.cursor.seq = 1;
    assert!(restarted.commit(1, s) == Err(Error::Rejected));
}
#[test]
fn counts_and_duplicate_replay_records_reject() {
    let s = Snapshot::empty([1; 32], 0x8300).unwrap();
    let mut encoded = encode(&s).unwrap();
    // Magic8 version2 tuple8 environment32 revision8 context32 direction2 floor8 positions32.
    let count = 132;
    encoded[count..count + 4].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(decode(&encoded).is_err());
    let mut s = s;
    s.receiver.replay = vec![
        sigrelay_protocol::messaging::ReplayRecord {
            key_id: [2; 32],
            attempt_id: [3; 32],
            deadline: 1
        };
        2
    ];
    assert!(encode(&s).is_err());
}
/// CG-ASTRA-03: `Reader::count`'s two bounds, each violated alone (max 2, width 3).
#[test]
fn snapshot_count_enforces_record_limit_independently() {
    use crate::reader::Reader;
    let mut exact = [0; 10];
    exact[..4].copy_from_slice(&2u32.to_be_bytes());
    assert!(Reader::new(&exact).count(2, 3) == Ok(2));
    // Nine remaining bytes hold three records; only the limit rejects.
    let mut over = [0; 13];
    over[..4].copy_from_slice(&3u32.to_be_bytes());
    assert!(Reader::new(&over).count(2, 3) == Err(Error::Rejected));
}
#[test]
fn snapshot_count_enforces_remaining_bytes_independently() {
    use crate::reader::Reader;
    // Count 2 is within the limit; five remaining bytes cannot hold two records.
    let mut short = [0; 9];
    short[..4].copy_from_slice(&2u32.to_be_bytes());
    assert!(Reader::new(&short).count(2, 3) == Err(Error::Rejected));
}
fn at(seq: u64, ordinal: u64) -> sigrelay_protocol::messaging::Position {
    sigrelay_protocol::messaging::Position { seq, ordinal }
}
/// CG-ASTRA-01 (V2-RECV-024): persisted positions obey the envelope count.
#[test]
fn snapshot_rejects_impossible_processed_pair() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    // Cursor equals processed, so only the pair itself is impossible.
    s.receiver.processed = at(1, 2);
    s.cursor = s.receiver.processed;
    assert!(s.validate() == Err(Error::Rejected));
}
#[test]
fn snapshot_decode_rejects_impossible_processed_position() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    s.receiver.processed = at(1, 1);
    let mut encoded = encode(&s).unwrap();
    // The processed ordinal follows the 100-byte header and 8-byte processed sequence.
    encoded[108..116].copy_from_slice(&2u64.to_be_bytes());
    assert!(matches!(decode(&encoded), Err(Error::Rejected)));
}
#[test]
fn snapshot_rejects_impossible_cursor_to_processed_delta() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    s.cursor = at(10, 4);
    s.receiver.processed = at(11, 6);
    assert!(matches!(s.validate(), Err(Error::Rejected)));
}
#[test]
fn snapshot_successor_rejects_impossible_processed_delta() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    s.receiver.processed = at(10, 4);
    let mut store = InMemory::new(s).unwrap();
    let mut next = store.load().unwrap();
    // Valid alone (cursor (0,0) to (11,6)); only the move from (10,4) is impossible.
    next.receiver.processed = at(11, 6);
    assert!(next.validate().is_ok());
    assert!(matches!(store.commit(0, next), Err(Error::Rejected)));
    let restored = store.restart().unwrap().load().unwrap();
    assert!(restored.receiver.processed == at(10, 4));
    assert!(restored.revision == 0);
}
#[test]
fn snapshot_successor_accepts_markers_between_envelopes() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    s.receiver.processed = at(10, 4);
    s.cursor = s.receiver.processed;
    let mut next = s.clone();
    next.receiver.processed = at(14, 6);
    next.cursor = at(12, 4);
    assert!(validate_successor(&s, &next).is_ok());
    assert!(decode(&encode(&next).unwrap()).is_ok());
}
/// CF-ASTRA-01: from cursor (8,3) and processed (10,4), each field may advance legally on its
/// own while the new cursor contradicts the old processed position. Every case is a valid
/// snapshot with legal per-field deltas, so only the cross check decides.
#[test]
fn snapshot_successor_cursor_agrees_with_previous_processed() {
    use sigrelay_protocol::messaging::Position;
    let mut old = Snapshot::empty([1; 32], 0x8300).unwrap();
    old.cursor = at(8, 3);
    old.receiver.processed = at(10, 4);
    let cases = [
        // Two envelopes claimed in the one slot after (10,4).
        (at(11, 6), at(13, 7), false),
        // Equal seq, other ordinal than the old processed position.
        (at(10, 3), at(14, 7), false),
        (at(10, 5), at(13, 7), false),
        // Controls: leading after a marker-free step, equal, and lagging behind (10,4).
        (at(11, 5), at(13, 7), true),
        (at(10, 4), at(13, 7), true),
        (at(9, 4), at(13, 7), true),
        (at(9, 3), at(13, 7), true),
    ];
    // A legal step, stated without the store's helpers: no field decreases and the
    // ordinal increase does not exceed the seq increase.
    let step = |a: Position, b: Position| {
        b.seq >= a.seq && b.ordinal >= a.ordinal && b.ordinal - a.ordinal <= b.seq - a.seq
    };
    for (cursor, processed, valid) in cases {
        let mut next = old.clone();
        next.cursor = cursor;
        next.receiver.processed = processed;
        assert!(next.validate().is_ok());
        assert!(step(old.cursor, cursor) && step(old.receiver.processed, processed));
        assert!(validate_successor(&old, &next).is_ok() == valid);
    }
    let mut store = InMemory::new(old).unwrap();
    let mut next = store.load().unwrap();
    next.cursor = at(11, 6);
    next.receiver.processed = at(13, 7);
    assert!(matches!(store.commit(0, next), Err(Error::Rejected)));
    let restored = store.restart().unwrap().load().unwrap();
    assert!(restored.cursor == at(8, 3) && restored.receiver.processed == at(10, 4));
}
/// A quarantine row records the relay-claimed position of a refused entry, which may be
/// the impossible one; persisting it must not fail the refusal's commit.
#[test]
fn snapshot_keeps_refused_entry_at_impossible_position() {
    // Ordinal above seq, and a present zero ordinal (RECV unit 2, V2-RECV-024/029).
    for position in [at(1, 2), at(1, 0)] {
        let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
        s.quarantine.push(Quarantine {
            position,
            reason: QuarantineReason::Invalid,
            envelope: vec![1],
        });
        let decoded = decode(&encode(&s).unwrap()).unwrap();
        assert!(decoded.quarantine[0].position == position);
    }
}
/// RECV unit 2 (R2P2-SOL-02, -05): seq 0 is never a relay position, and only an Invalid
/// row may carry a present zero ordinal. Writing and reading refuse separately: the
/// read side sees rows whose bytes were changed after a valid write.
#[test]
fn snapshot_refuses_zero_seq_and_a_conflict_at_zero_ordinal_on_both_sides() {
    let with = |position, reason| {
        let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
        s.quarantine.push(Quarantine {
            position,
            reason,
            envelope: vec![1],
        });
        s
    };
    let invalid = QuarantineReason::Invalid;
    let conflict = QuarantineReason::Conflict;
    // Encode side.
    assert!(encode(&with(at(0, 1), invalid)).is_err());
    assert!(encode(&with(at(1, 0), conflict)).is_err());
    assert!(encode(&with(at(1, 1), conflict)).is_ok());
    // Decode side: the quarantine row is last, seq 8, ordinal 8, reason 2, blob 4 + 1.
    let row = |position, reason| {
        let bytes = encode(&with(position, reason)).unwrap().to_vec();
        let start = bytes.len() - 23;
        (bytes, start)
    };
    let (mut bytes, start) = row(at(1, 1), invalid);
    assert!(decode(&bytes).is_ok());
    assert_eq!(bytes[start..start + 8], 1u64.to_be_bytes());
    bytes[start..start + 8].fill(0);
    assert!(decode(&bytes).is_err());
    let (mut bytes, start) = row(at(1, 0), invalid);
    assert!(decode(&bytes).is_ok());
    assert_eq!(bytes[start + 16..start + 18], 1u16.to_be_bytes());
    bytes[start + 16..start + 18].copy_from_slice(&2u16.to_be_bytes());
    assert!(decode(&bytes).is_err());
}
#[test]
fn records_cannot_be_erased_before_horizon_and_floor_commit() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    s.receiver
        .logical
        .push(sigrelay_protocol::messaging::LogicalRecord {
            logical_id: [2; 32],
            payload_id: [3; 32],
            schema: 0x8000,
            payload_digest: [4; 48],
            deadline: 1,
        });
    let mut store = InMemory::new(s).unwrap();
    let mut early = store.load().unwrap();
    early.receiver.logical.clear();
    assert!(store.commit(0, early) == Err(Error::Rejected));
    let mut next = store.load().unwrap();
    next.receiver = next
        .receiver
        .expire(sigrelay_protocol::messaging::horizon(1).unwrap() + 1)
        .unwrap();
    assert!(store.commit(0, next).is_ok());
    let s = store.restart().unwrap().load().unwrap();
    assert!(s.receiver.logical.is_empty());
    assert!(s.receiver.floor > sigrelay_protocol::messaging::horizon(1).unwrap());
}
#[test]
#[ignore = "registered Long persisted-state mutation and over-cap corpus"]
fn snapshot_decoder_mutation_long() {
    let s = Snapshot::empty([1; 32], 0x8300).unwrap();
    let bytes = encode(&s).unwrap();
    for i in 0..bytes.len() {
        for value in [0, 1, 127, 255] {
            let mut bad = bytes.clone();
            bad[i] = value;
            if let Ok(s) = decode(&bad) {
                assert!(encode(&s).unwrap().as_slice() == bad.as_slice());
            }
        }
    }
    assert!(decode(&vec![0; 64 * 1024 * 1024 + 1]).is_err());
}
#[test]
fn independent_first_version_empty_fixture() {
    use sigrelay_wire::SelectedWireProfile as P;
    let line = include_str!("../../../test-vectors/store-v1.tsv")
        .lines()
        .find(|l| l.starts_with(P::NAME))
        .unwrap();
    let fixture: Vec<u8> = line
        .split('\t')
        .nth(1)
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect();
    let s = Snapshot::empty([1; 32], 0x8300).unwrap();
    assert!(encode(&s).unwrap().as_slice() == fixture);
    assert!(decode(&fixture).is_ok());
}

#[test]
fn independent_populated_version_one_fixture() {
    use sigrelay_wire::SelectedWireProfile as P;
    let name = format!("{}_populated", P::NAME);
    let line = include_str!("../../../test-vectors/store-v1.tsv")
        .lines()
        .find(|l| l.split('\t').next() == Some(name.as_str()))
        .unwrap();
    let fixture: Vec<u8> = line
        .split('\t')
        .nth(1)
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect();
    let s = decode(&fixture).unwrap();
    assert!(s.revision == 17 && s.receiver.context == [1; 32] && s.receiver.direction == 0x8300);
    assert!(
        s.receiver.floor == 100
            && s.receiver.processed.seq == 7
            && s.receiver.processed.ordinal == 6
    );
    assert!(s.cursor.seq == 5 && s.cursor.ordinal == 4);
    assert!(s.receiver.logical.len() == 1 && s.receiver.replay.len() == 1);
    let l = &s.receiver.logical[0];
    assert!(
        l.logical_id == [2; 32]
            && l.payload_id == [3; 32]
            && l.schema == 0x8000
            && l.payload_digest == [4; 48]
            && l.deadline == 1000
    );
    let r = &s.receiver.replay[0];
    assert!(r.key_id == [5; 32] && r.attempt_id == [6; 32] && r.deadline == 1000);
    assert!(s.pending.len() == 1 && s.history.len() == 1 && s.quarantine.len() == 1);
    let p = &s.pending[0];
    assert!(
        p.identity.logical_id == [7; 32]
            && p.identity.payload_id == [8; 32]
            && p.identity.deadline == 2000
    );
    assert!(
        p.attempts == vec![[16; 32], [13; 32]]
            && p.content.len() == 332
            && p.envelope.len() == 1760
    );
    let h = &s.history[0];
    assert!(
        h.payload_id == [3; 32]
            && h.schema == 0x8000
            && h.text.as_slice() == b"public history fixture"
    );
    let q = &s.quarantine[0];
    assert!(
        q.position.seq == 9
            && q.position.ordinal == 8
            && q.reason == QuarantineReason::Conflict
            && q.envelope == b"malformed public envelope"
    );
    assert!(encode(&s).unwrap().as_slice() == fixture);
    for end in 0..fixture.len() {
        assert!(decode(&fixture[..end]).is_err());
    }
}

// Capacity assertions are allocation evidence, not a process-memory inspection
// proof. Other copies (including caller/UI snapshots) are outside this claim.
#[test]
fn snapshot_plaintext_is_sized_before_copying_all_record_kinds() {
    use sigrelay_wire::SelectedWireProfile as P;
    let name = format!("{}_populated", P::NAME);
    let line = include_str!("../../../test-vectors/store-v1.tsv")
        .lines()
        .find(|l| l.split('\t').next() == Some(name.as_str()))
        .unwrap();
    let fixture: Vec<u8> = line
        .split('\t')
        .nth(1)
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect();
    let mut s = decode(&fixture).unwrap();
    // The populated fixture includes logical/replay records, pending content,
    // multiple attempts, history, and quarantine. Vary the variable-size fields.
    for size in [1, 31, 256, 4097, 16384] {
        s.history[0].text = Zeroizing::new(vec![b'x'; size]);
        s.quarantine[0].envelope = vec![0; size];
        let bytes = encode(&s).unwrap();
        assert_eq!(bytes.capacity(), bytes.len());
        assert!(encode(&decode(&bytes).unwrap()).unwrap().as_slice() == bytes.as_slice());
    }
    let empty = encode(&Snapshot::empty([1; 32], 0x8300).unwrap()).unwrap();
    assert_eq!(empty.capacity(), empty.len());
}

#[test]
#[ignore = "registered Long snapshot exact allocation cap"]
fn snapshot_plaintext_exact_cap_and_over_cap() {
    let mut s = Snapshot::empty([1; 32], 0x8300).unwrap();
    let cap = 64 * 1024 * 1024;
    let mut remaining = cap - encode(&s).unwrap().len();
    let mut index = 1u32;
    while remaining > 0 {
        let mut n = 16384.min(remaining - 38);
        if remaining > n + 38 && remaining - n - 38 < 39 {
            n -= 39;
        }
        let mut id = [0; 32];
        id[..4].copy_from_slice(&index.to_be_bytes());
        s.history.push(History {
            payload_id: id,
            schema: 0x8000,
            text: Zeroizing::new(vec![b'x'; n]),
        });
        remaining -= n + 38;
        index += 1;
    }
    let bytes = encode(&s).unwrap();
    assert_eq!(bytes.len(), cap);
    assert_eq!(bytes.capacity(), bytes.len());
    drop(bytes);
    s.history.last_mut().unwrap().text.push(b'x');
    assert!(s.validate().is_ok());
    assert!(encode(&s).is_err());
}
/// D1-opus-01 and D2-opus-02: a receive plan is always a valid successor on today's store,
/// so neither a re-served duplicate nor an expired regressed ordinal wedges the commit.
#[test]
fn receive_plans_commit_as_valid_successors() {
    use sigrelay_protocol::messaging::{Admission, AuthenticatedContent, Outcome, Position};
    use sigrelay_protocol::messaging::{RejectClass, DAY, SKEW};
    let h = MessageHeader {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        slot: 0,
        key_id: [3; 32],
        k_p0: 0,
        k_p1: 0,
        sender_generation: 1,
        logical_id: [4; 32],
        attempt_id: [5; 32],
        deadline: 2 * DAY,
        bucket: 0x8700,
    };
    let c = AuthenticatedContent {
        payload_id: [6; 32],
        schema: 0x8000,
        digest: [7; 48],
    };
    let at = |seq, ordinal, admitted_at| Admission {
        position: Position { seq, ordinal },
        admitted_at,
        retention_days: 30,
        required_k: [0, 0],
        sender_generation: 1,
        key_release_index: 0,
        recipient_side: 0x8201,
        terminal_seq: None,
        entitled: true,
        removed: false,
    };
    fn eq(x: &[u8; 48], y: &[u8; 48]) -> bool {
        x == y
    }
    let pos = |seq, ordinal| Position { seq, ordinal };
    let mut store = InMemory::new(Snapshot::empty([1; 32], 0x8300).unwrap()).unwrap();
    let mut receive = |a: Admission| {
        let old = store.load().unwrap();
        let plan = old.receiver.receive(&h, &c, a, DAY, eq).unwrap();
        let mut next = old.clone();
        next.receiver = plan.next;
        assert!(validate_successor(&old, &next).is_ok());
        store.commit(old.revision, next).unwrap();
        let mut s = store.load().unwrap();
        s.cursor = s.receiver.processed;
        let revision = s.revision;
        store.commit(revision, s).unwrap();
        (plan.outcome, store.load().unwrap())
    };
    let (o, s) = receive(at(10, 8, DAY));
    assert!(o == Outcome::Processed && s.receiver.replay.len() == 1);
    let (o, s) = receive(at(12, 9, DAY));
    assert!(o == Outcome::Duplicate && s.receiver.replay.len() == 1);
    assert!(s.cursor == pos(12, 9));
    let (o, s) = receive(at(13, 3, h.deadline + SKEW + 1));
    assert!(o == Outcome::Rejected(RejectClass::Policy));
    assert!(s.cursor == pos(12, 9));
    let (o, s) = receive(at(14, 10, u64::MAX));
    assert!(o == Outcome::Expired && s.cursor == pos(14, 10));
}
