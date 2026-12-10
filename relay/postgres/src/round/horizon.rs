//! Accepted 2.4 step 7 with the wrap-safe arithmetic of accepted 2.5, over the attempt's first segment start `B`
//! (catalog design 3.4: `B := att_end`) and the anchor boundary `L = cov_xid_b`; and the projected oldest frozen xid
//! the age stop (3.5) is measured from. Pure functions over observed values; the adapter reads them (META042 C5b).
use super::xid::{SEG, SPAN_MAX};
use super::{sub_u, Fault};

/// The 32-bit xid space.
pub const EPOCH: u64 = 1 << 32;
/// pg_xact segments in the 32-bit space (`(f >> 20) mod 4096`).
pub const SEGMENTS: u64 = EPOCH / SEG;
const HALF: u64 = 1 << 31;

/// `P(x; N)`: the full XID of a normal 32-bit xid `x` observed before `N` (`N` read after `x`). Non-normal values
/// and `d ≥ 2³¹` fail closed.
pub fn project(x: u64, n: u64) -> Result<u64, Fault> {
    if !(3..EPOCH).contains(&x) {
        return Err(Fault::Horizon);
    }
    // Both operands below 2³², so the masked wrapping difference is `(N mod 2³² − x) mod 2³²`.
    let d = (n & (EPOCH - 1)).wrapping_sub(x) & (EPOCH - 1);
    if d >= HALF {
        return Err(Fault::Horizon);
    }
    sub_u(n, d).map_err(|_| Fault::Horizon)
}

/// Per-field rule for `pg_class.relfrozenxid`: normal for relkinds `r`, `t` and `m` (then projected), invalid (0) for
/// every other relkind (`None`).
pub fn relation(kind: &str, x: u64, n: u64) -> Result<Option<u64>, Fault> {
    match kind {
        "r" | "t" | "m" => project(x, n).map(Some),
        _ if x == 0 => Ok(None),
        _ => Err(Fault::Horizon),
    }
}

/// The horizons of one observation, read in this order: every relation's `(relkind, relfrozenxid)`, every database's
/// `datfrozenxid`, the checkpoint's `oldest_xid`, the pg_xact file names, then `N`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Observed {
    pub relations: Vec<(String, u64)>,
    pub databases: Vec<u64>,
    pub oldest_xid: u64,
    pub pg_xact: Vec<String>,
    pub n: u64,
}

impl Observed {
    /// The minimum projected `relfrozenxid` and `datfrozenxid` (3.5 age stop input).
    pub fn oldest(&self) -> Result<u64, Fault> {
        let mut oldest = self.n;
        for (kind, x) in &self.relations {
            if let Some(p) = relation(kind, *x, self.n)? {
                oldest = oldest.min(p);
            }
        }
        for x in &self.databases {
            oldest = oldest.min(project(*x, self.n)?);
        }
        if self.databases.is_empty() {
            return Err(Fault::Horizon);
        }
        Ok(oldest)
    }
}

/// The segment of a full XID, `(f >> 20) mod 4096`.
pub fn segment(f: u64) -> u64 {
    (f >> SEG.trailing_zeros()) & (SEGMENTS - 1)
}

/// The four-uppercase-hex-digit segment file name, if `name` is one.
pub fn segment_file(name: &str) -> Option<u64> {
    let ok = name.len() == 4
        && name
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b));
    if ok {
        u64::from_str_radix(name, 16).ok()
    } else {
        None
    }
}

/// Whether segment `s` lies in the circular run from `s(b)` forward to `s(n)`.
pub fn in_interval(s: u64, b: u64, n: u64) -> bool {
    let (lo, hi) = (segment(b), segment(n));
    let len = hi.wrapping_sub(lo) & (SEGMENTS - 1);
    s < SEGMENTS && (s.wrapping_sub(lo) & (SEGMENTS - 1)) <= len
}

/// Step 7 (accepted 2.4, 2.5) at the attempt's `B` with anchor boundary `L`:
/// - span: `N₇ − L ≤ 2³¹`, else the XID-span refusal (operator state);
/// - horizons: every projected `relfrozenxid` (r/t/m; others 0), every `datfrozenxid` and `oldest_xid` are `≥ B`;
/// - segments: `N₇ − B < 2³¹` and every pg_xact file is a segment name inside the circular interval `s(B)..s(N₇)`.
pub fn step7(b: u64, l: u64, o: &Observed) -> Result<(), Fault> {
    match o.n.checked_sub(l) {
        Some(span) if span <= SPAN_MAX => {}
        _ => return Err(Fault::XidSpan),
    }
    if o.oldest()? < b || project(o.oldest_xid, o.n)? < b {
        return Err(Fault::Horizon);
    }
    match o.n.checked_sub(b) {
        Some(d) if d < HALF => {}
        _ => return Err(Fault::Horizon),
    }
    for name in &o.pg_xact {
        match segment_file(name) {
            Some(s) if in_interval(s, b, o.n) => {}
            _ => return Err(Fault::Horizon),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
