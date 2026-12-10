//! Serialized host orchestration shared by the app boundary and Mac sender.
use crate::{
    login::{stage, AttemptBudget, LoginAttempt, LoginIdentity},
    Client, ReceiveTarget, SendTarget,
};
use sigrelay_bridge::{
    host::{Command, Host},
    AbiStatus as E,
};
use sigrelay_crypto::{
    login::{client::LoginSigner, AuthPin, SharePin},
    messaging::{DirectionSecret, MessageKey},
    XWingSecret,
};
use sigrelay_protocol::messaging::{Admission, Position};
use sigrelay_relay_interface::{
    array, container, object, Operation, RelayPort, Request, Response, StreamId, MESSAGES,
};
use sigrelay_store::{boundary, Store};
use sigrelay_wire::{
    codec::{Kind, Object},
    SelectedWireProfile as P,
};
use std::{
    collections::{BTreeMap, VecDeque},
    time::{SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;
mod event;
#[cfg(feature = "proto-network-app")]
pub(crate) mod login_diagnostic;
mod receive;
mod submit;
pub use event::{Event, EventKind, Outcome};
pub trait Port: RelayPort + Send {
    /// Called by LOGIN only; ordinary ports are already connected.
    fn connect_for_login(&mut self) -> Result<(), E> {
        Ok(())
    }
    /// Only the actual live TLS connection supplies this; never a Dart claim.
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E>;
}
impl Port for crate::transport::Transport {
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        crate::transport::Transport::exporter(self).map_err(port_error)
    }
}
pub struct Identity {
    pub share: SharePin,
    pub private: XWingSecret,
    pub auth: AuthPin,
    pub signer: LoginSigner,
}
pub struct Direction {
    pub context: [u8; 32],
    pub direction: u16,
    pub item: [u8; 48],
    pub key_id: [u8; 32],
    pub slot: u16,
    pub public: [u8; 1216],
    pub a: DirectionSecret,
    pub indices: [u64; 2],
    pub sender_generation: u64,
}
impl Direction {
    fn key(&self) -> MessageKey<'_> {
        MessageKey {
            context: self.context,
            direction: self.direction,
            item: self.item,
            key_id: self.key_id,
            slot: self.slot,
            public_key: &self.public,
        }
    }
    fn target<'a>(&'a self, key: &'a MessageKey<'a>) -> SendTarget<'a> {
        SendTarget {
            key,
            a: &self.a,
            indices: self.indices,
            sender_generation: self.sender_generation,
        }
    }
}
/// Trusted U3 fixed-key receive policy, installed with verified relationship
/// state, never inferred from an untrusted message header or supplied over C.
pub struct Incoming {
    pub direction: Direction,
    pub private: XWingSecret,
    pub policy: Admission,
}
pub struct Config {
    pub identity: Identity,
    pub outgoing: Direction,
    pub incoming: Incoming,
    pub route: [u8; 32],
    pub queue: [u8; 32],
}
pub struct NativeHost<T: Port, S: Store> {
    port: T,
    sender: Client<S>,
    receiver: Client<S>,
    config: Config,
    authenticated: bool,
    stream: Option<receive::ActiveStream>,
    events: VecDeque<Event>,
    published_cursor: Option<Position>,
    deferred_admissions: BTreeMap<[u8; 32], submit::DeferredAdmission>,
    clock: fn() -> Result<u64, E>,
    login_clock: fn() -> Result<u64, crate::Error>,
    #[cfg(feature = "proto-network")]
    login_stage: u32,
    #[cfg(feature = "proto-network")]
    login_failure: Option<u32>,
    #[cfg(feature = "proto-network")]
    receive_totals: [u64; 5],
}
fn now() -> Result<u64, E> {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| E::Unavailable)?
            .as_millis(),
    )
    .map_err(|_| E::Unavailable)
}
pub(super) fn port_error(e: sigrelay_relay_interface::Error) -> E {
    use sigrelay_relay_interface::Error;
    match e {
        Error::Rejected => E::Rejected,
        Error::Disconnected => E::Disconnected,
        Error::Backpressure => E::Busy,
        Error::StreamEnded => E::StreamEnded,
    }
}
fn local_error(e: crate::Error) -> E {
    match e {
        crate::Error::Rejected | crate::Error::Expired | crate::Error::NotPending => E::Rejected,
        crate::Error::Unavailable => E::Unavailable,
        crate::Error::KeyMissing => E::KeyMissing,
        crate::Error::KeyRecovery => E::KeyRecovery,
        crate::Error::StorageFull => E::StorageFull,
        crate::Error::Indeterminate => E::Indeterminate,
        crate::Error::FormatResetRequired => E::FormatResetRequired,
    }
}
fn request(op: Operation, entries: &[&[u8]]) -> Result<Vec<u8>, E> {
    container(
        Kind::RelayRequest,
        crate::id().map_err(local_error)?,
        op as u16,
        entries,
    )
    .map_err(port_error)
}
fn reference(kind: u16, id: [u8; 32]) -> Result<Vec<u8>, E> {
    let mut b = P::TUPLE.to_vec();
    b.extend(kind.to_be_bytes());
    b.extend(id);
    object(Kind::Ref, &b).map_err(port_error)
}
fn entries(response: &Response) -> Result<Vec<Object<'_>>, E> {
    let o = Object::decode(response.as_bytes(), boundary()).map_err(|_| E::Rejected)?;
    match u16::from_be_bytes(array(o.core().body(), 72).map_err(port_error)?) {
        0x9200 => (),
        0x9203 => return Err(E::Unavailable),
        _ => return Err(E::Rejected),
    }
    let mut tail = response.as_bytes().get(92..).ok_or(E::Rejected)?;
    let mut out = Vec::new();
    while !tail.is_empty() {
        let size = usize::try_from(u32::from_be_bytes(array(tail, 0).map_err(port_error)?))
            .map_err(|_| E::Rejected)?;
        let end = size.checked_add(4).ok_or(E::Rejected)?;
        out.push(
            Object::decode(tail.get(4..end).ok_or(E::Rejected)?, boundary())
                .map_err(|_| E::Rejected)?,
        );
        tail = tail.get(end..).ok_or(E::Rejected)?;
    }
    Ok(out)
}
impl<T: Port, S: Store> NativeHost<T, S> {
    pub fn new(port: T, sender: S, receiver: S, config: Config) -> Result<Self, E> {
        let sender = Client::new(sender).map_err(local_error)?;
        let receiver = Client::new(receiver).map_err(local_error)?;
        for (s, d) in [
            (&sender, &config.outgoing),
            (&receiver, &config.incoming.direction),
        ] {
            let snapshot = s.snapshot().map_err(local_error)?;
            if snapshot.receiver.context != d.context || snapshot.receiver.direction != d.direction
            {
                return Err(E::Rejected);
            }
        }
        Ok(Self {
            port,
            sender,
            receiver,
            config,
            authenticated: false,
            stream: None,
            events: VecDeque::new(),
            published_cursor: None,
            deferred_admissions: BTreeMap::new(),
            clock: now,
            login_clock: crate::login_clock::now,
            #[cfg(feature = "proto-network")]
            login_stage: stage::CONNECT_TLS,
            #[cfg(feature = "proto-network")]
            login_failure: None,
            #[cfg(feature = "proto-network")]
            receive_totals: [0; 5],
        })
    }
    /// Installs a numeric-only stage observer for this owning host.
    pub fn timing_observer(&mut self, observer: crate::TimingObserver) {
        self.sender.observer = Some(observer);
        self.receiver.observer = Some(observer);
    }
    fn exchange(&mut self, op: Operation, values: &[&[u8]]) -> Result<Response, E> {
        let b = request(op, values)?;
        let result = self
            .port
            .exchange(Request::decode(MESSAGES, &b).map_err(port_error)?);
        self.port_result(result)
    }
    fn port_result<V>(
        &mut self,
        result: Result<V, sigrelay_relay_interface::Error>,
    ) -> Result<V, E> {
        result.map_err(|error| {
            self.clear();
            port_error(error)
        })
    }
    fn login(&mut self) -> Result<Event, E> {
        self.authenticated = false;
        self.login_stage(stage::CONNECT_TLS);
        self.port.connect_for_login()?;
        self.login_stage(stage::CHALLENGE_EXCHANGE);
        let device = reference(0x9607, self.config.identity.share.device)?;
        self.login_stage(stage::BUDGET_CLOCK);
        let budget = AttemptBudget::with_clock(self.login_clock).map_err(local_error)?;
        self.login_stage(stage::CHALLENGE_EXCHANGE);
        let r = self.exchange(Operation::LoginChallenge, &[&device])?;
        let values = entries(&r)?;
        let challenge = values.first().ok_or(E::Rejected)?.as_bytes();
        self.login_stage(stage::EXPORTER);
        let exporter = self.port.exporter()?;
        self.login_stage(stage::CHALLENGE_VALIDATION);
        let i = &self.config.identity;
        let mut stage = stage::CHALLENGE_VALIDATION;
        let attempt = LoginAttempt::prepare_observed(
            challenge,
            LoginIdentity {
                share: &i.share,
                private: &i.private,
                auth: &i.auth,
                signer: &i.signer,
            },
            &exporter,
            budget,
            |value| stage = value,
        );
        drop(exporter);
        self.login_stage(stage);
        let attempt = attempt.map_err(local_error)?;
        self.login_stage(stage::PROOF_SUBMISSION);
        let mut emitter = submit::Login {
            port: &mut self.port,
            error: None,
        };
        let mut stage = stage::PROOF_SUBMISSION;
        if let Err(error) = attempt.submit_observed(&mut emitter, |value| stage = value) {
            let error = emitter.error.unwrap_or_else(|| local_error(error));
            if emitter.error.is_none() {
                self.login_stage(stage);
            }
            return Err(error);
        }
        self.authenticated = true;
        self.login_stage(stage::LOCAL_STORAGE);
        self.state()
    }
    fn login_stage(&mut self, stage: u32) {
        #[cfg(feature = "proto-network")]
        {
            self.login_stage = stage;
        }
        #[cfg(not(feature = "proto-network"))]
        let _ = stage;
    }
    fn state(&self) -> Result<Event, E> {
        let cursor = self.receiver.snapshot().map_err(local_error)?.cursor;
        Ok(Event::new(EventKind::State, Outcome::None, [0; 32], cursor))
    }
    fn history(&self, index: u64) -> Result<Event, E> {
        let state = self.receiver.snapshot().map_err(local_error)?;
        let total = u64::try_from(state.history.len()).map_err(|_| E::InternalFailure)?;
        if index >= total {
            let mut event = Event::simple(EventKind::Idle, Outcome::None);
            event.position.ordinal = total;
            return Ok(event);
        }
        let row = state
            .history
            .get(usize::try_from(index).map_err(|_| E::InternalFailure)?)
            .ok_or(E::InternalFailure)?;
        Event::message(row, index, total)
    }
    fn verify_pending(&mut self) -> Result<(), E> {
        let sent = self.sender.barrier().map_err(local_error)?;
        let received = self.receiver.barrier().map_err(local_error)?;
        if sent || received {
            self.events.clear();
            self.published_cursor = None;
        }
        Ok(())
    }
    fn clear(&mut self) {
        if let Some(stream) = self.stream.take() {
            self.port.cancel(stream.id);
        }
        self.port.disconnect();
        self.authenticated = false;
        self.events.clear();
        self.published_cursor = None;
    }
    fn invitation(&self, b: &[u8], clock: u64) -> Result<Event, E> {
        use crate::invitations::{fetched, FetchError};
        let result = (|| {
            let pointer = sigrelay_crypto::invitation::Pointer {
                environment: array(b, 0).map_err(|_| FetchError::Integrity)?,
                fetch_id: array(b, 32).map_err(|_| FetchError::Integrity)?,
                capability_digest: array(b, 64).map_err(|_| FetchError::Integrity)?,
            };
            let id = array(b, 112).map_err(|_| FetchError::Integrity)?;
            fetched(
                b.get(144..).ok_or(FetchError::Integrity)?,
                &id,
                &pointer,
                clock,
            )
        })();
        Ok(match result {
            Ok(_) => Event::simple(EventKind::Invitation, Outcome::InvitationValid),
            Err(error) => Event::invitation_failure(error),
        })
    }

    fn dispatch(&mut self, c: Command<'_>) -> Result<Event, E> {
        if !matches!(
            c,
            Command::Invitation(_)
                | Command::Login
                | Command::Cancel
                | Command::History(_)
                | Command::Pending(_)
                | Command::Status
        ) {
            self.verify_pending()?;
        }
        match c {
            Command::Status => return self.state(),
            Command::History(index) => return self.history(index),
            Command::Pending(index) => return self.pending(index),
            Command::AcknowledgeExpired(id) => return self.acknowledge_expired(id),
            Command::Cancel => {
                self.clear();
                self.verify_pending()?;
                return self.state();
            }
            Command::Reconnect => {
                self.clear();
                self.port.reconnect().map_err(port_error)?;
                return self.state();
            }
            Command::Invitation(b) => return self.invitation(b, (self.clock)()?),
            Command::Login if self.stream.is_some() => {
                self.login_stage(stage::ACCOUNT_BUSY);
                return Err(E::Busy);
            }
            Command::Login => {
                self.login_stage(stage::LOCAL_STORAGE);
                self.verify_pending()?;
                return self.login();
            }
            Command::Next if !self.events.is_empty() => return self.next(),
            _ => (),
        }
        if !self.authenticated {
            return Err(E::Rejected);
        }
        self.cleanup_known_admissions()?;
        match c {
            Command::Send(text) => self.send(text, (self.clock)()?),
            Command::Retry(id) => self.resend(id, false, self.clock),
            Command::Refresh(id) => self.resend(id, true, self.clock),
            Command::Fetch => self.fetch(false),
            Command::Subscribe => self.fetch(true),
            Command::Next => self.next(),
            Command::HighWater => self.high_water(),
            _ => Err(E::Unsupported),
        }
    }
}
impl<T: Port, S: Store + Send> Host for NativeHost<T, S> {
    fn execute(&mut self, c: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        #[cfg(feature = "proto-network")]
        {
            self.login_failure = None;
        }
        let result = self.dispatch(c);
        #[cfg(feature = "proto-network")]
        if matches!(c, Command::Login) && result.is_err() {
            self.login_failure = Some(self.login_stage);
        }
        if matches!(result, Err(E::Disconnected | E::StreamEnded))
            || (matches!(c, Command::Login)
                && result.is_err()
                && !(matches!(result, Err(E::Busy)) && self.stream.is_some()))
        {
            self.clear();
        }
        let mut e = result?;
        e.flags |= u32::from(self.authenticated) | if self.stream.is_some() { 2 } else { 0 };
        if !self.sender.needs_settle()
            && !self.receiver.needs_settle()
            && !self
                .deferred_admissions
                .values()
                .any(|admission| admission.cleanup_pending)
        {
            e.flags |= event::SETTLED;
        }
        e.encode()
    }
    fn close(&mut self) {
        #[cfg(feature = "proto-network")]
        {
            self.login_failure = None;
        }
        self.clear();
    }
}
impl<T: Port, S: Store> Drop for NativeHost<T, S> {
    fn drop(&mut self) {
        self.clear();
    }
}
#[cfg(any(test, feature = "proto-app"))]
pub mod reference_fixture;
#[cfg(test)]
mod tests;

#[cfg(feature = "proto-network")]
pub mod network;

#[cfg(feature = "proto-network")]
impl<T: Port, S: Store + Send> crate::benchmark::Observed for NativeHost<T, S> {
    fn receive_totals(&self) -> [u64; 5] {
        self.receive_totals
    }
    fn login_failure_stage(&self) -> Option<u32> {
        self.login_failure
    }
}
