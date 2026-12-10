//! V2-RELAY-038/039. Both stores supply the retained, entitled prefix from one snapshot.
//! A position owns its metadata, payload and (for I7) companion for all page limits.
use crate::{boundary, object, object_at, Error};
use sigrelay_wire::{
    codec::{Boundary, Kind, MAX_FETCH_BYTES, MAX_FETCH_ENVELOPES},
    SelectedWireProfile as P,
};
mod bootstrap;
pub use bootstrap::{Bootstrap, Mirror};

/// One eligible position borrowed from storage. Only the envelope form has an ordinal.
pub struct Entry<'a> {
    seq: u64,
    admitted: u64,
    ordinal: Option<u64>,
    object: &'a [u8],
    companion: Option<&'a [u8]>,
}

impl<'a> Entry<'a> {
    pub fn envelope(seq: u64, ordinal: u64, admitted: u64, object: &'a [u8]) -> Self {
        Self {
            seq,
            admitted,
            ordinal: Some(ordinal),
            object,
            companion: None,
        }
    }

    pub fn sequence(&self) -> u64 {
        self.seq
    }

    fn metadata(&self) -> Result<Vec<u8>, Error> {
        let mut b = P::TUPLE.to_vec();
        b.extend(self.seq.to_be_bytes());
        match self.ordinal {
            Some(n) => {
                b.extend(2u16.to_be_bytes());
                b.extend(n.to_be_bytes());
            }
            None => b.extend(1u16.to_be_bytes()),
        }
        b.extend(self.admitted.to_be_bytes());
        let context = Boundary {
            next_entry_is_envelope: self.ordinal.is_some(),
            ..boundary()
        };
        object_at(Kind::SequencedEntry, &b, context)
    }
}

/// Each input is in ascending sequence order, with up to one position of lookahead
/// beyond the requested count. Both must stop before any unseen custody candidate.
pub fn select<'a>(
    queue: [u8; 32],
    limit: u16,
    envelopes: impl Iterator<Item = Entry<'a>>,
    markers: impl Iterator<Item = Entry<'a>>,
    capped: bool,
) -> Result<Vec<Vec<u8>>, Error> {
    select_with_lookahead(queue, limit, envelopes, markers, capped).map(|(page, _)| page)
}

/// Also return the sequence of the first supplied position deferred by either wire limit.
pub fn select_with_lookahead<'a>(
    queue: [u8; 32],
    limit: u16,
    envelopes: impl Iterator<Item = Entry<'a>>,
    markers: impl Iterator<Item = Entry<'a>>,
    capped: bool,
) -> Result<(Vec<Vec<u8>>, Option<u64>), Error> {
    if !(1..=MAX_FETCH_ENVELOPES).contains(&usize::from(limit)) {
        return Err(Error::Rejected);
    }
    let lookahead = usize::from(limit).saturating_add(1);
    let mut entries: Vec<_> = envelopes
        .take(lookahead)
        .chain(markers.take(lookahead))
        .collect();
    entries.sort_unstable_by_key(|e| e.seq);
    if entries
        .windows(2)
        .any(|pair| matches!(pair, [a, b] if a.seq == b.seq))
    {
        return Err(Error::Disconnected);
    }

    let mut out = Vec::new();
    let mut size = 92usize + 4 + 68; // Outer header and length-framed PageHeader.
    let mut first = 0u64;
    let mut count = 0u16;
    let mut more = capped;
    let mut deferred = None;
    for entry in entries {
        if count == limit {
            more = true;
            deferred = Some(entry.seq);
            break;
        }
        let meta = entry.metadata()?;
        // Every transmitted object has a four-byte length. Charge the actual metadata
        // (eight bytes shorter on a marker) and the entire attachment before emitting any.
        let objects = [Some(meta.as_slice()), Some(entry.object), entry.companion];
        let next = objects
            .iter()
            .flatten()
            .try_fold(size, |n, bytes| n.checked_add(4)?.checked_add(bytes.len()))
            .ok_or(Error::Disconnected)?;
        if next > MAX_FETCH_BYTES {
            more = true;
            deferred = Some(entry.seq);
            break;
        }
        if count == 0 {
            first = entry.seq;
        }
        size = next;
        count = count.saturating_add(1);
        out.push(meta);
        out.push(entry.object.to_vec());
        if let Some(item) = entry.companion {
            out.push(item.to_vec());
        }
    }
    let mut header = P::TUPLE.to_vec();
    header.extend(queue);
    header.extend(first.to_be_bytes());
    header.extend(count.to_be_bytes());
    header.extend(if more { 2u16 } else { 1u16 }.to_be_bytes());
    out.insert(0, object(Kind::PageHeader, &header)?);
    Ok((out, deferred))
}
