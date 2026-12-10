#![forbid(unsafe_code)]
//! Memory-only connection authority (V2-RELAY-010/011, INV-7). The owner holds
//! one instance per actual client TLS connection; Drop forgets all session state.
use crate::clock::{LoginDeadline, LoginStart};
use rustls::ServerConnection;
use sigrelay_crypto::login::{relay::Challenge, AuthPin, SharePin, CHALLENGE_LIFETIME_MS};
use sigrelay_relay_interface::{
    array, boundary, container,
    rate::{Keyspace, Ledger},
    storage::{self, AuthorityId, Principal, Storage},
    Error, Operation, Request,
};
use sigrelay_wire::codec::Kind;
use std::{sync::Arc, time::Duration};
use zeroize::Zeroizing;
pub mod clock;
pub mod tls;
// V2-GATE-007: unknown-device challenges are unresolved outside PROTO.
#[cfg(feature = "v2-dev-2-proto")]
const LOGIN_ENABLED: bool = true;
#[cfg(not(feature = "v2-dev-2-proto"))]
const LOGIN_ENABLED: bool = false;

/// Public verification and encapsulation pins for one device.
pub type DeviceKeys = (Principal, SharePin, AuthPin);

/// I2 public binding lookup. Unknown/disabled devices return the same coarse error.
pub trait Devices {
    fn current(&self, device: [u8; 32]) -> Result<DeviceKeys, Error>;
    /// Login lookup, including replacement and proof revalidation. Bound
    /// all waits by `deadline`; refuse if a result cannot be obtained before it.
    fn login_current(&self, device: [u8; 32], deadline: LoginDeadline)
        -> Result<DeviceKeys, Error>;
    /// Pre-storage SUBMIT hook. PostgreSQL-backed hosts return `Ok(())` here:
    /// storage checks messaging participation and the exact device relationship grant
    /// under the writer lock before replay. An early relationship refusal would bypass
    /// the held-gate `TRY_LATER` response.
    fn admit(&self, principal: Principal, route: [u8; 32]) -> Result<(), Error>;
}

const CHALLENGE_WINDOW: Duration = Duration::from_millis(CHALLENGE_LIFETIME_MS);

struct Pending {
    principal: Principal,
    challenge: Challenge,
    deadline: LoginDeadline,
}

/// A relay session bound to its TLS connection, served through [`Self::serve`].
///
/// The synchronous exchange helper is available only in the edge's unit tests.
///
/// ```compile_fail
/// use sigrelay_relay_edge::{Connection, Devices};
/// use sigrelay_relay_interface::{storage::Storage, Request};
///
/// fn exchange(
///     connection: &mut Connection,
///     request: Request<'_>,
///     devices: &impl Devices,
///     store: &mut impl Storage,
/// ) {
///     let _ = connection.exchange(request, 0, devices, store);
/// }
/// ```
pub struct Connection {
    tls: ServerConnection,
    pending: Option<Pending>,
    session: Option<Principal>,
    /// Phase deadlines of `serve` ([`http::WINDOWS`]; unit tests shorten them).
    windows: http::Windows,
    /// From the host's TCP accept or, without an accept sample, the start of `serve`.
    login_by: Option<LoginDeadline>,
    limits: Arc<Ledger>,
}
impl Connection {
    /// `limits` is the serving process's one rate ledger, shared by every accepted connection (V2-META-012).
    pub fn new(tls: ServerConnection, limits: Arc<Ledger>) -> Self {
        Self {
            tls,
            pending: None,
            session: None,
            windows: http::WINDOWS,
            login_by: None,
            limits,
        }
    }
    /// Record the accept boundary so the Login window also covers storage attachment.
    pub fn accepted_at(&mut self, at: LoginStart) -> Result<(), Error> {
        self.login_by = Some(at.deadline(self.windows.login)?);
        Ok(())
    }
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, Error> {
        if self.tls.is_handshaking() {
            return Err(Error::Rejected);
        }
        self.tls
            .export_keying_material(
                Zeroizing::new([0; 32]),
                b"EXPORTER-Channel-Binding",
                Some(&[]),
            )
            .map_err(|_| Error::Rejected)
    }
    fn check_page_authority(
        &mut self,
        request: &Request<'_>,
        first: Option<u64>,
        grant: Option<AuthorityId>,
        devices: &impl Devices,
        store: &mut impl Storage,
    ) -> Result<(), Error> {
        let principal = self.session.ok_or(Error::Rejected)?;
        let read = storage::page_read(request, principal)?;
        Self::check_current(&mut self.session, principal, devices)?;
        store.check_page_authority(read, grant, first)
    }

    fn check_current(
        session: &mut Option<Principal>,
        principal: Principal,
        devices: &impl Devices,
    ) -> Result<(), Error> {
        match devices.current(principal.device) {
            Ok((current, ..)) if current == principal => Ok(()),
            Ok(_) | Err(Error::Rejected) => {
                *session = None;
                Err(Error::Rejected)
            }
            Err(error) => Err(error),
        }
    }
    /// The container answering `request`, before any operation-specific response decode.
    /// A stream producer classifies it with `Push::select` (V2-RELAY-039).
    pub(crate) fn respond(
        &mut self,
        request: &Request<'_>,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
        storage: &mut impl Storage,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<u8>, Error> {
        self.check_pending(clock)?;
        let result = self.execute(request, clock, devices, storage, grant);
        self.check_pending(clock)?;
        // Deliberately coarsen all recipient-dependent failures (V2-RELAY-021): one generic
        // REJECTED, or TRY_LATER for an outage (V2-RELAY-022). NO_ANSWER ends the connection
        // without a status, whether a write outcome is unknown or a read cut could not be proved.
        let (status, entries) = match result {
            Ok(entries) => (0x9200, entries),
            Err(e) => (storage::refusal(e)?, Vec::new()),
        };
        let refs: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
        container(Kind::RelayResponse, request.id, status, &refs)
    }
    fn check_pending(&mut self, clock: &impl Fn() -> Result<u64, Error>) -> Result<(), Error> {
        let Some(pending) = &self.pending else {
            return Ok(());
        };
        if pending.deadline.check().is_err() || clock()? > pending.challenge.expires_at() {
            self.pending = None;
            if self.login_by.is_some() {
                return Err(Error::Disconnected);
            }
        }
        Ok(())
    }

    fn pending_cap(&self, cap: Option<LoginDeadline>) -> Option<LoginDeadline> {
        match self.pending.as_ref() {
            Some(pending) => Some(cap.map_or(pending.deadline, |by| by.min(pending.deadline))),
            None => cap,
        }
    }
    fn execute(
        &mut self,
        request: &Request<'_>,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
        store: &mut impl Storage,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        match request.operation {
            Operation::LoginChallenge => self.issue_challenge(request, clock, devices),
            Operation::Login => {
                self.verify_login(request, clock, devices)?;
                Ok(Vec::new())
            }
            _ => {
                let principal = self.session.ok_or(Error::Rejected)?;
                let input = storage::input(request, principal, &self.limits)?;
                // V2-RECV-032 step 1: the decoded A.7 must bind its framed prefix before live lookup.
                if matches!(&input, storage::Input::Submit(a) if !storage::final_digest_matches(a.envelope))
                {
                    return Err(Error::Rejected);
                }
                let current = Self::check_current(&mut self.session, principal, devices);
                if let Err(Error::Rejected) = current {
                    if let storage::Input::Submit(a) = input {
                        store.check_stale_submit(a)?;
                    }
                    return Err(Error::Rejected);
                }
                current?;
                // The route limit travels with the admission; the backend charges it after replay, deadline and
                // currency, and refuses with inner TRY_LATER inside OK (V2-RELAY-022).
                if let storage::Input::Submit(ref a) = input {
                    devices.admit(principal, a.route)?;
                }
                match input {
                    storage::Input::Fetch(read) => store.read_page(read, grant),
                    _ => store.execute(input),
                }
            }
        }
    }

    fn issue_challenge(
        &mut self,
        request: &Request<'_>,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
    ) -> Result<Vec<Vec<u8>>, Error> {
        if !LOGIN_ENABLED || self.session.is_some() {
            return Err(Error::Rejected);
        }
        let entries = request.entries()?;
        let device = array(entries.first().ok_or(Error::Rejected)?.core().body(), 10)?;
        // V2-META-012, V2-RELAY-013: debit the presented ref before any lookup.
        self.limits
            .charge(Keyspace::Login, device)
            .map_err(|_| Error::Backpressure)?;
        let lookup_by = match self.pending_cap(self.login_by) {
            Some(by) => by,
            None => LoginStart::now()?.deadline(CHALLENGE_WINDOW)?,
        };
        lookup_by.check()?;
        let (principal, share, auth) = devices.login_current(device, lookup_by)?;
        lookup_by.check()?;
        if principal.device != share.device || principal.generation != share.generation {
            return Err(Error::Rejected);
        }
        // The wire expiry is inclusive. The original accept cutoff is still exclusive.
        let deadline = LoginStart::now()?.deadline(
            self.windows
                .challenge
                .saturating_add(Duration::from_millis(1)),
        )?;
        let challenge = Challenge::issue(&share, auth, self.exporter()?, clock()?, boundary())
            .map_err(|_| Error::Rejected)?;
        let bytes = challenge.bytes().to_vec();
        deadline.check()?;
        lookup_by.check()?;
        // Refusals leave the old live slot intact. Installation retires it.
        self.pending = Some(Pending {
            principal,
            challenge,
            deadline,
        });
        Ok(vec![bytes])
    }

    fn verify_login(
        &mut self,
        request: &Request<'_>,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
    ) -> Result<(), Error> {
        let Pending {
            principal,
            mut challenge,
            deadline,
        } = self.pending.take().ok_or(Error::Rejected)?;
        let by = self.login_by.map_or(deadline, |by| by.min(deadline));
        if !challenge.live_at(clock()?) || by.check().is_err() {
            return Err(Error::Rejected);
        }
        let current = devices.login_current(principal.device, by)?.0;
        if current != principal {
            return Err(Error::Rejected);
        }
        by.check().map_err(|_| Error::Rejected)?;
        let entries = request.entries()?;
        challenge
            .verify(
                entries.first().ok_or(Error::Rejected)?.as_bytes(),
                &*self.exporter()?,
                clock()?,
                boundary(),
            )
            .map_err(|_| Error::Rejected)?;
        if !challenge.live_at(clock()?) || by.check().is_err() {
            return Err(Error::Rejected);
        }
        self.session = Some(principal);
        Ok(())
    }

    pub fn disconnect(&mut self) {
        self.pending = None;
        self.session = None;
        self.login_by = None;
        self.tls.send_close_notify();
    }
}
pub mod http;

#[cfg(test)]
mod tests;
