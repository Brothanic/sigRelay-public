#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "bounded synthetic host fixtures; no plaintext assertions print operands"
)]
use super::*;
use sigrelay_relay_conformance::reference::{Memory, Reference, ACCOUNT, DEVICE};
use sigrelay_relay_interface::storage::Principal;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};
mod relay_outcomes;

fn field(b: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(b[offset..offset + 4].try_into().unwrap())
}
#[test]
fn send_receive_cursor_stream_backpressure_cancel_and_reconnect() {
    let mut h = reference_fixture::memory::sender().unwrap();
    let s = h.execute(Command::Send("synthetic text")).unwrap();
    assert_eq!(field(&s, 4), Outcome::Admitted as u32);
    assert!(h.sender.snapshot().unwrap().pending.is_empty());
    let r = h.execute(Command::Fetch).unwrap();
    assert!(r[64..] == *b"synthetic text");
    assert_eq!(field(&r, 4), Outcome::Processed as u32);
    assert_eq!(h.receiver.snapshot().unwrap().cursor.seq, 1);
    let gap = h.execute(Command::HighWater).unwrap();
    assert_eq!(gap[2..4], 7u16.to_le_bytes());
    assert_eq!(field(&gap, 4), 0);
    assert_eq!(u64::from_le_bytes(gap[48..56].try_into().unwrap()), 0);
    h.execute(Command::Subscribe).unwrap();
    assert!(matches!(h.execute(Command::Send("blocked")), Err(E::Busy)));
    assert_eq!(
        u16::from_le_bytes(h.execute(Command::Next).unwrap()[2..4].try_into().unwrap()),
        EventKind::Idle as u16
    );
    h.execute(Command::Cancel).unwrap();
    assert!(!h.authenticated && h.stream.is_none());
    h.execute(Command::Reconnect).unwrap();
    assert!(matches!(
        h.execute(Command::Send("blocked")),
        Err(E::Rejected)
    ));
}
#[test]
fn exact_retry_bytes_and_state_are_backend_independent() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.port.0.memory.lock().unwrap().current_indices = [1, 1];
    let send = h.execute(Command::Send("synthetic text")).unwrap();
    // The reference relay has no release marker for a stale submission.
    assert_eq!(field(&send, 4), Outcome::Rejected as u32);
    let id: [u8; 32] = send[8..40].try_into().unwrap();
    let bytes = h.sender.snapshot().unwrap().pending[0].envelope.clone();
    assert_eq!(
        field(&h.execute(Command::Retry(&id)).unwrap(), 4),
        Outcome::Rejected as u32
    );
    assert!(h.sender.snapshot().unwrap().pending[0].envelope == bytes);
    // Replay the very same retained pending envelope through two independent U4
    // reference adapters; these are not SpacetimeDB/PostgreSQL conformance claims.
    let mut responses = Vec::new();
    for _ in 0..2 {
        let memory = Memory::fixture().unwrap();
        let principal = Principal {
            account: ACCOUNT,
            device: DEVICE,
            generation: 2,
            enrollment: memory.enrollment(DEVICE).unwrap(),
        };
        let memory = Arc::new(Mutex::new(memory));
        let mut port = Reference::new(memory, principal);
        let route = reference(0x9600, h.config.route).unwrap();
        let b = request(Operation::Submit, &[&route, &bytes]).unwrap();
        let r = port
            .exchange(Request::decode(MESSAGES, &b).unwrap())
            .unwrap();
        responses.push(r.as_bytes().to_vec());
    }
    // request_id is fresh in each container; compare the typed result entries.
    assert!(responses[0][92..] == responses[1][92..]);
    h.port.0.memory.lock().unwrap().current_indices = [0, 0];
    let retry = h.execute(Command::Retry(&id)).unwrap();
    assert_eq!(field(&retry, 4), Outcome::Admitted as u32);
    let message = h.execute(Command::Fetch).unwrap();
    assert!(message[64..] == *b"synthetic text");
    // Reconnect/refetch from an older relay cursor does not display twice.
    let mut snapshot = h.receiver.snapshot().unwrap();
    snapshot.cursor = Position { seq: 0, ordinal: 0 };
    h.receiver = Client::new(sigrelay_store::InMemory::new(snapshot).unwrap()).unwrap();
    let duplicate = h.execute(Command::Fetch).unwrap();
    assert_eq!(field(&duplicate, 4), Outcome::Duplicate as u32);
    assert_eq!(duplicate.len(), 64);
}
#[test]
fn refresh_replaces_attempt_and_keeps_logical_identity() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.port.0.memory.lock().unwrap().current_indices = [1, 1];
    let send = h.execute(Command::Send("synthetic text")).unwrap();
    let id = send[8..40].try_into().unwrap();
    let before = h.sender.snapshot().unwrap().pending[0].clone();
    h.execute(Command::Refresh(&id)).unwrap();
    let after = h.sender.snapshot().unwrap().pending[0].clone();
    assert!(before.envelope != after.envelope);
    assert!(before.identity.logical_id == after.identity.logical_id);
    assert!(before.identity.payload_id == after.identity.payload_id);
    assert_eq!(after.attempts.len(), 2);
}

static RESEND_CLOCK: AtomicU64 = AtomicU64::new(0);
static RESEND_CLOCK_LOCK: Mutex<()> = Mutex::new(());

struct AdvanceClockOnCommit {
    inner: sigrelay_store::InMemory,
    after_commit: Option<u64>,
}

impl Store for AdvanceClockOnCommit {
    fn load(&self) -> Result<sigrelay_store::Snapshot, sigrelay_store::Error> {
        self.inner.load()
    }

    fn commit(
        &mut self,
        revision: u64,
        next: sigrelay_store::Snapshot,
    ) -> Result<u64, sigrelay_store::Error> {
        let revision = self.inner.commit(revision, next)?;
        if let Some(now) = self.after_commit.take() {
            RESEND_CLOCK.store(now, Ordering::Relaxed);
        }
        Ok(revision)
    }
}

fn assert_resend_expires_during_commit(refresh: bool) {
    let lock = RESEND_CLOCK_LOCK.lock().unwrap();
    let mut h = login_host_store([8; 32], |inner| AdvanceClockOnCommit {
        inner,
        after_commit: None,
    });
    h.execute(Command::Login).unwrap();
    RESEND_CLOCK.store(101, Ordering::Relaxed);
    h.clock = || Ok(RESEND_CLOCK.load(Ordering::Relaxed));

    let sent = h.execute(Command::Send("synthetic text")).unwrap();
    assert_eq!(field(&sent, 4), Outcome::Pending as u32);
    assert_eq!(h.port.submit_exchanges, 1);
    let id = sent[8..40].try_into().unwrap();
    let deadline = h.sender.snapshot().unwrap().pending[0].identity.deadline;
    RESEND_CLOCK.store(deadline, Ordering::Relaxed);
    h.sender.store.after_commit = Some(deadline + 1);

    let command = if refresh {
        Command::Refresh(&id)
    } else {
        Command::Retry(&id)
    };
    let reply = h.execute(command);
    let now = RESEND_CLOCK.load(Ordering::Relaxed);

    assert_eq!(now, deadline + 1);
    assert_eq!(h.port.submit_exchanges - 1, 0, "Submit after deadline");
    let reply = reply.unwrap();
    assert_eq!(field(&reply, 4), 9);
    assert!(reply[8..40] == id);
    assert_eq!(h.sender.snapshot().unwrap().pending.len(), 1);
    RESEND_CLOCK.store(deadline, Ordering::Relaxed);
    let expired = h.execute(Command::Pending(0)).unwrap();
    assert_eq!(field(&expired, 4), 9);
    assert!(expired[64..] == *b"synthetic text");
    h.execute(Command::AcknowledgeExpired(&id)).unwrap();
    assert!(h.sender.snapshot().unwrap().pending.is_empty());
    drop(lock);
}

#[test]
fn retry_does_not_submit_after_deadline_during_commit() {
    assert_resend_expires_during_commit(false);
}

#[test]
fn refresh_does_not_submit_after_deadline_during_commit() {
    assert_resend_expires_during_commit(true);
}

#[cfg(feature = "proto-fixtures")]
use crate::fixtures as login_fixtures;
#[cfg(not(feature = "proto-fixtures"))]
use crate::tests::fixture_source as login_fixtures;
struct LoginPort {
    challenge: Option<sigrelay_crypto::login::relay::Challenge>,
    exporter: [u8; 32],
    accepted: bool,
    disconnected: bool,
    fault: Option<sigrelay_relay_interface::Error>,
    connect_fault: bool,
    exporter_fault: bool,
    relay_clock: u64,
    submit_exchanges: u32,
}
impl Port for LoginPort {
    fn connect_for_login(&mut self) -> Result<(), E> {
        if self.connect_fault {
            Err(E::Disconnected)
        } else {
            Ok(())
        }
    }
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        if self.exporter_fault {
            return Err(E::Unavailable);
        }
        Ok(Zeroizing::new(self.exporter))
    }
}
impl RelayPort for LoginPort {
    fn exchange(&mut self, r: Request<'_>) -> Result<Response, sigrelay_relay_interface::Error> {
        use sigrelay_relay_interface::Error;
        if self.disconnected {
            return Err(Error::Disconnected);
        }
        if let Some(error) = self.fault.take() {
            self.disconnect();
            return Err(error);
        }
        let challenge = self.challenge.as_mut().ok_or(Error::Rejected)?;
        let (status, values) = match r.operation {
            Operation::LoginChallenge => (0x9200, vec![challenge.bytes().to_vec()]),
            Operation::Login => {
                let values = r.entries()?;
                let verified = challenge
                    .verify(
                        values.first().ok_or(Error::Rejected)?.as_bytes(),
                        &[8; 32],
                        self.relay_clock,
                        boundary(),
                    )
                    .is_ok();
                self.accepted = verified;
                (if verified { 0x9200 } else { 0x9204 }, vec![])
            }
            Operation::Submit => {
                self.submit_exchanges += 1;
                (0x9203, vec![])
            }
            _ => return Err(Error::Rejected),
        };
        let refs: Vec<&[u8]> = values.iter().map(Vec::as_slice).collect();
        Response::decode(&r, container(Kind::RelayResponse, r.id, status, &refs)?)
    }
    fn subscribe(&mut self, _: Request<'_>) -> Result<StreamId, sigrelay_relay_interface::Error> {
        Ok(StreamId(1))
    }
    fn next_page(
        &mut self,
        _: StreamId,
    ) -> Result<Option<Response>, sigrelay_relay_interface::Error> {
        if let Some(error) = self.fault.take() {
            self.disconnect();
            return Err(error);
        }
        Ok(None)
    }
    fn cancel(&mut self, _: StreamId) {
        self.disconnect();
    }
    fn disconnect(&mut self) {
        self.disconnected = true;
        self.accepted = false;
        self.challenge = None;
    }
    fn reconnect(&mut self) -> Result<(), sigrelay_relay_interface::Error> {
        self.disconnected = false;
        Ok(())
    }
}
fn login_host(exporter: [u8; 32]) -> NativeHost<LoginPort, sigrelay_store::InMemory> {
    login_host_store(exporter, |store| store)
}
fn login_host_store<S: Store>(
    exporter: [u8; 32],
    wrap: impl Fn(sigrelay_store::InMemory) -> S,
) -> NativeHost<LoginPort, S> {
    let f = login_fixtures::device(100).unwrap();
    let public = &f.public;
    let (_, auth) = sigrelay_crypto::login::rotation::verify(
        &public.rotation_certificate,
        &public.predecessor,
        1,
        boundary(),
    )
    .unwrap();
    let challenge = sigrelay_crypto::login::relay::Challenge::issue(
        &public.share,
        auth,
        Zeroizing::new([8; 32]),
        100,
        boundary(),
    )
    .unwrap();
    let port = LoginPort {
        challenge: Some(challenge),
        exporter,
        accepted: false,
        disconnected: false,
        fault: None,
        connect_fault: false,
        exporter_fault: false,
        relay_clock: 101,
        submit_exchanges: 0,
    };
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let config = reference_fixture::reference_config(f, private, public, Zeroizing::new([9; 32]));
    let store = || {
        sigrelay_store::InMemory::new(sigrelay_store::Snapshot::empty([5; 32], 0x8300).unwrap())
            .unwrap()
    };
    let mut h = NativeHost::new(port, wrap(store()), wrap(store()), config).unwrap();
    h.clock = || Ok(101);
    h
}
#[test]
fn host_login_binds_exporter_and_clears_authority_on_rejection() {
    for exporter in [[8; 32], [9; 32]] {
        let mut h = login_host(exporter);
        let result = h.execute(Command::Login);
        if exporter == [8; 32] {
            assert!(result.is_ok() && h.authenticated && h.port.accepted);
        } else {
            assert!(matches!(result, Err(E::Rejected)));
            assert!(!h.authenticated && h.port.disconnected);
        }
    }
}
#[test]
fn committed_history_is_recoverable_after_cancel_discards_unread_events() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    h.execute(Command::Fetch).unwrap();
    assert_eq!(h.events.len(), 1);
    h.execute(Command::Cancel).unwrap();
    assert!(h.events.is_empty());
    let row = h.execute(Command::History(1)).unwrap();
    assert!(row[64..] == *b"second synthetic text");
    assert_eq!(row.len(), 64 + 21);
    let end = h.execute(Command::History(2)).unwrap();
    assert_eq!(end.len(), 64);
}
#[test]
fn stream_commit_failure_closes_connection_and_replays_from_committed_cursor() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.execute(Command::Send("synthetic text")).unwrap();
    h.execute(Command::Subscribe).unwrap();
    let mut store = sigrelay_store::InMemory::new(h.receiver.snapshot().unwrap()).unwrap();
    store.fail_next_commit();
    h.receiver = Client::new(store).unwrap();
    assert!(matches!(h.execute(Command::Next), Err(E::Unavailable)));
    assert!(!h.authenticated && h.stream.is_none());
    h.execute(Command::Reconnect).unwrap();
    // U4 reference is explicitly preauthenticated, not a synthetic LOGIN pass.
    h.authenticated = true;
    assert!(h.execute(Command::Fetch).unwrap()[64..] == *b"synthetic text");
}

#[test]
fn busy_login_preserves_the_authenticated_stream_and_queued_events() {
    let mut h = login_host([8; 32]);
    h.execute(Command::Login).unwrap();
    h.execute(Command::Subscribe).unwrap();
    let stream = h.stream;
    h.events
        .push_back(Event::simple(EventKind::Idle, Outcome::None));
    // Even the clock must not be consulted for a preflight BUSY.
    h.clock = || Err(E::Unavailable);
    assert!(matches!(h.execute(Command::Login), Err(E::Busy)));
    assert!(h.authenticated && h.port.accepted && !h.port.disconnected);
    assert!(h.stream == stream && h.events.len() == 1);
    assert_eq!(field(&h.execute(Command::Status).unwrap(), 60), 67);
    h.execute(Command::Next).unwrap();
    h.execute(Command::Next).unwrap();
    assert!(h.authenticated && h.stream == stream && !h.port.disconnected);
}
#[test]
fn every_stream_port_error_clears_host_authority_even_after_self_disconnect() {
    use sigrelay_relay_interface::Error;
    for error in [
        Error::Rejected,
        Error::Backpressure,
        Error::Disconnected,
        Error::StreamEnded,
    ] {
        let mut h = login_host([8; 32]);
        h.execute(Command::Login).unwrap();
        h.execute(Command::Subscribe).unwrap();
        h.port.fault = Some(error);
        assert!(matches!(h.execute(Command::Next), Err(e) if e == port_error(error)));
        assert!(h.port.disconnected && !h.authenticated && h.stream.is_none());
        assert!(h.events.is_empty());
        assert_eq!(field(&h.execute(Command::Status).unwrap(), 60), 64);
        assert!(matches!(h.execute(Command::Next), Err(E::Rejected)));
    }
}
#[test]
fn exchange_port_error_discards_unread_events() {
    let mut h = login_host([8; 32]);
    h.execute(Command::Login).unwrap();
    h.events
        .push_back(Event::simple(EventKind::Idle, Outcome::None));
    h.port.fault = Some(sigrelay_relay_interface::Error::Rejected);
    assert!(matches!(h.execute(Command::HighWater), Err(E::Rejected)));
    assert!(h.port.disconnected && !h.authenticated && h.stream.is_none());
    assert!(h.events.is_empty());
    assert!(h.execute(Command::History(0)).is_ok());
}

#[test]
fn submit_port_error_clears_authority_and_keeps_the_pending_send() {
    let mut h = login_host([8; 32]);
    h.execute(Command::Login).unwrap();
    h.port.fault = Some(sigrelay_relay_interface::Error::Rejected);
    h.execute(Command::Send("synthetic text")).unwrap();
    assert!(h.port.disconnected && !h.authenticated && h.stream.is_none());
    assert_eq!(h.sender.snapshot().unwrap().pending.len(), 1);
}
#[test]
fn connection_loss_discards_unread_events_but_keeps_committed_history() {
    let mut h = reference_fixture::memory::sender().unwrap();
    h.execute(Command::Send("first synthetic text")).unwrap();
    h.execute(Command::Send("second synthetic text")).unwrap();
    h.execute(Command::Fetch).unwrap();
    assert_eq!(h.events.len(), 1);
    h.port.disconnect();
    assert!(matches!(
        h.execute(Command::HighWater),
        Err(E::Disconnected)
    ));
    assert!(h.events.is_empty() && !h.authenticated);
    let row = h.execute(Command::History(1)).unwrap();
    assert!(row[64..] == *b"second synthetic text");
}

#[test]
fn damaged_invitation_pointer_is_a_neutral_event_without_hint() {
    let mut h = login_host([8; 32]);
    let event = h.execute(Command::Invitation(&[])).unwrap();
    assert_eq!(field(&event, 4), Outcome::InvitationMiss as u32);
    assert_eq!(field(&event, 60), 64);
}

#[test]
fn login_never_consults_phone_wall_clock() {
    for clock in [0, 864_000_000, u64::MAX] {
        let mut h = login_host([8; 32]);
        h.clock = match clock {
            0 => || Ok(0),
            864_000_000 => || Ok(864_000_000),
            _ => || Ok(u64::MAX),
        };
        assert!(h.execute(Command::Login).is_ok());
        assert!(h.authenticated && h.port.accepted);
    }
    let mut h = login_host([8; 32]);
    h.clock = || Err(E::Unavailable);
    assert!(h.execute(Command::Login).is_ok());
}

#[test]
fn request_delay_including_sleep_exhausts_budget() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CALLS: AtomicU64 = AtomicU64::new(0);
    let mut h = login_host([8; 32]);
    CALLS.store(0, Ordering::SeqCst);
    h.login_clock = || {
        Ok(if CALLS.fetch_add(1, Ordering::SeqCst) == 0 {
            0
        } else {
            60_000_000_000
        })
    };
    assert!(h.execute(Command::Login).is_err());
    assert!(!h.authenticated && !h.port.accepted);
    #[cfg(feature = "proto-network")]
    assert_eq!(h.login_stage, 10);
}

#[cfg(feature = "proto-network")]
#[path = "login_diagnostic_tests.rs"]
mod login_diagnostic_tests;

#[test]
fn fresh_relay_challenge_accepts_phone_days_ahead_or_behind() {
    let clocks: [fn() -> Result<u64, E>; 2] = [|| Ok(100), || Ok(1_728_000_100)];
    for wall in clocks {
        let mut h = login_host([8; 32]);
        let mut auth = h.config.identity.auth.clone();
        // Fixture generation is certified and already verified by login_host.
        auth.device = h.config.identity.share.device;
        h.port.challenge = Some(
            sigrelay_crypto::login::relay::Challenge::issue(
                &h.config.identity.share,
                auth,
                Zeroizing::new([8; 32]),
                864_000_100,
                boundary(),
            )
            .unwrap(),
        );
        h.port.relay_clock = 864_000_101;
        h.clock = wall;
        assert!(h.execute(Command::Login).is_ok());
        assert!(h.authenticated && h.port.accepted);
    }
}

#[test]
fn relay_expired_challenge_is_refused_with_live_client_budget() {
    let mut h = login_host([8; 32]);
    h.port.relay_clock = 60_101;
    assert!(h.execute(Command::Login).is_err());
    assert!(!h.authenticated && !h.port.accepted);
}
/// API freeze §6: the store's FormatResetRequired reaches the host as status 18, never the
/// Stale/Unavailable arm.
#[test]
fn format_reset_required_reaches_status_18() {
    let e = crate::store_error(sigrelay_store::Error::FormatResetRequired);
    assert_eq!(e, crate::Error::FormatResetRequired);
    assert_eq!(local_error(e) as u32, 18);
    assert_eq!(local_error(e), E::FormatResetRequired);
}
