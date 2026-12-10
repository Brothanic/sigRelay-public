#![deny(unsafe_code)]
// Unsafe code is restricted to JNI, the Login clock, and the Android socket adapter.
//! Synchronous native execution shell with an HTTPS RelayPort transport.
//! Storage implements protected persistence; lifecycle owns account provisioning and reset.
//! The owning host serializes commands per direction; Emitter must finish the
//! current submission before returning, so refresh cannot leave queued old bytes.
use sigrelay_crypto::{
    messaging::{self, DirectionSecret, MessageKey, OpenError, Opened},
    XWingSecret,
};
use sigrelay_protocol::messaging::{
    Admission, AuthenticatedContent, Outcome, Position, RejectClass, SendIdentity,
};
use sigrelay_store::{boundary, History, Pending, Quarantine, QuarantineReason, Snapshot, Store};
use sigrelay_wire::{codec::Object, contexts::MessageHeader};
use std::collections::BTreeSet;
use zeroize::Zeroizing;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Rejected,
    Unavailable,
    KeyMissing,
    KeyRecovery,
    StorageFull,
    Indeterminate,
    Expired,
    NotPending,
    /// A recognized local format this build cannot open (ABI status 18).
    FormatResetRequired,
}
fn store_error(error: sigrelay_store::Error) -> Error {
    use sigrelay_store::Error as S;
    match error {
        S::Rejected => Error::Rejected,
        S::Stale | S::Unavailable => Error::Unavailable,
        S::KeyMissing => Error::KeyMissing,
        S::KeyRecovery => Error::KeyRecovery,
        S::StorageFull => Error::StorageFull,
        S::Indeterminate => Error::Indeterminate,
        S::FormatResetRequired => Error::FormatResetRequired,
    }
}
/// A synchronous seam for U4's transport adapter, not the frozen RelayPort.
pub trait Emitter {
    fn submit(&mut self, envelope: &[u8]) -> Result<(), Error>;
}
mod pending;
mod timing;
pub use timing::{TimingObserver, TimingStage};
/// After an indeterminate mutation, the caller must run the barrier before
/// acting on any state read from this client or publishing its cursor.
pub struct Client<S: Store> {
    store: S,
    unsettled: Option<bool>,
    expiry_floor: u64,
    retired_expired: BTreeSet<[u8; 32]>,
    observer: Option<TimingObserver>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SendResult {
    pub logical_id: [u8; 32],
    pub submitted: bool,
    pub unconfirmed: bool,
}
const RECEIVE_HELD_BACK: u32 = 1 << 4;

#[derive(Clone, Copy)]
pub struct Received {
    pub committed: bool,
    pub outcome: Outcome,
    pub flags: u32,
    pub history_index: Option<u64>,
    pub history_total: u64,
}
impl Received {
    fn new(outcome: Outcome, history_index: Option<u64>, state: &Snapshot) -> Result<Self, Error> {
        Ok(Self {
            committed: false,
            outcome,
            flags: 0,
            history_index,
            history_total: u64::try_from(state.history.len()).map_err(|_| Error::Rejected)?,
        })
    }
}
#[derive(Clone, Copy)]
pub struct ReceiveTarget<'a> {
    pub key: &'a MessageKey<'a>,
    pub private: &'a XWingSecret,
    pub a: &'a DirectionSecret,
    pub admission: Admission,
}
#[derive(Clone, Copy)]
pub struct SendTarget<'a> {
    pub key: &'a MessageKey<'a>,
    pub a: &'a DirectionSecret,
    pub indices: [u64; 2],
    pub sender_generation: u64,
}
fn id() -> Result<[u8; 32], Error> {
    let mut id = [0; 32];
    getrandom::fill(&mut id).map_err(|_| Error::Unavailable)?;
    if id.iter().all(|b| *b == 0) {
        return Err(Error::Unavailable);
    }
    Ok(id)
}
impl<S: Store> Client<S> {
    pub fn new(store: S) -> Result<Self, Error> {
        store
            .load()
            .map_err(store_error)?
            .validate()
            .map_err(|_| Error::Rejected)?;
        Ok(Self {
            store,
            unsettled: None,
            expiry_floor: 0,
            retired_expired: BTreeSet::new(),
            observer: None,
        })
    }
    pub fn into_store(self) -> S {
        self.store
    }
    pub fn snapshot(&self) -> Result<Snapshot, Error> {
        self.store.load().map_err(store_error)
    }
    pub(crate) fn needs_settle(&self) -> bool {
        self.unsettled.is_some()
    }
    pub fn barrier(&mut self) -> Result<bool, Error> {
        let Some(ambiguous) = self.unsettled else {
            return Ok(false);
        };
        self.store.barrier(ambiguous).map_err(store_error)?;
        self.unsettled = None;
        Ok(true)
    }
    fn commit(&mut self, mut next: Snapshot) -> Result<(), Error> {
        let old = self.snapshot()?;
        if old.revision != next.revision {
            return Err(Error::Unavailable);
        }
        sigrelay_store::validate_successor(&old, &next).map_err(|_| Error::Rejected)?;
        // Revision selection belongs to the compare-and-swap backend.
        next.revision = old.revision;
        self.store
            .commit(old.revision, next)
            .map(|_| ())
            .map_err(|error| {
                self.unsettled = Some(error == sigrelay_store::Error::Indeterminate);
                store_error(error)
            })
    }
    pub fn send(
        &mut self,
        text: &str,
        target: SendTarget<'_>,
        clock: u64,
        emitter: &mut impl Emitter,
    ) -> Result<SendResult, Error> {
        let mut state = self.snapshot()?;
        let now = clock.max(state.receiver.floor).max(self.expiry_floor);
        let identity = SendIdentity::new(id()?, id()?, now).map_err(|_| Error::Rejected)?;
        let content = messaging::content(&identity.payload_id, now, text, boundary())
            .map_err(|_| Error::Rejected)?;
        let attempt = id()?;
        let envelope = self.encrypt_attempt(identity, attempt, &content, target)?;
        let pending = Pending {
            identity,
            content,
            attempts: vec![attempt],
            envelope,
        };
        let bytes = pending.envelope.clone();
        let retired = pending::make_pending_room(&mut state, now);
        state.pending.push(pending);
        state.receiver.floor = now;
        // Complete pending bytes and content must be durable before first emission.
        let committed = self.commit(state);
        // After an ambiguous commit, a retained row takes precedence over its id.
        if matches!(committed, Ok(()) | Err(Error::Indeterminate)) {
            self.retired_expired.extend(retired);
        }
        let submitted = match committed {
            Ok(()) => emitter.submit(&bytes).is_ok(),
            Err(Error::Indeterminate) => {
                return Ok(SendResult {
                    logical_id: identity.logical_id,
                    submitted: false,
                    unconfirmed: true,
                });
            }
            Err(error) => return Err(error),
        };
        Ok(SendResult {
            logical_id: identity.logical_id,
            submitted,
            unconfirmed: false,
        })
    }
    pub fn retry(
        &mut self,
        logical_id: &[u8; 32],
        mut clock: impl FnMut() -> Result<u64, Error>,
        emitter: &mut impl Emitter,
    ) -> Result<bool, Error> {
        let (state, index) = self.resend_state(logical_id, clock()?)?;
        let pending = state.pending.get(index).ok_or(Error::Rejected)?;
        let identity = pending.identity;
        let bytes = pending.envelope.clone();
        self.commit_and_resend(state, identity, &bytes, clock, emitter)
    }
    pub fn refresh(
        &mut self,
        logical_id: &[u8; 32],
        target: SendTarget<'_>,
        mut clock: impl FnMut() -> Result<u64, Error>,
        emitter: &mut impl Emitter,
    ) -> Result<bool, Error> {
        let (mut state, index) = self.resend_state(logical_id, clock()?)?;
        let pending = state.pending.get_mut(index).ok_or(Error::Rejected)?;
        let attempt = id()?;
        if pending.attempts.contains(&attempt) {
            return Err(Error::Unavailable);
        }
        let identity = pending.identity;
        let bytes = self.encrypt_attempt(identity, attempt, &pending.content, target)?;
        pending.attempts.push(attempt);
        pending.envelope = bytes.clone();
        self.commit_and_resend(state, identity, &bytes, clock, emitter)
    }
    fn commit_and_resend(
        &mut self,
        state: Snapshot,
        identity: SendIdentity,
        bytes: &[u8],
        clock: impl FnOnce() -> Result<u64, Error>,
        emitter: &mut impl Emitter,
    ) -> Result<bool, Error> {
        let floor = state.receiver.floor;
        self.commit(state)?;
        // V2-RECV-037: the durable write may have crossed the send deadline.
        let now = clock()?.max(floor);
        if !identity.may_emit(now) {
            self.record_expiry(now);
            return Err(Error::Expired);
        }
        Ok(emitter.submit(bytes).is_ok())
    }
    /// Removes only a locally known admitted send. Unknown/no-result presentation
    /// after deadline is G-2, outside this shell; it never invents a delivery receipt.
    pub fn admitted(&mut self, logical_id: &[u8; 32]) -> Result<(), Error> {
        let mut state = self.snapshot()?;
        let before = state.pending.len();
        state
            .pending
            .retain(|p| &p.identity.logical_id != logical_id);
        if state.pending.len() == before {
            return Err(Error::Rejected);
        }
        self.commit(state)
    }
    pub fn receive(
        &mut self,
        bytes: &[u8],
        target: ReceiveTarget<'_>,
        clock: u64,
    ) -> Result<Received, Error> {
        let start = self.timing_start();
        let result = messaging::open(bytes, target.key, target.private, target.a, boundary());
        self.timing_finish(TimingStage::Decrypt, start);
        // Today's store records junk and authentic non-chat content as Invalid rows; the
        // returned class separates them. A local key failure records nothing.
        let class = match result {
            Ok(Opened::Chat(opened)) => return self.receive_chat(bytes, &opened, target, clock),
            Ok(Opened::NotChat { .. }) => RejectClass::Content, // V2-MSG-020
            Err(OpenError::Unauthenticated) => RejectClass::Policy,
            Err(OpenError::Operational) => return Err(Error::Unavailable),
        };
        self.quarantine(
            self.snapshot()?,
            bytes,
            target.admission,
            clock,
            Outcome::Rejected(class),
        )
    }
    fn receive_chat(
        &mut self,
        bytes: &[u8],
        opened: &messaging::OpenedContent,
        target: ReceiveTarget<'_>,
        clock: u64,
    ) -> Result<Received, Error> {
        let content = opened.payload();
        let mut state = self.snapshot()?;
        let input = AuthenticatedContent {
            payload_id: content.id,
            schema: content.schema,
            digest: messaging::payload_digest(content.schema, content.text),
        };
        let plan = state
            .receiver
            .receive(
                &opened.header,
                &input,
                target.admission,
                clock,
                digest_equal,
            )
            .map_err(|_| Error::Rejected)?;
        let outcome = plan.outcome;
        if matches!(outcome, Outcome::Processed | Outcome::Duplicate) {
            if let Some(history) = state.history.iter().find(|h| h.payload_id == content.id) {
                if history.schema != content.schema
                    || !messaging::payload_equal(&history.text, content.text)
                {
                    return self.quarantine(
                        state,
                        bytes,
                        target.admission,
                        clock,
                        Outcome::Conflict,
                    );
                }
            }
        }

        if matches!(outcome, Outcome::Conflict | Outcome::Rejected(_)) {
            return self.quarantine(state, bytes, target.admission, clock, outcome);
        }
        let mut history_index = None;
        if outcome == Outcome::Processed
            && !state.history.iter().any(|h| h.payload_id == content.id)
        {
            history_index = Some(u64::try_from(state.history.len()).map_err(|_| Error::Rejected)?);
            state.history.push(History {
                payload_id: content.id,
                schema: content.schema,
                text: Zeroizing::new(content.text.to_vec()),
            });
        }
        let mut received = Received::new(outcome, history_index, &state)?;
        if matches!(outcome, Outcome::Duplicate | Outcome::Expired)
            && target.admission.position.seq <= state.receiver.processed.seq
        {
            // A replay in the processed prefix cannot add state. Defer expiry
            // work and keep the durable floor until a real mutation.
            return Ok(received);
        }
        state.receiver = plan.next;
        self.commit(state)?; // Replay, logical state, floor and history together; no cursor yet.
        received.committed = true;
        Ok(received)
    }
    fn quarantine(
        &mut self,
        mut state: Snapshot,
        bytes: &[u8],
        admission: Admission,
        clock: u64,
        outcome: Outcome,
    ) -> Result<Received, Error> {
        let mut received = Received::new(outcome, None, &state)?;
        let position = admission.position;
        if state
            .quarantine
            .iter()
            .any(|q| q.position == position && q.envelope == bytes)
        {
            // The durable row already records this refusal. Leave the floor and
            // dedup records alone until a mutation actually commits.
            return Ok(received);
        }
        // A present zero ordinal is well-formed on the wire (V2-RECV-029) and an
        // impossible position for disposition (V2-RECV-024): keep its raw value. It is
        // refused before any conflict is found, so it is never a Conflict row.
        if bytes.is_empty() || bytes.len() > 32768 || position.seq == 0 {
            return Err(Error::Rejected);
        }
        if position.ordinal == 0 && outcome == Outcome::Conflict {
            return Err(Error::Rejected);
        }
        if state.quarantine.len() >= 256 {
            received.flags |= RECEIVE_HELD_BACK;
            return Ok(received);
        }
        let reason = if outcome == Outcome::Conflict {
            QuarantineReason::Conflict
        } else {
            QuarantineReason::Invalid
        };
        state.quarantine.push(Quarantine {
            position,
            reason,
            envelope: bytes.to_vec(),
        });
        state.receiver = state.receiver.expire(clock).map_err(|_| Error::Rejected)?;
        self.commit(state)?;
        received.committed = true;
        Ok(received)
    }
    /// Caller may only publish this cursor after this second commit returns. A
    /// crash after receive's commit leaves the entry replay-safe on restart.
    pub fn advance_cursor(&mut self) -> Result<Option<Position>, Error> {
        let mut state = self.snapshot()?;
        let cursor = state.receiver.processed;
        if state.cursor == cursor {
            return Ok(None);
        }
        state.cursor = cursor;
        self.commit(state)?;
        Ok(Some(cursor))
    }
    pub fn expire(&mut self, clock: u64) -> Result<(), Error> {
        let mut state = self.snapshot()?;
        state.receiver = state.receiver.expire(clock).map_err(|_| Error::Rejected)?;
        let floor = state.receiver.floor;
        state.pending.retain(|p| p.identity.may_emit(floor));
        self.commit(state)
    }
}
fn attempt_bytes(
    identity: SendIdentity,
    attempt: [u8; 32],
    content: &[u8],
    target: SendTarget<'_>,
) -> Result<Vec<u8>, Error> {
    let object = Object::decode(content, boundary()).map_err(|_| Error::Rejected)?;
    let bucket = u16::from_be_bytes(
        object
            .core()
            .body()
            .get(54..56)
            .ok_or(Error::Rejected)?
            .try_into()
            .map_err(|_| Error::Rejected)?,
    );
    let h = MessageHeader {
        context: target.key.context,
        direction: target.key.direction,
        item: target.key.item,
        slot: target.key.slot,
        key_id: target.key.key_id,
        k_p0: target.indices[0],
        k_p1: target.indices[1],
        sender_generation: target.sender_generation,
        logical_id: identity.logical_id,
        attempt_id: attempt,
        deadline: identity.deadline,
        bucket,
    };
    messaging::seal(&h, target.key, target.a, content, boundary()).map_err(|_| Error::Rejected)
}
#[cfg(test)]
mod tests;

#[cfg(feature = "proto-fixtures")]
pub mod fixtures;
pub mod login;
#[allow(unsafe_code)] // Narrow OS clock FFI; no secrets or transport operations.
mod login_clock;
#[cfg(all(feature = "proto-fixtures", not(debug_assertions)))]
compile_error!("PROTO fixtures are release-excluded");

fn digest_equal(a: &[u8; 48], b: &[u8; 48]) -> bool {
    messaging::payload_equal(a, b)
}

pub mod invitations;
pub mod transport;

pub mod host;
pub mod platform_keys;

pub mod storage;

#[cfg(target_os = "android")]
#[allow(unsafe_code)] // JNI export declaration only; EnvUnowned owns JNI validation.
mod android_app;
#[cfg(all(unix, any(feature = "proto-app", test)))]
pub mod lifecycle;

#[cfg(feature = "proto-network-app")]
pub mod network_app;

#[cfg(feature = "proto-network")]
pub mod benchmark;
