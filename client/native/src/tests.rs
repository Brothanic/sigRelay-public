#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic execution and crash fixtures"
)]
use super::*;
use sigrelay_protocol::messaging::{Position, DAY};
use sigrelay_store::{Error as StoreError, InMemory};
#[cfg(not(feature = "proto-fixtures"))]
#[path = "fixtures.rs"]
pub(crate) mod fixture_source;
#[cfg(feature = "proto-fixtures")]
use crate::fixtures as fixture_source;
struct Captured {
    bytes: Vec<Vec<u8>>,
    fail: bool,
}
impl Emitter for Captured {
    fn submit(&mut self, b: &[u8]) -> Result<(), Error> {
        self.bytes.push(b.to_vec());
        if self.fail {
            Err(Error::Unavailable)
        } else {
            Ok(())
        }
    }
}
fn capture() -> Captured {
    Captured {
        bytes: Vec::new(),
        fail: false,
    }
}
struct FaultStore {
    inner: InMemory,
    fail: bool,
}
impl Store for FaultStore {
    fn load(&self) -> Result<Snapshot, StoreError> {
        self.inner.load()
    }
    fn commit(&mut self, r: u64, s: Snapshot) -> Result<u64, StoreError> {
        if self.fail {
            self.fail = false;
            Err(StoreError::Unavailable)
        } else {
            self.inner.commit(r, s)
        }
    }
}
const POLICY: Outcome = Outcome::Rejected(RejectClass::Policy);
fn client() -> Client<FaultStore> {
    Client::new(FaultStore {
        inner: InMemory::new(Snapshot::empty([1; 32], 0x8300).unwrap()).unwrap(),
        fail: false,
    })
    .unwrap()
}
fn a(seq: u64) -> Admission {
    Admission {
        position: Position { seq, ordinal: seq },
        admitted_at: 100,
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
fn target<'a>(key: &'a MessageKey<'a>, a: &'a DirectionSecret) -> SendTarget<'a> {
    SendTarget {
        key,
        a,
        indices: [0, 0],
        sender_generation: 1,
    }
}
#[test]
fn pending_before_emission_exact_retry_refresh_and_deadline() {
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let a = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let mut sender = client();
    let mut sink = capture();
    sender.store.fail = true;
    assert!(sender
        .send("public synthetic text", target(&key, &a), 100, &mut sink)
        .is_err());
    assert!(sink.bytes.is_empty());
    assert!(sender.snapshot().unwrap().pending.is_empty());
    sink.fail = true;
    let sent = sender
        .send("public synthetic text", target(&key, &a), 100, &mut sink)
        .unwrap();
    assert!(!sent.submitted);
    let original = sink.bytes[0].clone();
    let mut sender = Client::new(sender.into_store()).unwrap();
    sink.fail = false;
    assert!(sender
        .retry(&sent.logical_id, || Ok(101), &mut sink)
        .unwrap());
    assert!(sink.bytes[1] == original);
    assert!(sender
        .refresh(&sent.logical_id, target(&key, &a), || Ok(102), &mut sink)
        .unwrap());
    let refreshed = sink.bytes[2].clone();
    assert!(refreshed != original);
    let p = sender.snapshot().unwrap().pending.remove(0);
    assert!(p.attempts.len() == 2 && p.attempts[0] != p.attempts[1]);
    assert!(p.identity.deadline == 100 + DAY);
    assert!(sender
        .retry(&sent.logical_id, || Ok(103), &mut sink)
        .unwrap());
    assert!(sink.bytes[3] == refreshed);
    let before = sink.bytes.len();
    assert!(sender
        .retry(&sent.logical_id, || Ok(101 + DAY), &mut sink)
        .is_err());
    assert!(sink.bytes.len() == before);
    sender.admitted(&sent.logical_id).unwrap();
    assert!(sender
        .retry(&sent.logical_id, || Ok(104), &mut sink)
        .is_err());
}
#[test]
fn processing_commit_before_cursor_and_restart_never_displays_twice() {
    for direction in [0x8300, 0x8301] {
        let private = XWingSecret::generate().unwrap();
        let public = private.public_key().unwrap();
        let asecret = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
        let key = MessageKey {
            context: [1; 32],
            direction,
            item: [2; 48],
            key_id: [3; 32],
            slot: 0,
            public_key: &public,
        };
        let mut sender =
            Client::new(InMemory::new(Snapshot::empty([1; 32], direction).unwrap()).unwrap())
                .unwrap();
        let mut sink = capture();
        let sent = sender
            .send(
                "public synthetic text",
                target(&key, &asecret),
                100,
                &mut sink,
            )
            .unwrap();
        let store = FaultStore {
            inner: InMemory::new(Snapshot::empty([1; 32], direction).unwrap()).unwrap(),
            fail: true,
        };
        let mut receiver = Client::new(store).unwrap();
        let rt = ReceiveTarget {
            key: &key,
            private: &private,
            a: &asecret,
            admission: a(1),
        };
        assert!(receiver.receive(&sink.bytes[0], rt, 101).is_err());
        assert!(receiver.snapshot().unwrap().history.is_empty());
        assert!(receiver.receive(&sink.bytes[0], rt, 101).unwrap().outcome == Outcome::Processed);
        let s = receiver.snapshot().unwrap();
        assert!(
            s.history.len() == 1
                && s.receiver.logical.len() == 1
                && s.cursor.seq == 0
                && s.receiver.processed.seq == 1
                && s.receiver.floor == 101
        );
        // Crash after processing, before the independent cursor commit.
        let mut receiver = Client::new(receiver.into_store()).unwrap();
        let duplicate = receiver.receive(&sink.bytes[0], rt, 101).unwrap();
        assert!(duplicate.outcome == Outcome::Duplicate && !duplicate.committed);
        let replayed = receiver.snapshot().unwrap();
        assert!(replayed.history.len() == 1 && replayed.revision == s.revision);
        receiver.store.fail = true;
        assert!(receiver.advance_cursor().is_err());
        assert!(receiver.snapshot().unwrap().cursor.seq == 0);
        assert!(receiver.advance_cursor().unwrap().unwrap().seq == 1);
        sender
            .refresh(
                &sent.logical_id,
                target(&key, &asecret),
                || Ok(102),
                &mut sink,
            )
            .unwrap();
        let mut rt = rt;
        rt.admission = a(2);
        let deadline = sender.snapshot().unwrap().pending[0].identity.deadline;
        let horizon = sigrelay_protocol::messaging::horizon(deadline).unwrap();
        let duplicate = receiver.receive(&sink.bytes[1], rt, horizon).unwrap();
        assert_eq!(duplicate.outcome, Outcome::Duplicate);
        assert!(receiver.snapshot().unwrap().history.len() == 1);
        receiver.expire(horizon + 1).unwrap();
        let mut receiver = Client::new(receiver.into_store()).unwrap();
        rt.admission = a(3);
        assert!(receiver.receive(&sink.bytes[0], rt, 0).unwrap().outcome == Outcome::Expired);
        assert!(receiver.snapshot().unwrap().history.len() == 1);
    }
}
#[test]
fn generation_two_fixture_login_and_exact_retry() {
    use crate::login::{AttemptBudget, LoginAttempt, LoginEmitter, LoginIdentity};
    use std::sync::atomic::{AtomicU64, Ordering};
    static TICKS: AtomicU64 = AtomicU64::new(0);
    TICKS.store(0, Ordering::SeqCst);
    let budget = AttemptBudget::with_clock(|| Ok(TICKS.load(Ordering::SeqCst))).unwrap();
    use sigrelay_crypto::login::{relay::Challenge, rotation, AuthPin};
    let f = fixture_source::device(100).unwrap();
    let record = &f.public;
    assert!(record.account_id.iter().any(|b| *b != 0) && record.device_ref == record.share.device);
    assert!(record.enabled && record.messaging_participation && record.relationship_control);
    assert!(record.share.generation == 2);
    assert!(rotation::verify(
        &record.rotation_certificate,
        &record.predecessor,
        1,
        boundary()
    )
    .is_ok());
    assert!(rotation::verify(
        &record.rotation_certificate,
        &record.predecessor,
        2,
        boundary()
    )
    .is_err());
    let auth = AuthPin::certified(
        record.auth.device,
        record.auth.keyset_id,
        2,
        record.auth.public_key,
    )
    .unwrap();
    let mut challenge = Challenge::issue(
        &record.share,
        auth,
        Zeroizing::new([8; 32]),
        100,
        boundary(),
    )
    .unwrap();
    let attempt = LoginAttempt::prepare(
        challenge.bytes(),
        LoginIdentity {
            share: &record.share,
            private: &f.share_private,
            auth: &record.auth,
            signer: &f.signer,
        },
        &[8; 32],
        budget,
    )
    .unwrap();
    struct LoginCapture(Vec<Zeroizing<Vec<u8>>>);
    impl LoginEmitter for LoginCapture {
        fn login(&mut self, p: &[u8]) -> Result<(), Error> {
            self.0.push(Zeroizing::new(p.to_vec()));
            Ok(())
        }
    }
    let mut captured = LoginCapture(Vec::new());
    attempt.submit(&mut captured).unwrap();
    attempt.submit(&mut captured).unwrap();
    assert!(messaging::payload_equal(&captured.0[0], &captured.0[1]));
    assert!(challenge
        .verify(&captured.0[0], &[8; 32], 103, boundary())
        .is_ok());
    assert!(challenge
        .verify(&captured.0[1], &[8; 32], 104, boundary())
        .is_err());
    TICKS.store(60_000_000_000, Ordering::SeqCst);
    assert!(attempt.submit(&mut captured).is_err());
    assert!(captured.0.len() == 2); // Expiry must prevent emission, not just report an error.
}
#[test]
fn invalid_and_conflicting_messages_stay_inert_in_quarantine() {
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let asecret = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let mut sender = client();
    let mut sink = capture();
    let sent = sender
        .send("first fixture", target(&key, &asecret), 100, &mut sink)
        .unwrap();
    let mut receiver = client();
    let rt = ReceiveTarget {
        key: &key,
        private: &private,
        a: &asecret,
        admission: a(1),
    };
    assert!(receiver.receive(&sink.bytes[0], rt, 100).unwrap().outcome == Outcome::Processed);
    let state = sender.snapshot().unwrap();
    let pending = &state.pending[0];
    let bad_content = messaging::content(
        &pending.identity.payload_id,
        100,
        "altered fixture",
        boundary(),
    )
    .unwrap();
    let altered = attempt_bytes(
        pending.identity,
        [12; 32],
        &bad_content,
        target(&key, &asecret),
    )
    .unwrap();
    let mut rt = rt;
    rt.admission = a(2);
    assert!(receiver.receive(&altered, rt, 101).unwrap().outcome == Outcome::Conflict);
    let s = receiver.snapshot().unwrap();
    assert!(
        s.history.len() == 1
            && s.quarantine.len() == 1
            && s.receiver.processed.seq == 1
            && s.cursor.seq == 0
    );
    assert!(receiver.receive(&altered, rt, 101).unwrap().outcome == Outcome::Conflict);
    assert!(receiver.snapshot().unwrap().quarantine.len() == 1);
    let mut invalid = sink.bytes[0].clone();
    invalid[16 + 224] ^= 1;
    rt.admission = a(3);
    assert!(receiver.receive(&invalid, rt, 101).unwrap().outcome == POLICY);
    let s = receiver
        .into_store()
        .inner
        .restart()
        .unwrap()
        .load()
        .unwrap();
    assert!(s.history.len() == 1 && s.quarantine.len() == 2 && s.receiver.processed.seq == 1);
    assert!(sender
        .retry(&sent.logical_id, || Ok(101), &mut sink)
        .is_ok());
}
/// D1-opus-01 and D2-opus-02 end to end on today's store: a re-served duplicate is
/// acknowledged, an expired regressed ordinal is held back, and overflowing relay or peer
/// times are discarded. None of them fails the receive commit.
#[test]
fn reserved_duplicate_regressed_ordinal_and_time_overflow_never_wedge_receive() {
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let asecret = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let mut sender = client();
    let mut sink = capture();
    for text in ["first fixture", "second fixture"] {
        sender
            .send(text, target(&key, &asecret), 100, &mut sink)
            .unwrap();
    }
    let at = |seq, ordinal, admitted_at| {
        let mut x = a(seq);
        x.position.ordinal = ordinal;
        x.admitted_at = admitted_at;
        x
    };
    let mut receiver = client();
    let mut rt = ReceiveTarget {
        key: &key,
        private: &private,
        a: &asecret,
        admission: at(1, 1, 100),
    };
    assert!(receiver.receive(&sink.bytes[0], rt, 101).unwrap().outcome == Outcome::Processed);
    // D2-opus-02: the same bytes re-served at a later position.
    rt.admission = at(2, 2, 100);
    assert!(receiver.receive(&sink.bytes[0], rt, 101).unwrap().outcome == Outcome::Duplicate);
    let s = receiver.snapshot().unwrap();
    assert!(s.history.len() == 1 && s.receiver.logical.len() == 1);
    assert!(s.receiver.replay.len() == 1);
    assert!(s.receiver.processed == Position { seq: 2, ordinal: 2 });
    assert!(receiver.advance_cursor().unwrap() == Some(Position { seq: 2, ordinal: 2 }));
    // D1-opus-01: late admission (V2-RECV-039) at a regressed ordinal is held back.
    let deadline = sender.snapshot().unwrap().pending[1].identity.deadline;
    rt.admission = at(3, 1, deadline + sigrelay_protocol::messaging::SKEW + 1);
    assert!(receiver.receive(&sink.bytes[1], rt, 101).unwrap().outcome == POLICY);
    let s = receiver.snapshot().unwrap();
    assert!(s.receiver.processed == Position { seq: 2, ordinal: 2 });
    assert!(s.quarantine.len() == 1 && s.history.len() == 1);
    // Relay-supplied admission time at u64::MAX: discarded, the receive continues.
    rt.admission = at(4, 3, u64::MAX);
    assert!(receiver.receive(&sink.bytes[1], rt, 101).unwrap().outcome == Outcome::Expired);
    assert!(receiver.advance_cursor().unwrap() == Some(Position { seq: 4, ordinal: 3 }));
    // Peer-authenticated deadline whose horizon is not representable: discarded.
    let identity = SendIdentity::new([20; 32], [21; 32], u64::MAX - 2 * DAY).unwrap();
    let content = messaging::content(&identity.payload_id, 100, "far", boundary()).unwrap();
    let far = attempt_bytes(identity, [22; 32], &content, target(&key, &asecret)).unwrap();
    rt.admission = at(5, 4, 100);
    let expired = receiver.receive(&far, rt, 101).unwrap();
    assert!(expired.outcome == Outcome::Expired && expired.committed);
    let s = receiver.snapshot().unwrap();
    assert!(s.history.len() == 1 && s.receiver.logical.len() == 1);
    let replayed = receiver.receive(&far, rt, 102).unwrap();
    assert!(replayed.outcome == Outcome::Expired && !replayed.committed);
    let after = receiver.snapshot().unwrap();
    assert!(after.revision == s.revision && after.receiver.floor == s.receiver.floor);
    assert!(receiver.advance_cursor().unwrap() == Some(Position { seq: 5, ordinal: 4 }));
}
/// Store-history §8.1 open boundary: a local key failure (Operational) says nothing about
/// the envelope. Receive reports Unavailable and records nothing, so a later retry with the
/// right key still processes the entry.
#[test]
fn local_key_failure_records_nothing() {
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let asecret = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let mut sender = client();
    let mut sink = capture();
    sender
        .send("fixture", target(&key, &asecret), 100, &mut sink)
        .unwrap();
    let wrong = XWingSecret::generate().unwrap();
    let mut receiver = client();
    let mut rt = ReceiveTarget {
        key: &key,
        private: &wrong,
        a: &asecret,
        admission: a(1),
    };
    assert!(matches!(
        receiver.receive(&sink.bytes[0], rt, 101),
        Err(Error::Unavailable)
    ));
    let s = receiver.snapshot().unwrap();
    assert!(s.quarantine.is_empty() && s.history.is_empty() && s.revision == 0);
    rt.private = &private;
    assert!(receiver.receive(&sink.bytes[0], rt, 101).unwrap().outcome == Outcome::Processed);
}
#[test]
fn send_rejects_cross_direction_store_target() {
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let a = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [2; 32],
        direction: 0x8301,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let mut sender = client();
    let mut sink = capture();
    assert!(sender
        .send("fixture", target(&key, &a), 100, &mut sink)
        .is_err());
    assert!(sink.bytes.is_empty());
    assert!(sender.snapshot().unwrap().pending.is_empty());
}

mod invitations;
mod receive_content;
