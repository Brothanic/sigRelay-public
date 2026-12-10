//! Public structural fixtures shared by the trace and the engine adapters: headers, envelopes, `SUBMIT`
//! requests and the decoding of an engine's submit result. Not authenticated content.
use super::{Currency, Id, Outcome};
use sigrelay_relay_interface::{array, boundary, container, object, storage, Error, Operation};
use sigrelay_wire::{
    codec::{Kind, Object},
    contexts::MessageHeader,
    SelectedWireProfile as P,
};

/// Relay time of every fixture (both engine fixtures start their clock at 100 ms).
pub const CLOCK: u64 = 100;
/// The send deadline of every fixture header, current at [`CLOCK`].
pub const DEADLINE: u64 = 100_000;

/// The first attempt of logical send `message`: a header current for `currency`, naming
/// `sender_control_generation`, with logical and attempt ids `[message; 32]`. An exact retry resends it unchanged.
pub fn header(currency: &Currency, sender_control_generation: u64, message: u8) -> MessageHeader {
    attempt(currency, sender_control_generation, message, message)
}

/// Another attempt of logical send `message`, such as a refresh (V2-RECV-031): logical id `[message; 32]` and its
/// own attempt id `[attempt; 32]`, under `currency`.
pub fn attempt(
    currency: &Currency,
    sender_control_generation: u64,
    message: u8,
    attempt: u8,
) -> MessageHeader {
    let [k_p0, k_p1] = currency.indices;
    MessageHeader {
        context: currency.context,
        direction: currency.direction,
        item: currency.item,
        slot: 0,
        key_id: currency.key_id,
        k_p0,
        k_p1,
        sender_generation: sender_control_generation,
        logical_id: [message; 32],
        attempt_id: [attempt; 32],
        deadline: DEADLINE,
        bucket: 0x8700,
    }
}

/// A complete `MessageEnvelope` around `header`, in the smallest bucket, laid out as the shared suite's, with the
/// real V2-WIRE-007 `final_envelope_digest` written after framing (RELAY-A6B, F2-opus-02: the relay refuses any
/// other).
pub fn envelope(header: &MessageHeader) -> Result<Vec<u8>, Error> {
    let mut b = header
        .encode(boundary())
        .map_err(|_| Error::Rejected)?
        .to_vec();
    b.extend([0; 1120]);
    b.extend(348u32.to_be_bytes());
    b.extend([0; 348]);
    b.extend([1; 48]); // placeholder; replaced by the digest below
    let mut raw = object(Kind::MessageEnvelope, &b)?;
    let end = raw.len().checked_sub(48).ok_or(Error::Rejected)?;
    let digest = storage::final_digest(raw.get(..end).ok_or(Error::Rejected)?);
    raw.get_mut(end..)
        .ok_or(Error::Rejected)?
        .copy_from_slice(&digest);
    Ok(raw)
}

/// A `SUBMIT` relay request for `header` on `route`.
pub fn submit_request(route: Id, header: &MessageHeader) -> Result<Vec<u8>, Error> {
    let mut r = P::TUPLE.to_vec();
    r.extend(0x9600u16.to_be_bytes());
    r.extend(route);
    let route = object(Kind::Ref, &r)?;
    container(
        Kind::RelayRequest,
        [9; 32],
        Operation::Submit as u16,
        &[&route, &envelope(header)?],
    )
}

/// Send a well-formed fixture attempt through the actual storage dispatch.
pub fn execute_submit(
    store: &mut impl storage::Storage,
    principal: storage::Principal,
    route: Id,
    header: &MessageHeader,
    limits: &sigrelay_relay_interface::rate::Ledger,
) -> Result<Vec<Vec<u8>>, Error> {
    let bytes = submit_request(route, header)?;
    let request =
        sigrelay_relay_interface::Request::decode(sigrelay_relay_interface::MESSAGES, &bytes)?;
    store.execute(storage::input(&request, principal, limits)?)
}

/// An engine's `Storage::execute` result for a `SUBMIT`, as an [`Outcome`]. `Err(Rejected)` is the relay-level
/// `REJECTED`; any other error, or a result that is not exactly one well-formed `SubmitResult`, is an error.
pub fn outcome(result: Result<Vec<Vec<u8>>, Error>) -> Result<Outcome, Error> {
    let entries = match result {
        Ok(entries) => entries,
        Err(Error::Rejected) => return Ok(Outcome::Rejected),
        Err(e) => return Err(e),
    };
    let [entry] = entries.as_slice() else {
        return Err(Error::Rejected);
    };
    let o = Object::decode(entry, boundary()).map_err(|_| Error::Rejected)?;
    if o.core().kind() != Kind::SubmitResult {
        return Err(Error::Rejected);
    }
    let body = o.core().body();
    let status = u16::from_be_bytes(array(body, 8)?);
    let (seq, at) = option(body, 10)?;
    let (ordinal, at) = option(body, at)?;
    let (marker, _) = option(body, at)?;
    match (status, seq, ordinal, marker) {
        (0x9201, Some(seq), Some(ordinal), None) => Ok(Outcome::Admitted { seq, ordinal }),
        (0x9202, None, None, Some(marker)) => Ok(Outcome::StaleRefresh { marker }),
        (0x9204, None, None, None) => Ok(Outcome::SubmitRejected),
        _ => Err(Error::Rejected),
    }
}

fn option(body: &[u8], at: usize) -> Result<(Option<u64>, usize), Error> {
    let next = at.checked_add(2).ok_or(Error::Rejected)?;
    match u16::from_be_bytes(array(body, at)?) {
        1 => Ok((None, next)),
        2 => Ok((
            Some(u64::from_be_bytes(array(body, next)?)),
            next.checked_add(8).ok_or(Error::Rejected)?,
        )),
        _ => Err(Error::Rejected),
    }
}
