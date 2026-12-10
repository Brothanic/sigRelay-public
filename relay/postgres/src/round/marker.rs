//! Mutable-table rebuild phase marker (catalog design 3.6, S1). The round record carries `mrb_table` and
//! `mrb_phase`; each phase transaction of table `t` updates the marker in the same transaction as its effect.
//!
//! | committed | effect | authority |
//! |---|---|---|
//! | 1 | `TRUNCATE H` | M |
//! | 2 | `INSERT INTO H SELECT * FROM M` (row-count check) | M (H equals M) |
//! | 3 | `TRUNCATE M` | H |
//! | 4 | `INSERT INTO M SELECT * FROM H` (row-count check) | M |
//! | 5 = 0 | `TRUNCATE H`, marker → none | M |
use super::Fault;

/// The mutable tables in the fixed lock order (`crate::REWRITE`).
pub const TABLES: usize = crate::REWRITE.len();

/// The durable marker: `None` (phase 0), or a table index into `crate::REWRITE` and the last committed
/// phase `1..=4`. Phase 5 commits the marker back to none, so it is never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    None,
    At { table: usize, phase: u8 },
}

/// The record holds (0, 0) or a one-based table number and phase 1 through 4.
/// Phase 5 clears the record. Out-of-range values are an operator state.
pub fn decode(mrb_table: i16, mrb_phase: i16) -> Result<Marker, Fault> {
    match (mrb_table, mrb_phase) {
        (0, 0) => Ok(Marker::None),
        (t, p @ 1..=4) => {
            let table = usize::try_from(t)
                .ok()
                .and_then(|n| n.checked_sub(1))
                .filter(|&n| n < TABLES)
                .ok_or(Fault::Marker)?;
            Ok(Marker::At {
                table,
                phase: u8::try_from(p).map_err(|_| Fault::Marker)?,
            })
        }
        _ => Err(Fault::Marker),
    }
}

/// The values written with phase `phase` of table `table` (phase 5 writes none).
pub fn encode(table: usize, phase: u8) -> Result<(i16, i16), Fault> {
    if table >= TABLES || !(1..=5).contains(&phase) {
        return Err(Fault::Marker);
    }
    if phase == 5 {
        return Ok((0, 0));
    }
    let t = i16::try_from(table).map_err(|_| Fault::Marker)?;
    Ok((t.saturating_add(1), i16::from(phase)))
}

/// One phase's effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Guarded TRUNCATE of the holding table (phases 1 and 5).
    TruncateHolding,
    /// Copy M → H with the row-count check (phase 2).
    CopyToHolding,
    /// Guarded TRUNCATE of the mutable table (phase 3).
    TruncateMutable,
    /// Copy H → M with the row-count check (phase 4).
    CopyToMutable,
}

pub fn effect(phase: u8) -> Result<Effect, Fault> {
    match phase {
        1 | 5 => Ok(Effect::TruncateHolding),
        2 => Ok(Effect::CopyToHolding),
        3 => Ok(Effect::TruncateMutable),
        4 => Ok(Effect::CopyToMutable),
        _ => Err(Fault::Marker),
    }
}

/// Which table holds the authoritative rows once `phase` has committed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Mutable,
    Holding,
}

pub fn authority(marker: Marker) -> Holder {
    match marker {
        Marker::At { phase: 3, .. } => Holder::Holding,
        _ => Holder::Mutable,
    }
}

/// Resume from the marker: the phases still to run, as `(table, first phase)`; the block's forced XIDs are
/// `6 − first`. `None` when no rebuild is in flight.
pub fn resume(marker: Marker) -> Option<(usize, u8)> {
    match marker {
        Marker::None => None,
        Marker::At { table, phase } => Some((table, phase.saturating_add(1))),
    }
}

/// Forced XIDs of a mutable block that runs phases `first..=5`.
pub fn xids(first: u8) -> Result<u64, Fault> {
    if (1..=5).contains(&first) {
        Ok(u64::from(6u8.saturating_sub(first)))
    } else {
        Err(Fault::Marker)
    }
}

/// Whether serving may run while this marker is durable. Serving stays closed while the durable marker is at
/// phases 1-3 (errata r4 §3.6/§4/C5a): at phase 3 M is empty, and at phase 2 a serving write into M would be lost
/// when the resumed phase 3 truncates M and phase 4 copies the older H back. Phase 1 is closed conservatively.
pub fn serving_may_open(marker: Marker) -> bool {
    !matches!(marker, Marker::At { phase: 1..=3, .. })
}

#[cfg(test)]
mod tests;
