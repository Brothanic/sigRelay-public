//! STORE-HISTORY C4: the log primitive (design §1.3, §1.4, §1.10 settle steps 3-5, §1.13, §1.15).
//!
//! A log holds numbered records in append-only segment files `v<V>-<K>-<SSSSSSSS>.seg`, each
//! framed as `u32 L ‖ nonce ‖ ciphertext ‖ tag` under the log key, and an append-only meta file
//! `v<V>-<K>.meta` holding a Merkle mountain range (MMR) over the frames. The root's [`Head`]
//! anchors the count, the tail and the MMR peaks; every read is verified against it. The
//! evictable kinds lose whole old segments: `e` by seals and the durable floor, `j` by the
//! hard-capped window of the newest 8 MiB.
//!
//! Nothing here publishes a root. Appends write and record what they touched ([`Touched`]);
//! the caller syncs, publishes the new head, and only then deletes [`Log::obsolete`] files.
//! Every file is recorded before the call that may change it, so after a failed append a
//! non-empty tracker means the directory may differ from the root: the account needs settle
//! (§1.10). An empty tracker after an error means nothing was written.
use crate::fs::{Fs, FsError, Touched};
use crate::protected::Random;
use crate::P;
use zeroize::Zeroizing;

mod evict;
mod frame;
mod mmr;
mod settle;
pub use evict::{ReceiveFrame, Seal};

/// Bytes of a segment header.
pub const SEGMENT_HEADER: u32 = 120;
/// Bytes of the meta header, and of one meta entry.
pub const META_HEADER: u64 = 128;
pub const META_ENTRY: u64 = 48;
/// Records per log, so that every index fits the tries' `u56`.
pub const MAX_RECORDS: u64 = 1 << 56;
/// The `j` window: the newest complete suffix of at most this many admitted bytes.
pub const JUNK_WINDOW: u64 = 8 * 1024 * 1024;
/// A seal frame's admitted size, reserved in every `e` segment.
pub const SEAL_FRAME: u32 = 73;
/// Nonce and tag bytes inside `L`.
const OVERHEAD: u32 = 40;
const COMMON: usize = 116;
/// The views of §1.1: 0 (reference), 1 (network outgoing), 2 (network incoming).
pub const MAX_VIEW: u8 = 2;

/// The four log kinds; the file-name letter is also the header and digest kind byte.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Kind {
    /// `h`: history, permanent.
    History,
    /// `q`: authenticated quarantine, permanent.
    Quarantine,
    /// `e`: receive records, evicted by seal and horizon.
    Receive,
    /// `j`: junk, evicted by the 8 MiB window.
    Junk,
}
impl Kind {
    pub const ALL: [Kind; 4] = [Kind::History, Kind::Quarantine, Kind::Receive, Kind::Junk];
    pub const fn letter(self) -> u8 {
        match self {
            Kind::History => b'h',
            Kind::Quarantine => b'q',
            Kind::Receive => b'e',
            Kind::Junk => b'j',
        }
    }
    pub fn from_letter(letter: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.letter() == letter)
    }
    /// The largest segment file, header included.
    pub const fn segment_limit(self) -> u32 {
        match self {
            Kind::History | Kind::Quarantine => 64 * 1024 * 1024,
            Kind::Receive | Kind::Junk => 1024 * 1024,
        }
    }
    /// The largest frame `L` (§1.15).
    pub const fn max_len(self) -> u32 {
        match self {
            Kind::History => 16_463,
            Kind::Quarantine | Kind::Junk => 32_830,
            Kind::Receive => 244,
        }
    }
    /// The smallest frame `L`: a non-empty plaintext, and for `j` the smallest junk record (23
    /// plaintext bytes, a 67-byte admitted frame), on which the window's read bound rests (§1.4).
    pub const fn min_len(self) -> u32 {
        match self {
            Kind::Junk => 63,
            // OVERHEAD + 1: a non-empty plaintext.
            _ => 41,
        }
    }
    pub const fn evictable(self) -> bool {
        matches!(self, Kind::Receive | Kind::Junk)
    }
    /// Frames one commit can append: the settle tripwire's limit (§1.10 step 4).
    pub const fn per_commit(self) -> u64 {
        match self {
            Kind::Receive => 2,
            _ => 1,
        }
    }
}

/// Errors of the log layer. The store maps them to statuses (`Corrupt` and `Rollback` are 8).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A bound, layout, digest or AEAD failure of stored data, or a named file missing or short.
    Corrupt,
    /// The tripwire found more authenticated frames than one commit can append.
    Rollback,
    /// The caller's input breaks a format limit; nothing was written.
    Invalid,
    /// A file system call failed.
    Fs(FsError),
    /// The random source failed.
    Random,
}
impl From<FsError> for Error {
    fn from(e: FsError) -> Self {
        Error::Fs(e)
    }
}
/// A read of a file the root names: absence or a short file is corruption.
fn read_error(e: FsError) -> Error {
    match e {
        FsError::NotFound | FsError::Rejected => Error::Corrupt,
        e => Error::Fs(e),
    }
}

/// Which log of which account: everything a header binds.
///
/// The fields are private to this module: outside it a scope exists only through
/// [`Scope::new`], so it holds a view of §1.1. The encoders of file names, headers, frame AAD
/// and leaf digests re-check the view, so no file of another view can be named, written or
/// read (IMPL-A-SCOPE-VIEW, the log side of IMPLB-ASTRA-05).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scope {
    namespace: [u8; 32],
    incarnation: [u8; 32],
    view: u8,
    kind: Kind,
}
impl Scope {
    /// `view` is 0 (reference), 1 (network outgoing) or 2 (network incoming); any other view
    /// is [`Error::Invalid`].
    pub fn new(
        namespace: [u8; 32],
        incarnation: [u8; 32],
        view: u8,
        kind: Kind,
    ) -> Result<Self, Error> {
        let scope = Self {
            namespace,
            incarnation,
            view,
            kind,
        };
        scope.checked_view()?;
        Ok(scope)
    }
    pub fn namespace(&self) -> &[u8; 32] {
        &self.namespace
    }
    pub fn incarnation(&self) -> &[u8; 32] {
        &self.incarnation
    }
    pub fn view(&self) -> u8 {
        self.view
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    /// The view if it is one of §1.1's, else [`Error::Invalid`]. Only code inside this module
    /// can hold a scope with another view.
    fn checked_view(&self) -> Result<u8, Error> {
        if self.view <= MAX_VIEW {
            Ok(self.view)
        } else {
            Err(Error::Invalid)
        }
    }
    fn common(&self, magic: &[u8; 8]) -> Result<Vec<u8>, Error> {
        let view = self.checked_view()?;
        let mut v = Vec::with_capacity(COMMON.saturating_add(12));
        v.extend_from_slice(magic);
        v.extend_from_slice(&1u16.to_be_bytes());
        v.extend_from_slice(&P::TUPLE);
        v.extend_from_slice(&P::ENVIRONMENT_ID);
        v.extend_from_slice(&self.namespace);
        v.extend_from_slice(&self.incarnation);
        v.push(view);
        v.push(self.kind.letter());
        Ok(v)
    }
    /// `SRV2LOG\0` common fields ‖ `u32` segment: 120 bytes.
    pub fn segment_header(&self, segment: u32) -> Result<Vec<u8>, Error> {
        let mut v = self.common(b"SRV2LOG\0")?;
        v.extend_from_slice(&segment.to_be_bytes());
        Ok(v)
    }
    /// `SRV2META` common fields ‖ 12 zero bytes: 128 bytes.
    pub fn meta_header(&self) -> Result<Vec<u8>, Error> {
        let mut v = self.common(b"SRV2META")?;
        v.extend_from_slice(&[0; 12]);
        Ok(v)
    }
    pub fn segment_name(&self, segment: u32) -> Result<String, Error> {
        Ok(format!(
            "v{}-{}-{:08x}.seg",
            self.checked_view()?,
            char::from(self.kind.letter()),
            segment
        ))
    }
    pub fn meta_name(&self) -> Result<String, Error> {
        Ok(format!(
            "v{}-{}.meta",
            self.checked_view()?,
            char::from(self.kind.letter())
        ))
    }
}

/// A log file name, parsed exactly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogFile {
    pub view: u8,
    pub kind: Kind,
    /// `None` for the meta file.
    pub segment: Option<u32>,
}
/// Recognizes `v<V>-<K>-<SSSSSSSS>.seg` and `v<V>-<K>.meta`, with lowercase hex; nothing else.
pub fn parse_name(name: &str) -> Option<LogFile> {
    let b = name.as_bytes();
    let (&[b'v', v, b'-', k], rest) = b.split_first_chunk::<4>()? else {
        return None;
    };
    let view = v.checked_sub(b'0').filter(|v| *v <= MAX_VIEW)?;
    let kind = Kind::from_letter(k)?;
    let segment = match rest {
        b".meta" => None,
        [b'-', hex @ .., b'.', b's', b'e', b'g'] if hex.len() == 8 => {
            let hex = std::str::from_utf8(hex).ok()?;
            if !hex
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            {
                return None;
            }
            Some(u32::from_str_radix(hex, 16).ok()?)
        }
        _ => return None,
    };
    Some(LogFile {
        view,
        kind,
        segment,
    })
}

/// A log's head in the root's H section (§1.2). Permanent kinds keep the evictable fields zero.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Head {
    pub n: u64,
    pub tail_segment: u32,
    /// The tail segment's committed length, header included; 0 while `n` is 0.
    pub tail_length: u32,
    pub first_live_segment: u32,
    pub first_live_index: u64,
    /// `e`: the tail segment's running maximum deadline. `j`: `j_total`.
    pub aux1: u64,
    /// `e`: 0. `j`: `j_first_cum`.
    pub aux2: u64,
    /// One per set bit of `n`, highest mountain first.
    pub peaks: Vec<[u8; 32]>,
}
impl Head {
    pub fn validate(&self, kind: Kind) -> Result<(), Error> {
        let ok = self.n <= MAX_RECORDS
            && u32::try_from(self.peaks.len()).ok() == Some(self.n.count_ones())
            && if self.n == 0 {
                self.tail_segment == 0
                    && self.tail_length == 0
                    && self.first_live_segment == 0
                    && self.first_live_index == 0
                    && self.aux1 == 0
                    && self.aux2 == 0
            } else {
                // Every segment holds at least one record, so segments never outnumber records.
                let smallest = SEGMENT_HEADER
                    .saturating_add(4)
                    .saturating_add(kind.min_len());
                let limit = match kind {
                    // A published e tail always keeps room for its seal (§1.4).
                    Kind::Receive => kind.segment_limit().saturating_sub(SEAL_FRAME),
                    _ => kind.segment_limit(),
                };
                self.tail_length >= smallest
                    && self.tail_length <= limit
                    && u64::from(self.tail_segment) < self.n
                    && self.first_live_segment <= self.tail_segment
                    && u64::from(self.first_live_segment) <= self.first_live_index
                    && self.first_live_index < self.n
            }
            && match kind {
                Kind::History | Kind::Quarantine => {
                    self.first_live_segment == 0
                        && self.first_live_index == 0
                        && self.aux1 == 0
                        && self.aux2 == 0
                }
                Kind::Receive => {
                    self.aux2 == 0 && (self.first_live_segment != 0 || self.first_live_index == 0)
                }
                Kind::Junk => self
                    .aux1
                    .checked_sub(self.aux2)
                    .is_some_and(|live| live <= JUNK_WINDOW),
            };
        if ok {
            Ok(())
        } else {
            Err(Error::Corrupt)
        }
    }
    /// Appends the head in §1.2's field order.
    pub fn encode(&self, kind: Kind, out: &mut Vec<u8>) -> Result<(), Error> {
        self.validate(kind).map_err(|_| Error::Invalid)?;
        out.extend_from_slice(&self.n.to_be_bytes());
        out.extend_from_slice(&self.tail_segment.to_be_bytes());
        out.extend_from_slice(&self.tail_length.to_be_bytes());
        if kind.evictable() {
            out.extend_from_slice(&self.first_live_segment.to_be_bytes());
            out.extend_from_slice(&self.first_live_index.to_be_bytes());
            out.extend_from_slice(&self.aux1.to_be_bytes());
            out.extend_from_slice(&self.aux2.to_be_bytes());
        }
        for p in &self.peaks {
            out.extend_from_slice(p);
        }
        Ok(())
    }
    /// Reads one head from the front of `input` and validates it.
    pub fn decode(kind: Kind, input: &mut &[u8]) -> Result<Self, Error> {
        let mut rest: &[u8] = input;
        let mut r = Reader(&mut rest);
        let n = r.u64()?;
        let tail_segment = r.u32()?;
        let tail_length = r.u32()?;
        let mut head = Head {
            n,
            tail_segment,
            tail_length,
            ..Head::default()
        };
        if kind.evictable() {
            head.first_live_segment = r.u32()?;
            head.first_live_index = r.u64()?;
            head.aux1 = r.u64()?;
            head.aux2 = r.u64()?;
        }
        let count = usize::try_from(n.count_ones()).map_err(|_| Error::Corrupt)?;
        if count.checked_mul(32).is_none_or(|need| need > r.0.len()) {
            return Err(Error::Corrupt);
        }
        head.peaks.reserve_exact(count);
        for _ in 0..count {
            head.peaks.push(r.array()?);
        }
        head.validate(kind)?;
        *input = rest;
        Ok(head)
    }
}

struct Reader<'a, 'b>(&'b mut &'a [u8]);
impl Reader<'_, '_> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (a, rest) = self.0.split_first_chunk::<N>().ok_or(Error::Corrupt)?;
        *self.0 = rest;
        Ok(*a)
    }
    fn u32(&mut self) -> Result<u32, Error> {
        self.array().map(u32::from_be_bytes)
    }
    fn u64(&mut self) -> Result<u64, Error> {
        self.array().map(u64::from_be_bytes)
    }
}

/// One verified record.
pub struct Record {
    pub index: u64,
    pub segment: u32,
    pub offset: u32,
    /// The frame's `L`; its admitted size is `4 + L`.
    pub len: u32,
    pub plaintext: Zeroizing<Vec<u8>>,
}

/// One log of one account, with its key. No plaintext or key outlives an operation's caller.
pub struct Log {
    scope: Scope,
    key: Zeroizing<[u8; 32]>,
}
impl Log {
    pub fn new(scope: Scope, key: Zeroizing<[u8; 32]>) -> Self {
        Self { scope, key }
    }
    pub fn scope(&self) -> &Scope {
        &self.scope
    }
    fn kind(&self) -> Kind {
        self.scope.kind
    }
    /// The entry check of every operation: the scope's view (else [`Error::Invalid`]), then the
    /// head's structure for this kind (§1.2 decoding, which holds the range rule: `h` and `q`
    /// start at 0, and `first_live_index < n` for a non-empty log), else [`Error::Corrupt`].
    /// Nothing is read, written or drawn before both pass.
    fn admit(&self, head: &Head) -> Result<(), Error> {
        self.scope.checked_view()?;
        head.validate(self.kind())
    }
    /// Appends one record to a permanent log (`h`, `q`) and returns the new head.
    pub fn append<F: Fs, R: Random>(
        &self,
        fs: &mut F,
        random: &mut R,
        head: &Head,
        plaintext: &[u8],
        touched: &mut Touched,
    ) -> Result<Head, Error> {
        if self.kind().evictable() {
            return Err(Error::Invalid);
        }
        self.admit(head)?;
        let len = frame_len(self.kind(), plaintext)?;
        let at = self.place(head, len, 0)?;
        let next_n = head
            .n
            .checked_add(1)
            .filter(|n| *n <= MAX_RECORDS)
            .ok_or(Error::Invalid)?;
        self.verify_carried(fs, head, next_n)?;
        self.put(fs, random, head, at, plaintext, touched)
    }
    /// Where a frame of `len` goes: the tail if it fits with `reserve` spare bytes, else the next
    /// segment (§1.3, §1.4).
    fn place(&self, head: &Head, len: u32, reserve: u32) -> Result<(u32, u32), Error> {
        if head.n == 0 {
            return Ok((0, SEGMENT_HEADER));
        }
        let end = head
            .tail_length
            .checked_add(4)
            .and_then(|e| e.checked_add(len))
            .and_then(|e| e.checked_add(reserve))
            .ok_or(Error::Invalid)?;
        if end <= self.kind().segment_limit() {
            Ok((head.tail_segment, head.tail_length))
        } else {
            Ok((
                head.tail_segment.checked_add(1).ok_or(Error::Invalid)?,
                SEGMENT_HEADER,
            ))
        }
    }
    /// Writes frame `head.n` at `at` = (segment, offset) and its MMR entries; returns the new
    /// head with the evictable fields unchanged.
    fn put<F: Fs, R: Random>(
        &self,
        fs: &mut F,
        random: &mut R,
        head: &Head,
        at: (u32, u32),
        plaintext: &[u8],
        touched: &mut Touched,
    ) -> Result<Head, Error> {
        let (segment, offset) = at;
        let index = head.n;
        if index >= MAX_RECORDS {
            return Err(Error::Invalid);
        }
        let mut nonce = [0; 24];
        random.fill(&mut nonce).map_err(|_| Error::Random)?;
        let aad = frame::aad(
            &self.scope,
            segment,
            index,
            offset,
            frame_len(self.kind(), plaintext)?,
        )?;
        let bytes = frame::seal(&self.key, &aad, plaintext, nonce)?;
        let size = u32::try_from(bytes.len()).map_err(|_| Error::Invalid)?;
        let end = offset.checked_add(size).ok_or(Error::Invalid)?;
        let name = self.scope.segment_name(segment)?;
        // Each file is recorded before its call: a failed create or append may still have
        // installed the name or extended the file (`fs::FsError`), so the tracker the caller
        // keeps on error names everything that may have changed (ST-ASTRA-01).
        if offset == SEGMENT_HEADER {
            let mut file = self.scope.segment_header(segment)?;
            file.extend_from_slice(&bytes);
            touched.created(&name);
            fs.create(&name, &file)?;
        } else {
            touched.wrote(&name);
            fs.append(&name, u64::from(offset), &bytes)?;
        }
        let leaf = mmr::leaf(&self.scope, index, segment, offset, &bytes)?;
        let (peaks, parents) = mmr::append(&head.peaks, index, leaf).ok_or(Error::Corrupt)?;
        let len = size.checked_sub(4).ok_or(Error::Invalid)?;
        let mut entries = Vec::with_capacity(parents.len().saturating_add(1).saturating_mul(48));
        entries.extend_from_slice(&leaf);
        for v in [segment, offset, len, 1] {
            entries.extend_from_slice(&v.to_be_bytes());
        }
        for p in &parents {
            entries.extend_from_slice(p);
            entries.extend_from_slice(&[0; 16]);
        }
        let meta = self.scope.meta_name()?;
        if index == 0 {
            let mut file = self.scope.meta_header()?;
            file.extend_from_slice(&entries);
            touched.created(&meta);
            fs.create(&meta, &file)?;
        } else {
            let at = meta_len(index)?;
            touched.wrote(&meta);
            fs.append(&meta, at, &entries)?;
        }
        Ok(Head {
            n: index.checked_add(1).ok_or(Error::Invalid)?,
            tail_segment: segment,
            tail_length: end,
            peaks,
            ..head.clone()
        })
    }
    /// The verified read of §1.3. `None` when `index` is past the end or evicted.
    pub fn read<F: Fs>(&self, fs: &F, head: &Head, index: u64) -> Result<Option<Record>, Error> {
        self.admit(head)?;
        self.read_inner(fs, head, index)
    }
    /// [`Log::read`] without validating `head`: the `j` window reads under a head whose window
    /// is still being advanced.
    fn read_inner<F: Fs>(&self, fs: &F, head: &Head, index: u64) -> Result<Option<Record>, Error> {
        if index >= head.n || index < head.first_live_index {
            return Ok(None);
        }
        let (entry, bytes) = self.verified_leaf(fs, head, index)?;
        let aad = frame::aad(&self.scope, entry.segment, index, entry.offset, entry.len)?;
        Ok(Some(Record {
            index,
            segment: entry.segment,
            offset: entry.offset,
            len: entry.len,
            plaintext: frame::open(&self.key, &aad, &bytes)?,
        }))
    }
    /// Leaf `index` authenticated against `head`, without decrypting: its entry is bounded, its
    /// frame read, and its digest folded to the head's peak. The entry's segment, offset and `L`
    /// are then authentic, because the leaf digest covers them and the frame.
    fn verified_leaf<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        index: u64,
    ) -> Result<(Entry, Vec<u8>), Error> {
        let entry = self.entry(fs, head, index)?;
        let bytes = self.frame_bytes(fs, &entry)?;
        let leaf = mmr::leaf(&self.scope, index, entry.segment, entry.offset, &bytes)?;
        let path = mmr::path(index, head.n).ok_or(Error::Corrupt)?;
        let mut siblings = Vec::with_capacity(path.siblings.len());
        for (position, left) in &path.siblings {
            let mut digest = [0; 32];
            self.meta_read(fs, head, *position, &mut digest)?;
            siblings.push((digest, *left));
        }
        if head.peaks.get(path.peak) != Some(&mmr::fold(leaf, &siblings)) {
            return Err(Error::Corrupt);
        }
        Ok((entry, bytes))
    }
    /// Reads meta position `position` (bounded by the committed MMR) into `buf`.
    fn meta_read<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        position: u64,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        if position >= mmr::size(head.n).ok_or(Error::Corrupt)? {
            return Err(Error::Corrupt);
        }
        let offset = position
            .checked_mul(META_ENTRY)
            .and_then(|o| o.checked_add(META_HEADER))
            .ok_or(Error::Corrupt)?;
        fs.read_at(&self.scope.meta_name()?, offset, buf)
            .map_err(read_error)
    }
    /// Leaf entry `index`, checked against §1.13 before any further I/O.
    fn entry<F: Fs>(&self, fs: &F, head: &Head, index: u64) -> Result<Entry, Error> {
        let mut raw = [0; 48];
        self.meta_read(fs, head, mmr::size(index).ok_or(Error::Corrupt)?, &mut raw)?;
        let (_, fields) = raw.split_first_chunk::<32>().ok_or(Error::Corrupt)?;
        let word = |i: usize| -> Result<u32, Error> {
            let b = fields.get(i..i.saturating_add(4)).ok_or(Error::Corrupt)?;
            Ok(u32::from_be_bytes(
                b.try_into().map_err(|_| Error::Corrupt)?,
            ))
        };
        let entry = Entry {
            segment: word(0)?,
            offset: word(4)?,
            len: word(8)?,
        };
        let end = entry
            .offset
            .checked_add(4)
            .and_then(|e| e.checked_add(entry.len))
            .ok_or(Error::Corrupt)?;
        let ok = word(12)? == 1
            && entry.segment >= head.first_live_segment
            && entry.segment <= head.tail_segment
            && entry.offset >= SEGMENT_HEADER
            && end <= self.kind().segment_limit()
            && (entry.segment != head.tail_segment || end <= head.tail_length)
            && entry.len >= self.kind().min_len()
            && entry.len <= self.kind().max_len();
        if ok {
            Ok(entry)
        } else {
            Err(Error::Corrupt)
        }
    }
    fn frame_bytes<F: Fs>(&self, fs: &F, entry: &Entry) -> Result<Vec<u8>, Error> {
        let size = usize::try_from(entry.len).map_err(|_| Error::Corrupt)?;
        let mut bytes = vec![0; size.checked_add(4).ok_or(Error::Corrupt)?];
        fs.read_at(
            &self.scope.segment_name(entry.segment)?,
            u64::from(entry.offset),
            &mut bytes,
        )
        .map_err(read_error)?;
        if bytes.get(..4) != Some(&entry.len.to_be_bytes()[..]) {
            return Err(Error::Corrupt);
        }
        Ok(bytes)
    }
    /// The files `head` names: the meta file and every live segment. A view outside §1.1 is
    /// [`Error::Invalid`]; a head that breaks §1.2's decoding rules is [`Error::Corrupt`], not
    /// "names fewer files", so the settle sweep cannot take a named file for an orphan.
    pub fn named(&self, head: &Head) -> Result<impl DoubleEndedIterator<Item = String>, Error> {
        self.obsolete(head, &Head::default())
    }
    /// Stream old names outside the new interval. Widen before computing exclusive ends.
    pub fn obsolete(
        &self,
        old: &Head,
        new: &Head,
    ) -> Result<impl DoubleEndedIterator<Item = String> + use<>, Error> {
        self.admit(old)?;
        self.admit(new)?;
        let range = |h: &Head| {
            let end = if h.n == 0 {
                0
            } else {
                u64::from(h.tail_segment).saturating_add(1)
            };
            u64::from(h.first_live_segment)..end
        };
        let old_range = range(old);
        let new_range = range(new);
        let below = old_range.start..old_range.end.min(new_range.start);
        let above = old_range.start.max(new_range.end)..old_range.end;
        let meta = if old.n != 0 && new.n == 0 {
            Some(self.scope.meta_name()?)
        } else {
            None
        };
        let view = self.scope.view();
        let kind = char::from(self.kind().letter());
        let segments = below
            .chain(above)
            .map(move |s| format!("v{view}-{kind}-{s:08x}.seg"));
        Ok(meta.into_iter().chain(segments))
    }
    /// Whether `file` belongs to this log but is not named by `head` (settle step 5). The view
    /// and the head are checked as in [`Log::named`].
    pub fn is_orphan(&self, head: &Head, file: &LogFile) -> Result<bool, Error> {
        self.admit(head)?;
        if file.view != self.scope.view || file.kind != self.kind() {
            return Ok(false);
        }
        Ok(match file.segment {
            _ if head.n == 0 => true,
            None => false,
            Some(s) => s < head.first_live_segment || s > head.tail_segment,
        })
    }
}

/// A bound-checked leaf entry.
#[derive(Clone, Copy, Debug)]
struct Entry {
    segment: u32,
    offset: u32,
    len: u32,
}

/// `L` for a plaintext; empty or oversized plaintext is refused.
fn frame_len(kind: Kind, plaintext: &[u8]) -> Result<u32, Error> {
    let len = u32::try_from(plaintext.len())
        .ok()
        .and_then(|n| n.checked_add(OVERHEAD))
        .ok_or(Error::Invalid)?;
    if len < kind.min_len() || len > kind.max_len() {
        return Err(Error::Invalid);
    }
    Ok(len)
}
/// The committed meta length for `n` records.
fn meta_len(n: u64) -> Result<u64, Error> {
    mmr::size(n)
        .and_then(|p| p.checked_mul(META_ENTRY))
        .and_then(|b| b.checked_add(META_HEADER))
        .ok_or(Error::Corrupt)
}

#[cfg(test)]
mod tests;
