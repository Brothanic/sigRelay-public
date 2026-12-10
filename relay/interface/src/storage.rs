//! §15 admission/storage whitelist. No TLS exporter, challenge, proof, IP or
//! session token crosses this boundary. Admission uses the device only for
//! authorization. Custody and replay must not retain the submitter device.
use crate::{
    array, boundary,
    rate::{Ledger, RouteQuota},
    Error, Operation, Request,
};
use sigrelay_wire::{
    codec::{Core, Kind, Object},
    contexts::MessageHeader,
};
/// Opaque lifetime of one enrollment or queue grant, internal to the relay.
pub type AuthorityId = [u8; 16];

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Principal {
    pub account: [u8; 32],
    pub device: [u8; 32],
    pub generation: u64,
    pub enrollment: AuthorityId,
}
pub struct Admission<'a> {
    pub account: [u8; 32],
    pub device: [u8; 32],
    pub generation: u64,
    pub enrollment: AuthorityId,
    pub route: [u8; 32],
    pub envelope: &'a [u8],
    /// The serving process's route limit for this request's route (V2-META-012), memory only. The backend reserves
    /// it inside its serialized admission; SQL never sees it.
    pub quota: RouteQuota<'a>,
}
impl Admission<'_> {
    /// Validate the envelope at the direct storage boundary (V2-RECV-032 step 1).
    pub fn header(&self) -> Result<MessageHeader, Error> {
        let b = boundary();
        let envelope = Object::decode(self.envelope, b).map_err(|_| Error::Rejected)?;
        if envelope.core().kind() != Kind::MessageEnvelope || !final_digest_matches(self.envelope) {
            return Err(Error::Rejected);
        }
        let header = envelope.core().body().get(..224).ok_or(Error::Rejected)?;
        let core = Core::decode(Kind::MessageHeader, header, b).map_err(|_| Error::Rejected)?;
        MessageHeader::decode(&core).map_err(|_| Error::Rejected)
    }
}
#[derive(Clone, Copy)]
pub struct Read {
    pub principal: Principal,
    pub queue: [u8; 32],
    pub after: u64,
    pub limit: u16,
}

/// Validate I10 against the authorized queue head. Equal means an idempotent
/// acknowledgement. Before a forward write the store also excludes known markers.
pub fn cursor_advances(
    current: (u64, u64),
    next: (u64, u64),
    head: (u64, u64),
) -> Result<bool, Error> {
    if next == current {
        return Ok(false);
    }
    let positions = next.0.checked_sub(current.0).ok_or(Error::Rejected)?;
    let envelopes = next.1.checked_sub(current.1).ok_or(Error::Rejected)?;
    let remaining = head.0.checked_sub(next.0).ok_or(Error::Rejected)?;
    let remaining_envelopes = head.1.checked_sub(next.1).ok_or(Error::Rejected)?;
    if envelopes == 0 || envelopes > positions || remaining_envelopes > remaining {
        return Err(Error::Rejected);
    }
    Ok(true)
}

pub enum Input<'a> {
    Submit(Admission<'a>),
    Fetch(Read),
    Cursor {
        principal: Principal,
        queue: [u8; 32],
        seq: u64,
        ordinal: u64,
    },
    HighWater {
        principal: Principal,
        queue: [u8; 32],
    },
}
/// Result entries are complete SRBE objects, checked before they reach a client.
/// Implementations atomically authorize/check/mutate each command. A subscription
/// invokes Fetch on each wake, rechecking enabled generation and entitlement.
///
/// Outcomes (V2-RELAY-022): `Ok` once the command was processed, including a write that
/// committed while its serving permit ended; `Err(Rejected)` refused it and changed nothing;
/// `Err(Disconnected | Backpressure)` could not process it now (an outage: closed gate,
/// ended permit, lost server connection) and changed nothing. See [`NO_ANSWER`] for a silent close.
pub trait Storage {
    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error>;

    /// Check serving availability for a SUBMIT whose session the edge invalidated.
    /// Gated backends use the same permit and authority lookup as ordinary SUBMIT.
    /// This path must never reach replay or admission.
    fn check_stale_submit(&mut self, _: Admission<'_>) -> Result<(), Error> {
        Ok(())
    }

    /// Select against one grant for the entire FETCH wait or SUBSCRIBE stream.
    /// Mutable-authority stores capture the first grant in the selection snapshot.
    fn read_page(
        &mut self,
        read: Read,
        _grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        self.execute(Input::Fetch(read))
    }

    /// Recheck live queue entitlement at publication, without selecting another page.
    /// Backends with mutable queue authority must override this. Fixed-authority
    /// adapters can rely on selection and the edge's live device check.
    fn check_page_authority(
        &mut self,
        _: Read,
        _: Option<AuthorityId>,
        _: Option<u64>,
    ) -> Result<(), Error> {
        Ok(())
    }
}
/// V2-WIRE-007: the final envelope digest is SHA-384 over the complete framed prefix.
pub fn final_digest(prefix: &[u8]) -> [u8; 48] {
    use sha2::Digest;
    sha2::Sha384::digest(prefix).into()
}

/// Check the final digest of a structurally decoded envelope or signed release item.
/// For MessageEnvelope admission this is V2-RECV-032 step 1.
pub fn final_digest_matches(object: &[u8]) -> bool {
    object
        .len()
        .checked_sub(48)
        .and_then(|end| object.split_at_checked(end))
        .is_some_and(|(prefix, digest)| final_digest(prefix).as_slice() == digest)
}

/// End the connection without a status (V2-RELAY-022). A write may have lost its COMMIT
/// acknowledgement, in which case an exact retry reconciles it (V2-RECV-032 step 3).
/// A read may have exhausted its attempts to prove an exact selection, without changing state.
pub const NO_ANSWER: Error = Error::StreamEnded;
/// The container status of a refused command (V2-RELAY-021/022): `REJECTED` (0x9204), or
/// `TRY_LATER` (0x9203) for an outage. Neither depends on recipient state. `Err` for
/// [`NO_ANSWER`], which must not be answered.
pub fn refusal(error: Error) -> Result<u16, Error> {
    match error {
        Error::Rejected => Ok(0x9204),
        Error::Disconnected | Error::Backpressure => Ok(0x9203),
        Error::StreamEnded => Err(NO_ANSWER),
    }
}
/// The queue, exclusive lower bound and maximum of a FETCH or SUBSCRIBE request.
pub(crate) struct Bounds {
    pub(crate) queue: [u8; 32],
    pub(crate) after: u64,
    pub(crate) limit: u16,
}
pub(crate) fn bounds(request: &Request<'_>) -> Result<Bounds, Error> {
    let entries = request.entries()?;
    fetch_bounds(entries.first().ok_or(Error::Rejected)?.core().body())
}
pub fn page_read(request: &Request<'_>, principal: Principal) -> Result<Read, Error> {
    let Bounds {
        queue,
        after,
        limit,
    } = bounds(request)?;
    Ok(Read {
        principal,
        queue,
        after,
        limit,
    })
}
fn fetch_bounds(fetch: &[u8]) -> Result<Bounds, Error> {
    Ok(Bounds {
        queue: array(fetch, 8)?,
        after: u64::from_be_bytes(array(fetch, 40)?),
        limit: u16::from_be_bytes(array(fetch, 48)?),
    })
}
/// `limits` is the ledger of the serving process that accepted the request.
pub fn input<'a>(
    request: &Request<'a>,
    principal: Principal,
    limits: &'a Ledger,
) -> Result<Input<'a>, Error> {
    if matches!(request.operation, Operation::Fetch | Operation::Subscribe) {
        return Ok(Input::Fetch(page_read(request, principal)?));
    }
    let entries = request.entries()?;
    let first = entries.first().ok_or(Error::Rejected)?.core().body();
    match request.operation {
        Operation::Submit => {
            let route = array(first, 10)?;
            Ok(Input::Submit(Admission {
                account: principal.account,
                device: principal.device,
                generation: principal.generation,
                enrollment: principal.enrollment,
                route,
                envelope: entries.get(1).ok_or(Error::Rejected)?.as_bytes(),
                quota: RouteQuota::new(limits, route),
            }))
        }
        Operation::Cursor => Ok(Input::Cursor {
            principal,
            queue: array(first, 8)?,
            seq: u64::from_be_bytes(array(first, 40)?),
            ordinal: u64::from_be_bytes(array(first, 48)?),
        }),
        Operation::HighWater => Ok(Input::HighWater {
            principal,
            queue: array(first, 10)?,
        }),
        _ => Err(Error::Rejected),
    }
}
