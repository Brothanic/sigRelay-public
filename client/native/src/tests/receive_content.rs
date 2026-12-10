use super::*;

#[test]
fn authentic_non_chat_is_quarantined_without_advancing_receive() {
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let secret = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let header = MessageHeader {
        context: key.context,
        direction: key.direction,
        item: key.item,
        slot: key.slot,
        key_id: key.key_id,
        k_p0: 0,
        k_p1: 0,
        sender_generation: 1,
        logical_id: [4; 32],
        attempt_id: [5; 32],
        deadline: 100 + DAY,
        bucket: 0x8700,
    };
    let envelope = messaging::fixtures::seal_non_chat(&header, &key, &secret, boundary());
    let target = ReceiveTarget {
        key: &key,
        private: &private,
        a: &secret,
        admission: a(1),
    };
    let mut receiver = client();
    let before = receiver.snapshot().unwrap();
    let outcome = Outcome::Rejected(RejectClass::Content);
    let received = receiver.receive(&envelope, target, 100).unwrap();
    assert!(received.outcome == outcome && received.committed);
    assert!(received.history_index.is_none() && received.history_total == 0);

    let after = receiver.snapshot().unwrap();
    assert!(after.revision > before.revision);
    assert!(after.receiver.processed == before.receiver.processed && after.cursor == before.cursor);
    assert!(after.history.is_empty() && after.quarantine.len() == 1);
    let row = &after.quarantine[0];
    assert!(row.position == target.admission.position && row.reason == QuarantineReason::Invalid);
    assert!(row.envelope == envelope);

    let replay = receiver.receive(&envelope, target, 101).unwrap();
    assert!(replay.outcome == outcome && !replay.committed);
    let replayed = receiver.snapshot().unwrap();
    assert!(replayed.revision == after.revision && replayed.quarantine.len() == 1);
}
