//! META042 C4b: the pool in service (catalog design 3.3, 3.10). The in-memory window map, the per-queue slot index
//! and the per-slot capacity counters, shared by maintenance and every attached store through the permit.
//!
//! Only maintenance changes the map, and only under the exclusive gate after the change committed; serving reads
//! it under the read guard. Admissions reserve capacity on a slot's atomic counter and widen the index before
//! COMMIT; fetches read the index and tighten it (rule 2). Startup loads the map from the authoritative pair,
//! validates the FREE slots (R2), rebuilds the index from storage and re-anchors every non-FREE slot before
//! serving opens.
use super::*;
use crate::capacity::{Counter, Limits};
use crate::round::fetch::{Index, Queue, SlotView};
use crate::round::worklist::{self, Key, Pool, SlotState};
#[cfg(feature = "test-hooks")]
pub use hooks::{Hook, Stage};
use std::collections::BTreeMap;
use std::sync::{atomic::AtomicU64, Mutex, RwLock};
pub(crate) mod canon;
/// Labelled test fixture (`test-hooks`): the one-shot Tv hook (C5A-SOL-R2-05).
#[cfg(feature = "test-hooks")]
pub use canon::{set_tv_hook, skip_next_tv_vacuum};
pub(crate) mod guarded;
pub(crate) mod hooks;
pub(crate) mod layout;
pub(crate) mod map;

/// Slots per read statement (probes, bounds, counts): `round::fetch::BATCH`.
pub(crate) const BATCH: usize = crate::round::fetch::BATCH;

/// The retention menu, the capacity limits and the fetch lock cap. Production: the product menu, the default limits
/// and `K_LOCK`; tests inject labelled values (design 3.3, 3.10: a short menu, a small `S_max`, caps 16 and 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub menu: Vec<i64>,
    pub limits: Limits,
    /// Slot lock cap per fetch statement, within `1..=K_LOCK`.
    pub fetch_cap: usize,
    /// The round period on the elapsed clock (accepted 2.1: due 30 min after the anchor's cut; META042 C5a). Tests
    /// inject a shorter one, labelled.
    pub round_ms: i64,
    /// The serving permit after the anchor's cut (accepted 2.1: 45 min). Tests may inject a shorter one, labelled;
    /// it may never exceed the product horizon, which the assignment horizon `A` covers.
    pub permit_ms: i64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            menu: pool::MENU.to_vec(),
            limits: Limits::default(),
            fetch_cap: crate::round::fetch::K_LOCK,
            round_ms: crate::round::clock::ROUND_MS,
            permit_ms: crate::round::clock::PERMIT_MS,
        }
    }
}

/// The authoritative map pair table and its generation (3.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Authority {
    pub b: bool,
    pub gen: i64,
}

/// The pool in service. Replaced as a whole at every startup.
pub(crate) struct Live {
    pub config: Config,
    pub pool: Pool,
    pub authority: Authority,
    /// One counter per slot; a FREE slot's counter is unused and restarted at assignment.
    pub counters: Vec<Counter>,
    pub index: Mutex<Index>,
}

impl Live {
    fn counter(&self, slot: u32) -> Option<&Counter> {
        self.counters.get(usize::try_from(slot).ok()?)
    }
    /// The class index of a retention, or `None` outside the menu.
    pub fn class(&self, retention: i64) -> Option<usize> {
        self.config.menu.iter().position(|r| *r == retention)
    }
    /// What the fetch needs to know about a slot (rule 3 and the FREE skip).
    pub fn view(&self, slot: u32) -> Option<SlotView> {
        match self.pool.state(slot)? {
            SlotState::Free(_) => Some(SlotView {
                free: true,
                window_end: 0,
            }),
            SlotState::Active((_, w)) | SlotState::Retiring((_, w)) => Some(SlotView {
                free: false,
                window_end: worklist::window_end(w).ok()?,
            }),
        }
    }
}

/// Shared between maintenance and every attached store (`maintenance::Permit`).
#[derive(Default)]
pub(crate) struct Shared {
    live: RwLock<Option<Live>>,
    pub(crate) fetch_alarms: AtomicU64,
}

impl Shared {
    /// Serving and maintenance reads of the pool in service.
    pub(crate) fn with<R>(&self, f: impl FnOnce(&Live) -> Result<R, Error>) -> Result<R, Error> {
        let live = self.live.read().map_err(|_| Error::Disconnected)?;
        f(live.as_ref().ok_or(Error::Disconnected)?)
    }
    /// Maintenance changes, only under the exclusive gate (or with serving closed at startup).
    pub(crate) fn with_mut<R>(
        &self,
        f: impl FnOnce(&mut Live) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let mut live = self.live.write().map_err(|_| Error::Disconnected)?;
        f(live.as_mut().ok_or(Error::Disconnected)?)
    }
    pub(crate) fn install(&self, live: Option<Live>) -> Result<(), Error> {
        *self.live.write().map_err(|_| Error::Disconnected)? = live;
        Ok(())
    }

    /// Resolve the attempt's slot from the map and reserve its charge (3.10, atomic check-and-reserve). A window
    /// without a slot and a full or blocked slot are the fixed retryable refusal; a retention outside the menu is
    /// rejected.
    pub(crate) fn reserve(&self, retention: i64, now: i64, charge: u64) -> Result<u32, Error> {
        self.with(|live| {
            let class = live.class(retention).ok_or(Error::Rejected)?;
            let w = worklist::window(now, retention).map_err(rejected)?;
            let slot = live
                .pool
                .active_slot((class, w))
                .ok_or(Error::Disconnected)?;
            let bound = live.config.limits.bound().ok_or(Error::Rejected)?;
            live.counter(slot)
                .ok_or(Error::Rejected)?
                .reserve(charge, bound)
                .map_err(|_| Error::Disconnected)?;
            Ok(slot)
        })
    }
    /// Admission, before COMMIT: the superset invariant's widening.
    pub(crate) fn widen(&self, queue: Queue, slot: u32, seq: i64) -> Result<(), Error> {
        self.with(|live| {
            live.index
                .lock()
                .map_err(|_| Error::Disconnected)?
                .widen(queue, slot, seq);
            Ok(())
        })
    }
    /// The retention menu in service.
    pub(crate) fn menu(&self) -> Result<Vec<i64>, Error> {
        self.with(|live| Ok(live.config.menu.clone()))
    }
    /// Test and qualification view of one slot: (counter, blocked).
    pub(crate) fn counter(&self, slot: u32) -> Option<(u64, bool)> {
        self.with(|live| {
            let c = live.counter(slot).ok_or(Error::Rejected)?;
            Ok((c.value(), c.blocked()))
        })
        .ok()
    }
    /// Test view: the ACTIVE slot of a (class, window).
    pub(crate) fn active(&self, key: Key) -> Option<u32> {
        self.with(|live| live.pool.active_slot(key).ok_or(Error::Rejected))
            .ok()
    }
}

/// The FREE canonical state (R2, design 3.6 step 3): heap 0 bytes, index 8192 bytes, exact FREE values.
pub(crate) fn observe(
    c: &mut impl Exec,
    slots: &[u32],
) -> Result<BTreeMap<u32, crate::round::canon::SlotObservation>, Error> {
    use crate::round::canon::{SlotObservation, Stats};
    let ids: Vec<i32> = slots
        .iter()
        .map(|s| i32::try_from(*s).map_err(rejected))
        .collect::<Result<_, _>>()?;
    let rows = c
        .rows(crate::sql::reg::SLOT_STATE, &[&ids])
        .map_err(rejected)?;
    let mut out = BTreeMap::new();
    for r in rows {
        let slot = u32::try_from(r.get::<_, i32>(0)).map_err(rejected)?;
        let tuples = |v: f32| f64::from(v);
        let o = SlotObservation {
            heap_bytes: r.get(1),
            index_bytes: r.get(2),
            heap: Stats::new(
                i64::from(r.get::<_, i32>(3)),
                tuples(r.get(4)),
                i64::from(r.get::<_, i32>(5)),
                i64::from(r.get::<_, i32>(6)),
            ),
            index: Stats::new(i64::from(r.get::<_, i32>(7)), tuples(r.get(8)), 0, 0),
        };
        out.insert(slot, o);
    }
    if out.len() != slots.len() {
        return Err(Error::Rejected);
    }
    Ok(out)
}

/// `Φ(s)` per slot: heap main, FSM and VM plus the primary key's main and FSM forks (3.10).
pub(crate) fn phi(c: &mut impl Exec, slots: &[u32]) -> Result<BTreeMap<u32, u64>, Error> {
    let ids: Vec<i32> = slots
        .iter()
        .map(|s| i32::try_from(*s).map_err(rejected))
        .collect::<Result<_, _>>()?;
    let rows = c
        .rows(crate::sql::reg::SLOT_PHI, &[&ids])
        .map_err(rejected)?;
    let mut out = BTreeMap::new();
    for r in rows {
        let slot = u32::try_from(r.get::<_, i32>(0)).map_err(rejected)?;
        let bytes = u64::try_from(r.get::<_, i64>(1)).map_err(rejected)?;
        out.insert(slot, bytes);
    }
    if out.len() != slots.len() {
        return Err(Error::Rejected);
    }
    Ok(out)
}

/// Most measured allocation one startup scan statement covers (CAPMOVE round 3): a batch of up to `BATCH` slots
/// whose `Φ` sums to at most this, or one larger slot alone. Every row occupies at least 100 heap bytes, so a
/// statement returns at most `max(16 MiB, Φ(slot)) / 100` rows.
const SCAN_BATCH_BYTES: u64 = 16 * 1024 * 1024;

/// The startup scan rows: per `(slot, queue)` the sequence bounds, and per slot the live rows' charges.
type Scanned = (BTreeMap<(u32, Queue), (i64, i64)>, BTreeMap<u32, u64>);

/// Startup rebuild (3.10, CAPMOVE round 3): one plain scan of every non-FREE slot (`sql::slot_rows`), aggregated
/// here. The per-queue bounds rebuild the index; the charges, `capacity::part_charge` of each row's chunk length,
/// seed the counters (CAPMOVE-D2). No grouped SQL (AUDIT-STARTUP-GROUPBY: a hash aggregate over many queue groups
/// spills, and `temp_file_limit = 0` refuses it).
fn scan(c: &mut Client, slots: &[u32], measured: &BTreeMap<u32, u64>) -> Result<Scanned, Error> {
    let mut bounds: BTreeMap<(u32, Queue), (i64, i64)> = BTreeMap::new();
    let mut charges: BTreeMap<u32, u64> = slots.iter().map(|s| (*s, 0)).collect();
    let mut batch: Vec<u32> = Vec::new();
    let mut bytes = 0u64;
    let mut statements: Vec<Vec<u32>> = Vec::new();
    for slot in slots {
        let phi = measured.get(slot).copied().ok_or(Error::Rejected)?;
        if !batch.is_empty()
            && (batch.len() >= BATCH || bytes.saturating_add(phi) > SCAN_BATCH_BYTES)
        {
            statements.push(std::mem::take(&mut batch));
            bytes = 0;
        }
        batch.push(*slot);
        bytes = bytes.saturating_add(phi);
    }
    if !batch.is_empty() {
        statements.push(batch);
    }
    for batch in statements {
        for r in c.rows(&sql::slot_rows(&batch)?, &[]).map_err(rejected)? {
            let slot = u32::try_from(r.get::<_, i32>(0)).map_err(rejected)?;
            let queue: Vec<u8> = r.get(1);
            let queue: Queue = queue.try_into().map_err(rejected)?;
            let seq: i64 = r.get(2);
            let len = usize::try_from(r.get::<_, i32>(3)).map_err(rejected)?;
            let charge = crate::capacity::part_charge(len).ok_or(Error::Rejected)?;
            let total = charges.get_mut(&slot).ok_or(Error::Rejected)?;
            *total = total.checked_add(charge).ok_or(Error::Rejected)?;
            let e = bounds.entry((slot, queue)).or_insert((seq, seq));
            e.0 = e.0.min(seq);
            e.1 = e.1.max(seq);
        }
    }
    Ok((bounds, charges))
}

/// What startup found (`load`).
pub(crate) enum Loaded {
    /// The pool in service. Its head obligation (C8TWIN-D2) is the caller's: it does not depend on what `load` saw.
    Pool { live: Box<Live> },
    /// The capacity preconditions failed for `slots` distinct slots (the fixed alarm once per slot and the capacity
    /// operator state; no pool is installed):
    /// - CAPMOVE round 3: a non-FREE slot, or the FREE head queued for Td (C8TWIN-D2: every startup's), whose measured
    ///   allocation exceeds `S_max − R` (`Limits::ceiling`), whatever its live rows' charges (for example a full slot
    ///   whose rows a committed DELETE or an interrupted Td removed). Checked before the scan, so such a slot is never
    ///   read.
    /// - CAPMOVE-D2: otherwise, a non-FREE slot whose live rows' charges exceed the admission bound (admitted under
    ///   an earlier rule, or seeded): a copy of it is not provably within `S_max`.
    Refused { slots: u32 },
    /// C8TWIN-D2 (3.7, R2): a FREE slot other than the head is not exactly canonical. The Inventory operator state,
    /// before the pool is in service; nothing is written.
    Inventory,
}

/// Startup (3.6 R1a/R2, 3.10): the authoritative map into a C2 pool, the pool bound for the menu, every FREE slot
/// but the head exactly canonical (else the operator state; the head is never read for the choice, C8TWIN-D2), the
/// per-queue index rebuilt from storage and every non-FREE slot's counter anchored at `max(Φ, Σ charges of its live
/// rows)` (CAPMOVE-D2).
pub(crate) fn load(
    c: &mut Client,
    config: Config,
    states: &[(u32, SlotState)],
    authority: Authority,
) -> Result<Loaded, Error> {
    let pool = Pool::from_rows(states, config.menu.len()).map_err(rejected)?;
    let p = u64::try_from(pool.len()).map_err(rejected)?;
    worklist::assert_pool_bound(p, &config.menu).map_err(rejected)?;
    let head = pool.free_head();
    // C8TWIN-D2 (META042-C8-TWIN-T1): every startup canonicalizes the FIFO head once (work-list item 0, after the
    // RETIRING completions), chosen without reading its sizes, statistics or contents. Whether an interrupted T1
    // copied rows into the head would otherwise decide the recovery's blocks, and so follow traffic (3.6). Every
    // other FREE slot must be exactly canonical, or the operator state.
    let others: Vec<u32> = pool.free_list().filter(|s| Some(*s) != head).collect();
    for (_, o) in observe(c, &others)? {
        if crate::round::canon::reentry(crate::round::canon::MapState::Free { head: false }, &o)
            .is_err()
        {
            return Ok(Loaded::Inventory);
        }
    }
    let used: Vec<u32> = (0..u32::try_from(pool.len()).map_err(rejected)?)
        .filter(|s| !matches!(pool.state(*s), Some(SlotState::Free(_))))
        .collect();
    let measured = phi(c, &used)?;
    // CAPMOVE round 4 (ASTRA-R3-02): the physical precondition before any slot is read.
    let ceiling = config.limits.ceiling().ok_or(Error::Rejected)?;
    let mut over_ceiling = measured.values().filter(|p| **p > ceiling).count();
    // C8TWIN-D2: the head is queued for Td at every startup, so its allocation is always checked here (a safety
    // refusal for over-bound state; in supported state it cannot change which blocks run).
    if let Some(h) = head {
        if phi(c, &[h])?.get(&h).is_none_or(|p| *p > ceiling) {
            over_ceiling = over_ceiling.saturating_add(1);
        }
    }
    if over_ceiling > 0 {
        return Ok(Loaded::Refused {
            slots: u32::try_from(over_ceiling).map_err(rejected)?,
        });
    }
    let (bounds, charges) = scan(c, &used, &measured)?;
    let index = Index::rebuild(
        bounds
            .into_iter()
            .map(|((slot, queue), (lo, hi))| (queue, slot, lo, hi)),
    )
    .map_err(rejected)?;
    let bound = config.limits.bound().ok_or(Error::Rejected)?;
    let over_bound = charges.values().filter(|c| **c > bound).count();
    if over_bound > 0 {
        return Ok(Loaded::Refused {
            slots: u32::try_from(over_bound).map_err(rejected)?,
        });
    }
    let counters = (0..u32::try_from(pool.len()).map_err(rejected)?)
        .map(|s| {
            let phi = measured.get(&s).copied().unwrap_or(0);
            Counter::start(phi.max(charges.get(&s).copied().unwrap_or(0)))
        })
        .collect();
    let live = Live {
        config,
        pool,
        authority,
        counters,
        index: Mutex::new(index),
    };
    Ok(Loaded::Pool {
        live: Box::new(live),
    })
}

/// Re-anchor after a block (3.10), under the exclusive gate after the block's commits: every slot charged since its
/// last anchor gets `ctr := max(ctr, Φ)` (CAPMOVE-D2: never lowered). Returns the number of model violations (each
/// is the fixed alarm and blocks its slot for the rest of its window).
pub(crate) fn reanchor(c: &mut Client, shared: &Shared) -> Result<u32, Error> {
    let (charged, s_fix) = shared.with(|live| {
        let slots: Vec<u32> = (0u32..)
            .zip(live.counters.iter())
            .filter(|(s, k)| {
                k.charged() && !matches!(live.pool.state(*s), Some(SlotState::Free(_)) | None)
            })
            .map(|(s, _)| s)
            .collect();
        Ok((slots, live.config.limits.s_fix))
    })?;
    if charged.is_empty() {
        return Ok(0);
    }
    let measured = phi(c, &charged)?;
    shared.with(|live| {
        let mut violations = 0u32;
        for (slot, bytes) in &measured {
            let counter = live.counter(*slot).ok_or(Error::Rejected)?;
            if counter.anchor(*bytes, s_fix) == crate::capacity::Anchor::Violation {
                violations = violations.saturating_add(1);
            }
        }
        Ok(violations)
    })
}

#[cfg(test)]
mod tests;
