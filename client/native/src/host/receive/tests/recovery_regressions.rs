use super::*;

#[test]
fn fetch_try_later_retains_authentication_and_allows_another_fetch() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
    h.execute(Command::Send("synthetic text")).unwrap();
    h.port.fetch_refusal = true;
    assert!(matches!(h.execute(Command::Fetch), Err(E::Unavailable)));
    assert_eq!(flags(&h.execute(Command::Status).unwrap()), 65);
    let message = h.execute(Command::Fetch).unwrap();
    assert!(message.get(64..) == Some(b"synthetic text"));
}

struct RefuseRemoval {
    inner: sigrelay_store::InMemory,
    blocked: bool,
}

impl Store for RefuseRemoval {
    fn load(&self) -> Result<sigrelay_store::Snapshot, StoreError> {
        self.inner.load()
    }

    fn commit(&mut self, revision: u64, next: sigrelay_store::Snapshot) -> Result<u64, StoreError> {
        if self.blocked && next.pending.is_empty() && !self.load()?.pending.is_empty() {
            return Err(StoreError::StorageFull);
        }
        self.inner.commit(revision, next)
    }
}

fn blocked_removal(inner: sigrelay_store::InMemory) -> RefuseRemoval {
    RefuseRemoval {
        inner,
        blocked: true,
    }
}

fn flags(event: &[u8]) -> u32 {
    u32::from_le_bytes(event.get(60..64).unwrap().try_into().unwrap())
}

#[test]
fn admission_is_not_published_until_it_survives_reopen() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, blocked_removal).unwrap();
    let send = h.execute(Command::Send("synthetic text")).unwrap();
    let id = send.get(8..40).unwrap().try_into().unwrap();
    let before_cleanup = h.sender.store.inner.restart().unwrap();
    // Both early and late reopen see only a send whose result was not published.
    for (clock, outcome) in [(100, 1u32), (86_400_101, 9)] {
        let mut reopened =
            reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
        reopened.sender = Client::new(before_cleanup.restart().unwrap()).unwrap();
        reopened.clock = if clock == 100 {
            || Ok(100)
        } else {
            || Ok(86_400_101)
        };
        let pending = reopened.execute(Command::Pending(0)).unwrap();
        assert!(pending.get(4..8) == Some(outcome.to_le_bytes().as_slice()));
        assert!(send.get(4..8) == Some(1u32.to_le_bytes().as_slice()));
        assert_ne!(flags(&send) & event::UNCONFIRMED, 0);
    }

    h.sender.store.blocked = false;
    let admission = h.execute(Command::Retry(&id)).unwrap();
    assert!(admission.get(4..8) == Some(2u32.to_le_bytes().as_slice()));
    assert_eq!(slot(&admission, 40), 1);
    assert_eq!(slot(&admission, 48), 1);
    assert_eq!(h.port.submits, 1);

    let mut reopened =
        reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
    reopened.sender = Client::new(h.sender.store.inner.restart().unwrap()).unwrap();
    reopened.clock = || Ok(86_400_101);
    assert_eq!(slot(&reopened.execute(Command::Pending(0)).unwrap(), 48), 0);
}

#[test]
fn a_second_failed_cleanup_keeps_the_first_admission_receipt() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, blocked_removal).unwrap();
    let first = h.execute(Command::Send("first synthetic send")).unwrap();
    let first_id = first.get(8..40).unwrap().try_into().unwrap();
    assert_ne!(flags(&first) & event::UNCONFIRMED, 0);

    // An unrelated operation settles the first cleanup without taking the receipt.
    h.sender.store.blocked = false;
    h.execute(Command::Fetch).unwrap();
    h.sender.store.blocked = true;
    let second = h.execute(Command::Send("second synthetic send")).unwrap();
    let second_id = second.get(8..40).unwrap().try_into().unwrap();
    assert_ne!(flags(&second) & event::UNCONFIRMED, 0);

    h.sender.store.blocked = false;
    for (id, seq) in [(first_id, 1), (second_id, 2)] {
        let receipt = h.execute(Command::Retry(&id)).unwrap();
        assert!(receipt.get(4..8) == Some(2u32.to_le_bytes().as_slice()));
        assert_eq!(slot(&receipt, 40), seq);
    }
    assert_eq!(h.port.submits, 2);
}

#[test]
fn account_is_unsettled_after_barrier_if_removal_is_still_owed() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, blocked_removal).unwrap();
    h.execute(Command::Send("synthetic text")).unwrap();
    for command in [Command::Cancel, Command::Status, Command::Pending(0)] {
        let result = h.execute(command).unwrap();
        assert_eq!(flags(&result) & event::SETTLED, 0);
    }
    h.sender.store.blocked = false;
    h.execute(Command::Reconnect).unwrap();
    h.authenticated = true; // This reference fixture bypasses TLS Login.
    h.execute(Command::Fetch).unwrap();
    assert_ne!(
        flags(&h.execute(Command::Status).unwrap()) & event::SETTLED,
        0
    );
}

#[test]
fn full_quarantine_holds_new_refusal_and_keeps_committed_page_prefix() {
    use sigrelay_store::{Quarantine, QuarantineReason};
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
    let mut seed = h.receiver.snapshot().unwrap();
    seed.quarantine.extend((10..265).map(|seq| Quarantine {
        position: Position { seq, ordinal: seq },
        reason: QuarantineReason::Invalid,
        envelope: vec![1],
    }));
    h.receiver = Client::new(sigrelay_store::InMemory::new(seed).unwrap()).unwrap();
    h.execute(Command::Send("fills last quarantine slot"))
        .unwrap();
    h.port.rewrite_fetch = Some(Box::new(forge_last_envelope));
    let recorded = h.execute(Command::Fetch).unwrap();
    assert_eq!(flags(&recorded) & (1 << 4), 0);
    assert_eq!(h.receiver.snapshot().unwrap().quarantine.len(), 256);

    let revision = h.receiver.snapshot().unwrap().revision;
    h.port.rewrite_fetch = Some(Box::new(forge_last_envelope));
    let repeated = h.execute(Command::Fetch).unwrap();
    assert!(recorded == repeated);
    assert_eq!(h.receiver.snapshot().unwrap().revision, revision);

    let prior_evidence = h.receiver.snapshot().unwrap().quarantine;
    // The first entry is now processable. The second has no quarantine slot.
    h.execute(Command::Send("distinct refusal")).unwrap();
    h.port.rewrite_fetch = Some(Box::new(forge_last_envelope));
    let prefix = h.execute(Command::Fetch).unwrap();
    assert!(prefix.get(64..) == Some(b"fills last quarantine slot"));
    let held = h.execute(Command::Next).unwrap();
    assert!(held.get(2..4) == Some(4u16.to_le_bytes().as_slice()));
    assert!(held.get(4..8) == Some(5u32.to_le_bytes().as_slice()));
    assert_ne!(flags(&held) & (1 << 4), 0);
    assert_eq!(slot(&held, 40), 2);
    assert_eq!(held.len(), 64);
    let state = h.receiver.snapshot().unwrap();
    assert_eq!(state.cursor.seq, 1);
    assert_eq!(state.history.len(), 1);
    assert_eq!(state.quarantine.len(), 256);
    for (new, old) in state.quarantine.iter().zip(&prior_evidence) {
        assert!(new.position == old.position && new.reason == old.reason);
        assert!(new.envelope == old.envelope);
    }
    assert!(h.execute(Command::History(0)).unwrap() == prefix);
}
