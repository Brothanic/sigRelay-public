//! Copy-on-write batch insert (design §1.7). Touched pages are loaded verified into a
//! working tree, rewritten in memory (dead entries dropped, identity rules applied,
//! splits), then written once each, children before parents, in one append.
use super::crypt::{page_digest, seal};
use super::format::{
    capacity, collisions_fit, generation_header, nibble, Entry, Head, Page, Ranges, Ref, CHILD_LEN,
    ENTRY_LEN, HEADER_END, MIN_PAGE_L, TERMINAL_DEPTH,
};
use super::read::Reader;
use super::{Domain, Error, Insert, Io, Status, Targets, Trie};
use crate::fs::Fs;

/// A node of the working tree: an untouched stored subtree, or a dirty page.
pub(super) enum Node {
    Stored(Ref),
    Leaf(Vec<Entry>),
    Inner(Box<[Option<Node>; 16]>),
}

impl Node {
    /// Total bytes appended by Sink::node. Each dirty frame adds its length prefix,
    /// the AEAD overhead, the four-byte page header and its entries or references.
    fn appended_size(&self) -> Result<u64, Error> {
        let frame = u64::from(MIN_PAGE_L).saturating_add(4);
        match self {
            Self::Stored(_) => Ok(0),
            Self::Leaf(entries) => u64::try_from(entries.len())
                .ok()
                .and_then(|n| n.checked_mul(ENTRY_LEN as u64))
                .and_then(|n| n.checked_add(frame))
                .ok_or(Error::Corrupt),
            Self::Inner(children) => children.iter().flatten().try_fold(frame, |n, child| {
                let added = child.appended_size()?;
                n.checked_add(CHILD_LEN as u64)
                    .and_then(|n| n.checked_add(added))
                    .ok_or(Error::Corrupt)
            }),
        }
    }
}

/// Shape `entries` (sorted, live, at most 16 per key) as the subtree at `depth`: one
/// leaf if they fit, otherwise an internal page split by nibble `depth`.
pub(super) fn shape(entries: Vec<Entry>, depth: u8) -> Result<Node, Error> {
    if entries.len() <= capacity(depth) {
        return Ok(Node::Leaf(entries));
    }
    if depth >= TERMINAL_DEPTH {
        return Err(Error::Corrupt);
    }
    let next = depth.checked_add(1).ok_or(Error::Corrupt)?;
    let mut groups: [Vec<Entry>; 16] = Default::default();
    for e in entries {
        groups
            .get_mut(usize::from(nibble(&e.key, depth)?))
            .ok_or(Error::Corrupt)?
            .push(e);
    }
    let mut children: Box<[Option<Node>; 16]> = Box::default();
    for (slot, group) in children.iter_mut().zip(groups) {
        if !group.is_empty() {
            *slot = Some(shape(group, next)?);
        }
    }
    Ok(Node::Inner(children))
}

/// Collects page frames at increasing offsets and appends them to one generation file.
pub(super) struct Sink<'s, 'c, F: Fs> {
    io: &'s mut Io<'c, F>,
    pub(super) generation: u32,
    name: String,
    header: Vec<u8>,
    /// Offset of the first unflushed byte, and of the next frame.
    start: u64,
    pub(super) cursor: u64,
    buffer: Vec<u8>,
    pub(super) written: u64,
}
const FLUSH_AT: usize = 1024 * 1024;
impl<'s, 'c, F: Fs> Sink<'s, 'c, F> {
    /// Create generation `generation` exclusively, holding its header.
    pub(super) fn create(
        io: &'s mut Io<'c, F>,
        trie: &Trie<'_>,
        generation: u32,
    ) -> Result<Self, Error> {
        let sink = Self::append(io, trie, generation, HEADER_END)?;
        sink.io.touched.created(&sink.name);
        sink.io.fs.create(&sink.name, &sink.header)?;
        Ok(sink)
    }

    /// Append to generation `generation` at its committed end `start`.
    pub(super) fn append(
        io: &'s mut Io<'c, F>,
        trie: &Trie<'_>,
        generation: u32,
        start: u64,
    ) -> Result<Self, Error> {
        Ok(Self {
            io,
            generation,
            name: trie.file_name(generation)?,
            header: generation_header(trie.context, trie.kind, generation)?,
            start,
            cursor: start,
            buffer: Vec::new(),
            written: 0,
        })
    }

    /// Encrypt and queue one page at the cursor; return its reference.
    pub(super) fn page(&mut self, trie: &Trie<'_>, page: &Page, depth: u8) -> Result<Ref, Error> {
        let mut nonce = [0u8; 24];
        self.io.random.fill(&mut nonce).map_err(|_| Error::Random)?;
        let plain = zeroize::Zeroizing::new(page.encode(depth)?);
        let frame = seal(trie.page_key, &self.header, self.cursor, nonce, &plain)?;
        let length = u32::try_from(frame.len().saturating_sub(4)).map_err(|_| Error::Corrupt)?;
        let digest = page_digest(
            trie.kind,
            trie.context,
            self.generation,
            self.cursor,
            &frame,
        )?;
        let r = Ref {
            offset: self.cursor,
            length,
            digest,
        };
        let size = r.size()?;
        self.cursor = self.cursor.checked_add(size).ok_or(Error::Corrupt)?;
        self.written = self.written.checked_add(size).ok_or(Error::Corrupt)?;
        self.buffer.extend(frame);
        if self.buffer.len() >= FLUSH_AT {
            self.flush()?;
        }
        Ok(r)
    }

    pub(super) fn flush(&mut self) -> Result<(), Error> {
        if !self.buffer.is_empty() {
            self.io.touched.wrote(&self.name);
            self.io.fs.append(&self.name, self.start, &self.buffer)?;
            self.start = self.cursor;
            self.buffer.clear();
        }
        Ok(())
    }

    /// Write a working subtree children first, in nibble order; return its reference.
    pub(super) fn node(&mut self, trie: &Trie<'_>, node: Node, depth: u8) -> Result<Ref, Error> {
        match node {
            Node::Stored(r) => Ok(r),
            Node::Leaf(entries) => self.page(trie, &Page::Leaf(entries), depth),
            Node::Inner(children) => {
                let next = depth.checked_add(1).ok_or(Error::Corrupt)?;
                let mut refs = [None; 16];
                for (slot, child) in refs.iter_mut().zip(*children) {
                    if let Some(child) = child {
                        *slot = Some(self.node(trie, child, next)?);
                    }
                }
                self.page(trie, &Page::Internal(Box::new(refs)), depth)
            }
        }
    }
}

/// The in-memory state of one batch.
struct Batch<'r, 's, 't, F: Fs> {
    /// The shared handle of the read phase, also passed to the candidate callback.
    fs: &'s F,
    reader: Option<&'r Reader<'s, 't, F>>,
    targets: &'r dyn Targets<F>,
    entries: u64,
    dropped: u64,
    /// Admitted sizes of the stored pages this batch replaces.
    freed: u64,
}
impl<F: Fs> Batch<'_, '_, '_, F> {
    /// Load a stored page on the insert path into a dirty node, dropping dead entries.
    fn open(&mut self, r: &Ref, depth: u8, path: &[u8; 16]) -> Result<Node, Error> {
        let reader = self.reader.ok_or(Error::Corrupt)?;
        let page = reader.load(r, depth, path)?;
        self.freed = self.freed.checked_add(r.size()?).ok_or(Error::Corrupt)?;
        Ok(match page {
            Page::Leaf(mut entries) => {
                let before = entries.len();
                entries.retain(|e| {
                    e.domain()
                        .is_some_and(|d| reader.ranges.of(d).contains(e.index))
                });
                let dropped = u64::try_from(before.saturating_sub(entries.len()))
                    .map_err(|_| Error::Corrupt)?;
                self.dropped = self.dropped.checked_add(dropped).ok_or(Error::Corrupt)?;
                self.entries = self.entries.checked_sub(dropped).ok_or(Error::Corrupt)?;
                Node::Leaf(entries)
            }
            Page::Internal(children) => {
                let mut nodes: Box<[Option<Node>; 16]> = Box::default();
                for (slot, child) in nodes.iter_mut().zip(*children) {
                    *slot = child.map(Node::Stored);
                }
                Node::Inner(nodes)
            }
        })
    }

    fn insert(
        &mut self,
        node: &mut Node,
        depth: u8,
        entry: Entry,
        ins: &Insert<'_>,
    ) -> Result<(), Error> {
        if let Node::Stored(r) = node {
            let r = *r;
            *node = self.open(&r, depth, &entry.key)?;
        }
        match node {
            Node::Stored(_) => Err(Error::Corrupt),
            Node::Inner(children) => {
                let slot = children
                    .get_mut(usize::from(nibble(&entry.key, depth)?))
                    .ok_or(Error::Corrupt)?;
                match slot {
                    Some(child) => {
                        let next = depth.checked_add(1).ok_or(Error::Corrupt)?;
                        self.insert(child, next, entry, ins)
                    }
                    None => {
                        *slot = Some(Node::Leaf(vec![entry]));
                        self.entries = self.entries.checked_add(1).ok_or(Error::Corrupt)?;
                        Ok(())
                    }
                }
            }
            Node::Leaf(entries) => {
                self.leaf(entries, entry, ins)?;
                if entries.len() > capacity(depth) {
                    *node = shape(std::mem::take(entries), depth)?;
                }
                Ok(())
            }
        }
    }

    /// Insert or replace by identity in one rewritten leaf (dead entries already gone).
    fn leaf(
        &mut self,
        entries: &mut Vec<Entry>,
        entry: Entry,
        ins: &Insert<'_>,
    ) -> Result<(), Error> {
        let mut found: Option<(usize, Status)> = None;
        for (i, e) in entries.iter().enumerate() {
            if e.key != entry.key || e.tag != entry.tag {
                continue;
            }
            if let Some(status) = self
                .targets
                .same(self.fs, ins.domain, e.index, ins.identity)?
            {
                if found.is_some() {
                    // Two live entries of one identity: the stored invariant is broken.
                    return Err(Error::Corrupt);
                }
                found = Some((i, status));
            }
        }
        match (ins.domain, found) {
            (_, None) => self.entries = self.entries.checked_add(1).ok_or(Error::Corrupt)?,
            // Present: a repeat or a conflict the caller must have decided by lookup.
            (Domain::Pid | Domain::Qdg | Domain::Jnk, Some(_)) => return Err(Error::Invalid),
            (Domain::Lid | Domain::Rpl, Some((_, s))) if s.live => return Err(Error::Invalid),
            (Domain::Lpl, Some((_, s))) if s.live && !s.consistent => return Err(Error::Invalid),
            (Domain::Lid | Domain::Rpl | Domain::Lpl, Some((i, _))) => {
                if i >= entries.len() {
                    return Err(Error::Corrupt);
                }
                entries.remove(i);
            }
        }
        let position = entries.binary_search(&entry).err().ok_or(Error::Invalid)?;
        entries.insert(position, entry);
        if !collisions_fit(entries) {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}

/// Apply the batch to the working tree; returns (root, entries, dropped, freed bytes).
fn apply<F: Fs>(
    trie: &Trie<'_>,
    fs: &F,
    head: &Head,
    ranges: &Ranges,
    admitted: &Ranges,
    batch: &[Insert<'_>],
    targets: &dyn Targets<F>,
) -> Result<(Node, u64, u64, u64), Error> {
    let reader = if head.is_empty() {
        None
    } else {
        Some(Reader::new(trie, fs, head, ranges)?)
    };
    let mut work = Batch {
        fs,
        reader: reader.as_ref(),
        targets,
        entries: head.entries,
        dropped: 0,
        freed: 0,
    };
    let mut root = head.root().map(Node::Stored);
    for ins in batch {
        let key = trie.key(ins.domain, ins.identity)?;
        let entry = Entry::new(key, ins.domain, ins.index)?;
        if !admitted.of(ins.domain).contains(ins.index) {
            return Err(Error::Invalid);
        }
        match root.as_mut() {
            Some(node) => work.insert(node, 0, entry, ins)?,
            None => {
                root = Some(Node::Leaf(vec![entry]));
                work.entries = work.entries.checked_add(1).ok_or(Error::Corrupt)?;
            }
        }
    }
    let root = root.ok_or(Error::Corrupt)?;
    Ok((root, work.entries, work.dropped, work.freed))
}

pub(super) fn insert<F: Fs>(
    trie: &Trie<'_>,
    io: &mut Io<'_, F>,
    head: &Head,
    ranges: &Ranges,
    batch: &[Insert<'_>],
    targets: &dyn Targets<F>,
) -> Result<Head, Error> {
    head.validate()?;
    if batch.is_empty() {
        return Ok(*head);
    }
    let plan = plan(trie, &*io.fs, head, ranges, ranges, batch, targets)?;
    plan.write(io, trie)
}

pub(crate) struct Plan {
    head: Head,
    root: Node,
    entries: u64,
    dropped: u64,
    retained: u64,
}

pub(crate) fn plan<F: Fs>(
    trie: &Trie<'_>,
    fs: &F,
    head: &Head,
    stored: &Ranges,
    admitted: &Ranges,
    batch: &[Insert<'_>],
    targets: &dyn Targets<F>,
) -> Result<Plan, Error> {
    trie.admit(stored)?;
    head.validate()?;
    let (root, entries, dropped, freed) = apply(trie, fs, head, stored, admitted, batch, targets)?;
    let start = if head.is_empty() {
        HEADER_END
    } else {
        let name = trie.file_name(head.generation)?;
        let size = fs.size(&name).map_err(|e| match e {
            crate::fs::FsError::NotFound | crate::fs::FsError::Rejected => Error::Corrupt,
            e => Error::Fs(e),
        })?;
        if size != head.committed_length {
            return Err(Error::Corrupt);
        }
        size
    };
    start
        .checked_add(root.appended_size()?)
        .ok_or(Error::Corrupt)?;
    let live = if head.is_empty() {
        HEADER_END
    } else {
        head.live_bytes
    };
    let retained = live
        .checked_sub(freed)
        .filter(|n| *n >= HEADER_END)
        .ok_or(Error::Corrupt)?;
    Ok(Plan {
        head: *head,
        root,
        entries,
        dropped,
        retained,
    })
}

impl Plan {
    pub(crate) fn write<F: Fs>(self, io: &mut Io<'_, F>, trie: &Trie<'_>) -> Result<Head, Error> {
        let Plan {
            head,
            root,
            entries,
            dropped,
            retained,
        } = self;
        let mut sink = if head.is_empty() {
            Sink::create(io, trie, 0)?
        } else {
            Sink::append(io, trie, head.generation, head.committed_length)?
        };
        let r = sink.node(trie, root, 0)?;
        sink.flush()?;
        let live = retained.checked_add(sink.written).ok_or(Error::Corrupt)?;
        let next = Head {
            generation: head.generation,
            committed_length: sink.cursor,
            live_bytes: live,
            entries,
            dangling_bound: head.dangling_bound.saturating_sub(dropped),
            root_offset: r.offset,
            root_length: r.length,
            root_digest: r.digest,
        };
        next.validate()?;
        Ok(next)
    }
}
