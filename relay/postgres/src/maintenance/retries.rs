//! CAPMOVE rounds 4 and 5: the per-slot streak of consecutive failed canonicalize blocks (`capacity::CANON_RETRIES`).
//! CAPMOVE-D3: only blocks that called Td are counted (`custody::canon::td_attempted`); a block refused before Td
//! leaves the streak as it is.
//!
//! A streak belongs to one occupancy of a slot: the window key of an ACTIVE or RETIRING slot (a move's old slot keeps
//! its key), or the FIFO entry of a FREE head. It ends when a release is published (Tm committed and the in-memory
//! map followed), even if the block fails afterwards (CAPMOVE-SOL-R4-01, CAPMOVE-ASTRA-R4-01): the slot is then
//! canonical, and whatever the failed Td retained is gone. A reused slot has a new occupancy, so it can never inherit
//! a streak. The streaks are in memory; a new startup clears them, and its `Φ ≤ S_max − R` precondition covers what
//! earlier retries retained.
use crate::round::worklist::{Key, SlotState};
use std::collections::BTreeMap;

/// One occupancy of a slot (see the module comment).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Occupancy {
    Window(Key),
    Free(u64),
}

impl Occupancy {
    fn of(state: SlotState) -> Occupancy {
        match state {
            SlotState::Active(key) | SlotState::Retiring(key) => Occupancy::Window(key),
            SlotState::Free(q) => Occupancy::Free(q),
        }
    }
}

/// The failure streaks, by slot, each with the occupancy it was counted for.
#[derive(Debug, Default)]
pub(super) struct Streaks(BTreeMap<u32, (Occupancy, u32)>);

impl Streaks {
    /// The streak of `slot` in its current `state` (0 for an unknown slot or another occupancy).
    pub(super) fn count(&self, slot: u32, state: Option<SlotState>) -> u32 {
        match (self.0.get(&slot), state.map(Occupancy::of)) {
            (Some((counted, n)), Some(now)) if *counted == now => *n,
            _ => 0,
        }
    }
    /// A canonicalize block of `slot`, in `state` before the block, failed without publishing a release.
    pub(super) fn failed(&mut self, slot: u32, state: Option<SlotState>) {
        let Some(now) = state.map(Occupancy::of) else {
            return;
        };
        let n = self.count(slot, state).saturating_add(1);
        self.0.insert(slot, (now, n));
    }
    /// `slot`'s release was published: its streak ends.
    pub(super) fn released(&mut self, slot: u32) {
        self.0.remove(&slot);
    }
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_streak_counts_failures_of_one_occupancy() {
        let mut s = Streaks::default();
        let active = Some(SlotState::Active((0, 7)));
        let retiring = Some(SlotState::Retiring((0, 7)));
        assert_eq!(s.count(3, active), 0);
        // A move's old slot keeps its window key, so its item-0 failures form one streak in either state. The move's
        // own failed canonicalization is never counted (`attempt::moves`): its Td is the chain's uncounted first,
        // which gives errata A1's bound of `CANON_RETRIES + 1` Td (B1-opus-03, B3-opus-04).
        s.failed(3, retiring);
        s.failed(3, retiring);
        s.failed(3, retiring);
        assert_eq!(s.count(3, retiring), 3);
        assert_eq!(s.count(3, active), 3, "one occupancy: the window key");
        assert_eq!(s.count(4, retiring), 0, "per slot");
        s.released(3);
        assert_eq!(s.count(3, retiring), 0);
        s.failed(3, None);
        assert_eq!(s.count(3, retiring), 0, "an unknown slot is not counted");
    }

    #[test]
    fn a_reused_slot_never_inherits_a_streak() {
        // CAPMOVE-SOL-R4-01 / ASTRA-R4-01: even a streak that was not ended at its release is not the next
        // occupant's. The slot's state then names another window, or another FIFO entry for a FREE head.
        let mut s = Streaks::default();
        for _ in 0..crate::capacity::CANON_RETRIES {
            s.failed(5, Some(SlotState::Retiring((1, 40))));
        }
        assert_eq!(
            s.count(5, Some(SlotState::Retiring((1, 40)))),
            crate::capacity::CANON_RETRIES
        );
        assert_eq!(s.count(5, Some(SlotState::Free(9))), 0);
        assert_eq!(s.count(5, Some(SlotState::Active((1, 41)))), 0);
        assert_eq!(s.count(5, Some(SlotState::Active((2, 40)))), 0);
        // The new occupant's first failure starts its own streak at 1.
        s.failed(5, Some(SlotState::Active((1, 41))));
        assert_eq!(s.count(5, Some(SlotState::Active((1, 41)))), 1);
        // A dirty FREE head re-queued by a published release has a new FIFO entry.
        s.failed(6, Some(SlotState::Free(10)));
        assert_eq!(s.count(6, Some(SlotState::Free(10))), 1);
        assert_eq!(s.count(6, Some(SlotState::Free(11))), 0);
        s.clear();
        assert_eq!(s.count(5, Some(SlotState::Active((1, 41)))), 0);
    }
}
