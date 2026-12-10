//! Physical slot capacity (META042 C4b; catalog design 3.10 round 4, independent reviewer r3 F1, errata r4 §3.10): the per-part
//! charge, the atomic check-and-reserve against `S_max − S_fix − R` (decisions CAPMOVE-D1/D2), and the re-anchor
//! rule. Pure logic and atomics; the adapter measures `Φ(s)` with `pg_relation_size` per fork (`crate::custody`).
//!
//! `Φ(s)` is the physical allocation of slot `s`: heap main, FSM and VM forks plus the primary key's main and FSM
//! forks. Admission reserves a charge before its first statement that can assign an XID, take a row lock or extend
//! a relation; a charge is never refunded. CAPMOVE-D2: `ctr` is a charge sum that nothing lowers. A re-anchor sets
//! `ctr := max(ctr, Φ)`, a move's new slot carries the old slot's counter, and startup takes `max(Φ, Σ charges of
//! the live rows)`. So `ctr` always covers the charges of a slot's live rows, which bound a copy of them in any
//! order (T1, any scan start, any retry) up to the copy allowance of `R_M` (derived for the wire part sizes and both
//! C9 fills: a page left because a small part did not fit is more than half full; stranded and final pages, and the
//! split window of B-tree leaves and internal pages, are what the allowance pays).
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Default `S_max`: 128 MiB per slot (design 3.3, 3.10; C9 qualified this fixed default for its two fills and phases).
pub const S_MAX: u64 = 128 * 1024 * 1024;
/// Default headroom `S_fix`: 1 MiB per slot (fork pages, bulk extension, each connection's open target page).
pub const S_FIX: u64 = 1024 * 1024;
/// The maintenance reserve `R` (decisions CAPMOVE-D2 and round 3), separate from `S_fix` and never spendable by
/// admission: everything a slot can allocate beyond its serving model (`Φ ≤ ctr + S_fix`) without a charge, from
/// PostgreSQL 18.6 source. Each line says whether it is a proof or a derived (tested) claim.
/// - Forks, 8 pages (proof): VM at most 1 (VACUUM creates it, `vacuumlazy.c:1349`, `visibilitymap.c:233`, `:624`;
///   one page maps 32,672 heap pages); FSM at most 7 (block `b` needs `⌊b / 4,069⌋ + 3` pages, `freespace.c:462-495`,
///   `:633-669`, for at most 16,385 heap pages); the key's FSM stays empty.
/// - T1's copy beyond the live rows' charges, 24 pages (derived; the per-part model is itself a tested claim):
///   - heap 6: a serial copy closes a page because a part of at most 4,052 footprint bytes does not fit, so the page
///     holds more than half a page and its parts pay for it, or because a larger part does not fit, which can strand
///     an underfilled page; a stranded page is found again by the next small part through its FSM leaf page, so at
///     most one per FSM range (5) plus the final target remain. Footprints in (4,052, 4,084] are excluded (FSM
///     rounding); no wire part size and neither C9 fixture has one;
///   - key 6 constant pages: metapage, root, and the rightmost page of each level (90:10 and 70:30 splits);
///   - key 12 pages for the split window: a 50:50 split may land within 5 % (leaves) or 7.5 % (internal) of the
///     balanced point (`nbtsplitloc.c:849-850`), leaving at least 53 entries per leaf and 50 downlinks per internal
///     page, at most 6 bytes per entry beyond its 152; small parts' heap charge (at least twice their footprint)
///     absorbs theirs, and at most `B / 8,344` large parts remain.
/// - Td, 6 pages (derived), for a failure chain of at most `CANON_RETRIES + 1` Td on one slot (enforced): its
///   sentinels' heap page, and its key insertions' split propagation (a leaf, at most 3 internal levels for at most
///   16,384 key pages with 50 or more downlinks, and a new root). Each Td of a chain retains its dead sentinel until
///   a Tv succeeds: unpruned a 68-byte tuple, pruned an LP_DEAD line pointer (`pruneheap.c:1192-1212`; only VACUUM
///   makes it reusable), and one key entry (a duplicate of the fixed sentinel key, marked LP_DEAD by the unique check
///   only once dead to all). A fresh heap page holds at least 120 such tuples (8,168 / 68), so 51 fit in the one
///   page; after a split a leaf keeps at least 3,596 free bytes, room for 52 entries of 68 bytes even without
///   deduplication, so 51 fit in the one cascade. A one-leaf key (the root is its only leaf) has no parent to
///   cascade into: its first split is a rightmost split, which keeps the left page at the leaf fillfactor and can put
///   the minimum sentinel there (`nbtsplitloc.c:79-95`). It allocates a new leaf and a new root (2 pages); the left
///   page's next split is non-rightmost and adds one leaf whose downlink fits the new root, so a chain takes at most
///   3 key pages there (round 5, SOL-R4). After a committed Tr the key is a metapage: the next sentinel allocates its
///   root (inside the 5), and the replaced key's pages were freed at Tr's commit.
/// - Tr, 1 page (proof): the new metapage coexists with the old index file until commit.
///
/// Measured (CAPMOVE rounds 2-4): a virgin head's first freeze 4 pages, an FSM leaf crossing 2, Td 2 (heap and FSM
/// leaf), Td's sentinel into a full non-rightmost leaf 1 key page, Tr 1; 600 retried Td on a 13-page slot with every
/// sentinel kept alive by a snapshot: a heap page per about 120 and one key page in all (`capmove/exp-r4`); on a full
/// one-leaf key (119 rows), 2 key pages by the 51st Td and the next at the 136th (`capmove/exp-r5`).
pub const R_M: u64 = 39 * PAGE;
/// CAPMOVE round 4 (ASTRA-R3-01): consecutive failed canonicalize blocks of one slot after which maintenance stops
/// retrying it (the fixed capacity alarm and the capacity operator state). With the first Td (a move's, or the first
/// item-0/expiry block) a chain runs at most 51 Td, which `R_M`'s Td component holds (at least 120 per heap page, at
/// least 52 per key split). At the host's 30-second tick that is 25 minutes of failures in a row. The count belongs to
/// the slot's occupancy and ends when its release is published, even if the block fails afterwards (round 5;
/// `maintenance::retries`). It is in memory: a new startup clears it, and its `Φ ≤ S_max − R` precondition
/// re-establishes the whole reserve.
pub const CANON_RETRIES: u32 = 50;
/// A part's fixed tuple bytes besides its chunk (tuple-fit table of 3.10): header 24, four `int8` 32, two `int2` 4,
/// `queue` 4 + 32 and the chunk's 4-byte header.
const TUPLE_FIXED: u64 = 100;
/// A line pointer.
const LINE_POINTER: u64 = 4;
/// Half of a heap page's 8,168 usable bytes.
const HALF_PAGE: u64 = 4_084;
const PAGE: u64 = 8_192;
/// Twice an index entry's footprint of at most 68 bytes, plus internal pages and rounding.
const INDEX: u64 = 152;

/// `F(c) = MAXALIGN(100 + c) + 4`: a part's heap footprint, tuple plus line pointer.
pub fn footprint(chunk: usize) -> Option<u64> {
    let tuple = u64::try_from(chunk).ok()?.checked_add(TUPLE_FIXED)?;
    let aligned = tuple.checked_add(7)? & !7;
    aligned.checked_add(LINE_POINTER)
}

/// The charge of one part: `h(c) + 152` with `h(c) = min(8192, ⌈F(c) · 8192 / 4084⌉)`.
pub fn part_charge(chunk: usize) -> Option<u64> {
    let scaled = footprint(chunk)?.checked_mul(PAGE)?;
    let heap = scaled.div_ceil(HALF_PAGE).min(PAGE);
    heap.checked_add(INDEX)
}

/// An attempt's charge: the sum over its parts.
pub fn charge(parts: &[&[u8]]) -> Option<u64> {
    parts
        .iter()
        .try_fold(0u64, |acc, p| acc.checked_add(part_charge(p.len())?))
}

/// `S_max` and `S_fix` (labelled test values are smaller; production uses the defaults).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub s_max: u64,
    pub s_fix: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            s_max: S_MAX,
            s_fix: S_FIX,
        }
    }
}

impl Limits {
    /// The admission bound `S_max − S_fix − R` (`None` when the limits leave no room).
    pub fn bound(&self) -> Option<u64> {
        self.s_max.checked_sub(self.s_fix)?.checked_sub(R_M)
    }
    /// The startup physical precondition `S_max − R` (CAPMOVE round 3): every non-FREE slot, and a dirty FREE head
    /// queued for canonicalization, must leave the whole maintenance reserve free before the first block.
    pub fn ceiling(&self) -> Option<u64> {
        self.s_max.checked_sub(R_M)
    }
}

/// Why a reservation was refused (no database state changes either way).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `ctr + charge > S_max − S_fix − R`.
    Full,
    /// The slot's model was violated at a re-anchor: no further admissions in its window.
    Blocked,
}

/// One slot's counter. `ctr` is the single atomic every admission of the slot serializes on.
#[derive(Debug, Default)]
pub struct Counter {
    ctr: AtomicU64,
    blocked: AtomicBool,
    /// A charge was reserved since the last re-anchor (the slot is re-anchored after the next block).
    charged: AtomicBool,
}

/// The re-anchor's verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Ok,
    /// `Φ(s) > ctr(s) + S_fix`: the fixed alarm (model violation); the slot is blocked.
    Violation,
}

impl Counter {
    /// Atomic check-and-reserve: add `charge` if `ctr + charge ≤ bound`, else refuse. Two attempts near the
    /// boundary cannot both pass on the same remaining capacity.
    pub fn reserve(&self, charge: u64, bound: u64) -> Result<(), Refusal> {
        if self.blocked.load(Ordering::SeqCst) {
            return Err(Refusal::Blocked);
        }
        self.ctr
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |c| {
                c.checked_add(charge).filter(|n| *n <= bound)
            })
            .map_err(|_| Refusal::Full)?;
        self.charged.store(true, Ordering::SeqCst);
        Ok(())
    }
    /// The counter now.
    pub fn value(&self) -> u64 {
        self.ctr.load(Ordering::SeqCst)
    }
    pub fn blocked(&self) -> bool {
        self.blocked.load(Ordering::SeqCst)
    }
    /// Whether a charge was reserved since the last re-anchor.
    pub fn charged(&self) -> bool {
        self.charged.load(Ordering::SeqCst)
    }
    /// Re-anchor from the measured allocation, under the exclusive gate (no admission in flight): first check the
    /// model against the counter, then `ctr := max(ctr, Φ)` (CAPMOVE-D2: never lowered). A violation blocks the
    /// slot for the rest of its window.
    pub fn anchor(&self, phi: u64, s_fix: u64) -> Anchor {
        let ctr = self.ctr.fetch_max(phi, Ordering::SeqCst);
        self.charged.store(false, Ordering::SeqCst);
        if ctr.checked_add(s_fix).is_none_or(|limit| phi > limit) {
            self.blocked.store(true, Ordering::SeqCst);
            Anchor::Violation
        } else {
            Anchor::Ok
        }
    }
    /// A move's new slot (META042 C5a): the old slot's counter, or the new slot's measured allocation if larger
    /// (CAPMOVE-D2: the charges of the copied rows stay counted), keeping the old slot's block, so a model violation
    /// still blocks the window for the rest of its life (the block follows the window, not the slot).
    pub fn moved(phi: u64, from: &Counter) -> Counter {
        let c = Counter::start(phi.max(from.value()));
        c.blocked.store(from.blocked(), Ordering::SeqCst);
        c
    }
    /// A slot assigned from FREE starts from its measured allocation; startup passes `max(Φ, Σ live charges)`.
    pub fn start(phi: u64) -> Counter {
        Counter {
            ctr: AtomicU64::new(phi),
            blocked: AtomicBool::new(false),
            charged: AtomicBool::new(false),
        }
    }
}

#[cfg(test)]
mod tests;
