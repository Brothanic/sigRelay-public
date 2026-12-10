#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic pending codec fixtures"
)]
//! STORE API freeze §7: the fixed 20/116-byte big-endian vectors of the `p` head and the
//! directory entry, truncated input, and the §1.13 bounds.
use super::*;
use crate::fs::model::FaultFs;
use crate::fs::Touched;
use crate::protected::Random;
use sha2::{Digest, Sha384};
use sigrelay_wire::SelectedWireProfile as P;

mod component;
mod crash;
mod malformed;
mod vectors;

fn hex(s: &str) -> Vec<u8> {
    let digits: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    digits
        .chunks(2)
        .map(|d| u8::from_str_radix(std::str::from_utf8(d).unwrap(), 16).unwrap())
        .collect()
}

fn head() -> PendingHead {
    PendingHead {
        generation: 0x0102_0304,
        committed_length: 0x0000_0000_0001_0078,
        live_bytes: 0x0000_0000_0000_9abc,
    }
}
const HEAD_HEX: &str = "01020304 0000000000010078 0000000000009abc";

fn entry() -> PendingEntry {
    PendingEntry {
        identity: SendIdentity {
            logical_id: [0x11; 32],
            payload_id: [0x22; 32],
            deadline: 0x0000_0193_0000_0001,
        },
        offset: 0x0000_0000_0000_0078,
        length: 0x0001_0629,
        digest: [0x33; 32],
    }
}
fn entry_hex() -> String {
    format!(
        "{}{}{}{}{}{}",
        "11".repeat(32),
        "22".repeat(32),
        "0000019300000001",
        "0000000000000078",
        "00010629",
        "33".repeat(32)
    )
}

#[test]
fn head_vector_is_20_bytes_big_endian() {
    let mut out = Vec::new();
    head().encode(&mut out).unwrap();
    assert_eq!(out, hex(HEAD_HEX));
    assert_eq!(out.len(), HEAD_LEN);
    let mut input = &out[..];
    assert_eq!(PendingHead::decode(&mut input).unwrap(), head());
    assert!(input.is_empty());
    // The empty head is all zeros.
    let mut zero = Vec::new();
    PendingHead::default().encode(&mut zero).unwrap();
    assert_eq!(zero, [0; HEAD_LEN]);
    assert!(PendingHead::decode(&mut &zero[..]).unwrap().is_empty());
}

#[test]
fn entry_vector_is_116_bytes_big_endian() {
    let mut out = Vec::new();
    entry().encode(&mut out).unwrap();
    assert_eq!(out, hex(&entry_hex()));
    assert_eq!(out.len(), ENTRY_LEN);
    let mut input = &out[..];
    assert_eq!(PendingEntry::decode(&mut input).unwrap(), entry());
    assert!(input.is_empty());
}

/// The decoders consume exactly their width from the front and leave the rest, so the root
/// codec can enforce the directory count and exact section consumption.
#[test]
fn decoders_consume_exactly_their_width() {
    let mut bytes = Vec::new();
    head().encode(&mut bytes).unwrap();
    entry().encode(&mut bytes).unwrap();
    entry().encode(&mut bytes).unwrap();
    bytes.push(0xee);
    let mut input = &bytes[..];
    PendingHead::decode(&mut input).unwrap();
    assert_eq!(input.len(), 2 * ENTRY_LEN + 1);
    PendingEntry::decode(&mut input).unwrap();
    PendingEntry::decode(&mut input).unwrap();
    assert_eq!(input, [0xee]);
}

#[test]
fn truncated_input_is_corrupt_and_not_consumed() {
    let mut h = Vec::new();
    head().encode(&mut h).unwrap();
    for n in 0..HEAD_LEN {
        let mut input = &h[..n];
        assert_eq!(PendingHead::decode(&mut input), Err(Error::Corrupt));
        assert_eq!(input.len(), n);
    }
    let mut e = Vec::new();
    entry().encode(&mut e).unwrap();
    for n in 0..ENTRY_LEN {
        let mut input = &e[..n];
        assert_eq!(PendingEntry::decode(&mut input), Err(Error::Corrupt));
        assert_eq!(input.len(), n);
    }
}

/// The field layout written by hand, so the decoder also sees values the encoder refuses.
fn raw_head(h: &PendingHead) -> Vec<u8> {
    let mut out = h.generation.to_be_bytes().to_vec();
    out.extend(h.committed_length.to_be_bytes());
    out.extend(h.live_bytes.to_be_bytes());
    out
}
fn raw_entry(e: &PendingEntry) -> Vec<u8> {
    let mut out = e.identity.logical_id.to_vec();
    out.extend(e.identity.payload_id);
    out.extend(e.identity.deadline.to_be_bytes());
    out.extend(e.offset.to_be_bytes());
    out.extend(e.length.to_be_bytes());
    out.extend(e.digest);
    out
}
/// The encoder and decoder agree on validity: into a pre-populated buffer the encoder appends
/// exactly the raw layout or refuses with `Corrupt` and leaves the buffer as it was; the
/// decoder consumes the raw layout only on success.
fn head_decodes(h: PendingHead) -> Result<PendingHead, Error> {
    let raw = raw_head(&h);
    let mut input = &raw[..];
    let r = PendingHead::decode(&mut input);
    assert_eq!(input.is_empty(), r.is_ok());
    let mut out = vec![0xee; 3];
    match h.encode(&mut out) {
        Ok(()) => assert_eq!(out[3..], raw[..]),
        Err(e) => assert_eq!((e, &out[..]), (Error::Corrupt, &[0xee; 3][..])),
    }
    assert_eq!(out.len() > 3, r.is_ok());
    r
}
fn entry_decodes(e: PendingEntry) -> Result<PendingEntry, Error> {
    let raw = raw_entry(&e);
    let mut input = &raw[..];
    let r = PendingEntry::decode(&mut input);
    assert_eq!(input.is_empty(), r.is_ok());
    let mut out = vec![0xee; 3];
    match e.encode(&mut out) {
        Ok(()) => assert_eq!(out[3..], raw[..]),
        Err(err) => assert_eq!((err, &out[..]), (Error::Corrupt, &[0xee; 3][..])),
    }
    assert_eq!(out.len() > 3, r.is_ok());
    r
}

#[test]
fn head_bounds() {
    let ok = |generation, committed_length, live_bytes| PendingHead {
        generation,
        committed_length,
        live_bytes,
    };
    for h in [
        ok(0, 0, 0),
        ok(0, HEADER_LEN, HEADER_LEN),
        ok(7, HEADER_LEN, HEADER_LEN),
        ok(u32::MAX, u64::MAX, u64::MAX),
    ] {
        assert_eq!(head_decodes(h), Ok(h));
    }
    for h in [
        // An empty generation has every field zero.
        ok(1, 0, 0),
        ok(0, 0, 1),
        // A named generation covers its header, and its live bytes count it (L4-R1).
        ok(0, 1, 0),
        ok(0, HEADER_LEN - 1, 0),
        ok(0, HEADER_LEN, 0),
        ok(0, HEADER_LEN, HEADER_LEN - 1),
        // Live bytes never exceed the committed length.
        ok(0, HEADER_LEN, HEADER_LEN + 1),
        ok(0, u64::MAX - 1, u64::MAX),
    ] {
        assert_eq!(head_decodes(h), Err(Error::Corrupt));
    }
}

#[test]
fn entry_bounds() {
    let with = |f: &dyn Fn(&mut PendingEntry)| {
        let mut e = entry();
        f(&mut e);
        e
    };
    for e in [
        with(&|e| e.length = MIN_FRAME_L),
        with(&|e| e.length = MAX_FRAME_L),
        with(&|e| {
            e.length = MAX_FRAME_L;
            e.offset = u64::MAX - 4 - u64::from(MAX_FRAME_L);
        }),
    ] {
        assert_eq!(entry_decodes(e), Ok(e));
    }
    for e in [
        with(&|e| e.offset = HEADER_LEN - 1),
        with(&|e| e.offset = 0),
        with(&|e| e.length = 0),
        with(&|e| e.length = MIN_FRAME_L - 1),
        with(&|e| e.length = MAX_FRAME_L + 1),
        with(&|e| e.length = u32::MAX),
        with(&|e| {
            e.length = MAX_FRAME_L;
            e.offset = u64::MAX - 3 - u64::from(MAX_FRAME_L);
        }),
        with(&|e| e.offset = u64::MAX),
        with(&|e| e.identity.logical_id = [0; 32]),
        with(&|e| e.identity.payload_id = [0; 32]),
        with(&|e| e.identity.payload_id = e.identity.logical_id),
        with(&|e| e.identity.deadline = u64::MAX),
    ] {
        assert_eq!(entry_decodes(e), Err(Error::Corrupt));
    }
}

/// The messaging binding every fixture row carries (as test-vectors/store-v1.tsv's row).
pub(super) const BINDING: [u8; 32] = [1; 32];
pub(super) const DIRECTION: u16 = 0x8300;
pub(super) const KEY: [u8; 32] = [0x5a; 32];

pub(super) fn context(view: u8) -> trie::FileContext {
    trie::FileContext::new([0x11; 8], [0x22; 32], [0x08; 32], [0x01; 32], view).unwrap()
}
pub(super) fn rows(view: u8) -> PendingRows {
    PendingRows::new(&context(view), BINDING, DIRECTION, Zeroizing::new(KEY)).unwrap()
}

/// Test id `k` of row `l`: nonzero and distinct for distinct (l, k).
pub(super) fn id(l: u16, k: u16) -> Id {
    let mut id = [0xa5; 32];
    id[..2].copy_from_slice(&l.to_be_bytes());
    id[2..4].copy_from_slice(&k.to_be_bytes());
    id
}

fn object(kind: u16, schema: u16, body: &[u8]) -> Vec<u8> {
    let mut out = b"SRB1".to_vec();
    for v in [1, kind, kind, schema] {
        out.extend(u16::to_be_bytes(v));
    }
    out.extend((body.len() as u32).to_be_bytes());
    out.extend(body);
    out
}

/// A row that passes `Pending::validate` for [`BINDING`]/[`DIRECTION`] (the shape of
/// spec/vectors/store.py's populated row): row `l` with `attempts` attempts (ids `id(l, 2..)`)
/// and a text of `text` bytes (a wire bucket).
pub(super) fn row_with(l: u16, attempts: u16, text: usize, deadline: u64) -> Pending {
    row_from(
        l,
        (2..2 + attempts).map(|k| id(l, k)).collect(),
        text,
        deadline,
    )
}
/// The same with explicit attempts; the envelope names the last one. Content depends only on
/// `l` and `text`, a wire bucket holding the shortest text that needs it.
pub(super) fn row_from(l: u16, attempts: Vec<Id>, text: usize, deadline: u64) -> Pending {
    let (logical, payload) = (id(l, 0), id(l, 1));
    let buckets = [256, 1024, 4096, 8192, 16_384];
    let b = buckets.iter().position(|n| *n == text).unwrap();
    let (code, length) = (
        0x8700 + b as u16,
        if b == 0 { 1 } else { buckets[b - 1] + 1 },
    );
    let mut body = P::TUPLE.to_vec();
    body.extend(0x8000u16.to_be_bytes());
    body.extend(payload);
    body.extend(1u64.to_be_bytes());
    body.extend((length as u32).to_be_bytes());
    body.extend(code.to_be_bytes());
    body.extend((text as u32).to_be_bytes());
    body.resize(body.len() + length, b'p');
    body.resize(body.len() + text - length, 0);
    let content = object(0x8012, 0x8001, &body);
    let mut header = P::TUPLE.to_vec();
    header.extend(BINDING);
    header.extend(DIRECTION.to_be_bytes());
    header.extend([9; 48]);
    header.extend(0u16.to_be_bytes());
    header.extend([10; 32]);
    for v in [11u64, 12, 1] {
        header.extend(v.to_be_bytes());
    }
    header.extend(logical);
    header.extend(attempts.last().unwrap());
    header.extend(deadline.to_be_bytes());
    header.extend(0x8001u16.to_be_bytes());
    header.extend(code.to_be_bytes());
    let mut body = header;
    body.extend([14; 1120]);
    let sealed = content.len() + 16;
    body.extend((sealed as u32).to_be_bytes());
    body.resize(body.len() + sealed, 15);
    body.extend([0; 48]);
    let mut envelope = object(0x8106, 0x8000, &body);
    let n = envelope.len() - 48;
    let digest = Sha384::digest(&envelope[..n]);
    envelope[n..].copy_from_slice(&digest);
    Pending {
        identity: SendIdentity {
            logical_id: logical,
            payload_id: payload,
            deadline,
        },
        content: Zeroizing::new(content),
        attempts,
        envelope,
    }
}
pub(super) fn row(l: u16) -> Pending {
    row_with(l, 1, 256, 2000 + u64::from(l))
}
/// The 67,200-byte maximum row: 16,460 B content, 1,024 attempts, a 17,888 B envelope.
pub(super) fn max_row(l: u16) -> Pending {
    row_with(l, 1024, 16_384, 9000)
}

/// The k-th nonce is k as 24 big-endian bytes (the vector generators' rule).
#[derive(Clone, Default)]
pub(super) struct Counter(pub u64);
impl Random for Counter {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), crate::Error> {
        let mut nonce = [0u8; 24];
        nonce[16..].copy_from_slice(&self.0.to_be_bytes());
        self.0 += 1;
        bytes.copy_from_slice(&nonce);
        Ok(())
    }
}

/// One write with a fresh [`Touched`], then the syncs a commit does before its root.
pub(super) fn commit(
    fs: &mut FaultFs,
    random: &mut Counter,
    op: impl FnOnce(&mut fs::Io<'_, FaultFs>) -> Result<PendingImage, Error>,
) -> Result<PendingImage, Error> {
    let mut touched = Touched::default();
    let out = op(&mut fs::Io {
        fs: &mut *fs,
        random,
        touched: &mut touched,
    })?;
    touched.sync(fs)?;
    Ok(out)
}

pub(super) fn delta(ops: Vec<PendingOp>) -> PendingDelta {
    let mut d = PendingDelta::default();
    for op in ops {
        d.push(op).unwrap();
    }
    d
}

/// The real image holds the oracle's ids in order, and every row's bytes match.
pub(super) fn agree(
    r: &PendingRows,
    fs: &FaultFs,
    image: &PendingImage,
    oracle: &memory::MemoryPending,
) {
    assert_eq!(image.identities(), oracle.identities());
    for (i, want) in oracle.rows.iter().enumerate() {
        let got = r.at(fs, image, i as u16).unwrap().unwrap();
        // A Boolean with a fixed label: a mismatch must not print row plaintext.
        let same = *rows::encode_row(&got).unwrap() == *rows::encode_row(want).unwrap();
        assert!(same, "row {i}: bytes differ from the oracle");
    }
    assert_eq!(
        r.at(fs, image, oracle.rows.len() as u16)
            .unwrap()
            .map(|_| ()),
        None
    );
}

pub(super) fn mutations(fs: &FaultFs) -> usize {
    fs.trace().iter().filter(|c| c.op.mutates()).count()
}
