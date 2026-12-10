#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic pool and page fixtures and assertions"
)]
use super::*;

fn lp(off: u16, flags: u8, len: u16) -> u32 {
    u32::from(off) | (u32::from(flags) << 15) | (u32::from(len) << 17)
}

fn page(blk: u32, lps: Vec<u32>, upper: u16) -> Page {
    let lower = u16::try_from(24 + 4 * lps.len()).unwrap();
    Page {
        blk,
        lower,
        upper,
        special: BLCKSZ,
        version: PAGE_VERSION,
        prune: 0,
        lps,
    }
}

fn slot(oid: u32) -> Row {
    Row {
        oid,
        slot: true,
        xmax: 0,
    }
}

#[test]
fn line_pointer_fields_decode() {
    let it = Item::of(lp(7_000, 1, 280));
    assert_eq!((it.off, it.flags, it.len), (7_000, 1, 280));
    assert_eq!(maxalign(273), Some(280));
    assert_eq!(maxalign(280), Some(280));
    assert_eq!(maxalign(u16::MAX), None);
}

#[test]
fn page_and_header_facts_round_trip() {
    let p = page(9, vec![lp(7900, 1, 280), lp(0, 0, 0)], 7_900);
    let enc = p.encode();
    assert_eq!(enc.len(), 12 + 8);
    assert_eq!(Page::decode(9, &enc).unwrap(), p);
    assert!(Page::decode(9, &enc[..enc.len() - 1]).is_err());
    // A line-pointer array that disagrees with pd_lower is refused.
    let mut short = p.clone();
    short.lps.pop();
    assert!(Page::decode(9, &short.encode()).is_err());
    let h = Header {
        p: 8_044,
        min_later: 352,
        max_residual: 252,
        pad: 128,
    };
    assert_eq!(Header::decode(&h.encode()).unwrap(), h);
    assert!(
        Header::decode(&[]).is_err(),
        "an empty header is an incomplete bootstrap"
    );
    let mut v2 = h.encode();
    v2[0] = 2;
    assert!(Header::decode(&v2).is_err());
}

#[test]
fn helper_rows_are_range_checked() {
    let lps = lp(7_900, 1, 280).to_le_bytes();
    assert!(Page::from_helper(3, [28, 7_900, 8_192, 8_196], 0, &lps).is_ok());
    assert!(Page::from_helper(3, [32, 7_900, 8_192, 8_196], 0, &lps).is_err());
    assert!(Page::from_helper(-1, [28, 7_900, 8_192, 8_196], 0, &lps).is_err());
    assert!(Page::from_helper(3, [28, 7_900, 8_192, 8_196], -1, &lps).is_err());
    assert!(Page::from_helper(3, [28, 7_900, 8_192, 8_196], 0, &lps[..3]).is_err());
}

#[test]
fn clean_heap_row_page_passes_every_rule() {
    // Two slot rows, an initdb row reached by a redirect, and an unused item.
    let p = page(
        4,
        vec![
            lp(7_900, 1, 280),
            lp(7_600, 1, 280),
            lp(4, 2, 0),
            lp(7_400, 1, 176),
            lp(0, 0, 0),
        ],
        344,
    );
    let mut rows = Rows::new();
    rows.insert((4, 1), slot(20_000));
    rows.insert((4, 2), slot(20_001));
    rows.insert(
        (4, 4),
        Row {
            oid: 1_259,
            slot: false,
            xmax: 0,
        },
    );
    let r = check_pages(std::slice::from_ref(&p), &rows, 352);
    assert!(r.clean(), "{r:?}");
}

#[test]
fn each_l_violation_is_counted_by_kind() {
    let mut rows = Rows::new();
    rows.insert((1, 1), slot(20_000));
    rows.insert(
        (1, 2),
        Row {
            oid: 30_000,
            slot: false,
            xmax: 0,
        },
    );
    rows.insert(
        (1, 4),
        Row {
            oid: 20_005,
            slot: true,
            xmax: 77,
        },
    );
    // Item 2 is foreign, 3 is an invisible (dead) tuple, 4 carries xmax, 5 a dead pointer, 6 a redirect to a slot row.
    let lps = vec![
        lp(7_900, 1, 280),
        lp(7_500, 1, 352),
        lp(7_200, 1, 280),
        lp(6_900, 1, 280),
        lp(0, 3, 0),
        lp(1, 2, 0),
    ];
    let mut p = page(1, lps, 7_000);
    p.prune = 42;
    p.special = 8_176;
    let r = check_pages(&[p], &rows, 352);
    assert_eq!(
        r,
        Report {
            header: 1,
            foreign: 2,
            xmax: 1,
            dead: 1,
            redirect: 1,
            prune: 1,
            residual: 1,
            changed: 0,
        }
    );
    assert!(!r.clean());
}

#[test]
fn residual_rule_is_strict_against_the_smallest_later_tuple() {
    let rows = Rows::new();
    let at = |gap: u16| page(2, vec![], 24 + gap);
    assert_eq!(check_pages(&[at(351)], &rows, 352).residual, 0);
    assert_eq!(check_pages(&[at(352)], &rows, 352).residual, 1);
}

#[test]
fn every_page_level_difference_is_a_finding_from_c4b() {
    // Design 6.3: from C4b everything in 3.1 is binding; each of these was only a diagnostic before.
    let recorded = vec![page(5, vec![lp(7_900, 1, 280), lp(7_600, 1, 280)], 7_000)];
    assert_eq!(changed_pages(&recorded, &recorded), 0);
    let mut foreign = recorded.clone();
    foreign[0].lps.push(lp(6_800, 1, 176));
    foreign[0].lower += 4;
    foreign[0].upper = 6_800;
    assert_eq!(changed_pages(&recorded, &foreign), 1);
    let mut moved = recorded.clone();
    moved[0].lps[0] = lp(7_800, 1, 280);
    assert_eq!(changed_pages(&recorded, &moved), 1);
    let mut versioned = recorded.clone();
    versioned[0].lps[1] = lp(3, 2, 0);
    assert_eq!(changed_pages(&recorded, &versioned), 1);
    let mut hinted = recorded.clone();
    hinted[0].prune = 7;
    assert_eq!(changed_pages(&recorded, &hinted), 1);
    let mut extra = recorded.clone();
    extra.push(page(6, vec![], 8_000));
    assert_eq!(changed_pages(&recorded, &extra), 1);
}
