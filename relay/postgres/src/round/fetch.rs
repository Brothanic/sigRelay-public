//! Per-queue slot index and complete-message fetch planner (catalog design 3.10, P0-5, independent reviewer r2 F2, round-3
//! upper-bound tightening). The adapter implements [`Snapshot`] with a fixed queue head and
//! a stable custody layout under the maintenance read guard.
//!
//! Superset invariant: every committed custody row of queue `q` in slot `s` with sequence `x` has an entry
//! `(s, a, b)` with `a ≤ x ≤ b`. Admission widens before COMMIT, a move re-keys under the exclusive gate, Tm drops
//! the slot, startup rebuilds from storage, and fetch tightening (rule 2) is the only other change.
use super::parts::{assemble_all, Message, PartRow};
use super::{add_i, Fault};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Upper bound for the configured custody lock cap. Each independent statement
/// touches at most the configured cap and [`BATCH`] slots.
pub const K_LOCK: usize = 256;
/// Most slots per probe statement.
pub const BATCH: usize = 64;
/// Most messages per page (`MAX_FETCH_ENVELOPES`).
pub const MAX_LIMIT: usize = 64;

pub type Queue = [u8; 32];

/// Bounds `a ≤ b` on the sequences a slot may hold for one queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub a: i64,
    pub b: i64,
}

/// The in-memory per-queue slot index (process memory, holding nothing custody does not already hold).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Index {
    queues: BTreeMap<Queue, BTreeMap<u32, Entry>>,
}

impl Index {
    /// Startup rebuild from `(queue, slot, min(seq), max(seq))` per queue of each non-FREE slot (aggregated from the
    /// startup scan, `custody::scan`).
    pub fn rebuild(rows: impl IntoIterator<Item = (Queue, u32, i64, i64)>) -> Result<Index, Fault> {
        let mut index = Index::default();
        for (queue, slot, lo, hi) in rows {
            if lo > hi {
                return Err(Fault::Fetch);
            }
            index.widen(queue, slot, lo);
            index.widen(queue, slot, hi);
        }
        Ok(index)
    }
    /// Admission, before COMMIT (an abort leaves a harmless superset).
    pub fn widen(&mut self, queue: Queue, slot: u32, seq: i64) {
        let e = self
            .queues
            .entry(queue)
            .or_default()
            .entry(slot)
            .or_insert(Entry { a: seq, b: seq });
        e.a = e.a.min(seq);
        e.b = e.b.max(seq);
    }
    /// A move's re-key `from → to`, under the exclusive gate after T1 commits.
    pub fn rekey(&mut self, from: u32, to: u32) {
        for slots in self.queues.values_mut() {
            if let Some(moved) = slots.remove(&from) {
                let e = slots.entry(to).or_insert(moved);
                e.a = e.a.min(moved.a);
                e.b = e.b.max(moved.b);
            }
        }
    }
    /// Canonicalization drops the slot's entries after Tm.
    pub fn drop_slot(&mut self, slot: u32) {
        for slots in self.queues.values_mut() {
            slots.remove(&slot);
        }
        self.queues.retain(|_, slots| !slots.is_empty());
    }
    pub fn entries(&self, queue: &Queue) -> Vec<(u32, Entry)> {
        self.queues
            .get(queue)
            .map(|m| m.iter().map(|(s, e)| (*s, *e)).collect())
            .unwrap_or_default()
    }
    pub fn entry(&self, queue: &Queue, slot: u32) -> Option<Entry> {
        self.queues.get(queue)?.get(&slot).copied()
    }

    /// Rule 2, tightening of every probed entry, cursor-independent, under the index lock (the caller holds it and
    /// the read guard). The entry's **current** `b` decides, so a concurrent widening is never undone:
    /// - `b ≤ S_snap`: `(a, b) :=` the visible bounds; removed when the slot has no visible row of the queue;
    /// - `b > S_snap`: `a := max(a, visible min)`, or `S_snap + 1` with no visible row; `b` is kept.
    pub fn tighten(
        &mut self,
        queue: &Queue,
        probed: &[(u32, Option<(i64, i64)>)],
        s_snap: i64,
    ) -> Result<(), Fault> {
        let Some(slots) = self.queues.get_mut(queue) else {
            return Ok(());
        };
        for &(slot, visible) in probed {
            let Some(e) = slots.get_mut(&slot) else {
                continue;
            };
            if e.b <= s_snap {
                match visible {
                    Some((lo, hi)) => *e = Entry { a: lo, b: hi },
                    None => {
                        slots.remove(&slot);
                    }
                }
            } else {
                let lo = match visible {
                    Some((lo, _)) => lo,
                    None => add_i(s_snap, 1)?,
                };
                e.a = e.a.max(lo);
            }
        }
        if slots.is_empty() {
            self.queues.remove(queue);
        }
        Ok(())
    }
}

/// What the fetch needs to know about a slot from the in-memory map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotView {
    pub free: bool,
    /// `(w + 1)·W` of the slot's window.
    pub window_end: i64,
}

/// A candidate with its lower bound `λ = max(a, after + 1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Candidate {
    pub lambda: i64,
    pub slot: u32,
}

/// Step 2: candidates ordered by `(λ, s)`: `b > after`, the slot not FREE, rule 3 (window not ended at `T`) and
/// rule 4 (`λ ≤ S_snap`). Rules 3 and 4 skip entries for this fetch only. An entry for a slot unknown to the map
/// is inconsistent.
pub fn candidates(
    entries: &[(u32, Entry)],
    after: i64,
    t: i64,
    s_snap: i64,
    view: impl Fn(u32) -> Option<SlotView>,
) -> Result<Vec<Candidate>, Fault> {
    let Some(floor) = after.checked_add(1) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for &(slot, e) in entries {
        let v = view(slot).ok_or(Fault::Fetch)?;
        let lambda = e.a.max(floor);
        if e.b > after && !v.free && v.window_end > t && lambda <= s_snap {
            out.push(Candidate { lambda, slot });
        }
    }
    out.sort_unstable();
    Ok(out)
}

/// One probed slot: its part-0 identities `> after` with `expires ≥ T`, ascending (at most `limit + 1`), and its
/// visible bounds `(min(seq), max(seq))` over all its rows of the queue, with no cursor or expiry filter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    pub slot: u32,
    pub seqs: Vec<i64>,
    pub visible: Option<(i64, i64)>,
}

/// Steps 3-4: the k-way merge with its stopping rule and the safe prefix (rule 1).
#[derive(Clone, Debug)]
pub struct Merge {
    cands: Vec<Candidate>,
    visited: usize,
    after: i64,
    s_snap: i64,
    limit: usize,
    batch: usize,
    ids: BTreeMap<i64, u32>,
    probed: Vec<(u32, Option<(i64, i64)>)>,
    stopped: bool,
}

/// The first `limit + 1` eligible identities `(seq, slot)` ascending, or all if fewer,
/// and every probed slot's visible bounds for tightening.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub ids: Vec<(i64, u32)>,
    pub probed: Vec<(u32, Option<(i64, i64)>)>,
}

impl Merge {
    pub fn new(
        cands: Vec<Candidate>,
        after: i64,
        s_snap: i64,
        limit: usize,
        cap: usize,
    ) -> Result<Merge, Fault> {
        if !(1..=MAX_LIMIT).contains(&limit) || !(1..=K_LOCK).contains(&cap) {
            return Err(Fault::Fetch);
        }
        let stopped = cands.is_empty();
        Ok(Merge {
            cands,
            visited: 0,
            after,
            s_snap,
            limit,
            batch: cap.min(BATCH),
            ids: BTreeMap::new(),
            probed: Vec::new(),
            stopped,
        })
    }
    /// The next batch of slots to probe, or `None` once the merge has stopped.
    pub fn next_batch(&self) -> Option<Vec<u32>> {
        if self.stopped {
            return None;
        }
        let rest = self.cands.get(self.visited..)?;
        Some(rest.iter().take(self.batch).map(|c| c.slot).collect())
    }
    /// Absorb the probes of the batch just returned by [`Merge::next_batch`], in that order.
    pub fn absorb(&mut self, probes: &[Probe]) -> Result<(), Fault> {
        let batch = self.next_batch().ok_or(Fault::Fetch)?;
        if probes.len() != batch.len() || probes.iter().zip(&batch).any(|(p, s)| p.slot != *s) {
            return Err(Fault::Fetch);
        }
        for p in probes {
            self.absorb_one(p)?;
        }
        self.visited = self.visited.saturating_add(batch.len());
        let keep = self.limit.saturating_add(1);
        while self.ids.len() > keep {
            self.ids.pop_last();
        }
        // An unvisited slot can tie the last identity's lower bound. Stop
        // early only when all retained identities strictly precede that bound.
        self.stopped = self.cands.get(self.visited).is_none_or(|next| {
            self.ids.len() == keep
                && self
                    .ids
                    .last_key_value()
                    .is_some_and(|(seq, _)| *seq < next.lambda)
        });
        Ok(())
    }
    fn absorb_one(&mut self, p: &Probe) -> Result<(), Fault> {
        let mut last = self.after;
        for &seq in &p.seqs {
            let in_bounds = p.visible.is_some_and(|(lo, hi)| lo <= seq && seq <= hi);
            if seq <= last || seq > self.s_snap || !in_bounds {
                return Err(Fault::Fetch);
            }
            last = seq;
            if self.ids.insert(seq, p.slot).is_some_and(|s| s != p.slot) {
                return Err(Fault::Fetch);
            }
        }
        if p.visible
            .is_some_and(|(lo, hi)| lo > hi || hi > self.s_snap)
        {
            return Err(Fault::Fetch);
        }
        self.probed.push((p.slot, p.visible));
        Ok(())
    }
    pub fn finish(self) -> Result<Selection, Fault> {
        if !self.stopped {
            return Err(Fault::Fetch);
        }
        Ok(Selection {
            ids: self.ids.into_iter().collect(),
            probed: self.probed,
        })
    }
}

/// Custody as of the fixed head in the authorization snapshot.
pub trait Snapshot {
    /// Step 1: the direction's `seq` from the authorization snapshot.
    fn s_snap(&mut self) -> Result<i64, Fault>;
    /// Step 3: one probe per slot, in order; at most `per_slot` identities each.
    fn probe(
        &mut self,
        slots: &[u32],
        after: i64,
        t: i64,
        per_slot: usize,
    ) -> Result<Vec<Probe>, Fault>;
    /// Step 5: all parts of the identities, ordered by `(seq, part)`.
    fn parts(&mut self, ids: &[(i64, u32)]) -> Result<Vec<PartRow>, Fault>;
}

/// A fetch request after authorization, with a slot lock cap per statement
/// (`1..=K_LOCK`; production passes `K_LOCK`).
#[derive(Clone, Copy, Debug)]
pub struct Request {
    pub queue: Queue,
    pub after: i64,
    pub t: i64,
    pub limit: usize,
    pub cap: usize,
}

/// Up to `limit + 1` complete messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    pub messages: Vec<Message>,
    pub probed: usize,
}

/// Steps 1-8 under one read guard. `guard` is the caller's read guard; it is held until tightening has finished
/// and is released when this function returns (step 8), so no block (and no move's re-key) can run between the
/// snapshot and the tightening. Candidates are read from the index after `S_snap`, so every row visible in the
/// snapshot already has its entry.
pub fn fetch<G, S: Snapshot>(
    guard: G,
    index: &Mutex<Index>,
    req: &Request,
    view: impl Fn(u32) -> Option<SlotView>,
    snap: &mut S,
) -> Result<Fetched, Fault> {
    let s_snap = snap.s_snap()?;
    let entries = index.lock().map_err(|_| Fault::Fetch)?.entries(&req.queue);
    let cands = candidates(&entries, req.after, req.t, s_snap, view)?;
    #[cfg(feature = "test-hooks")]
    let candidate_count = cands.len();
    let mut merge = Merge::new(cands, req.after, s_snap, req.limit, req.cap)?;
    let per_slot = req.limit.saturating_add(1);
    while let Some(batch) = merge.next_batch() {
        let probes = snap.probe(&batch, req.after, req.t, per_slot)?;
        merge.absorb(&probes)?;
    }
    let sel = merge.finish()?;
    let rows = snap.parts(&sel.ids)?;
    let seqs: Vec<i64> = sel.ids.iter().map(|(seq, _)| *seq).collect();
    let messages = assemble_all(&seqs, &rows)?;
    index
        .lock()
        .map_err(|_| Fault::Fetch)?
        .tighten(&req.queue, &sel.probed, s_snap)?;
    drop(guard);
    #[cfg(feature = "test-hooks")]
    crate::observations::record(crate::observations::Event::Fetch(
        candidate_count as u64,
        sel.probed.len() as u64,
    ));
    Ok(Fetched {
        messages,
        probed: sel.probed.len(),
    })
}

#[cfg(test)]
mod tests;
