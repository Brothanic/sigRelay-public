#![forbid(unsafe_code)]
//! V2-RELAY-001/020/021/034: backend-independent, validated SRBE only.
use sigrelay_wire::{
    codec::{Boundary, Core, Kind, Object, MAX_CONTAINER},
    SelectedWireProfile as P,
};

pub const MAX_WAIT_MS: u32 = 1_000;
pub const MESSAGES: u16 = 0x9500;
pub const LIVE_STREAM: u16 = 0x9501;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Rejected,
    Disconnected,
    Backpressure,
    StreamEnded,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum Operation {
    LoginChallenge = 0x9100,
    Login = 0x9101,
    Submit = 0x9102,
    Fetch = 0x9103,
    Subscribe = 0x9104,
    Cursor = 0x9105,
    HighWater = 0x9106,
}
impl TryFrom<u16> for Operation {
    type Error = Error;
    fn try_from(n: u16) -> Result<Self, Error> {
        match n {
            0x9100 => Ok(Self::LoginChallenge),
            0x9101 => Ok(Self::Login),
            0x9102 => Ok(Self::Submit),
            0x9103 => Ok(Self::Fetch),
            0x9104 => Ok(Self::Subscribe),
            0x9105 => Ok(Self::Cursor),
            0x9106 => Ok(Self::HighWater),
            _ => Err(Error::Rejected),
        }
    }
}
pub fn boundary() -> Boundary<'static> {
    Boundary {
        environment_id: &P::ENVIRONMENT_ID,
        relay_namespace: P::RELAY_NAMESPACE,
        relationship_route: true,
        next_entry_is_envelope: true,
    }
}
/// No Debug/Display: a LOGIN request contains transient proof secrets (INV-7).
pub struct Request<'a> {
    bytes: &'a [u8],
    pub operation: Operation,
    pub id: [u8; 32],
}
impl<'a> Request<'a> {
    pub fn decode(channel: u16, bytes: &'a [u8]) -> Result<Self, Error> {
        if channel != MESSAGES {
            return Err(Error::Rejected);
        }
        let object = Object::decode(bytes, boundary()).map_err(|_| Error::Rejected)?;
        if object.core().kind() != Kind::RelayRequest {
            return Err(Error::Rejected);
        }
        let body = object.core().body();
        let operation = Operation::try_from(u16::from_be_bytes(array(body, 72)?))?;
        Ok(Self {
            bytes,
            operation,
            id: array(body, 40)?,
        })
    }
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes
    }
    pub fn entries(&self) -> Result<Vec<Object<'a>>, Error> {
        let mut tail = self.bytes.get(92..).ok_or(Error::Rejected)?;
        let mut entries = Vec::new();
        while !tail.is_empty() {
            let size = u32::from_be_bytes(array(tail, 0)?) as usize;
            let end = 4usize.checked_add(size).ok_or(Error::Rejected)?;
            entries.push(
                Object::decode(tail.get(4..end).ok_or(Error::Rejected)?, boundary())
                    .map_err(|_| Error::Rejected)?,
            );
            tail = tail.get(end..).ok_or(Error::Rejected)?;
        }
        Ok(entries)
    }
}
pub struct Response(Vec<u8>);
impl Response {
    pub fn decode(request: &Request<'_>, bytes: Vec<u8>) -> Result<Self, Error> {
        let o = Object::decode(&bytes, boundary()).map_err(|_| Error::Rejected)?;
        o.validate_response_for(request.operation as u16, boundary())
            .map_err(|_| Error::Rejected)?;
        if array::<32>(o.core().body(), 40)? != request.id {
            return Err(Error::Rejected);
        }
        Ok(Self(bytes))
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    fn first_page_seq(&self, operation: Operation) -> Result<Option<u64>, Error> {
        let object = Object::decode(&self.0, boundary()).map_err(|_| Error::Rejected)?;
        let page = object
            .fetch_page(operation as u16)
            .map_err(|_| Error::Rejected)?;
        Ok(page.first_seq())
    }

    fn refused(request: &Request<'_>, error: Error) -> Result<Self, Error> {
        Self::decode(
            request,
            container(
                Kind::RelayResponse,
                request.id,
                storage::refusal(error)?,
                &[],
            )?,
        )
    }

    /// Replace a prepared success with a coarse refusal if live authority was lost.
    pub fn check_page_authority(
        self,
        request: &Request<'_>,
        check: impl FnOnce(Option<u64>) -> Result<(), Error>,
    ) -> Result<Self, Error> {
        if matches!(request.operation, Operation::Fetch | Operation::Subscribe)
            && self.as_bytes().get(88..90) == Some(&[0x92, 0])
        {
            if let Err(error) = check(self.first_page_seq(request.operation)?) {
                return Self::refused(request, error);
            }
        }
        Ok(self)
    }
}
/// One SUBSCRIBE selection as a stream producer forms it, before anything is sent
/// (V2-RELAY-039, A6b). Producers classify the selection here, so an idle selection
/// never reaches the SUBSCRIBE response decoder, which refuses an empty push.
pub enum Push {
    /// A successful selection without entries. It is not sent. `more` lets the
    /// producer drain a capped selection; the stream lower bound is unchanged.
    Idle { more: bool },
    /// A push with at least one entry. `last_seq` is the page's validated last
    /// sequence, a marker's included: the next push starts above it.
    Page {
        response: Response,
        last_seq: u64,
        more: bool,
    },
    /// A refusal. It is delivered, then the subscription ends.
    End(Response),
}
impl Push {
    /// Recheck prepared pages and end idle subscriptions if authority was lost.
    pub fn check_authority(
        self,
        request: &Request<'_>,
        check: impl FnOnce(Option<u64>) -> Result<(), Error>,
    ) -> Result<Self, Error> {
        let first = match &self {
            Self::Page { response, .. } => response.first_page_seq(Operation::Subscribe)?,
            Self::Idle { .. } => None,
            Self::End(_) => return Ok(self),
        };
        match check(first) {
            Ok(()) => Ok(self),
            Err(error) => Ok(Self::End(Response::refused(request, error)?)),
        }
    }

    /// One producer step over the subscription's SUBSCRIBE request bytes: select with
    /// `respond`, classify the selection, and after a page move the request's exclusive
    /// `from_seq` to the page's last sequence, so the next step selects strictly above
    /// it. An idle selection or a refusal leaves the bound unchanged.
    pub fn select(
        subscription: &mut [u8],
        respond: impl FnOnce(&Request<'_>) -> Result<Vec<u8>, Error>,
    ) -> Result<Self, Error> {
        let push = {
            let request = Request::decode(MESSAGES, subscription)?;
            // Before `respond`: another operation must not reach storage through this step.
            if request.operation != Operation::Subscribe {
                return Err(Error::Rejected);
            }
            let selected = respond(&request)?;
            Self::decode(&request, selected)?
        };
        if let Self::Page { last_seq, .. } = &push {
            // FetchCore from_seq: container 92 + length 4 + prefix 16 + Tup 8 + queue 32.
            subscription
                .get_mut(152..160)
                .ok_or(Error::Rejected)?
                .copy_from_slice(&last_seq.to_be_bytes());
        }
        Ok(push)
    }
    pub fn decode(request: &Request<'_>, bytes: Vec<u8>) -> Result<Self, Error> {
        if request.operation != Operation::Subscribe {
            return Err(Error::Rejected);
        }
        let selected = {
            let o = Object::decode(&bytes, boundary()).map_err(|_| Error::Rejected)?;
            if array::<32>(o.core().body(), 40)? != request.id {
                return Err(Error::Rejected);
            }
            if u16::from_be_bytes(array(o.core().body(), 72)?) == 0x9200 {
                // The established-message page grammar, which admits an empty selection.
                let page = o
                    .fetch_page(Operation::Fetch as u16)
                    .map_err(|_| Error::Rejected)?;
                // The selection answers this request: its queue (an idle one too), strictly
                // above its exclusive bound and within its maximum. Entitlement and
                // completeness stay with storage (V2-RELAY-035/039).
                let fetch = storage::bounds(request)?;
                if page.queue() != fetch.queue
                    || page.count() > fetch.limit
                    || page.first_seq().is_some_and(|seq| seq <= fetch.after)
                {
                    return Err(Error::Rejected);
                }
                if page.last_seq().is_some() {
                    o.validate_response_for(Operation::Subscribe as u16, boundary())
                        .map_err(|_| Error::Rejected)?;
                }
                Some((page.last_seq(), page.more()))
            } else {
                None
            }
        };
        Ok(match selected {
            None => Self::End(Response::decode(request, bytes)?),
            Some((None, more)) => Self::Idle { more },
            Some((Some(last_seq), more)) => Self::Page {
                // Validated above as this request's SUBSCRIBE response.
                response: Response(bytes),
                last_seq,
                more,
            },
        })
    }
}
/// FETCH and SUBSCRIBE use an exclusive `from_seq`: pages contain seq > from_seq.
/// FETCH waits for data for at most min(wait_ms, MAX_WAIT_MS = 1,000 ms), returning early on
/// data, refusal or shutdown. SUBSCRIBE uses bounded liveness wakes instead.
/// Each poll yields at most one bounded page. A transport MUST NOT queue unread
/// pages: pause reading under backpressure. Reconnect requires fresh LOGIN and
/// resubscribe from the client's atomically committed cursor (V2-RECV-012).
pub trait RelayPort {
    fn exchange(&mut self, request: Request<'_>) -> Result<Response, Error>;
    fn subscribe(&mut self, request: Request<'_>) -> Result<StreamId, Error>;
    /// Some is one push: a page with at least one entry, or the terminal refusal.
    /// There is no empty initial snapshot or liveness page (V2-RELAY-039, A6b). None
    /// means no new page yet, with the stream still open. Polling may block for a
    /// bounded wake.
    /// Stream termination is Error::StreamEnded and disconnects the port; transport
    /// failures are Error::Disconnected. Neither is represented by None.
    fn next_page(&mut self, stream: StreamId) -> Result<Option<Response>, Error>;
    fn cancel(&mut self, stream: StreamId);
    fn disconnect(&mut self);
    fn reconnect(&mut self) -> Result<(), Error>;
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamId(pub u64);
pub fn array<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N], Error> {
    bytes
        .get(offset..offset.checked_add(N).ok_or(Error::Rejected)?)
        .ok_or(Error::Rejected)?
        .try_into()
        .map_err(|_| Error::Rejected)
}
pub fn object(kind: Kind, body: &[u8]) -> Result<Vec<u8>, Error> {
    object_at(kind, body, boundary())
}
fn object_at(kind: Kind, body: &[u8], b: Boundary<'_>) -> Result<Vec<u8>, Error> {
    let core = Core::decode(kind, body, b).map_err(|_| Error::Rejected)?;
    let mut out = vec![0; body.len().checked_add(16).ok_or(Error::Rejected)?];
    core.encode_into(&mut out).map_err(|_| Error::Rejected)?;
    Ok(out)
}
pub fn container(
    kind: Kind,
    id: [u8; 32],
    selector: u16,
    entries: &[&[u8]],
) -> Result<Vec<u8>, Error> {
    let mut body = container_body_buffer(entries)?;
    encode_container_body(&mut body, id, selector, entries)?;
    object(kind, &body)
}

fn container_body_buffer(entries: &[&[u8]]) -> Result<Vec<u8>, Error> {
    const HEADER_LEN: usize = 8 + 32 + 32 + 2 + 2;
    const MAX_BODY_LEN: usize = MAX_CONTAINER - 16;
    let len = entries
        .iter()
        .try_fold(HEADER_LEN, |len, entry| {
            len.checked_add(4)?.checked_add(entry.len())
        })
        .filter(|&len| len <= MAX_BODY_LEN)
        .ok_or(Error::Rejected)?;
    Ok(Vec::with_capacity(len))
}

fn encode_container_body(
    body: &mut Vec<u8>,
    id: [u8; 32],
    selector: u16,
    entries: &[&[u8]],
) -> Result<(), Error> {
    body.extend(P::TUPLE);
    body.extend(P::ENVIRONMENT_ID);
    body.extend(id);
    body.extend(selector.to_be_bytes());
    body.extend(
        u16::try_from(entries.len())
            .map_err(|_| Error::Rejected)?
            .to_be_bytes(),
    );
    for entry in entries {
        body.extend(
            u32::try_from(entry.len())
                .map_err(|_| Error::Rejected)?
                .to_be_bytes(),
        );
        body.extend(*entry);
    }
    Ok(())
}
pub mod page;
pub mod rate;
pub mod storage;

pub mod http;

#[cfg(test)]
mod tests;
