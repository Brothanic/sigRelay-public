//! Metadata pair authority (catalog design 3.6, S1): the round record and the window map each live in a pair of
//! tables `X_a`/`X_b` whose rows carry a generation `gen`. Writes are `UPDATE … WHERE gen = g` on the authority,
//! never INSERT, so no write can manufacture authority. A rebuild is a block of three phases:
//! Q1 `TRUNCATE S`, Q2 `INSERT INTO S SELECT …, gen + 1 FROM A`, Q3 `TRUNCATE A` (executed by `custody::map` and
//! `maintenance::record`; Q1 also empties a stale spare).
use super::Fault;

/// One table of a pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::A => Side::B,
            Side::B => Side::A,
        }
    }
}

/// What a table holds, summarized from its rows' generations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contents {
    Empty,
    /// Every row has this generation.
    Gen(u64),
    /// Rows with different generations: impossible on the supported path.
    Mixed,
}

impl Contents {
    /// Summarize the generations of a table's rows (as read under the pair locks).
    pub fn of(gens: &[u64]) -> Contents {
        match gens.split_first() {
            None => Contents::Empty,
            Some((first, rest)) if rest.iter().all(|g| g == first) => Contents::Gen(*first),
            Some(_) => Contents::Mixed,
        }
    }
}

/// The authoritative table, its generation, and the stale table (exactly `gen − 1`) if one is non-empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Authority {
    pub side: Side,
    pub gen: u64,
    pub stale: Option<Side>,
}

/// Authority over table contents: the non-empty table with the highest `gen`; if both are non-empty the other must
/// have exactly `gen − 1`. Equal generations, both empty, any other gap, or a mixed table are an operator state.
pub fn authority(a: Contents, b: Contents) -> Result<Authority, Fault> {
    match (a, b) {
        (Contents::Gen(ga), Contents::Empty) => Ok(Authority {
            side: Side::A,
            gen: ga,
            stale: None,
        }),
        (Contents::Empty, Contents::Gen(gb)) => Ok(Authority {
            side: Side::B,
            gen: gb,
            stale: None,
        }),
        (Contents::Gen(ga), Contents::Gen(gb)) if ga.checked_add(1) == Some(gb) => Ok(Authority {
            side: Side::B,
            gen: gb,
            stale: Some(Side::A),
        }),
        (Contents::Gen(ga), Contents::Gen(gb)) if gb.checked_add(1) == Some(ga) => Ok(Authority {
            side: Side::A,
            gen: ga,
            stale: Some(Side::B),
        }),
        _ => Err(Fault::PairAuthority),
    }
}

/// The record pair additionally requires exactly one row in the authoritative table.
pub fn record_authority(a: &[u64], b: &[u64]) -> Result<Authority, Fault> {
    let auth = authority(Contents::of(a), Contents::of(b))?;
    let rows = match auth.side {
        Side::A => a.len(),
        Side::B => b.len(),
    };
    if rows == 1 {
        Ok(auth)
    } else {
        Err(Fault::PairAuthority)
    }
}

#[cfg(test)]
mod tests;
