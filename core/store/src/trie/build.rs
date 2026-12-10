//! Generation rebuilds (design §1.7, §4.2 step 5): bulk load and exact compaction.
//! Both write the canonical shape of a sorted entry list into a new generation,
//! bottom-up, every page once: a subtree that fits one leaf is that leaf, otherwise an
//! internal page split by nibble.
use super::format::{collisions_fit, with_nibble, Entry, Head, Page, Ranges, Ref, INDEX_LIMIT};
use super::read::Reader;
use super::write::{shape, Sink};
use super::{Error, Io, Trie};
use crate::fs::Fs;

/// Write `entries` (sorted, distinct, live) as generation `generation`.
fn rebuild<F: Fs>(
    trie: &Trie<'_>,
    io: &mut Io<'_, F>,
    generation: u32,
    entries: Vec<Entry>,
) -> Result<Head, Error> {
    let count = u64::try_from(entries.len()).map_err(|_| Error::Corrupt)?;
    let root = shape(entries, 0)?;
    let mut sink = Sink::create(io, trie, generation)?;
    let r = sink.node(trie, root, 0)?;
    sink.flush()?;
    let head = Head {
        generation,
        committed_length: sink.cursor,
        live_bytes: sink.cursor,
        entries: count,
        dangling_bound: 0,
        root_offset: r.offset,
        root_length: r.length,
        root_digest: r.digest,
    };
    head.validate()?;
    Ok(head)
}

/// Migration bulk load of a fresh generation 0. Entries must belong to this trie,
/// point into their log's live range, and be distinct with at most 16 per key.
/// Identity uniqueness is the caller's (migration verifies every lookup, §4.2 step 6).
pub(super) fn bulk_load<F: Fs>(
    trie: &Trie<'_>,
    io: &mut Io<'_, F>,
    ranges: &Ranges,
    mut entries: Vec<Entry>,
) -> Result<Head, Error> {
    // Every check runs before the generation is created: a refusal writes nothing.
    for e in &entries {
        let domain = e.domain().ok_or(Error::Invalid)?;
        if domain.kind() != trie.kind
            || e.index >= INDEX_LIMIT
            || !ranges.of(domain).contains(e.index)
        {
            return Err(Error::Invalid);
        }
    }
    entries.sort_unstable();
    if entries.windows(2).any(|w| w.first() == w.get(1)) || !collisions_fit(&entries) {
        return Err(Error::Invalid);
    }
    if entries.is_empty() {
        return Ok(Head::default());
    }
    rebuild(trie, io, 0, entries)
}

/// Walks the committed generation in key order, verifying every page, keeping the
/// live entries and counting the dropped ones.
struct Walk<'r, 's, 't, F: Fs> {
    reader: &'r Reader<'s, 't, F>,
    live: Vec<Entry>,
    dropped: u64,
}
impl<F: Fs> Walk<'_, '_, '_, F> {
    fn node(&mut self, r: &Ref, depth: u8, path: [u8; 16]) -> Result<(), Error> {
        match self.reader.load(r, depth, &path)? {
            Page::Leaf(entries) => {
                let ranges = self.reader.ranges;
                for e in entries {
                    if e.domain().is_some_and(|d| ranges.of(d).contains(e.index)) {
                        self.live.push(e);
                    } else {
                        self.dropped = self.dropped.checked_add(1).ok_or(Error::Corrupt)?;
                    }
                }
                Ok(())
            }
            Page::Internal(children) => {
                let next = depth.checked_add(1).ok_or(Error::Corrupt)?;
                for (c, child) in (0u8..).zip(*children) {
                    if let Some(child) = child {
                        self.node(&child, next, with_nibble(&path, depth, c)?)?;
                    }
                }
                Ok(())
            }
        }
    }
}

/// Exact compaction into G+1. The whole old generation is read and verified before
/// G+1 is created, so a verification failure aborts with nothing written. Copied plus
/// dropped must equal `entries`. Afterwards `dangling_bound` = 0. Memory: 24 B per
/// live entry. Keeping nothing writes an empty root leaf (generations never repeat).
pub(super) fn compact<F: Fs>(
    trie: &Trie<'_>,
    io: &mut Io<'_, F>,
    head: &Head,
    ranges: &Ranges,
) -> Result<Head, Error> {
    head.validate()?;
    let Some(root) = head.root() else {
        return Ok(*head);
    };
    let generation = head.generation.checked_add(1).ok_or(Error::Invalid)?;
    let entries = {
        let reader = Reader::new(trie, &*io.fs, head, ranges)?;
        let mut walk = Walk {
            reader: &reader,
            live: Vec::new(),
            dropped: 0,
        };
        walk.node(&root, 0, [0; 16])?;
        let copied = u64::try_from(walk.live.len()).map_err(|_| Error::Corrupt)?;
        if copied.checked_add(walk.dropped) != Some(head.entries) {
            return Err(Error::Corrupt);
        }
        walk.live
    };
    rebuild(trie, io, generation, entries)
}
