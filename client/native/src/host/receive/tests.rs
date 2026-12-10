#![allow(
    clippy::unwrap_used,
    reason = "public synthetic fixtures; assertions do not print message operands"
)]
use super::*;

mod abi_faults;
mod page_validation;
#[cfg(feature = "proto-network")]
#[test]
fn fixture_counts_receive_commit_before_event_drain_and_failed_cursor_commit() {
    use crate::benchmark::Observed;
    use sigrelay_store::{InMemory, Snapshot};
    let mut h = reference_fixture::memory::sender().unwrap();
    h.execute(Command::Send("synthetic counter fixture"))
        .unwrap();
    let (request, scope) = issued(&h, 0, page::PAGE_POSITIONS);
    let authority = h.receive_authority().unwrap();
    let response = h
        .port
        .exchange(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    h.process_page(intake(&response, scope, authority)).unwrap();
    assert!(h.receive_totals() == [1, 0, 0, 0, 0]);
    assert!(!h.events.is_empty());
    let replacement = InMemory::new(Snapshot::empty([5; 32], 0x8300).unwrap()).unwrap();
    let old = std::mem::replace(&mut h.receiver, Client::new(replacement).unwrap());
    let mut store = old.into_store();
    store.fail_next_commit();
    h.receiver = Client::new(store).unwrap();
    // The empty page processes nothing but still owes the cursor commit, which fails.
    let empty = empty_page_more(
        &h.config.queue,
        &Request::decode(MESSAGES, &request).unwrap(),
        false,
    );
    assert!(h.commit_page(intake(&empty, scope, authority)).is_err());
    assert!(h.events.is_empty());
    assert!(h.receive_totals() == [1, 0, 0, 0, 0]);
    h.process_page(intake(&response, scope, authority)).unwrap();
    assert!(h.receive_totals() == [1, 1, 0, 0, 0]);
}

/// Byte ranges of the container entries of a complete SRBE container.
fn entry_ranges(bytes: &[u8]) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    let mut at = 92usize;
    while at < bytes.len() {
        let len = u32::from_be_bytes(array(bytes, at).unwrap()) as usize;
        let start = at.checked_add(4).unwrap();
        let end = start.checked_add(len).unwrap();
        ranges.push(start..end);
        at = end;
    }
    ranges
}
/// Recompute an authenticated object's final digest over its preceding octets.
fn reseal(object: &mut [u8]) {
    use sha2::{Digest, Sha384};
    let end = object.len().checked_sub(48).unwrap();
    let (prefix, digest) = object.split_at_mut(end);
    digest.copy_from_slice(&Sha384::digest(prefix));
}
/// Forge the page's last envelope so that it is structurally and digest valid but
/// fails authentication: an entry-local refusal, not a whole-page refusal.
fn forge_last_envelope(mut bytes: Vec<u8>) -> Vec<u8> {
    let last = entry_ranges(&bytes).pop().unwrap();
    let envelope = bytes.get_mut(last).unwrap();
    let tag = envelope.len().checked_sub(49).unwrap();
    *envelope.get_mut(tag).unwrap() ^= 1;
    reseal(envelope);
    bytes
}
/// An issued FETCH request and its intake scope, exactly as the host forms them.
fn issued<T: Port, S: Store>(h: &NativeHost<T, S>, after: u64, limit: u16) -> (Vec<u8>, Scope) {
    let fetch = h.fetch_object(after, limit).unwrap();
    let bytes = request(Operation::Fetch, &[&fetch]).unwrap();
    let decoded = Request::decode(MESSAGES, &bytes).unwrap();
    let scope =
        Scope::from_request(&decoded, h.receive_authority().unwrap(), Purpose::Intake).unwrap();
    (bytes, scope)
}
fn intake(response: &Response, scope: Scope, authority: page::Authority) -> IntakePage<'_> {
    page::validate(response, scope, authority)
        .unwrap()
        .into_intake()
        .unwrap()
}
/// A header-only established page answering `req` (V2-RECV-029: first_seq and count zero).
fn empty_page_more(queue: &[u8; 32], req: &Request<'_>, more: bool) -> Response {
    let mut header = P::TUPLE.to_vec();
    header.extend(queue);
    header.extend(0u64.to_be_bytes());
    header.extend(0u16.to_be_bytes());
    header.extend(if more { 2u16 } else { 1u16 }.to_be_bytes());
    let header = object(Kind::PageHeader, &header).unwrap();
    let bytes = container(Kind::RelayResponse, req.id, 0x9200, &[&header]).unwrap();
    Response::decode(req, bytes).unwrap()
}

#[test]
fn idle_fetch_does_not_commit_a_new_revision() {
    let mut h = reference_fixture::memory::sender().unwrap();
    let revision = h.receiver.snapshot().unwrap().revision;
    h.execute(Command::Fetch).unwrap();
    assert_eq!(h.receiver.snapshot().unwrap().revision, revision);
}

#[test]
fn failed_second_receive_discards_page_events_preserves_history_and_keeps_cursor() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let mut h = reference_fixture::memory::sender().unwrap();
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    CALLS.store(0, Ordering::Relaxed);
    h.clock = || match CALLS.fetch_add(1, Ordering::Relaxed) {
        1 => Err(E::Unavailable),
        _ => Ok(100),
    };
    assert!(matches!(h.execute(Command::Fetch), Err(E::Unavailable)));
    let state = h.receiver.snapshot().unwrap();
    assert_eq!(state.cursor.seq, 0);
    assert_eq!(state.history.len(), 1);
    assert!(h.events.is_empty());
    h.clock = || Ok(100);
    assert!(h.execute(Command::Fetch).is_ok());
    assert_eq!(h.receiver.snapshot().unwrap().cursor.seq, 2);
}

#[test]
fn expired_row_survives_next_send_below_capacity() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.port.0.memory.lock().unwrap().current_indices = [1, 1];
    let first = h.execute(Command::Send("first synthetic send")).unwrap();
    let id = first.get(8..40).unwrap().try_into().unwrap();
    h.clock = || Ok(86_400_101);
    let expired = h.execute(Command::Pending(0)).unwrap();
    assert!(expired.get(4..8) == Some(9u32.to_le_bytes().as_slice()));

    h.execute(Command::Send("next synthetic send")).unwrap();
    let retry = h.execute(Command::Retry(&id)).unwrap();
    assert!(retry.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    let row = h.execute(Command::Pending(0)).unwrap();
    assert!(row.get(8..40) == Some(id.as_slice()));
    assert!(row.get(64..) == Some(b"first synthetic send".as_slice()));
}

#[test]
fn refresh_and_retry_report_existing_expiry() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.port.0.memory.lock().unwrap().current_indices = [1, 1];
    let sent = h.execute(Command::Send("synthetic text")).unwrap();
    let id = sent.get(8..40).unwrap().try_into().unwrap();
    h.clock = || Ok(86_400_101);

    let refresh = h.execute(Command::Refresh(&id)).unwrap();
    assert!(refresh.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    let retry = h.execute(Command::Retry(&id)).unwrap();
    assert!(retry.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    assert!(refresh.get(8..40) == Some(id.as_slice()));
    assert!(retry.get(8..40) == Some(id.as_slice()));
    assert_eq!(h.sender.snapshot().unwrap().pending.len(), 1);
}

#[test]
fn expired_nonadmitted_sends_release_a_full_pending_list() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.port.0.memory.lock().unwrap().current_indices = [1, 1];
    let first = h.execute(Command::Send("synthetic pending text")).unwrap();
    let id = first.get(8..40).unwrap().try_into().unwrap();
    for _ in 1..256 {
        h.execute(Command::Send("synthetic pending text")).unwrap();
    }
    assert_eq!(h.sender.snapshot().unwrap().pending.len(), 256);
    h.clock = || Ok(86_400_101);
    assert!(h.execute(Command::Send("next synthetic send")).is_ok());
    assert_eq!(h.sender.snapshot().unwrap().pending.len(), 1);
    let retry = h.execute(Command::Retry(&id)).unwrap();
    assert!(retry.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    let refresh = h.execute(Command::Refresh(&id)).unwrap();
    assert!(refresh.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
}

type Fixture = reference_fixture::ReferencePort;
type PortError = sigrelay_relay_interface::Error;

/// One-shot rewrite of the next FETCH response's complete bytes before the port decode.
type Rewrite = Box<dyn FnOnce(Vec<u8>) -> Vec<u8> + Send>;
/// A fault on the next SUBSCRIBE poll (RECV unit 2, F03).
#[derive(Clone, Copy, Eq, PartialEq)]
enum PushFault {
    None,
    /// The transport reports loss of the stream.
    Loss,
    /// The previous push is delivered again (overlap with the intaken end).
    Replay,
}
struct CursorFault {
    inner: Fixture,
    cursor_fault: bool,
    fetch_refusal: bool,
    corrupt_page_tail: bool,
    rewrite_fetch: Option<Rewrite>,
    push_fault: PushFault,
    /// Relay-side max_entries for subscriptions, so a backlog arrives as successive pushes.
    push_limit: Option<u16>,
    subscription: Option<Vec<u8>>,
    last_push: Option<Vec<u8>>,
    fetches: usize,
    cursors: usize,
    submits: usize,
}
impl Port for CursorFault {
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        self.inner.exporter()
    }
}
impl RelayPort for CursorFault {
    fn exchange(&mut self, req: Request<'_>) -> Result<Response, PortError> {
        if req.operation == Operation::Cursor {
            self.cursors = self.cursors.checked_add(1).unwrap();
            if self.cursor_fault {
                self.cursor_fault = false;
                return Response::decode(
                    &req,
                    container(Kind::RelayResponse, req.id, 0x9204, &[])?,
                );
            }
        }
        if req.operation == Operation::Submit {
            self.submits = self.submits.checked_add(1).unwrap();
        }
        if req.operation == Operation::Fetch {
            self.fetches = self.fetches.checked_add(1).unwrap();
            if let Some(rewrite) = self.rewrite_fetch.take() {
                let bytes = self
                    .inner
                    .exchange(Request::decode(MESSAGES, req.as_bytes())?)?
                    .as_bytes()
                    .to_vec();
                return Response::decode(&req, rewrite(bytes));
            }
            if std::mem::take(&mut self.fetch_refusal) {
                return Response::decode(
                    &req,
                    container(Kind::RelayResponse, req.id, 0x9203, &[])?,
                );
            }
            if std::mem::take(&mut self.corrupt_page_tail) {
                let mut bytes = self
                    .inner
                    .exchange(Request::decode(MESSAGES, req.as_bytes())?)?
                    .as_bytes()
                    .to_vec();
                *bytes.last_mut().unwrap() ^= 1;
                return Response::decode(&req, bytes);
            }
        }
        self.inner.exchange(req)
    }
    fn subscribe(&mut self, req: Request<'_>) -> Result<StreamId, PortError> {
        let mut bytes = req.as_bytes().to_vec();
        if let Some(limit) = self.push_limit {
            // FetchCore max_entries: container 92 + length 4 + prefix 16 + Tup 8 + queue 32 + from_seq 8.
            bytes
                .get_mut(160..162)
                .unwrap()
                .copy_from_slice(&limit.to_be_bytes());
        }
        self.subscription = Some(bytes.clone());
        self.inner.subscribe(Request::decode(MESSAGES, &bytes)?)
    }
    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, PortError> {
        match std::mem::replace(&mut self.push_fault, PushFault::None) {
            PushFault::None => (),
            PushFault::Loss => {
                self.inner.disconnect();
                return Err(PortError::Disconnected);
            }
            PushFault::Replay => {
                let request = self.subscription.clone().unwrap();
                let previous = self.last_push.clone().unwrap();
                let request = Request::decode(MESSAGES, &request)?;
                return Response::decode(&request, previous).map(Some);
            }
        }
        let page = self.inner.next_page(id)?;
        if let Some(page) = &page {
            self.last_push = Some(page.as_bytes().to_vec());
        }
        Ok(page)
    }
    fn cancel(&mut self, id: StreamId) {
        self.inner.cancel(id)
    }
    fn disconnect(&mut self) {
        self.inner.disconnect()
    }
    fn reconnect(&mut self) -> Result<(), PortError> {
        self.inner.reconnect()
    }
}
impl CursorFault {
    fn new(inner: Fixture) -> Self {
        Self {
            inner,
            cursor_fault: false,
            fetch_refusal: false,
            corrupt_page_tail: false,
            rewrite_fetch: None,
            push_fault: PushFault::None,
            push_limit: None,
            subscription: None,
            last_push: None,
            fetches: 0,
            cursors: 0,
            submits: 0,
        }
    }
}

type StoreError = sigrelay_store::Error;
struct CommitFault {
    inner: sigrelay_store::InMemory,
    fail_revision: Option<u64>,
    install_failed_commit: bool,
    barrier_ready: bool,
    storage_full: bool,
}
impl CommitFault {
    fn new(inner: sigrelay_store::InMemory) -> Self {
        Self {
            inner,
            fail_revision: None,
            install_failed_commit: true,
            barrier_ready: true,
            storage_full: false,
        }
    }
}
impl Store for CommitFault {
    fn load(&self) -> Result<sigrelay_store::Snapshot, StoreError> {
        self.inner.load()
    }
    fn commit(&mut self, revision: u64, next: sigrelay_store::Snapshot) -> Result<u64, StoreError> {
        if std::mem::take(&mut self.storage_full) {
            return Err(StoreError::StorageFull);
        }
        if self.fail_revision == Some(revision) {
            self.fail_revision = None;
            if self.install_failed_commit {
                self.inner.commit(revision, next)?;
            }
            self.barrier_ready = false;
            return Err(StoreError::Indeterminate);
        }
        self.inner.commit(revision, next)
    }
    fn barrier(&self, _: bool) -> Result<(), StoreError> {
        self.barrier_ready
            .then_some(())
            .ok_or(StoreError::Indeterminate)
    }
}

fn slot(bytes: &[u8], start: usize) -> u64 {
    let end = start.checked_add(8).unwrap();
    u64::from_le_bytes(bytes.get(start..end).unwrap().try_into().unwrap())
}

#[test]
fn rejected_cursor_keeps_history_retries_publication_and_leaves_no_queued_events() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
    // Advance the relay admission index independently of the history index.
    h.port
        .inner
        .0
        .memory
        .lock()
        .unwrap()
        .seed_fixture_positions(10, 10)
        .unwrap();
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    h.port.cursor_fault = true;
    assert!(matches!(h.execute(Command::Fetch), Err(E::Rejected)));
    assert_eq!(h.receiver.snapshot().unwrap().cursor.seq, 12);
    assert!(h.events.is_empty());
    assert!(h.authenticated);
    let last = h.execute(Command::History(1)).unwrap();
    assert!(last.get(..2) == Some(2u16.to_le_bytes().as_slice()));
    assert!(last.get(64..) == Some(b"second synthetic text"));
    assert_eq!(slot(&last, 40), 2);
    assert_eq!(slot(&last, 48), 2);
    let idle = h.execute(Command::History(u64::MAX)).unwrap();
    assert_eq!(slot(&idle, 48), 2);
    h.execute(Command::Fetch).unwrap();
    assert_eq!(h.port.cursors, 2);
    h.execute(Command::Fetch).unwrap();
    assert_eq!(h.port.cursors, 2);
}

#[test]
fn unconfirmed_cursor_probes_are_unsettled_and_relay_publication_waits_for_barrier() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap();
    h.execute(Command::Send("synthetic text")).unwrap();
    // Receive is revision 0 -> 1. The cursor replacement is visible at revision
    // 2, but the receipt for its durability was lost.
    h.receiver.store.fail_revision = Some(1);
    assert!(matches!(h.execute(Command::Fetch), Err(E::Indeterminate)));
    assert!(h.events.is_empty());
    assert_eq!(h.port.cursors, 0);
    let provisional = h.execute(Command::History(u64::MAX)).unwrap();
    assert!(provisional.get(60..64) == Some(1u32.to_le_bytes().as_slice()));
    let provisional_row = h.execute(Command::History(0)).unwrap();
    assert!(provisional_row.get(60..64) == Some(1u32.to_le_bytes().as_slice()));
    assert!(matches!(h.execute(Command::Fetch), Err(E::Indeterminate)));
    assert_eq!(h.port.cursors, 0);
    h.receiver.store.barrier_ready = true;
    let second = h.execute(Command::Fetch).unwrap();
    assert!(second.get(2..4) == Some(5u16.to_le_bytes().as_slice()));
    assert!(second.get(60..64) == Some(65u32.to_le_bytes().as_slice()));
    assert_eq!(h.port.cursors, 1);
    let row = h.execute(Command::History(0)).unwrap();
    assert!(row.get(64..) == Some(b"synthetic text"));
}

#[test]
fn unconfirmed_send_is_pending_and_only_emits_after_the_barrier() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap();
    h.sender.store.fail_revision = Some(0);
    let sent = h.execute(Command::Send("synthetic text")).unwrap();
    let id: [u8; 32] = sent.get(8..40).unwrap().try_into().unwrap();
    assert!(sent.get(4..8) == Some(1u32.to_le_bytes().as_slice()));
    assert!(sent.get(60..64) == Some(33u32.to_le_bytes().as_slice()));
    assert_eq!(h.port.submits, 0);
    assert!(matches!(
        h.execute(Command::Retry(&id)),
        Err(E::Indeterminate)
    ));
    assert_eq!(h.port.submits, 0);
    h.sender.store.barrier_ready = true;
    let admitted = h.execute(Command::Retry(&id)).unwrap();
    assert!(admitted.get(4..8) == Some(2u32.to_le_bytes().as_slice()));
    assert!(admitted.get(8..40) == Some(id.as_slice()));
    assert_eq!(h.port.submits, 1);
}

#[test]
fn live_message_and_history_share_coordinates_independent_of_admission() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.port
        .0
        .memory
        .lock()
        .unwrap()
        .seed_fixture_positions(10, 10)
        .unwrap();
    h.execute(Command::Send("synthetic text")).unwrap();
    let message = h.execute(Command::Fetch).unwrap();
    assert_eq!(h.receiver.snapshot().unwrap().cursor.seq, 11);
    let history = h.execute(Command::History(0)).unwrap();
    assert!(message == history);
    assert_eq!(slot(&message, 40), 1);
    assert_eq!(slot(&message, 48), 1);
}

#[test]
fn a_page_of_committed_prefix_replays_leaves_the_store_unchanged() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.execute(Command::Send("synthetic text")).unwrap();
    let (response, scope) = h.fetch_response(0, 64).unwrap();
    let authority = h.receive_authority().unwrap();
    let first = page::validate(&response, scope, authority)
        .unwrap()
        .into_intake()
        .unwrap();
    assert!(h.commit_page(first).unwrap().is_some());
    h.events.clear();
    let revision = h.receiver.snapshot().unwrap().revision;
    h.clock = || Ok(101);
    let (overlap, scope) = h.fetch_response(0, 64).unwrap();
    let second = page::validate(&overlap, scope, authority)
        .unwrap()
        .into_intake()
        .unwrap();
    assert!(h.commit_page(second).unwrap().is_none());
    assert_eq!(h.receiver.snapshot().unwrap().revision, revision);
}

#[test]
fn unconfirmed_cleanup_defers_admission_and_cleans_up_without_resubmission() {
    for installed in [false, true] {
        let mut h =
            reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap();
        h.sender.store.fail_revision = Some(1);
        h.sender.store.install_failed_commit = installed;
        let pending = h.execute(Command::Send("synthetic text")).unwrap();
        assert!(pending.get(4..8) == Some(1u32.to_le_bytes().as_slice()));
        assert!(pending.get(60..64) == Some(33u32.to_le_bytes().as_slice()));
        let id: [u8; 32] = pending.get(8..40).unwrap().try_into().unwrap();
        let probe = h.execute(Command::Pending(u64::MAX)).unwrap();
        assert!(probe.get(60..64) == Some(1u32.to_le_bytes().as_slice()));
        assert!(matches!(
            h.execute(Command::Retry(&id)),
            Err(E::Indeterminate)
        ));
        h.sender.store.barrier_ready = true;
        let retried = h.execute(Command::Retry(&id)).unwrap();
        assert!(retried.get(4..8) == Some(2u32.to_le_bytes().as_slice()));
        assert_eq!(h.port.submits, 1);
        let settled = h.execute(Command::Pending(u64::MAX)).unwrap();
        assert!(settled.get(60..64) == Some(65u32.to_le_bytes().as_slice()));
        assert_eq!(slot(&settled, 48), 0);
    }
}

#[test]
fn expired_resend_reports_expiry_with_an_indeterminate_floor_write() {
    for refresh in [false, true] {
        let mut h =
            reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap();
        h.port.inner.0.memory.lock().unwrap().current_indices = [1, 1];
        let sent = h.execute(Command::Send("synthetic text")).unwrap();
        let id = sent.get(8..40).unwrap().try_into().unwrap();
        h.clock = || Ok(86_400_101);
        h.sender.store.fail_revision = Some(h.sender.snapshot().unwrap().revision);
        let command = if refresh {
            Command::Refresh(&id)
        } else {
            Command::Retry(&id)
        };

        let expired = h.execute(command).unwrap();
        assert!(expired.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
        assert!(expired.get(8..40) == Some(id.as_slice()));
        assert!(expired.get(60..64) == Some(1u32.to_le_bytes().as_slice()));
        assert!(matches!(h.execute(command), Err(E::Indeterminate)));

        h.sender.store.barrier_ready = true;
        h.clock = || Ok(100);
        let settled = h.execute(command).unwrap();
        assert!(settled.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
        assert!(settled.get(60..64) == Some(65u32.to_le_bytes().as_slice()));
        assert_eq!(h.port.submits, 1);
    }
}

#[test]
fn expired_retry_reports_expiry_with_a_failed_floor_write() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
    h.port.inner.0.memory.lock().unwrap().current_indices = [1, 1];
    let sent = h.execute(Command::Send("synthetic text")).unwrap();
    let id = sent.get(8..40).unwrap().try_into().unwrap();
    h.clock = || Ok(86_400_101);
    h.sender.store.fail_next_commit();

    let expired = h.execute(Command::Retry(&id)).unwrap();
    assert!(expired.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    assert_eq!(h.sender.snapshot().unwrap().receiver.floor, 100);

    h.clock = || Ok(100);
    let retained = h.execute(Command::Pending(0)).unwrap();
    assert!(retained.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    assert!(retained.get(64..) == Some(b"synthetic text".as_slice()));
    assert_eq!(h.port.submits, 1);
}

#[test]
fn pending_reads_text_after_reopen_and_only_acknowledgement_retires_by_id() {
    let mut h = reference_fixture::memory::sender_with(CursorFault::new, |store| store).unwrap();
    h.port.inner.0.memory.lock().unwrap().current_indices = [1, 1];
    let pending = h
        .execute(Command::Send("first synthetic pending text"))
        .unwrap();
    h.execute(Command::Send("second synthetic pending text"))
        .unwrap();
    let id: [u8; 32] = pending.get(8..40).unwrap().try_into().unwrap();
    let store = h.sender.store.restart().unwrap();
    h.sender = Client::new(store).unwrap();
    let row = h.execute(Command::Pending(0)).unwrap();
    assert!(row.get(8..40) == Some(id.as_slice()));
    assert!(row.get(64..) == Some(b"first synthetic pending text".as_slice()));
    assert_eq!(slot(&row, 48), 2);
    assert!(matches!(
        h.execute(Command::AcknowledgeExpired(&id)),
        Err(E::Rejected)
    ));
    h.clock = || Ok(86_400_101);
    let expired = h.execute(Command::Retry(&id)).unwrap();
    assert!(expired.get(4..8) == Some(9u32.to_le_bytes().as_slice()));
    let retained = h.execute(Command::Pending(0)).unwrap();
    assert!(retained.get(64..) == Some(b"first synthetic pending text".as_slice()));
    h.clock = || Ok(100);
    h.authenticated = false;
    h.execute(Command::AcknowledgeExpired(&id)).unwrap();
    h.execute(Command::AcknowledgeExpired(&id)).unwrap();
    let remaining = h.execute(Command::Pending(0)).unwrap();
    assert!(remaining.get(64..) == Some(b"second synthetic pending text".as_slice()));
    assert_eq!(slot(&remaining, 48), 1);
    assert_eq!(h.port.submits, 2);
}

/// A relay port whose FETCH pages claim ordinal seq + 1 for every entry from `from_seq` on:
/// impossible counts (V2-RECV-024) in an otherwise well-formed page.
struct ImpossibleOrdinals {
    inner: Fixture,
    from_seq: u64,
    /// Claim a present zero ordinal instead (RECV unit 2: structurally valid, V2-RECV-029).
    zero: bool,
}
impl ImpossibleOrdinals {
    /// Offsets of the ordinals to rewrite, with their new values.
    fn rewrites(&self, r: &Response) -> Vec<(usize, u64)> {
        let base = r.as_bytes().as_ptr() as usize;
        let values = entries(r).unwrap();
        let pairs = values.get(1..).unwrap();
        let mut out = Vec::new();
        for pair in pairs.chunks(2) {
            let meta = pair.first().unwrap().core().body();
            let seq = u64::from_be_bytes(meta.get(8..16).unwrap().try_into().unwrap());
            if seq >= self.from_seq {
                let at = (meta.as_ptr() as usize).checked_sub(base).unwrap();
                let claimed = if self.zero {
                    0
                } else {
                    seq.checked_add(1).unwrap()
                };
                out.push((at.checked_add(18).unwrap(), claimed));
            }
        }
        out
    }
}
impl Port for ImpossibleOrdinals {
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        self.inner.exporter()
    }
}
impl RelayPort for ImpossibleOrdinals {
    fn exchange(&mut self, req: Request<'_>) -> Result<Response, PortError> {
        let fetch = req.operation == Operation::Fetch;
        let raw = req.as_bytes().to_vec();
        let r = self.inner.exchange(req)?;
        if !fetch {
            return Ok(r);
        }
        let mut bytes = r.as_bytes().to_vec();
        for (at, ordinal) in self.rewrites(&r) {
            let end = at.checked_add(8).unwrap();
            let field = bytes.get_mut(at..end).unwrap();
            field.copy_from_slice(&ordinal.to_be_bytes());
        }
        Response::decode(&Request::decode(MESSAGES, &raw)?, bytes)
    }
    fn subscribe(&mut self, req: Request<'_>) -> Result<StreamId, PortError> {
        self.inner.subscribe(req)
    }
    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, PortError> {
        self.inner.next_page(id)
    }
    fn cancel(&mut self, id: StreamId) {
        self.inner.cancel(id)
    }
    fn disconnect(&mut self) {
        self.inner.disconnect()
    }
    fn reconnect(&mut self) -> Result<(), PortError> {
        self.inner.reconnect()
    }
}
fn event_is(event: &[u8], kind: EventKind, outcome: Outcome) -> bool {
    event.get(2..4) == Some(&(kind as u16).to_le_bytes()[..])
        && event.get(4..8) == Some(&(outcome as u32).to_le_bytes()[..])
}
/// Pins the specified fetch-only limit (V2-RECV-045; manager decision 2026-11-25 keeps it,
/// follow-up RECV-STALL). An envelope whose ordinal exceeds its seq (V2-RECV-024) is refused
/// inert and quarantined, and the page stops there. The cursor stays below it, so every
/// fetch re-serves it and it is refused again without a commit. Change this deliberately.
#[test]
fn refused_impossible_ordinal_stops_the_page_and_stays_refused_without_commit() {
    let mut h = reference_fixture::memory::sender_with(
        |inner| ImpossibleOrdinals {
            inner,
            from_seq: 2,
            zero: false,
        },
        |store| store,
    )
    .unwrap();
    for text in [
        "first synthetic text",
        "second synthetic text",
        "third synthetic text",
    ] {
        h.execute(Command::Send(text)).unwrap();
    }
    let at = |seq, ordinal| Position { seq, ordinal };
    // (1,1) is processed, (2,3) refused; (3,4) is never reached on this page.
    let first = h.execute(Command::Fetch).unwrap();
    assert!(event_is(&first, EventKind::Message, Outcome::Processed));
    let refused = h.execute(Command::Next).unwrap();
    assert!(event_is(&refused, EventKind::Receive, Outcome::Rejected));
    let idle = h.execute(Command::Next).unwrap();
    assert!(event_is(&idle, EventKind::Idle, Outcome::None));
    let s = h.receiver.snapshot().unwrap();
    assert!(s.cursor == at(1, 1) && s.receiver.processed == at(1, 1));
    assert!(s.history.len() == 1 && s.quarantine.len() == 1);
    assert!(s.quarantine.first().unwrap().position == at(2, 3));
    let revision = s.revision;
    // Re-served from the unchanged cursor: refused again, nothing committed.
    h.clock = || Ok(101);
    for _ in 0..2 {
        let again = h.execute(Command::Fetch).unwrap();
        assert!(event_is(&again, EventKind::Receive, Outcome::Rejected));
        let idle = h.execute(Command::Next).unwrap();
        assert!(event_is(&idle, EventKind::Idle, Outcome::None));
        let s = h.receiver.snapshot().unwrap();
        assert!(s.revision == revision && s.cursor == at(1, 1));
        assert!(s.history.len() == 1 && s.quarantine.len() == 1);
    }
}

/// RECV unit 2 (F04, independent review finding 4): a present zero ordinal passes whole-page
/// validation and is an impossible position for disposition (V2-RECV-024/029). The
/// valid prefix commits, the zero entry is kept as refused evidence with its raw
/// (seq, 0), and neither the accepted anchor nor the published cursor moves past
/// it. The later entry stays behind the held refusal, as for any refused entry.
#[test]
fn present_zero_ordinal_is_refused_evidence_and_moves_no_anchor_or_ack() {
    let mut h = reference_fixture::memory::sender_with(
        |inner| ImpossibleOrdinals {
            inner,
            from_seq: 2,
            zero: true,
        },
        |store| store,
    )
    .unwrap();
    for text in [
        "first synthetic text",
        "second synthetic text",
        "third synthetic text",
    ] {
        h.execute(Command::Send(text)).unwrap();
    }
    let at = |seq, ordinal| Position { seq, ordinal };
    let first = h.execute(Command::Fetch).unwrap();
    assert!(event_is(&first, EventKind::Message, Outcome::Processed));
    let refused = h.execute(Command::Next).unwrap();
    assert!(event_is(&refused, EventKind::Receive, Outcome::Rejected));
    assert!(event_is(
        &h.execute(Command::Next).unwrap(),
        EventKind::Idle,
        Outcome::None
    ));
    let s = h.receiver.snapshot().unwrap();
    assert!(s.cursor == at(1, 1) && s.receiver.processed == at(1, 1));
    assert!(s.history.len() == 1 && s.quarantine.len() == 1);
    assert!(s.quarantine.first().unwrap().position == at(2, 0));
    assert!(h.published_cursor == Some(at(1, 1)));
    assert!(h.authenticated);
    let revision = s.revision;
    h.clock = || Ok(101);
    let again = h.execute(Command::Fetch).unwrap();
    assert!(event_is(&again, EventKind::Receive, Outcome::Rejected));
    let s = h.receiver.snapshot().unwrap();
    assert!(s.revision == revision && s.cursor == at(1, 1));
    assert!(s.history.len() == 1 && s.quarantine.len() == 1);
}

mod recovery_regressions;
