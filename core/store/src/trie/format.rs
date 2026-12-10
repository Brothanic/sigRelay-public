//! Trie formats (design §1.2, §1.7, §1.15), big endian: domains and their frozen tag
//! bytes, entries, leaf and internal pages, the trie head in H, the generation header.
use super::Error;

pub const HEADER_LEN: usize = 120;
pub(super) const HEADER_END: u64 = 120;
pub const HEAD_LEN: usize = 80;
pub(super) const ENTRY_LEN: usize = 24;
pub const LEAF_ENTRIES: usize = 128;
pub const TERMINAL_ENTRIES: usize = 16;
pub const TERMINAL_DEPTH: u8 = 32;
/// Index entries carry a `u56` record index.
pub const INDEX_LIMIT: u64 = 0x0100_0000_0000_0000;
/// The views of §1.1 are 0 (reference), 1 (network outgoing) and 2 (network incoming).
pub const VIEW_LIMIT: u8 = 3;
/// Compaction trigger slack (§1.7): `committed_length > 2 × live_bytes + 4 MiB`.
pub const COMPACTION_SLACK: u64 = 4 * 1024 * 1024;
/// Frame `L` covers nonce (24), ciphertext and tag (16).
pub(super) const SEAL_LEN: usize = 40;
/// The largest page frame (a full leaf, §1.15) and the smallest (an empty root leaf).
pub(super) const MAX_PAGE_L: u32 = 3116;
pub(super) const MIN_PAGE_L: u32 = 44;
pub(super) const CHILD_LEN: usize = 44;
const INTERNAL_BODY: usize = 16 * CHILD_LEN;
const MAGIC: &[u8; 8] = b"SRV2IDX\0";

/// Trie `x` (`pid`, `qdg`) or `y` (`lid`, `lpl`, `rpl`, `jnk`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    X,
    Y,
}
impl Kind {
    /// The `u8 kind` of file headers and digest preimages: the file-name letter.
    pub fn byte(self) -> u8 {
        match self {
            Kind::X => b'x',
            Kind::Y => b'y',
        }
    }
}

/// The log an entry's record index points into.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Log {
    H,
    Q,
    E,
    J,
}

/// Index domains with their frozen tag bytes (§1.7).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Domain {
    Pid,
    Qdg,
    Lid,
    Lpl,
    Rpl,
    Jnk,
}
impl Domain {
    pub const ALL: [Domain; 6] = [
        Domain::Pid,
        Domain::Qdg,
        Domain::Lid,
        Domain::Lpl,
        Domain::Rpl,
        Domain::Jnk,
    ];
    pub fn tag(self) -> u8 {
        match self {
            Domain::Pid => 1,
            Domain::Qdg => 2,
            Domain::Lid => 3,
            Domain::Lpl => 4,
            Domain::Rpl => 5,
            Domain::Jnk => 6,
        }
    }
    pub fn from_tag(tag: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.tag() == tag)
    }
    /// The ASCII domain name that prefixes the key data under HMAC.
    pub fn name(self) -> &'static [u8; 3] {
        match self {
            Domain::Pid => b"pid",
            Domain::Qdg => b"qdg",
            Domain::Lid => b"lid",
            Domain::Lpl => b"lpl",
            Domain::Rpl => b"rpl",
            Domain::Jnk => b"jnk",
        }
    }
    pub fn kind(self) -> Kind {
        match self {
            Domain::Pid | Domain::Qdg => Kind::X,
            Domain::Lid | Domain::Lpl | Domain::Rpl | Domain::Jnk => Kind::Y,
        }
    }
    pub fn log(self) -> Log {
        match self {
            Domain::Pid => Log::H,
            Domain::Qdg => Log::Q,
            Domain::Lid | Domain::Lpl | Domain::Rpl => Log::E,
            Domain::Jnk => Log::J,
        }
    }
    /// Key data length: an id (32), SHA-384 of an envelope (48), key id ‖ attempt id (64).
    pub fn identity_len(self) -> usize {
        match self {
            Domain::Pid | Domain::Lid | Domain::Lpl => 32,
            Domain::Qdg | Domain::Jnk => 48,
            Domain::Rpl => 64,
        }
    }
}

/// A log's live record range `[first, n)`; `first` is 0 for the permanent logs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Live {
    pub first: u64,
    pub n: u64,
}
impl Live {
    pub fn contains(self, index: u64) -> bool {
        self.first <= index && index < self.n
    }
}

/// The live ranges of the four logs under one root (or one commit's new state).
///
/// The fields are private to the trie module: outside it ranges come only from
/// [`Ranges::from_heads`] (or the all-empty [`Ranges::default`]), so a caller cannot normalize
/// a displaced permanent bound or carry a range its heads do not hold (the range rule, §1.7).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ranges {
    pub(super) h: Live,
    pub(super) q: Live,
    pub(super) e: Live,
    pub(super) j: Live,
}
impl Ranges {
    /// The ranges of one view's four log heads: `[first_live_index, n)` each. Every head is
    /// first checked against §1.2's decoding rules for its kind; a head that breaks them is
    /// [`Error::Corrupt`] and no ranges are built. In particular a permanent head (`h`, `q`)
    /// whose lower bound is not 0 is refused, not normalized to 0, so corruption of the root
    /// cannot be hidden (§1.7 range rule).
    pub fn from_heads(
        h: &crate::log::Head,
        q: &crate::log::Head,
        e: &crate::log::Head,
        j: &crate::log::Head,
    ) -> Result<Self, Error> {
        use crate::log::Kind as L;
        let live = |head: &crate::log::Head, kind: L| -> Result<Live, Error> {
            head.validate(kind).map_err(|_| Error::Corrupt)?;
            Ok(Live {
                first: head.first_live_index,
                n: head.n,
            })
        };
        let ranges = Self {
            h: live(h, L::History)?,
            q: live(q, L::Quarantine)?,
            e: live(e, L::Receive)?,
            j: live(j, L::Junk)?,
        };
        // Implied by the heads' rules; kept so the two checks cannot drift apart.
        ranges.validate().map_err(|_| Error::Corrupt)?;
        Ok(ranges)
    }
    /// Every range has `first ≤ n`, and the permanent logs `h` and `q` start at 0: otherwise
    /// [`Error::Invalid`]. Trie operations check this before any I/O, so a malformed range
    /// cannot make a leaf rewrite or a compaction drop live entries as dead.
    pub fn validate(&self) -> Result<(), Error> {
        let ordered = [self.h, self.q, self.e, self.j]
            .iter()
            .all(|live| live.first <= live.n);
        if !ordered || self.h.first != 0 || self.q.first != 0 {
            return Err(Error::Invalid);
        }
        Ok(())
    }
    pub(crate) fn with_receive_end(mut self, end: u64) -> Self {
        self.e.n = end;
        self
    }

    pub fn of(&self, domain: Domain) -> Live {
        match domain.log() {
            Log::H => self.h,
            Log::Q => self.q,
            Log::E => self.e,
            Log::J => self.j,
        }
    }
}

/// key(16) ‖ `u8` tag ‖ `u56` index; the derived order is (key, tag, index).
///
/// The fields are private to the trie module: outside it an entry exists only through
/// [`Entry::new`], so every entry holds a known tag and an index below 2^56, and no
/// encoding path can drop the index's high byte (IMPLB-ASTRA-03).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Entry {
    pub(super) key: [u8; 16],
    pub(super) tag: u8,
    pub(super) index: u64,
}
impl Entry {
    /// An entry for `domain`; an index of 2^56 or more is [`Error::Invalid`].
    pub fn new(key: [u8; 16], domain: Domain, index: u64) -> Result<Self, Error> {
        if index >= INDEX_LIMIT {
            return Err(Error::Invalid);
        }
        Ok(Self {
            key,
            tag: domain.tag(),
            index,
        })
    }
    pub fn key(&self) -> [u8; 16] {
        self.key
    }
    pub fn tag(&self) -> u8 {
        self.tag
    }
    pub fn index(&self) -> u64 {
        self.index
    }
    pub fn domain(&self) -> Option<Domain> {
        Domain::from_tag(self.tag)
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(ENTRY_LEN);
        self.put(&mut out);
        out
    }
    fn put(&self, out: &mut Vec<u8>) {
        let [_, a, b, c, d, e, f, g] = self.index.to_be_bytes();
        out.extend(self.key);
        out.push(self.tag);
        out.extend([a, b, c, d, e, f, g]);
    }
    fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
        let key = r.array::<16>()?;
        let tag = r.u8()?;
        let [a, b, c, d, e, f, g] = r.array::<7>()?;
        Ok(Self {
            key,
            tag,
            index: u64::from_be_bytes([0, a, b, c, d, e, f, g]),
        })
    }
}

/// Nibble `depth` of a key, high nibble first; it selects the child at that depth.
pub fn nibble(key: &[u8; 16], depth: u8) -> Result<u8, Error> {
    let byte = *key
        .get(usize::from(depth.wrapping_shr(1)))
        .ok_or(Error::Corrupt)?;
    Ok(if depth & 1 == 0 {
        byte.wrapping_shr(4)
    } else {
        byte & 0x0f
    })
}

/// Whether `a` and `b` agree on their first `depth` nibbles.
pub(super) fn same_prefix(a: &[u8; 16], b: &[u8; 16], depth: u8) -> bool {
    (0..depth.min(TERMINAL_DEPTH)).all(|d| nibble(a, d).ok() == nibble(b, d).ok())
}

/// `path` with nibble `depth` set to `value` (for walks that build a prefix).
pub(super) fn with_nibble(path: &[u8; 16], depth: u8, value: u8) -> Result<[u8; 16], Error> {
    let mut out = *path;
    let byte = out
        .get_mut(usize::from(depth.wrapping_shr(1)))
        .ok_or(Error::Corrupt)?;
    let value = value & 0x0f;
    *byte = if depth & 1 == 0 {
        (*byte & 0x0f) | value.wrapping_shl(4)
    } else {
        (*byte & 0xf0) | value
    };
    Ok(out)
}

/// Entry capacity of a leaf at `depth`: 128, or 16 for the depth-32 terminal leaf.
pub(super) fn capacity(depth: u8) -> usize {
    if depth >= TERMINAL_DEPTH {
        TERMINAL_ENTRIES
    } else {
        LEAF_ENTRIES
    }
}

/// A page reference: frame offset in the generation, frame `L`, page digest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ref {
    pub offset: u64,
    pub length: u32,
    pub digest: [u8; 32],
}
impl Ref {
    /// The frame's admitted size, 4 + L.
    pub(super) fn size(&self) -> Result<u64, Error> {
        u64::from(self.length).checked_add(4).ok_or(Error::Corrupt)
    }
}

/// A decoded page. Internal children are indexed by nibble.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Page {
    Leaf(Vec<Entry>),
    Internal(Box<[Option<Ref>; 16]>),
}
impl Page {
    pub(super) fn encode(&self, depth: u8) -> Result<Vec<u8>, Error> {
        match self {
            Page::Leaf(entries) => {
                let count = u16::try_from(entries.len()).map_err(|_| Error::Corrupt)?;
                let size = entries
                    .len()
                    .checked_mul(ENTRY_LEN)
                    .and_then(|n| n.checked_add(4))
                    .ok_or(Error::Corrupt)?;
                let mut out = Vec::with_capacity(size);
                out.extend([0, depth]);
                out.extend(count.to_be_bytes());
                for e in entries {
                    e.put(&mut out);
                }
                Ok(out)
            }
            Page::Internal(children) => {
                let mut bitmap = 0u16;
                let mut body = Vec::with_capacity(INTERNAL_BODY);
                for (c, child) in (0u16..).zip(children.iter()) {
                    if let Some(r) = child {
                        bitmap |= 1u16.wrapping_shl(u32::from(c));
                        body.extend(r.offset.to_be_bytes());
                        body.extend(r.length.to_be_bytes());
                        body.extend(r.digest);
                    }
                }
                let mut out = Vec::with_capacity(body.len().saturating_add(4));
                out.extend([1, depth]);
                out.extend(bitmap.to_be_bytes());
                out.extend(body);
                Ok(out)
            }
        }
    }

    /// Decode and check a page met at `depth` on the walk of `path` (§1.13): depth,
    /// count against length and capacity, strict order, shared prefix, tags of this
    /// trie, indices below their log's n, at most 16 entries per identical key.
    pub(super) fn decode(
        plain: &[u8],
        depth: u8,
        path: &[u8; 16],
        kind: Kind,
        ranges: &Ranges,
    ) -> Result<Self, Error> {
        let mut r = Reader(plain);
        let page_type = r.u8()?;
        if r.u8()? != depth || depth > TERMINAL_DEPTH {
            return Err(Error::Corrupt);
        }
        let page = match page_type {
            0 => Page::Leaf(decode_leaf(&mut r, depth, path, kind, ranges)?),
            1 if depth < TERMINAL_DEPTH => Page::Internal(Box::new(decode_internal(&mut r)?)),
            _ => return Err(Error::Corrupt),
        };
        r.end()?;
        Ok(page)
    }
}

fn decode_leaf(
    r: &mut Reader<'_>,
    depth: u8,
    path: &[u8; 16],
    kind: Kind,
    ranges: &Ranges,
) -> Result<Vec<Entry>, Error> {
    let count = usize::from(r.u16()?);
    let fits = count.checked_mul(ENTRY_LEN).is_some_and(|n| n == r.0.len());
    // Only the root may be an empty leaf (a compaction that kept nothing).
    if count > capacity(depth) || !fits || (count == 0 && depth != 0) {
        return Err(Error::Corrupt);
    }
    let mut entries: Vec<Entry> = Vec::with_capacity(count);
    for _ in 0..count {
        let e = Entry::read(r)?;
        let domain = e.domain().ok_or(Error::Corrupt)?;
        if domain.kind() != kind
            || e.index >= ranges.of(domain).n
            || !same_prefix(&e.key, path, depth)
            || entries.last().is_some_and(|last| *last >= e)
        {
            return Err(Error::Corrupt);
        }
        entries.push(e);
    }
    if !collisions_fit(&entries) {
        return Err(Error::Corrupt);
    }
    Ok(entries)
}

fn decode_internal(r: &mut Reader<'_>) -> Result<[Option<Ref>; 16], Error> {
    let bitmap = r.u16()?;
    let present = usize::try_from(bitmap.count_ones()).map_err(|_| Error::Corrupt)?;
    let fits = present
        .checked_mul(CHILD_LEN)
        .is_some_and(|n| n == r.0.len());
    if bitmap == 0 || !fits {
        return Err(Error::Corrupt);
    }
    let mut children = [None; 16];
    for (c, slot) in (0u16..).zip(children.iter_mut()) {
        if bitmap & 1u16.wrapping_shl(u32::from(c)) != 0 {
            *slot = Some(Ref {
                offset: r.u64()?,
                length: r.u32()?,
                digest: r.array::<32>()?,
            });
        }
    }
    Ok(children)
}

/// At most 16 entries share one key in any leaf (C5 clarification of §1.7's
/// terminal bound), so a collision fails where it occurs, never at a later split.
/// `entries` must be sorted.
pub(super) fn collisions_fit(entries: &[Entry]) -> bool {
    let mut run = 0usize;
    let mut previous: Option<[u8; 16]> = None;
    for e in entries {
        run = if previous == Some(e.key) {
            run.saturating_add(1)
        } else {
            1
        };
        previous = Some(e.key);
        if run > TERMINAL_ENTRIES {
            return false;
        }
    }
    true
}

/// The trie head in H (§1.2), 80 B in this field order.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Head {
    pub generation: u32,
    pub committed_length: u64,
    pub live_bytes: u64,
    pub entries: u64,
    pub dangling_bound: u64,
    pub root_offset: u64,
    pub root_length: u32,
    pub root_digest: [u8; 32],
}
impl Head {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD_LEN);
        out.extend(self.generation.to_be_bytes());
        for v in [
            self.committed_length,
            self.live_bytes,
            self.entries,
            self.dangling_bound,
            self.root_offset,
        ] {
            out.extend(v.to_be_bytes());
        }
        out.extend(self.root_length.to_be_bytes());
        out.extend(self.root_digest);
        out
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader(bytes);
        let head = Self {
            generation: r.u32()?,
            committed_length: r.u64()?,
            live_bytes: r.u64()?,
            entries: r.u64()?,
            dangling_bound: r.u64()?,
            root_offset: r.u64()?,
            root_length: r.u32()?,
            root_digest: r.array::<32>()?,
        };
        r.end()?;
        head.validate()?;
        Ok(head)
    }
    /// Empty: every field zero. Otherwise the root frame lies inside the committed
    /// generation and the live bytes cover at least the header and the root.
    pub fn validate(&self) -> Result<(), Error> {
        if self.committed_length == 0 {
            return if *self == Self::default() {
                Ok(())
            } else {
                Err(Error::Corrupt)
            };
        }
        let root_end = self
            .root_offset
            .checked_add(4)
            .and_then(|n| n.checked_add(u64::from(self.root_length)));
        let minimum = HEADER_END
            .checked_add(4)
            .and_then(|n| n.checked_add(u64::from(self.root_length)));
        let capacity = self
            .live_bytes
            .saturating_sub(HEADER_END)
            .checked_div(ENTRY_LEN as u64);
        if self.root_offset < HEADER_END
            || !(MIN_PAGE_L..=MAX_PAGE_L).contains(&self.root_length)
            || root_end.is_none_or(|end| end > self.committed_length)
            || minimum.is_none_or(|m| self.live_bytes < m)
            || capacity.is_none_or(|most| self.entries > most)
            || self.live_bytes > self.committed_length
        {
            return Err(Error::Corrupt);
        }
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.committed_length == 0
    }
    pub fn root(&self) -> Option<Ref> {
        (!self.is_empty()).then_some(Ref {
            offset: self.root_offset,
            length: self.root_length,
            digest: self.root_digest,
        })
    }
    /// §1.7 trigger: `committed_length > 2 × live_bytes + 4 MiB` or
    /// `dangling_bound > entries / 2`.
    pub fn needs_compaction(&self) -> bool {
        let slack = self
            .live_bytes
            .saturating_mul(2)
            .saturating_add(COMPACTION_SLACK);
        self.committed_length > slack || self.dangling_bound > self.entries.wrapping_shr(1)
    }
    /// Account for entries made dead outside a leaf rewrite: an `e` seal's
    /// `y_written`, or one per evicted junk frame. Apply before the commit's inserts.
    pub fn add_dangling(&mut self, n: u64) {
        self.dangling_bound = self.dangling_bound.saturating_add(n);
    }
}

/// The tuple, environment, namespace and incarnation of the common header, and the view.
///
/// The view is private to the trie module: outside it a context exists only through
/// [`FileContext::new`], which refuses any view but 0, 1 and 2 (IMPLB-ASTRA-05). The file
/// name, header and page digest encoders re-check it, and every trie operation checks it
/// before any I/O.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileContext {
    pub tuple: [u8; 8],
    pub environment: [u8; 32],
    pub namespace: [u8; 32],
    pub incarnation: [u8; 32],
    pub(super) view: u8,
}
impl FileContext {
    /// A context of view 0 (reference), 1 (network outgoing) or 2 (network incoming); any
    /// other view is [`Error::Invalid`].
    pub fn new(
        tuple: [u8; 8],
        environment: [u8; 32],
        namespace: [u8; 32],
        incarnation: [u8; 32],
        view: u8,
    ) -> Result<Self, Error> {
        let context = Self {
            tuple,
            environment,
            namespace,
            incarnation,
            view,
        };
        context.checked_view()?;
        Ok(context)
    }
    pub fn view(&self) -> u8 {
        self.view
    }
    /// The view if it is one of §1.1's, else [`Error::Invalid`]. Only code inside the trie
    /// module can hold a context with another view.
    pub(super) fn checked_view(&self) -> Result<u8, Error> {
        if self.view < VIEW_LIMIT {
            Ok(self.view)
        } else {
            Err(Error::Invalid)
        }
    }
}

/// `SRV2IDX\0` ‖ `u16(1)` ‖ tuple ‖ environment ‖ namespace ‖ incarnation ‖ `u8` view ‖
/// `u8` kind ‖ `u32` generation = 120 B. Also the page AAD's generation header. A view
/// outside §1.1 is [`Error::Invalid`].
pub fn generation_header(
    context: &FileContext,
    kind: Kind,
    generation: u32,
) -> Result<Vec<u8>, Error> {
    let view = context.checked_view()?;
    let mut out = Vec::with_capacity(HEADER_LEN);
    out.extend(MAGIC);
    out.extend(1u16.to_be_bytes());
    out.extend(context.tuple);
    out.extend(context.environment);
    out.extend(context.namespace);
    out.extend(context.incarnation);
    out.extend([view, kind.byte()]);
    out.extend(generation.to_be_bytes());
    Ok(out)
}

pub(super) struct Reader<'a>(pub(super) &'a [u8]);
impl<'a> Reader<'a> {
    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (a, b) = self.0.split_at_checked(n).ok_or(Error::Corrupt)?;
        self.0 = b;
        Ok(a)
    }
    pub(super) fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.take(N)?.try_into().map_err(|_| Error::Corrupt)
    }
    fn u8(&mut self) -> Result<u8, Error> {
        Ok(u8::from_be_bytes(self.array::<1>()?))
    }
    fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_be_bytes(self.array::<2>()?))
    }
    pub(super) fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_be_bytes(self.array::<4>()?))
    }
    fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_be_bytes(self.array::<8>()?))
    }
    pub(super) fn end(&self) -> Result<(), Error> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Error::Corrupt)
        }
    }
}
