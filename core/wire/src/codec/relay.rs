//! V2-WIRE-016/017, V2-RELAY-020/038/039. Page validation borrows the wire bytes.
use super::{cursor::*, Boundary, Kind, Object, MAX_FETCH_BYTES, MAX_FETCH_ENVELOPES, MAX_OBJECT};
use crate::Error;

const OK: u16 = 0x9200;

pub(super) fn validate<'a>(
    kind: Kind,
    c: &mut Cursor<'a>,
    b: Boundary<'_>,
) -> Result<Option<FetchPage<'a>>, Error> {
    b.validate(c.take(8)?)?;
    b.with_environment(c.take(32)?)?;
    let request_id = read_id(c)?;
    let selector = if kind == Kind::RelayRequest {
        let op = c.u16()?;
        require((0x9100..=0x9115).contains(&op))?;
        op
    } else {
        c.choice(&[OK, 0x9203, 0x9204])?
    };
    let count = c.u16()?;
    require(count <= 1024)?;
    if kind == Kind::RelayRequest {
        super::entry_types::request(selector, c.0, count, b)?;
        c.take(c.0.len())?;
        return Ok(None);
    }
    if selector != OK {
        require(count == 0)?;
    }
    if count == 0 {
        return Ok(None);
    }
    let container_bytes = c.0.len().checked_add(92).ok_or(BAD)?;
    let first = entry(c, b)?;
    if first.core.kind == Kind::PageHeader {
        require(page_fits(container_bytes))?;
        return page(first, c, count, request_id, b).map(Some);
    }
    require(first.core.kind != Kind::SequencedEntry)?;
    for _ in 1..count {
        let object = entry(c, b)?;
        require(!matches!(
            object.core.kind,
            Kind::PageHeader | Kind::SequencedEntry
        ))?;
    }
    Ok(None)
}

/// V2-RELAY-020/038: the whole response, SRBE and container header, every length
/// field and every marker companion included, is at most 1 MiB.
pub(super) const fn page_fits(container_bytes: usize) -> bool {
    container_bytes <= MAX_FETCH_BYTES
}

fn entry<'a>(c: &mut Cursor<'a>, b: Boundary<'_>) -> Result<Object<'a>, Error> {
    Object::decode_inner(c.bytes(MAX_OBJECT)?, b, false)
}

fn read_id<'a>(c: &mut Cursor<'a>) -> Result<&'a [u8; 32], Error> {
    c.nonzero(32)?.try_into().map_err(|_| BAD)
}

/// Structurally validated established-message page. The caller still binds
/// it to a request and verifies direction and digests before using any position.
#[derive(Clone, Copy)]
pub struct FetchPage<'a> {
    entries: &'a [u8],
    request_id: &'a [u8; 32],
    queue: &'a [u8; 32],
    count: u16,
    first_seq: u64,
    last_seq: Option<u64>,
    more: bool,
}

impl<'a> FetchPage<'a> {
    pub const fn request_id(&self) -> [u8; 32] {
        *self.request_id
    }

    pub const fn queue(&self) -> [u8; 32] {
        *self.queue
    }

    pub const fn count(&self) -> u16 {
        self.count
    }

    pub const fn first_seq(&self) -> Option<u64> {
        if self.count == 0 {
            None
        } else {
            Some(self.first_seq)
        }
    }

    pub const fn last_seq(&self) -> Option<u64> {
        self.last_seq
    }

    pub const fn more(&self) -> bool {
        self.more
    }

    /// Walk the retained framing to recover the exact position and companion
    /// spans. This does not re-run the codec or consult standalone metadata context.
    pub fn positions(self) -> impl Iterator<Item = Result<FetchPosition<'a>, Error>> + 'a {
        let mut entries = Cursor(self.entries);
        (0..self.count).map(move |_| position(&mut entries))
    }
}

/// One sequence position. A marker's companion has no position or ordinal of its own.
pub struct FetchPosition<'a> {
    pub seq: u64,
    pub ordinal: Option<u64>,
    pub admitted_at: u64,
    pub kind: Kind,
    pub object: &'a [u8],
    pub companion: Option<&'a [u8]>,
}

fn position_entries<'a>(entries: &mut Cursor<'a>) -> Result<(&'a [u8], &'a [u8], Kind), Error> {
    let meta = entries.bytes(MAX_OBJECT)?;
    let object = entries.bytes(MAX_OBJECT)?;
    let mut tag = Cursor(object);
    tag.take(8)?;
    Ok((meta, object, Kind::try_from(tag.u16()?)?))
}

fn metadata(bytes: &[u8]) -> Result<(u64, Option<u64>, u64), Error> {
    let mut meta = Cursor(bytes);
    meta.take(24)?; // SRBE prefix and tuple, both checked during the page walk.
    Ok((meta.u64()?, meta.opt_u64()?, meta.u64()?))
}

fn position<'a>(entries: &mut Cursor<'a>) -> Result<FetchPosition<'a>, Error> {
    let (meta, object, kind) = position_entries(entries)?;
    let (seq, ordinal, admitted_at) = metadata(meta)?;
    let companion = if kind == Kind::ReleaseMarker {
        Some(entries.bytes(MAX_OBJECT)?)
    } else {
        None
    };
    Ok(FetchPosition {
        seq,
        ordinal,
        admitted_at,
        kind,
        object,
        companion,
    })
}

fn page<'a>(
    header: Object<'a>,
    entries: &mut Cursor<'a>,
    outer_count: u16,
    request_id: &'a [u8; 32],
    b: Boundary<'_>,
) -> Result<FetchPage<'a>, Error> {
    let mut h = Cursor(header.core.body);
    h.take(8)?;
    let queue = read_id(&mut h)?;
    let first_seq = h.u64()?;
    let count = h.u16()?;
    let more = h.opt()?;
    require(usize::from(count) <= MAX_FETCH_ENVELOPES)?;
    let min_count = count
        .checked_mul(2)
        .and_then(|n| n.checked_add(1))
        .ok_or(BAD)?;
    let max_count = min_count.checked_add(count).ok_or(BAD)?;
    require((min_count..=max_count).contains(&outer_count))?;
    require((first_seq == 0) == (count == 0))?;

    let bytes = entries.0;
    let mut last_seq = None;
    let mut consumed = 1u16;
    for _ in 0..count {
        let (meta, object, kind) = position_entries(entries)?;
        let payload = Object::decode_inner(object, b, false)?;
        let context = Boundary {
            next_entry_is_envelope: kind == Kind::MessageEnvelope,
            ..b
        };
        let sequenced = Object::decode_inner(meta, context, false)?;
        require(sequenced.core.kind == Kind::SequencedEntry)?;
        let (seq, _, _) = metadata(meta)?;
        require(last_seq.map_or(seq == first_seq, |previous| seq > previous))?;
        last_seq = Some(seq);
        let width = match kind {
            Kind::MessageEnvelope => 2,
            Kind::ReleaseMarker => {
                companion(&payload, seq, entries, b)?;
                3
            }
            _ => return Err(BAD),
        };
        consumed = consumed.checked_add(width).ok_or(BAD)?;
    }
    require(consumed == outer_count && entries.0.is_empty())?;
    Ok(FetchPage {
        entries: bytes,
        request_id,
        queue,
        count,
        first_seq,
        last_seq,
        more,
    })
}

fn companion(
    marker: &Object<'_>,
    seq: u64,
    entries: &mut Cursor<'_>,
    b: Boundary<'_>,
) -> Result<(), Error> {
    let mut m = Cursor(marker.core.body);
    m.take(40)?;
    require(m.u64()? == seq)?;
    let marker_kind = m.u16()?;
    let released = entry(entries, b)?;
    // Pending scheduled codecs fail in Object::decode_inner until they land.
    match (marker_kind, released.core.kind) {
        (0x9010..=0x9012, Kind::ReleaseItem) => {
            let mut item = Cursor(released.core.body);
            item.take(42)?;
            require(item.u16()?.checked_add(0x10) == Some(marker_kind))
        }
        (0x9013, Kind::ReserveRelease) => Ok(()),
        _ => Err(BAD),
    }
}
