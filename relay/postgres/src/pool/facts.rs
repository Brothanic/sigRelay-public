//! Layout invariant L (catalog design 3.1): decoded `pg_class` heap-row pages, the recorded bootstrap facts and the
//! checks against them. Pure logic: the SQL that reads pages and rows lives in `pool` and `pool::startup`.
//!
//! A heap-row page is a `pg_class` page that holds slot heap rows. The helper `public.relay_heap_row_pages()`
//! returns, per recorded page, the header fields and the raw line-pointer array; never tuple bytes. Visible rows
//! (oid, slot or not, `xmax`) come from SQL by `ctid`.
use sigrelay_relay_interface::Error;
use std::collections::BTreeMap;

/// `pd_pagesize_version` of an 8 KiB page with layout version 4.
pub const PAGE_VERSION: u16 = 8192 | 4;
pub const BLCKSZ: u16 = 8192;
/// `FirstNormalObjectId`: every initdb catalog row has a smaller oid.
pub const FIRST_NORMAL_OID: u32 = 16_384;
const LP_UNUSED: u8 = 0;
const LP_NORMAL: u8 = 1;
const LP_REDIRECT: u8 = 2;
const HEADER_VERSION: u8 = 1;

fn bad<T>(_: T) -> Error {
    Error::Rejected
}

/// `MAXALIGN` (8 bytes on the supported 64-bit builds).
pub fn maxalign(n: u16) -> Option<u16> {
    n.checked_add(7).map(|v| v & !7)
}

/// One line pointer: offset, flags and length (`ItemIdData`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub off: u16,
    pub flags: u8,
    pub len: u16,
}

impl Item {
    pub fn of(raw: u32) -> Item {
        Item {
            off: u16::try_from(raw & 0x7fff).unwrap_or(0),
            flags: u8::try_from((raw >> 15) & 3).unwrap_or(0),
            len: u16::try_from(raw >> 17).unwrap_or(0),
        }
    }
}

/// The recorded header fields and line-pointer array of one heap-row page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub blk: u32,
    pub lower: u16,
    pub upper: u16,
    pub special: u16,
    pub version: u16,
    pub prune: u32,
    pub lps: Vec<u32>,
}

impl Page {
    /// From one row of `relay_heap_row_pages()`; the helper already range-checked the header.
    pub fn from_helper(
        blk: i32,
        fields: [i32; 4],
        prune: i64,
        line_pointers: &[u8],
    ) -> Result<Page, Error> {
        let [lower, upper, special, version] = fields.map(u16::try_from);
        let page = Page {
            blk: u32::try_from(blk).map_err(bad)?,
            lower: lower.map_err(bad)?,
            upper: upper.map_err(bad)?,
            special: special.map_err(bad)?,
            version: version.map_err(bad)?,
            prune: u32::try_from(prune).map_err(bad)?,
            lps: words(line_pointers)?,
        };
        let expected =
            usize::from(page.lower.checked_sub(24).ok_or(Error::Rejected)?).checked_div(4);
        if Some(page.lps.len()) != expected || page.lower > page.upper || page.upper > page.special
        {
            return Err(Error::Rejected);
        }
        Ok(page)
    }
    /// The recorded form: five header fields, then the line pointers, little-endian.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(12usize.saturating_add(self.lps.len().saturating_mul(4)));
        for v in [self.lower, self.upper, self.special, self.version] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.prune.to_le_bytes());
        for lp in &self.lps {
            out.extend_from_slice(&lp.to_le_bytes());
        }
        out
    }
    pub fn decode(blk: u32, facts: &[u8]) -> Result<Page, Error> {
        let (head, rest) = facts.split_at_checked(12).ok_or(Error::Rejected)?;
        let half = |i: usize| -> Result<u16, Error> {
            let b = head.get(i..i.saturating_add(2)).ok_or(Error::Rejected)?;
            Ok(u16::from_le_bytes(b.try_into().map_err(bad)?))
        };
        let prune = head.get(8..12).ok_or(Error::Rejected)?;
        let prune = u32::from_le_bytes(prune.try_into().map_err(bad)?);
        let fields = [half(0)?, half(2)?, half(4)?, half(6)?];
        Page::from_helper(
            i32::try_from(blk).map_err(bad)?,
            fields.map(i32::from),
            i64::from(prune),
            rest,
        )
    }
    /// `pd_upper − pd_lower`: room for a new tuple, its line pointer included.
    pub fn residual(&self) -> u16 {
        self.upper.saturating_sub(self.lower)
    }
    /// The line pointer at offset number `off` (1-based).
    pub fn item(&self, off: u16) -> Option<Item> {
        let i = usize::from(off).checked_sub(1)?;
        self.lps.get(i).map(|v| Item::of(*v))
    }
}

fn words(bytes: &[u8]) -> Result<Vec<u32>, Error> {
    let (chunks, tail) = bytes.as_chunks::<4>();
    if !tail.is_empty() {
        return Err(Error::Rejected);
    }
    Ok(chunks.iter().map(|c| u32::from_le_bytes(*c)).collect())
}

/// The map pair's header row: fixed bootstrap facts beside the page and slot rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// Pool size `P`.
    pub p: u32,
    /// `MAXALIGN` of the smallest pool `pg_class` tuple other than a slot heap row.
    pub min_later: u16,
    /// The largest `pd_upper − pd_lower` over the heap-row pages at bootstrap.
    pub max_residual: u16,
    /// Length of the reloption pad.
    pub pad: u16,
}

impl Header {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![HEADER_VERSION];
        out.extend_from_slice(&self.p.to_le_bytes());
        for v in [self.min_later, self.max_residual, self.pad] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
    /// An empty or unknown header is an incomplete bootstrap.
    pub fn decode(facts: &[u8]) -> Result<Header, Error> {
        let b: [u8; 11] = facts.try_into().map_err(bad)?;
        let [v, p0, p1, p2, p3, m0, m1, r0, r1, d0, d1] = b;
        if v != HEADER_VERSION {
            return Err(Error::Rejected);
        }
        Ok(Header {
            p: u32::from_le_bytes([p0, p1, p2, p3]),
            min_later: u16::from_le_bytes([m0, m1]),
            max_residual: u16::from_le_bytes([r0, r1]),
            pad: u16::from_le_bytes([d0, d1]),
        })
    }
}

/// A visible `pg_class` row, located by its `ctid`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub oid: u32,
    pub slot: bool,
    pub xmax: u32,
}

/// Visible rows by (block, offset number).
pub type Rows = BTreeMap<(u32, u16), Row>;

/// Findings of an L check, by kind. Every count is zero when L holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Pages whose `pd_special` or `pd_pagesize_version` is not a plain 8 KiB heap page.
    pub header: u32,
    /// Normal items that are not a visible slot or initdb row (dead or foreign tuples).
    pub foreign: u32,
    /// Visible rows with `xmax` set.
    pub xmax: u32,
    /// Dead line pointers.
    pub dead: u32,
    /// Redirects that do not lead to an initdb row.
    pub redirect: u32,
    /// Pages with a prune hint.
    pub prune: u32,
    /// Pages whose residual space fits the smallest later tuple.
    pub residual: u32,
    /// Pages whose header fields or line-pointer array differ from the recorded facts.
    pub changed: u32,
}

impl Report {
    pub fn clean(&self) -> bool {
        *self == Report::default()
    }
}

fn bump(v: &mut u32) {
    *v = v.saturating_add(1);
}

/// The page-level rules of 3.1 step 5 on every page: only slot heap rows, initdb rows, unused items and redirects
/// to initdb rows; no `xmax`, no prune hint; residual below `min_later` (MAXALIGN of the smallest later tuple).
pub fn check_pages(pages: &[Page], rows: &Rows, min_later: u16) -> Report {
    let mut r = Report::default();
    for page in pages {
        if page.special != BLCKSZ || page.version != PAGE_VERSION {
            bump(&mut r.header);
        }
        if page.prune != 0 {
            bump(&mut r.prune);
        }
        if page.residual() >= min_later {
            bump(&mut r.residual);
        }
        for (i, raw) in page.lps.iter().enumerate() {
            let item = Item::of(*raw);
            let off = u16::try_from(i.saturating_add(1)).unwrap_or(u16::MAX);
            let row = rows.get(&(page.blk, off));
            match item.flags {
                LP_UNUSED => {}
                LP_NORMAL => match row {
                    Some(row) if row.slot || row.oid < FIRST_NORMAL_OID => {
                        if row.xmax != 0 {
                            bump(&mut r.xmax);
                        }
                    }
                    _ => bump(&mut r.foreign),
                },
                LP_REDIRECT => {
                    let target = page.item(item.off).filter(|t| t.flags == LP_NORMAL);
                    let initdb = rows
                        .get(&(page.blk, item.off))
                        .is_some_and(|t| !t.slot && t.oid < FIRST_NORMAL_OID);
                    if target.is_none() || !initdb {
                        bump(&mut r.redirect);
                    }
                }
                _ => bump(&mut r.dead),
            }
        }
    }
    r
}

/// Slot heap rows by slot number: the recorded `ctid` of each.
pub type Slots = BTreeMap<u32, (u32, u16)>;

/// Pages whose recorded header fields or line-pointer array changed (binding from C4b, design 6.3).
pub fn changed_pages(recorded: &[Page], now: &[Page]) -> u32 {
    let was: BTreeMap<u32, &Page> = recorded.iter().map(|p| (p.blk, p)).collect();
    let n = now
        .iter()
        .filter(|p| was.get(&p.blk).is_none_or(|w| **w != **p))
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
