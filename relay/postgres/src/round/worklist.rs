//! Window map, pool, frontier and assignment windows of the round (catalog design 3.3; R1a/R2 of 3.6).
//!
//! Retention classes are durations in ms (the product menu {1, 3, 7, 14, 30} days, or an injected, labelled test
//! menu). An admission at relay time `T` with retention `r` targets window `⌊(T + r)/W⌋`.
use super::{add_i, ceil_div_u, floor_div_i, mul_i, sub_i, Fault};
use std::collections::{BTreeMap, BTreeSet};

const DAY_MS: i64 = 86_400_000;
/// The product retention menu (`SettingsCore.retention_days`).
pub const PRODUCT_MENU: [i64; 5] = [DAY_MS, 3 * DAY_MS, 7 * DAY_MS, 14 * DAY_MS, 30 * DAY_MS];
/// `A = 45 min + W`: the permit horizon plus one window.
pub const A_MS: i64 = super::clock::PERMIT_MS + crate::WINDOW_MS;
/// `L = 40 min`: canonicalization lag on the success path (round period plus round duration).
pub const L_MS: i64 = 2_400_000;
/// FREE slots per free-freeze block.
pub const FREE_FREEZE_BATCH: usize = 1_000;

/// `P_min = Σ_{r∈R} (⌈r/W⌉ + ⌈A/W⌉ + ⌈L/W⌉ + 1) + 1`.
pub fn p_min(menu: &[i64]) -> Result<u64, Fault> {
    let w = u64::try_from(crate::WINDOW_MS).map_err(|_| Fault::Arithmetic)?;
    let per = |ms: i64| {
        u64::try_from(ms)
            .map_err(|_| Fault::Arithmetic)
            .and_then(|v| ceil_div_u(v, w))
    };
    let fixed = per(A_MS)?
        .checked_add(per(L_MS)?)
        .and_then(|v| v.checked_add(1))
        .ok_or(Fault::Arithmetic)?;
    menu.iter().try_fold(1u64, |acc, &r| {
        acc.checked_add(per(r)?)
            .and_then(|v| v.checked_add(fixed))
            .ok_or(Fault::Arithmetic)
    })
}

/// Startup assertion before serving: `P ≥ P_min`.
pub fn assert_pool_bound(p: u64, menu: &[i64]) -> Result<(), Fault> {
    if p >= p_min(menu)? {
        Ok(())
    } else {
        Err(Fault::PoolBound)
    }
}

/// Window index of an admission at `t` with retention `r`.
pub fn window(t: i64, r: i64) -> Result<i64, Fault> {
    floor_div_i(add_i(t, r)?, crate::WINDOW_MS)
}
/// Window end `(w + 1)·W`.
pub fn window_end(w: i64) -> Result<i64, Fault> {
    mul_i(add_i(w, 1)?, crate::WINDOW_MS)
}

/// A (retention class index, window) pair.
pub type Key = (usize, i64);

/// A slot's state in the window map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotState {
    /// Canonical and empty, with FIFO number `q`.
    Free(u64),
    Active(Key),
    /// Data removal pending (the old slot of a move).
    Retiring(Key),
}

/// The window map over the pool: slot `i` is `relay.custody_s<i>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    slots: Vec<SlotState>,
    free: BTreeMap<u64, u32>,
    active: BTreeMap<Key, u32>,
    fifo_hw: u64,
}

impl Pool {
    /// R1a map validation: every slot `0 … P−1` exactly once, classes inside the menu, FIFO numbers unique, at most
    /// one ACTIVE and one RETIRING slot per key.
    pub fn from_rows(rows: &[(u32, SlotState)], classes: usize) -> Result<Pool, Fault> {
        let mut by_slot: BTreeMap<u32, SlotState> = BTreeMap::new();
        for &(slot, state) in rows {
            if by_slot.insert(slot, state).is_some() {
                return Err(Fault::Pool);
            }
        }
        let p = u32::try_from(by_slot.len()).map_err(|_| Fault::Pool)?;
        if by_slot.keys().copied().ne(0..p) {
            return Err(Fault::Pool);
        }
        let mut pool = Pool {
            slots: by_slot.into_values().collect(),
            free: BTreeMap::new(),
            active: BTreeMap::new(),
            fifo_hw: 0,
        };
        let mut retiring = BTreeSet::new();
        for (slot, state) in (0..p).zip(pool.slots.iter()) {
            let fresh = match *state {
                SlotState::Free(q) => pool.free.insert(q, slot).is_none(),
                SlotState::Active(k) => k.0 < classes && pool.active.insert(k, slot).is_none(),
                SlotState::Retiring(k) => k.0 < classes && retiring.insert(k),
            };
            if !fresh {
                return Err(Fault::Pool);
            }
        }
        pool.fifo_hw = pool.free.keys().next_back().copied().unwrap_or(0);
        Ok(pool)
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
    pub fn state(&self, slot: u32) -> Option<SlotState> {
        self.slots.get(usize::try_from(slot).ok()?).copied()
    }
    pub fn active_slot(&self, key: Key) -> Option<u32> {
        self.active.get(&key).copied()
    }
    /// ACTIVE keys and slots, ordered by key.
    pub fn active(&self) -> impl Iterator<Item = (Key, u32)> + '_ {
        self.active.iter().map(|(k, s)| (*k, *s))
    }
    /// FREE slots in FIFO order.
    pub fn free_list(&self) -> impl Iterator<Item = u32> + '_ {
        self.free.values().copied()
    }
    pub fn free_head(&self) -> Option<u32> {
        self.free.values().next().copied()
    }
    /// RETIRING slots in slot order.
    pub fn retiring(&self) -> impl Iterator<Item = u32> + '_ {
        (0u32..)
            .zip(self.slots.iter())
            .filter(|(_, s)| matches!(s, SlotState::Retiring(_)))
            .map(|(i, _)| i)
    }

    fn set(&mut self, slot: u32, state: SlotState) -> Result<(), Fault> {
        let cell = self
            .slots
            .get_mut(usize::try_from(slot).map_err(|_| Fault::Pool)?)
            .ok_or(Fault::Pool)?;
        match *cell {
            SlotState::Free(q) => {
                self.free.remove(&q);
            }
            SlotState::Active(k) => {
                self.active.remove(&k);
            }
            SlotState::Retiring(_) => {}
        }
        *cell = state;
        let fresh = match state {
            SlotState::Free(q) => self.free.insert(q, slot).is_none(),
            SlotState::Active(k) => self.active.insert(k, slot).is_none(),
            SlotState::Retiring(_) => true,
        };
        if fresh {
            Ok(())
        } else {
            Err(Fault::Pool)
        }
    }
    /// Take the FREE head for `state` (a move's target or an assignment); an empty free list fails the block.
    pub fn take_head(&mut self, state: SlotState) -> Result<u32, Fault> {
        let head = self.free_head().ok_or(Fault::FreeListEmpty)?;
        self.set(head, state)?;
        Ok(head)
    }
    /// Tm: return a canonicalized slot to the FREE tail with the next FIFO number. Numbering is reconstructed above
    /// the highest FREE number at load (errata r4 §3.3); overflow is refused (`Fault::Arithmetic`).
    pub fn release(&mut self, slot: u32) -> Result<u64, Fault> {
        let q = self.fifo_hw.checked_add(1).ok_or(Fault::Arithmetic)?;
        self.set(slot, SlotState::Free(q))?;
        self.fifo_hw = q;
        Ok(q)
    }
    /// A move's T1 map update: the old slot becomes RETIRING, the FREE head becomes ACTIVE for the key.
    pub fn move_window(&mut self, key: Key) -> Result<(u32, u32), Fault> {
        let from = self.active_slot(key).ok_or(Fault::Pool)?;
        self.set(from, SlotState::Retiring(key))?;
        let to = self.take_head(SlotState::Active(key))?;
        Ok((from, to))
    }
}

/// Frontier coverage (3.3): every window `⌊(t + r)/W⌋` with `t ∈ [c, min(n, T_max)]`, for every class, whether
/// or not anything was admitted. Ordered by (class, window).
pub fn frontier(menu: &[i64], c: i64, n: i64, t_max: i64) -> Result<Vec<Key>, Fault> {
    let hi = n.min(t_max);
    let mut out = Vec::new();
    if hi < c {
        return Ok(out);
    }
    for (class, &r) in menu.iter().enumerate() {
        let mut w = window(c, r)?;
        while w <= window(hi, r)? {
            out.push((class, w));
            w = add_i(w, 1)?;
        }
    }
    Ok(out)
}

/// Open ACTIVE keys on the frontier, in move order. Iterate only mapped windows even after long downtime.
pub(crate) fn movable(
    pool: &Pool,
    menu: &[i64],
    c: i64,
    n: i64,
    t_max: i64,
) -> Result<Vec<Key>, Fault> {
    let hi = n.min(t_max);
    let mut keys = Vec::new();
    if hi < c {
        return Ok(keys);
    }
    for (class, &retention) in menu.iter().enumerate() {
        let first = (class, window(c, retention)?);
        let last = (class, window(hi, retention)?);
        for (&key, _) in pool.active.range(first..=last) {
            if window_end(key.1)? > n {
                keys.push(key);
            }
        }
    }
    Ok(keys)
}

/// Windows the map block must hold assigned after cut `n` (errata r4 §3.3): `⌊(n + r)/W⌋ ≤ w ≤ ⌊(n + A + r)/W⌋`
/// per class. Retained older ACTIVE windows stay assigned until they expire.
pub fn assignable(menu: &[i64], n: i64) -> Result<Vec<Key>, Fault> {
    let mut out = Vec::new();
    for (class, &r) in menu.iter().enumerate() {
        let mut w = window(n, r)?;
        while w <= window(add_i(n, A_MS)?, r)? {
            out.push((class, w));
            w = add_i(w, 1)?;
        }
    }
    Ok(out)
}

/// Maximum number of frontier windows per class: `⌊(min(n, T_max) − c)/W⌋ + 2`.
pub fn frontier_bound(c: i64, n: i64, t_max: i64) -> Result<i64, Fault> {
    add_i(floor_div_i(sub_i(n.min(t_max), c)?, crate::WINDOW_MS)?, 2)
}

#[cfg(test)]
mod tests;
