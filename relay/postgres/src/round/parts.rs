//! Envelope parts (catalog design 3.10, S7): an envelope of length `len` is stored as `n = ⌈len/8000⌉` rows of
//! one slot, part `i` holding bytes `[8000·i, min(8000·(i+1), len))`, with the same `seq`, `ordinal`, `admitted`,
//! `expires` and `nparts = n`. The cross-column rule `part < nparts` lives here, in admission and fetch, since
//! the slots have no table CHECK (3.1, construction (a)).
use super::Fault;

/// Bytes per full part (`relay.chunk_t`: `octet_length BETWEEN 1 AND 8000`).
pub const CHUNK: usize = 8_000;
/// Most parts per envelope (`relay.nparts_t`: `BETWEEN 1 AND 3`).
pub const MAX_PARTS: usize = 3;
/// The stored envelope cap: the wire maximum of a `MessageEnvelope` (V2-WIRE-007; errata r4 §3.10 replaces
/// design 3.10's 16,660, which is the RevisionManifest plaintext maximum). Still at most three parts.
pub const ENVELOPE_CAP: usize = sigrelay_wire::codec::MAX_ENVELOPE;

// Tuple fit (3.10): PLAIN varlenas keep a 4-byte header with int alignment. Header 24, four int8 32, two int2 4,
// queue 4 + 32, chunk 4 + 8000: 8,100 bytes against MaxHeapTupleSize 8192 − MAXALIGN(24 + 4) = 8,160.
const TUPLE_MAX: usize = 24 + 32 + 4 + (4 + 32) + (4 + CHUNK);
const MAX_HEAP_TUPLE: usize = 8_192 - 32;
const _: () = assert!(TUPLE_MAX == 8_100 && TUPLE_MAX <= MAX_HEAP_TUPLE);
const _: () = assert!(ENVELOPE_CAP <= CHUNK * MAX_PARTS);

/// Split an envelope into its parts, refusing an empty or oversized envelope.
pub fn split(envelope: &[u8]) -> Result<Vec<&[u8]>, Fault> {
    if envelope.is_empty() || envelope.len() > ENVELOPE_CAP {
        return Err(Fault::Parts);
    }
    Ok(envelope.chunks(CHUNK).collect())
}

/// One stored part row as fetched, ordered by `(seq, part)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRow {
    pub seq: i64,
    pub part: i16,
    pub nparts: i16,
    pub ordinal: i64,
    pub admitted: i64,
    pub expires: i64,
    pub chunk: Vec<u8>,
}

/// One complete, validated message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub seq: i64,
    pub ordinal: i64,
    pub admitted: i64,
    pub expires: i64,
    pub envelope: Vec<u8>,
}

/// Validate one message's parts (3.10 step 6) and assemble it:
/// parts `0 … n−1` each exactly once with `n = nparts`; the same `nparts`, `ordinal`, `admitted` and `expires`
/// on every part; all but the last exactly 8,000 bytes and the last in `[1, 8000]`; total at most the cap.
/// Any violation is the fixed alarm and `Rejected`; a partial envelope is never output.
pub fn assemble(rows: &[PartRow]) -> Result<Message, Fault> {
    let first = rows.first().ok_or(Fault::Parts)?;
    let n = usize::try_from(first.nparts).map_err(|_| Fault::Parts)?;
    if !(1..=MAX_PARTS).contains(&n) || rows.len() != n {
        return Err(Fault::Parts);
    }
    let mut envelope = Vec::with_capacity(n.saturating_mul(CHUNK));
    for (i, row) in rows.iter().enumerate() {
        let same = row.seq == first.seq
            && row.nparts == first.nparts
            && row.ordinal == first.ordinal
            && row.admitted == first.admitted
            && row.expires == first.expires;
        let in_order = usize::try_from(row.part).is_ok_and(|p| p == i);
        let last = i.checked_add(1) == Some(n);
        let size_ok = if last {
            (1..=CHUNK).contains(&row.chunk.len())
        } else {
            row.chunk.len() == CHUNK
        };
        if !(same && in_order && size_ok) {
            return Err(Fault::Parts);
        }
        envelope.extend_from_slice(&row.chunk);
    }
    if envelope.len() > ENVELOPE_CAP {
        return Err(Fault::Parts);
    }
    Ok(Message {
        seq: first.seq,
        ordinal: first.ordinal,
        admitted: first.admitted,
        expires: first.expires,
        envelope,
    })
}

/// Validate the part rows of every selected identity (ordered by `(seq, part)`) and assemble them in order.
/// Every identity must have its parts, and no row may belong to an unselected identity.
pub fn assemble_all(ids: &[i64], rows: &[PartRow]) -> Result<Vec<Message>, Fault> {
    let mut out = Vec::with_capacity(ids.len());
    let mut rest = rows;
    for &seq in ids {
        let len = rest.iter().take_while(|r| r.seq == seq).count();
        let (mine, tail) = rest.split_at_checked(len).ok_or(Fault::Parts)?;
        out.push(assemble(mine)?);
        rest = tail;
    }
    if rest.is_empty() {
        Ok(out)
    } else {
        Err(Fault::Parts)
    }
}

#[cfg(test)]
mod tests;
