//! STORE-HISTORY C10a: receive records in `e` and their `y` index (design §1.5), as frozen
//! by the STORE-ACTIVATION API freeze §3 and its D-8 amendment 1 (the `j` head argument).
//!
//! [`ReceiveLog`] binds the `e` log and the keyed `y` trie of one validated account view to
//! the authenticated pre-transition floor. Per operation it reads through published heads
//! ([`ReceiveLog::records`], the protocol's [`ReceiveRecords`]), evicts sealed `e` segments
//! below that floor ([`ReceiveLog::evict`]) and stages one receive frame with its `y`
//! entries ([`ReceiveLog::stage`]). Nothing here publishes a root: staging records what it
//! touched in [`Io`], and the returned heads are candidates for the account to publish.
//!
//! `y` also holds the `jnk` entries of the junk log `j`, and every `y` page is checked against
//! the live range of the log each entry points into. So reads take the published `j` head and
//! staging the candidate one; `h` and `q` stay empty, since a `y` page refuses their tags.
//!
//! Dormant: nothing in today's store calls it.
use crate::account::trie_fault;
use crate::fs::{Fs, Io};
use crate::protected::Random;
use crate::{log, trie};
use sigrelay_protocol::messaging::{
    horizon, valid_id, Fault, LogicalRecord, ReceiveRecords, ReplayRecord,
};
use std::cell::RefCell;
use trie::{Domain, Insert, Ranges, Status};

/// The `e` log head and the `y` trie head of one view, supplied per operation. Heads
/// returned by staging are candidates for the account to publish.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReceiveHeads {
    pub e: log::Head,
    pub y: trie::Head,
}

pub(crate) fn indexed(e: &log::Head, y: &trie::Head) -> Result<(), trie::Error> {
    if e.n != 0 && y.entries == 0 {
        return Err(trie::Error::Corrupt);
    }
    Ok(())
}

/// An error of the receive-record component, without losing the component cause.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Log(log::Error),
    Trie(trie::Error),
}
impl From<log::Error> for Error {
    fn from(e: log::Error) -> Self {
        Error::Log(e)
    }
}
impl From<trie::Error> for Error {
    fn from(e: trie::Error) -> Self {
        Error::Trie(e)
    }
}

/// The plaintext kind byte of a receive frame (§1.5); seals are kind 2.
pub(crate) const FRAME_KIND: u8 = 1;
/// Content bits of a receive frame.
pub(crate) const LOGICAL: u8 = 1;
pub(crate) const REPLAY: u8 = 2;
/// Plaintext bytes of the two live frame shapes (revision errata: 0b11 and 0b10 only): 2 +
/// logical record (122) + payload maximum (8) + replay record (72), and 2 + replay record.
pub(crate) const BOTH_LEN: usize = 204;
pub(crate) const REPLAY_ONLY_LEN: usize = 74;
/// The most records one sealed `e` segment can hold (replay-only frames, §1.4): the bound on
/// the verified reads of one rollover's `y_written` scan.
pub(crate) const MAX_SEALED_RECORDS: u32 = 8_884;

/// One decoded receive frame. A live frame holds a replay record, and a logical record
/// with its `payload_max_deadline` exactly when it is a Processed frame.
#[derive(Clone)]
pub(crate) struct Frame {
    pub(crate) logical: Option<(LogicalRecord, u64)>,
    pub(crate) replay: ReplayRecord,
}
impl Frame {
    /// The plaintext: kind ‖ contents ‖ [logical (v1) ‖ `u64` payload max] ‖ replay (v1).
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(BOTH_LEN);
        out.push(FRAME_KIND);
        match &self.logical {
            Some((l, payload_max)) => {
                out.push(LOGICAL | REPLAY);
                out.extend_from_slice(&l.logical_id);
                out.extend_from_slice(&l.payload_id);
                out.extend_from_slice(&l.schema.to_be_bytes());
                out.extend_from_slice(&l.payload_digest);
                out.extend_from_slice(&l.deadline.to_be_bytes());
                out.extend_from_slice(&payload_max.to_be_bytes());
            }
            None => out.push(REPLAY),
        }
        out.extend_from_slice(&self.replay.key_id);
        out.extend_from_slice(&self.replay.attempt_id);
        out.extend_from_slice(&self.replay.deadline.to_be_bytes());
        out
    }
    /// Exactly a live kind-1 frame of valid records, else [`log::Error::Corrupt`]: the masks
    /// 0b01 and 0b00 (and any other) are refused, as are a short or long plaintext, an invalid
    /// id, schema or digest, an overflowing horizon and a payload maximum below the deadline.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, log::Error> {
        let mut r = Reader(bytes);
        if r.array::<1>()? != [FRAME_KIND] {
            return Err(log::Error::Corrupt);
        }
        let logical = match r.array::<1>()? {
            [3] => {
                let l = LogicalRecord {
                    logical_id: r.array()?,
                    payload_id: r.array()?,
                    schema: u16::from_be_bytes(r.array()?),
                    payload_digest: r.array()?,
                    deadline: u64::from_be_bytes(r.array()?),
                };
                Some((l, u64::from_be_bytes(r.array()?)))
            }
            [2] => None,
            _ => return Err(log::Error::Corrupt),
        };
        let replay = ReplayRecord {
            key_id: r.array()?,
            attempt_id: r.array()?,
            deadline: u64::from_be_bytes(r.array()?),
        };
        let exact = if logical.is_some() {
            BOTH_LEN
        } else {
            REPLAY_ONLY_LEN
        };
        if !r.0.is_empty() || bytes.len() != exact {
            return Err(log::Error::Corrupt);
        }
        let frame = Self { logical, replay };
        if !frame.valid() {
            return Err(log::Error::Corrupt);
        }
        Ok(frame)
    }
    fn valid(&self) -> bool {
        let logical = self.logical.as_ref().is_none_or(|(l, payload_max)| {
            valid_logical(l)
                && l.deadline == self.replay.deadline
                && *payload_max >= l.deadline
                && horizon(*payload_max).is_ok()
        });
        logical && valid_replay(&self.replay)
    }
    /// The frame's largest deadline, including the payload maximum: the seal's input.
    fn deadline(&self) -> u64 {
        let logical = self.logical.as_ref().map_or(0, |(l, m)| l.deadline.max(*m));
        logical.max(self.replay.deadline)
    }
    /// The `y` entries a frame wrote: two for a logical record, one for a replay record.
    fn y_written(&self) -> u32 {
        if self.logical.is_some() {
            3
        } else {
            1
        }
    }
    /// The identity a domain's entry names in this frame, and whether that record is live
    /// under `floor`: `lid` and `rpl` by their own deadline, `lpl` by the payload maximum.
    fn identity(&self, domain: Domain, floor: u64) -> Result<(Vec<u8>, bool), trie::Error> {
        let live = |deadline: u64| horizon(deadline).map(|end| floor <= end);
        let corrupt = |_| trie::Error::Corrupt;
        match (domain, &self.logical) {
            (Domain::Lid, Some((l, _))) => {
                Ok((l.logical_id.to_vec(), live(l.deadline).map_err(corrupt)?))
            }
            (Domain::Lpl, Some((l, max))) => {
                Ok((l.payload_id.to_vec(), live(*max).map_err(corrupt)?))
            }
            (Domain::Rpl, _) => {
                let r = &self.replay;
                Ok((pair(r).to_vec(), live(r.deadline).map_err(corrupt)?))
            }
            // An index entry naming a component the frame lacks is a layout inconsistency.
            (Domain::Lid | Domain::Lpl, None) => Err(trie::Error::Corrupt),
            _ => Err(trie::Error::Invalid),
        }
    }
}
fn valid_logical(l: &LogicalRecord) -> bool {
    valid_id(&l.logical_id)
        && valid_id(&l.payload_id)
        && l.schema == 0x8000
        && l.payload_digest.iter().any(|b| *b != 0)
        && horizon(l.deadline).is_ok()
}
fn valid_replay(r: &ReplayRecord) -> bool {
    valid_id(&r.key_id) && valid_id(&r.attempt_id) && horizon(r.deadline).is_ok()
}
/// `rpl` key data: key id ‖ attempt id.
fn pair(r: &ReplayRecord) -> [u8; 64] {
    let mut out = [0; 64];
    let (key, attempt) = out.split_at_mut(32);
    key.copy_from_slice(&r.key_id);
    attempt.copy_from_slice(&r.attempt_id);
    out
}
fn pair_of(key_id: &[u8; 32], attempt_id: &[u8; 32]) -> [u8; 64] {
    pair(&ReplayRecord {
        key_id: *key_id,
        attempt_id: *attempt_id,
        deadline: 0,
    })
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], log::Error> {
        let (a, rest) = self.0.split_first_chunk::<N>().ok_or(log::Error::Corrupt)?;
        self.0 = rest;
        Ok(*a)
    }
}

/// The `e` log and the keyed `y` trie of one view, bound to the authenticated pre-transition
/// floor of the root they were opened under.
pub struct ReceiveLog<'a> {
    e: log::Log,
    y: trie::Trie<'a>,
    floor: u64,
}

impl<'a> ReceiveLog<'a> {
    /// `e` must be a receive log and `y` a `y` trie of the same namespace, incarnation and
    /// view, with this build's tuple and environment; otherwise [`log::Error::Invalid`]. `floor`
    /// is the durable root's floor: every lookup's liveness and every eviction decision uses it.
    pub fn new(e: log::Log, y: trie::Trie<'a>, floor: u64) -> Result<Self, Error> {
        let scope = e.scope();
        let bound = scope.kind() == log::Kind::Receive
            && y.kind == trie::Kind::Y
            && y.context.tuple == crate::P::TUPLE
            && y.context.environment == crate::P::ENVIRONMENT_ID
            && scope.view() == y.context.view()
            && scope.namespace() == &y.context.namespace
            && scope.incarnation() == &y.context.incarnation;
        if !bound {
            return Err(Error::Log(log::Error::Invalid));
        }
        Ok(Self { e, y, floor })
    }

    /// The protocol lookups over `heads` (the published ones) and the published `j` head
    /// (amendment 1), live under the construction floor. Every failure is a [`Fault`] by its
    /// cause; only verified absence, expiry or an empty trie is a miss.
    pub fn records<'s, F: Fs>(
        &'s self,
        fs: &'s F,
        heads: &'s ReceiveHeads,
        j: &'s log::Head,
    ) -> impl ReceiveRecords + 's {
        // ReceiveLog is covariant in its lifetime: shorten it to the borrow's.
        let log: &'s ReceiveLog<'s> = self;
        Records {
            log,
            fs,
            heads,
            ranges: indexed(&heads.e, &heads.y).and_then(|()| ranges(&heads.e, j)),
        }
    }

    /// Ordinary receives stage on published heads. At settled Open or eligible page completion
    /// after successful cursor handling, stage on the pair returned by [`ReceiveLog::evict`]. `j`
    /// is the commit's candidate `j` head, after any junk append or eviction (amendment 1). Both
    /// components (Processed) or the replay alone (Duplicate at a new position) append one frame
    /// and insert its `lid`, `lpl` and `rpl` entries in one `y` batch; neither returns `heads`
    /// unchanged; a logical record alone is [`log::Error::Invalid`] (no-migration: no live writer
    /// emits it).
    ///
    /// Every refusal comes before the first write, decided by the pre-append lookups and the
    /// leaves they read: invalid records, a live `lid` or `rpl`, a live `lpl` with another
    /// schema or digest, an inconsistent index entry (Corrupt), and the 16-entry cap on one
    /// key, counted over the entries of every domain at that key.
    ///
    /// After the first possible mutation, an operational failure can still end the stage: a
    /// file system error from a create or append (the call may have taken full, partial or no
    /// effect), or a failed nonce draw (`Random`, for example for a `y` page after the `e` frame
    /// was appended). The stage then returns that cause and no heads. Treat every such error as a
    /// potentially effective failed mutation (freeze §6): discard the candidate and require
    /// settle, **even when `io.touched` is empty** (it records only the files the components
    /// noted, and a call that fails may change a file before it is noted). Settle recovers both
    /// shapes: on populated heads it trims the named segment, meta and generation tails to their
    /// committed lengths; on heads that named no file (empty `e` or `y`), the new segment, meta
    /// and generation files are orphans that its sweep removes.
    pub fn stage<F: Fs>(
        &self,
        io: &mut Io<'_, F>,
        heads: &ReceiveHeads,
        j: &log::Head,
        logical: Option<&LogicalRecord>,
        replay: Option<&ReplayRecord>,
    ) -> Result<ReceiveHeads, Error> {
        indexed(&heads.e, &heads.y)?;
        let (logical, replay) = match (logical, replay) {
            (None, None) => return Ok(heads.clone()),
            (Some(_), None) => return Err(Error::Log(log::Error::Invalid)),
            (logical, Some(replay)) => (logical, replay),
        };
        if logical.is_some_and(|l| !valid_logical(l) || l.deadline != replay.deadline)
            || !valid_replay(replay)
        {
            return Err(Error::Log(log::Error::Invalid));
        }
        heads.e.validate(log::Kind::Receive)?;
        heads.y.validate()?;
        let before = ranges(&heads.e, j)?;
        let fs = &*io.fs;
        let frame = self.prepare_frame(fs, heads, &before, logical, replay)?;
        let plaintext = frame.encode();
        let receive = log::ReceiveFrame {
            plaintext: &plaintext,
            deadline: frame.deadline(),
        };
        let index = self.e.receive_index(&heads.e, &plaintext)?;
        let after = before.with_receive_end(index.checked_add(1).ok_or(log::Error::Invalid)?);
        let rpl = pair(replay);
        let mut batch = Vec::with_capacity(3);
        if let Some(l) = logical {
            batch.push(Insert {
                domain: Domain::Lid,
                identity: &l.logical_id,
                index,
            });
            batch.push(Insert {
                domain: Domain::Lpl,
                identity: &l.payload_id,
                index,
            });
        }
        batch.push(Insert {
            domain: Domain::Rpl,
            identity: &rpl,
            index,
        });
        let consistent = logical.map(|l| (l.schema, l.payload_digest));
        let targets = Lookups::new(self, &heads.e, consistent);
        let plan = trie::plan_insert(&self.y, fs, &heads.y, &before, &after, &batch, &targets)?;
        let scan = |fs: &F, first: u64, records: u32| self.seal_scan(fs, &heads.e, first, records);
        let e = self.e.append_receive(
            &mut *io.fs,
            &mut DynRandom(&mut *io.random),
            &heads.e,
            receive,
            scan,
            &mut *io.touched,
        )?;
        let y = plan.write(io, &self.y)?;
        Ok(ReceiveHeads { e, y })
    }

    fn prepare_frame<F: Fs>(
        &self,
        fs: &F,
        heads: &ReceiveHeads,
        before: &Ranges,
        logical: Option<&LogicalRecord>,
        replay: &ReplayRecord,
    ) -> Result<Frame, Error> {
        // Preflight against the pre-append heads: refusals before any write.
        let mut keys = KeyLoad::default();
        let mut probe = |domain, identity: &[u8]| -> Result<Probe, trie::Error> {
            let targets = Lookups::new(self, &heads.e, None);
            let (hit, sharing) = self
                .y
                .find_sharing(fs, &heads.y, before, domain, identity, &targets)?;
            let frame = match hit {
                Some(h) => Some(targets.frame(h.index)?),
                None => None,
            };
            let live = hit.is_some_and(|h| h.status.live);
            // After the insert the key holds its in-range entries of every domain plus each
            // batch entry that replaces no identity match.
            keys.add(self.y.key(domain, identity)?, sharing, hit.is_none())?;
            Ok(Probe { live, frame })
        };
        if probe(Domain::Rpl, &pair(replay))?.live {
            return Err(Error::Trie(trie::Error::Invalid));
        }
        let mut frame = Frame {
            logical: None,
            replay: replay.clone(),
        };
        if let Some(l) = logical {
            if probe(Domain::Lid, &l.logical_id)?.live {
                return Err(Error::Trie(trie::Error::Invalid));
            }
            // payload_max_deadline: the running maximum over the live newest frame.
            let mut payload_max = l.deadline;
            let lpl = probe(Domain::Lpl, &l.payload_id)?;
            if let (true, Some(old)) = (lpl.live, lpl.frame) {
                let (o, old_max) = old.logical.ok_or(trie::Error::Corrupt)?;
                if o.schema != l.schema
                    || !crate::equal_digest(&o.payload_digest, &l.payload_digest)
                {
                    return Err(Error::Trie(trie::Error::Invalid));
                }
                payload_max = payload_max.max(old_max);
            }
            frame.logical = Some((l.clone(), payload_max));
        }
        if keys.over_cap() {
            return Err(Error::Trie(trie::Error::Invalid));
        }
        Ok(frame)
    }

    /// Evict every sealed `e` segment whose horizon lies strictly below the construction
    /// (durable) floor, starting at `heads`, and add each evicted seal's `y_written` to the
    /// `y` head's dangling bound (saturating; never a refusal). Zero steps return `heads`.
    pub fn evict<F: Fs>(&self, fs: &F, heads: &ReceiveHeads) -> Result<ReceiveHeads, Error> {
        heads.y.validate()?;
        let mut next = heads.clone();
        while let Some((e, written)) = self.e.evict_receive(fs, &next.e, self.floor)? {
            next.e = e;
            next.y.add_dangling(u64::from(written));
        }
        Ok(next)
    }

    /// The rollover count of §1.4: read the sealed segment's records verified under the
    /// pre-append head and count the `y` entries each wrote. At most 8,884 reads.
    fn seal_scan<F: Fs>(
        &self,
        fs: &F,
        head: &log::Head,
        first: u64,
        records: u32,
    ) -> Result<u32, log::Error> {
        if records > MAX_SEALED_RECORDS {
            return Err(log::Error::Corrupt);
        }
        let mut written = 0u32;
        let mut maximum = 0;
        for offset in 0..u64::from(records) {
            let index = first.checked_add(offset).ok_or(log::Error::Corrupt)?;
            let record = self.e.read(fs, head, index)?.ok_or(log::Error::Corrupt)?;
            let frame = Frame::decode(&record.plaintext)?;
            maximum = maximum.max(frame.deadline());
            written = written
                .checked_add(frame.y_written())
                .ok_or(log::Error::Corrupt)?;
        }
        if maximum != head.aux1 {
            return Err(log::Error::Corrupt);
        }
        Ok(written)
    }
}

/// Trie ranges for `y`: `e` and `j` from their heads, `h` and `q` empty.
fn ranges(e: &log::Head, j: &log::Head) -> Result<Ranges, trie::Error> {
    let empty = log::Head::default();
    Ranges::from_heads(&empty, &empty, e, j)
}

/// One preflight lookup: whether the identity has a live record, and the frame of its
/// identity match (live or not).
struct Probe {
    live: bool,
    frame: Option<Frame>,
}

/// Entries per key after the batch, over the keys the batch inserts: the key's in-range
/// entries of every domain in its leaf, plus each batch entry that replaces no identity
/// match. Two batch domains share a key only through a cross-domain 128-bit collision; both
/// probes then read the same leaf.
#[derive(Default)]
struct KeyLoad(Vec<([u8; 16], usize, usize)>);
impl KeyLoad {
    fn add(&mut self, key: [u8; 16], sharing: usize, adds: bool) -> Result<(), trie::Error> {
        let adds = usize::from(adds);
        match self.0.iter_mut().find(|(k, _, _)| *k == key) {
            Some((_, existing, added)) => {
                // One key, one leaf: both probes must have counted it alike.
                if *existing != sharing {
                    return Err(trie::Error::Corrupt);
                }
                *added = added.checked_add(adds).ok_or(trie::Error::Corrupt)?;
            }
            None => self.0.push((key, sharing, adds)),
        }
        Ok(())
    }
    fn over_cap(&self) -> bool {
        let over = |(_, existing, added): &([u8; 16], usize, usize)| {
            existing.saturating_add(*added) > trie::TERMINAL_ENTRIES
        };
        self.0.iter().any(over)
    }
}

/// [`Random`] through the shared `dyn` handle of [`Io`].
struct DynRandom<'r, 'c>(&'r mut (dyn Random + 'c));
impl Random for DynRandom<'_, '_> {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), crate::Error> {
        self.0.fill(bytes)
    }
}

/// The verified `e` reads behind `y` candidates, under one `e` head and the construction
/// floor. The frame of the last identity match is kept, so a hit is not read twice.
struct Lookups<'l, 'a> {
    log: &'l ReceiveLog<'a>,
    e: &'l log::Head,
    /// `lpl` inserts: the schema and digest of the record being inserted.
    consistent: Option<(u16, [u8; 48])>,
    matched: RefCell<Option<(u64, Frame)>>,
}
impl<'l, 'a> Lookups<'l, 'a> {
    fn new(log: &'l ReceiveLog<'a>, e: &'l log::Head, consistent: Option<(u16, [u8; 48])>) -> Self {
        Self {
            log,
            e,
            consistent,
            matched: RefCell::new(None),
        }
    }
    /// The frame of the hit at `index`, as the candidate read decoded it.
    fn frame(&self, index: u64) -> Result<Frame, trie::Error> {
        match self.matched.borrow_mut().take() {
            Some((i, frame)) if i == index => Ok(frame),
            _ => Err(trie::Error::Corrupt),
        }
    }
}
impl<F: Fs> trie::Targets<F> for Lookups<'_, '_> {
    fn same(
        &self,
        fs: &F,
        domain: Domain,
        index: u64,
        identity: &[u8],
    ) -> Result<Option<Status>, trie::Error> {
        let record = self.log.e.read(fs, self.e, index).map_err(log_to_trie)?;
        // An in-range entry whose record the log does not hold is an inconsistent index.
        let record = record.ok_or(trie::Error::Corrupt)?;
        let frame = Frame::decode(&record.plaintext).map_err(log_to_trie)?;
        let (actual, live) = frame.identity(domain, self.log.floor)?;
        if actual != identity {
            // The walk found this entry under the probe's key. Another identity is a genuine
            // 128-bit collision only if it derives that same key; otherwise the authenticated
            // index names the wrong record, which is an inconsistency (L3-ASTRA-01).
            let probed = self.log.y.key(domain, identity)?;
            if self.log.y.key(domain, &actual)? != probed {
                return Err(trie::Error::Corrupt);
            }
            return Ok(None);
        }
        let consistent = match (domain, &frame.logical, self.consistent) {
            (Domain::Lpl, Some((l, _)), Some((schema, digest))) => {
                l.schema == schema && crate::equal_digest(&l.payload_digest, &digest)
            }
            _ => true,
        };
        *self.matched.borrow_mut() = Some((index, frame));
        Ok(Some(Status { live, consistent }))
    }
}
/// A log failure inside a trie operation, by the same cause class (freeze §6).
fn log_to_trie(e: log::Error) -> trie::Error {
    match e {
        log::Error::Corrupt | log::Error::Rollback => trie::Error::Corrupt,
        log::Error::Invalid => trie::Error::Invalid,
        log::Error::Fs(e) => trie::Error::Fs(e),
        log::Error::Random => trie::Error::Random,
    }
}

/// [`ReceiveLog::records`]: the three lookups bound to one pair of heads, one `j` range and
/// the construction floor.
struct Records<'s, F: Fs> {
    log: &'s ReceiveLog<'s>,
    fs: &'s F,
    heads: &'s ReceiveHeads,
    ranges: Result<Ranges, trie::Error>,
}
impl<F: Fs> Records<'_, F> {
    /// The live hit for `identity` with its frame; dead or absent is `None`.
    fn hit(&self, domain: Domain, identity: &[u8]) -> Result<Option<Frame>, Fault> {
        let ranges = self.ranges.as_ref().map_err(trie_fault)?;
        let targets = Lookups::new(self.log, &self.heads.e, None);
        let hit = self
            .log
            .y
            .find(self.fs, &self.heads.y, ranges, domain, identity, &targets)
            .map_err(|e| trie_fault(&e))?;
        match hit {
            Some(h) if h.status.live => {
                targets.frame(h.index).map(Some).map_err(|e| trie_fault(&e))
            }
            _ => Ok(None),
        }
    }
}
impl<F: Fs> ReceiveRecords for Records<'_, F> {
    fn logical(&self, logical_id: &[u8; 32]) -> Result<Option<LogicalRecord>, Fault> {
        let frame = self.hit(Domain::Lid, logical_id)?;
        frame
            .map(|f| f.logical.map(|(l, _)| l).ok_or(Fault::Corrupt))
            .transpose()
    }
    fn replay_used(&self, key_id: &[u8; 32], attempt_id: &[u8; 32]) -> Result<bool, Fault> {
        Ok(self
            .hit(Domain::Rpl, &pair_of(key_id, attempt_id))?
            .is_some())
    }
    fn payload(&self, payload_id: &[u8; 32]) -> Result<Option<(u16, [u8; 48])>, Fault> {
        let frame = self.hit(Domain::Lpl, payload_id)?;
        frame
            .map(|f| {
                f.logical
                    .map(|(l, _)| (l.schema, l.payload_digest))
                    .ok_or(Fault::Corrupt)
            })
            .transpose()
    }
}

#[cfg(test)]
mod tests;
