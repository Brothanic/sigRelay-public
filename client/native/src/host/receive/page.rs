//! Pure request-bound validation shared by intake and targeted repair.
use super::{array, boundary, port_error, Kind, Object, Operation, Request, Response, StreamId, E};
use sha2::{Digest, Sha384};
use sigrelay_wire::codec::{Core, FetchPosition, MAX_FETCH_ENVELOPES};

/// The page position cap as a FETCH `max_entries`. A marker and its companion
/// occupy one position (V2-RELAY-038).
pub(super) const PAGE_POSITIONS: u16 = 64;
const _: () = assert!(PAGE_POSITIONS as usize == MAX_FETCH_ENVELOPES);

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Authority {
    pub queue: [u8; 32],
    pub direction_context: [u8; 32],
    pub device: [u8; 32],
    pub generation: u64,
    pub entitled_after: u64,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Purpose {
    Intake,
    // Used by the downstream repair driver with exactly the same page checks.
    #[allow(dead_code)]
    Repair,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Scope {
    authority: Authority,
    request_id: [u8; 32],
    operation: Operation,
    requested_after: u64,
    previous_push_end: Option<u64>,
    limit: u16,
    purpose: Purpose,
}

impl Scope {
    pub(super) fn from_request(
        request: &Request<'_>,
        authority: Authority,
        purpose: Purpose,
    ) -> Result<Self, E> {
        match request.operation {
            Operation::Fetch => (),
            Operation::Subscribe if purpose == Purpose::Intake => (),
            _ => return Err(E::Rejected),
        }
        let entries = request.entries().map_err(port_error)?;
        let [fetch] = entries.as_slice() else {
            return Err(E::Rejected);
        };
        let body = fetch.core().body();
        if fetch.core().kind() != Kind::Fetch
            || array::<32>(body, 8).map_err(port_error)? != authority.queue
        {
            return Err(E::Rejected);
        }
        let limit = u16::from_be_bytes(array(body, 48).map_err(port_error)?);
        let wait = u32::from_be_bytes(array(body, 50).map_err(port_error)?);
        if !(1..=PAGE_POSITIONS).contains(&limit) {
            return Err(E::Rejected);
        }
        // V2-RECV-051: a targeted repair probe asks for one entry and does not wait.
        // Its owner chooses from_seq = skipped_seq - 1; this scope binds that bound.
        if purpose == Purpose::Repair && (limit != 1 || wait != 0) {
            return Err(E::Rejected);
        }
        Ok(Self {
            authority,
            request_id: request.id,
            operation: request.operation,
            requested_after: u64::from_be_bytes(array(body, 40).map_err(port_error)?),
            previous_push_end: None,
            limit,
            purpose,
        })
    }

    pub(super) fn authorized_by(&self, current: Authority) -> bool {
        self.authority == current
    }

    /// The caller advances this only after successful intake on the active,
    /// ordered subscription. The response has no declared lower bound.
    pub(super) fn push_intaken(&mut self, end: u64) {
        self.previous_push_end = Some(end);
    }

    fn lower_bound(&self) -> u64 {
        self.previous_push_end.unwrap_or(self.requested_after)
    }
}

/// The request scope fields the protected journal persists and re-verifies with a
/// referenced page (V2-RECV-043; unit 4). Read-only: a scope is formed only from
/// an issued request.
#[allow(dead_code)]
impl Scope {
    pub(super) fn authority(&self) -> Authority {
        self.authority
    }
    pub(super) fn request_id(&self) -> [u8; 32] {
        self.request_id
    }
    pub(super) fn operation(&self) -> Operation {
        self.operation
    }
    /// The exclusive lower bound this page answers: the request's `from_seq`, or
    /// the preceding intaken push's end on an ordered subscription.
    pub(super) fn bound(&self) -> u64 {
        self.lower_bound()
    }
    pub(super) fn limit(&self) -> u16 {
        self.limit
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::host) struct ActiveStream {
    pub(in crate::host) id: StreamId,
    pub(super) scope: Scope,
}

pub(super) struct ValidatedPage<'a> {
    // Unit 4 journals these exact bytes with the request scope.
    #[allow(dead_code)]
    bytes: &'a [u8],
    scope: Scope,
    last_seq: Option<u64>,
    positions: Vec<FetchPosition<'a>>,
}

pub(super) struct IntakePage<'a>(ValidatedPage<'a>);

impl<'a> ValidatedPage<'a> {
    pub(super) fn positions(&self) -> &[FetchPosition<'a>] {
        &self.positions
    }

    pub(super) fn into_intake(self) -> Result<IntakePage<'a>, E> {
        if self.scope.purpose != Purpose::Intake {
            return Err(E::Rejected);
        }
        Ok(IntakePage(self))
    }
}

impl<'a> IntakePage<'a> {
    pub(super) fn last_seq(&self) -> Option<u64> {
        self.0.last_seq
    }

    pub(super) fn positions(&self) -> &[FetchPosition<'a>] {
        self.0.positions()
    }

    #[allow(dead_code)]
    pub(super) fn journal_input(&self) -> (&'a [u8], Scope, Option<(u64, u64)>) {
        let page = &self.0;
        (
            page.bytes,
            page.scope,
            page.last_seq.map(|end| (page.scope.lower_bound(), end)),
        )
    }
}

pub(super) fn validate<'a>(
    response: &'a Response,
    scope: Scope,
    current: Authority,
) -> Result<ValidatedPage<'a>, E> {
    if !scope.authorized_by(current) {
        return Err(E::Rejected);
    }
    let bytes = response.as_bytes();
    let decoded = Object::decode(bytes, boundary()).map_err(|_| E::Rejected)?;
    // Bind the request before any status-specific result: a TRY_LATER for another
    // request is a refusal here, not this request's Unavailable.
    if array::<32>(decoded.core().body(), 40).map_err(port_error)? != scope.request_id {
        return Err(E::Rejected);
    }
    let status = u16::from_be_bytes(array(decoded.core().body(), 72).map_err(port_error)?);
    match status {
        0x9200 => (),
        0x9203 => return Err(E::Unavailable),
        _ => return Err(E::Rejected),
    }
    let page = decoded
        .fetch_page(scope.operation as u16)
        .map_err(|_| E::Rejected)?;
    let floor = scope.lower_bound().max(current.entitled_after);
    if page.request_id() != scope.request_id
        || page.queue() != current.queue
        || page.count() > scope.limit
        || page.first_seq().is_some_and(|seq| seq <= floor)
    {
        return Err(E::Rejected);
    }

    let mut positions = Vec::with_capacity(usize::from(page.count()));
    for position in page.positions() {
        let position = position.map_err(|_| E::Rejected)?;
        validate_position(&position, &current.direction_context)?;
        positions.push(position);
    }
    Ok(ValidatedPage {
        bytes,
        scope,
        last_seq: page.last_seq(),
        positions,
    })
}

fn validate_position(position: &FetchPosition<'_>, context: &[u8; 32]) -> Result<(), E> {
    // Both A.4 and A.7 begin with the tuple and direction_context_id.
    if position.object.get(24..56) != Some(context.as_slice()) {
        return Err(E::Rejected);
    }
    match (position.kind, position.companion) {
        (Kind::MessageEnvelope, None) => final_digest(position.object),
        (Kind::ReleaseMarker, Some(companion)) => companion_digest(position.object, companion),
        _ => Err(E::Rejected),
    }
}

fn final_digest(bytes: &[u8]) -> Result<(), E> {
    let end = bytes.len().checked_sub(48).ok_or(E::Rejected)?;
    let (prefix, digest) = bytes.split_at_checked(end).ok_or(E::Rejected)?;
    let computed: [u8; 48] = Sha384::digest(prefix).into();
    if computed.as_slice() != digest {
        return Err(E::Rejected);
    }
    Ok(())
}

fn companion_digest(marker: &[u8], companion: &[u8]) -> Result<(), E> {
    const SIGNED_ITEM_TRAILER: usize = 3377 + 48; // One HSig and the final wrapper digest.
    let marker_kind = u16::from_be_bytes(array(marker, 64).map_err(port_error)?);
    let (kind, end) = if marker_kind == 0x9013 {
        (Kind::ReserveRelease, companion.len())
    } else {
        final_digest(companion)?;
        let end = companion
            .len()
            .checked_sub(SIGNED_ITEM_TRAILER)
            .ok_or(E::Rejected)?;
        (Kind::ReleaseItemCore, end)
    };
    let body = companion.get(16..end).ok_or(E::Rejected)?;
    let core = Core::decode(kind, body, boundary()).map_err(|_| E::Rejected)?;
    let mut frame = vec![0; body.len().checked_add(28).ok_or(E::Rejected)?];
    let len = core
        .encode_digest_into(&mut frame)
        .map_err(|_| E::Rejected)?;
    let digest: [u8; 48] = Sha384::digest(frame.get(..len).ok_or(E::Rejected)?).into();
    if marker.get(68..116) != Some(digest.as_slice()) {
        return Err(E::Rejected);
    }
    Ok(())
}
