//! Rule V preconditions, exact in-place values and canonicalization re-entry (catalog design 3.2, 3.7, R2 of
//! 3.6). The adapter reads `pg_class` and relation sizes under the statement's own lock; these functions decide.
use super::Fault;

/// Size of an empty B-tree (its metapage only).
pub const EMPTY_INDEX_BYTES: i64 = 8_192;

/// In-place `pg_class` statistics: `relpages`, `reltuples`, `relallvisible`, `relallfrozen`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub pages: i64,
    pub tuples: f64,
    pub all_visible: i64,
    pub all_frozen: i64,
}

impl Stats {
    pub const fn new(pages: i64, tuples: f64, all_visible: i64, all_frozen: i64) -> Self {
        Stats {
            pages,
            tuples,
            all_visible,
            all_frozen,
        }
    }
    /// Exact equality (`reltuples` is compared bitwise, so −1 and 0 are exact values, never a tolerance).
    pub fn is(&self, other: &Stats) -> bool {
        self.pages == other.pages
            && self.tuples.total_cmp(&other.tuples).is_eq()
            && self.all_visible == other.all_visible
            && self.all_frozen == other.all_frozen
    }
}

/// Slot heap in the FREE state (and while ACTIVE on the frontier): `0, 0, 0, 0`.
pub const FREE_HEAP: Stats = Stats::new(0, 0.0, 0, 0);
/// Slot index after Tv's VACUUM: `1, 0`.
pub const FREE_INDEX: Stats = Stats::new(1, 0.0, 0, 0);
/// Slot index after REINDEX, before Tv (P0-2): `0, −1`.
pub const REINDEXED_INDEX: Stats = Stats::new(0, -1.0, 0, 0);
/// Mutable, holding or pair heap and indexes after the guarded TRUNCATE (never vacuumed): `0, −1, 0, 0`.
pub const TRUNCATED: Stats = Stats::new(0, -1.0, 0, 0);

/// Guarded TRUNCATE precondition (Rule V): the heap row and every index row hold the exact after-TRUNCATE values.
pub fn truncate_precondition(heap: &Stats, indexes: &[Stats]) -> Result<(), Fault> {
    if heap.is(&TRUNCATED) && indexes.iter().all(|i| i.is(&TRUNCATED)) {
        Ok(())
    } else {
        Err(Fault::Precondition)
    }
}

/// What Tr's pre-build check observed under the slot's ACCESS EXCLUSIVE lock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReindexCheck {
    pub live_rows: bool,
    /// The fixed helper shows another backend with an `xmin` or `xid` (a recently dead row could be built).
    pub foreign_snapshot: bool,
    pub index: Stats,
}

/// Guarded REINDEX precondition: zero live rows, no older snapshot, and the index row exactly (1, 0) or (0, −1).
pub fn reindex_precondition(c: &ReindexCheck) -> Result<(), Fault> {
    let canonical = c.index.is(&FREE_INDEX) || c.index.is(&REINDEXED_INDEX);
    if !c.live_rows && !c.foreign_snapshot && canonical {
        Ok(())
    } else {
        Err(Fault::Precondition)
    }
}

/// Physical state of a slot: main-fork bytes and primary-key bytes, with the two `pg_class` rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotObservation {
    pub heap_bytes: i64,
    pub index_bytes: i64,
    pub heap: Stats,
    pub index: Stats,
}

impl SlotObservation {
    /// The exact FREE state: heap 0 bytes, index 8192 bytes, `0, 0, 0, 0` and `1, 0`.
    pub fn is_free_canonical(&self) -> bool {
        self.heap_bytes == 0
            && self.index_bytes == EMPTY_INDEX_BYTES
            && self.heap.is(&FREE_HEAP)
            && self.index.is(&FREE_INDEX)
    }
}

/// Post-check after Tv: the exact FREE state, else the block fails and the slot stays RETIRING.
pub fn post_check(o: &SlotObservation) -> Result<(), Fault> {
    if o.is_free_canonical() {
        Ok(())
    } else {
        Err(Fault::NotCanonical)
    }
}

/// Tv must take exactly one lock XID (its truncation). No XID means it did not truncate (failsafe, lock not
/// acquired, an interrupting waiter, an unremovable tuple, or LP_DEAD items).
pub fn tv_truncated(xids_consumed: u64) -> Result<(), Fault> {
    if xids_consumed == 1 {
        Ok(())
    } else {
        Err(Fault::NotCanonical)
    }
}

/// Move T1's check of the FREE head under its lock: heap 0 bytes and index 8192 bytes.
pub fn free_head_empty(heap_bytes: i64, index_bytes: i64) -> Result<(), Fault> {
    if heap_bytes == 0 && index_bytes == EMPTY_INDEX_BYTES {
        Ok(())
    } else {
        Err(Fault::NotCanonical)
    }
}

/// A slot's map state as far as re-entry is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapState {
    Free { head: bool },
    Active,
    Retiring,
}

/// Re-entry decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reentry {
    /// Nothing to do.
    Keep,
    /// Run the whole sequence from Td (sentinel, Tr, Tv, post-check, Tm, catalog VACUUM) as a new block at a new
    /// position. Never resumed mid-sequence.
    Canonicalize,
}

/// Re-entry rule (3.7 with C8TWIN-D2) and R2 pool validation (3.6): a RETIRING slot is canonicalized from Td, and
/// so is the startup's FIFO head, **whatever its observation** (the choice reads no size, statistic or content, so
/// it cannot follow traffic); a non-canonical FREE slot other than the head is an operator state. ACTIVE slot
/// contents are not validated here.
pub fn reentry(state: MapState, o: &SlotObservation) -> Result<Reentry, Fault> {
    match state {
        MapState::Retiring | MapState::Free { head: true } => Ok(Reentry::Canonicalize),
        MapState::Active => Ok(Reentry::Keep),
        MapState::Free { head: false } if o.is_free_canonical() => Ok(Reentry::Keep),
        MapState::Free { head: false } => Err(Fault::FreeSlotDirty),
    }
}

/// The canonicalize sequence's forced XIDs: Td, Tr, Tv's lock XID, Tm.
pub const CANONICALIZE_XIDS: u64 = 4;

#[cfg(test)]
mod tests;
