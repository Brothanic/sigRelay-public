#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic pool and page fixtures and assertions"
)]
use super::*;

/// The 16-byte boot identifier the pre-CLOCK bootstrap record carried (no boot observed yet).
const NO_BOOT: [u8; 16] = [0; 16];
/// The pre-burn reserve `R` (design 3.4), as C2's `round::xid` uses it.
const RESERVE: i64 = 1 << 13;

fn record() -> Record {
    let (cov, att) = initial_xids(750).unwrap();
    Record {
        seq: 0,
        cov: [0, 1_000_000, 1_000_000],
        cov_boot: NO_BOOT.to_vec(),
        cov_xid_b: cov,
        hw: [0, 1_000_000, 1_000_000],
        hw_boot: NO_BOOT.to_vec(),
        missed: 0,
        missed_seq: -1,
        clock_anomalies: 0,
        att_end: att,
        exp_cov_t: 600_000,
        marker: (0, 0),
    }
}

#[test]
fn initial_xid_fields_follow_the_accepted_formulas() {
    assert_eq!(initial_xids(750), Some((0, SEG)));
    // N_init ≤ b − 2R: exactly at the limit stays on that boundary, one past moves up.
    assert_eq!(initial_xids(SEG - 2 * RESERVE), Some((0, SEG)));
    assert_eq!(initial_xids(SEG - 2 * RESERVE + 1), Some((0, 2 * SEG)));
    assert_eq!(initial_xids(3 * SEG + 5), Some((3 * SEG, 4 * SEG)));
    assert_eq!(initial_xids(i64::MAX), None);
}

#[test]
fn pair_authority_over_every_content_combination() {
    let empty = (0, 0, 0);
    let g = |n: i64| (3, n, n);
    assert_eq!(authority(g(1), empty), Ok((false, 1)));
    assert_eq!(authority(empty, g(4)), Ok((true, 4)));
    assert_eq!(authority(g(4), g(5)), Ok((true, 5)), "a is stale");
    assert_eq!(authority(g(6), g(5)), Ok((false, 6)), "b is stale");
    for (a, b) in [
        (empty, empty),
        (g(5), g(5)),
        (g(5), g(7)),
        ((3, 4, 5), empty),
        (empty, (2, 0, 0)),
    ] {
        assert_eq!(authority(a, b), Err(Error::Rejected), "{a:?} {b:?}");
    }
}

#[test]
fn bootstrap_record_is_valid_and_each_field_rule_refuses() {
    let r = record();
    assert!(record_ok(&r, 800));
    assert!(!record_ok(&r, -1), "cov_xid_b above N");
    // C5b asserts N < att_end − 64 (3.4: every segment is reserved before any burn into it).
    assert!(record_ok(&r, r.att_end - 65));
    assert!(!record_ok(&r, r.att_end - 64));
    assert!(!record_ok(&r, r.att_end + 5));
    let cases: [fn(&mut Record); 12] = [
        |r| r.seq = -1,
        |r| r.missed_seq = 1,
        |r| r.missed = -1,
        |r| r.clock_anomalies = -2,
        |r| r.cov_boot = vec![0; 15],
        |r| r.cov_xid_b = 7,
        |r| r.att_end = r.cov_xid_b - SEG,
        |r| r.hw[2] = r.cov[2] - 1,
        |r| r.hw[0] = r.cov[0] - 1,
        |r| r.exp_cov_t = 600_001,
        |r| r.exp_cov_t = 1_200_000,
        |r| r.marker = (6, 1),
    ];
    for (i, change) in cases.iter().enumerate() {
        let mut bad = record();
        change(&mut bad);
        assert!(!record_ok(&bad, 800), "case {i}");
    }
    let mut other_boot = record();
    other_boot.hw_boot = vec![1; 16];
    other_boot.hw[0] = 0;
    other_boot.cov[0] = 99;
    assert!(
        record_ok(&other_boot, 800),
        "E is not compared across boots"
    );
    let mut marker = record();
    for last_tables in [(4, 4), (5, 1), (5, 4)] {
        marker.marker = last_tables;
        assert!(record_ok(&marker, 800), "{last_tables:?}");
    }
    marker.marker = (0, 3);
    assert!(!record_ok(&marker, 800));
}

fn header_row(p: u32) -> MapRow {
    let h = Header {
        p,
        min_later: 352,
        max_residual: 252,
        pad: PAD_LEN,
    };
    (HEADER, 0, 0, 0, 0, 0, 0, 0, h.encode())
}

fn page_row(blk: i32) -> MapRow {
    let p = Page {
        blk: u32::try_from(blk).unwrap(),
        lower: 24,
        upper: 300,
        special: 8_192,
        version: 8_196,
        prune: 0,
        lps: vec![],
    };
    (PAGE, blk, 0, 0, 0, 0, 0, 0, p.encode())
}

fn map(p: u32) -> Vec<MapRow> {
    let mut rows = vec![header_row(p), page_row(300), page_row(301)];
    for i in 0..p {
        let id = i32::try_from(i).unwrap();
        rows.push((
            SLOT,
            id,
            FREE,
            i64::from(id),
            0,
            0,
            300 + id % 2,
            i16::try_from(1 + id / 2).unwrap(),
            vec![],
        ));
    }
    rows
}

#[test]
fn map_validation_accepts_the_bootstrap_map() {
    let p = u32::try_from(p_min().unwrap()).unwrap();
    let m = map_ok(&map(p), 5).unwrap();
    assert_eq!(m.header.p, p);
    assert_eq!(m.pages.len(), 2);
    assert_eq!(m.slots.len(), usize::try_from(p).unwrap());
}

#[test]
fn map_validation_refuses_each_structural_fault() {
    let p = u32::try_from(p_min().unwrap()).unwrap();
    assert!(map_ok(&map(p - 1), 5).is_err(), "P below P_min");
    let cases: [fn(&mut Vec<MapRow>); 9] = [
        |m| m.retain(|r| r.0 != HEADER),
        |m| m[0].8 = vec![],
        |m| m.retain(|r| r.0 != PAGE),
        |m| m.pop().map(|_| ()).unwrap_or(()),
        |m| m[5].3 = m[4].3,
        |m| m[5].2 = 7,
        |m| m[5].6 = 999,
        |m| m[5].4 = 1,
        |m| m.push((9, 0, 0, 0, 0, 0, 0, 0, vec![])),
    ];
    for (i, change) in cases.iter().enumerate() {
        let mut rows = map(p);
        change(&mut rows);
        assert!(map_ok(&rows, 5).is_err(), "case {i}");
    }
    let mut dup = map(p);
    let last = dup.len() - 1;
    dup[last].1 = 0;
    assert!(map_ok(&dup, 5).is_err(), "a slot listed twice");
    let mut shared = map(p);
    shared[4].7 = shared[3].7;
    shared[4].6 = shared[3].6;
    assert!(map_ok(&shared, 5).is_err(), "two slots at one ctid");
}

#[test]
fn active_and_retiring_states_are_well_formed() {
    use crate::round::worklist::SlotState;
    assert_eq!(slot_state(FREE, 3, 0, 0, 5), Some(SlotState::Free(3)));
    assert_eq!(
        slot_state(ACTIVE, 0, 4, 2_900, 5),
        Some(SlotState::Active((4, 2_900)))
    );
    assert_eq!(
        slot_state(RETIRING, 0, 0, 1, 5),
        Some(SlotState::Retiring((0, 1)))
    );
    assert_eq!(
        slot_state(ACTIVE, 0, 5, 1, 5),
        None,
        "class outside the menu"
    );
    assert_eq!(
        slot_state(ACTIVE, 0, 5, 1, 6),
        Some(SlotState::Active((5, 1))),
        "a labelled sixth class"
    );
    assert_eq!(slot_state(ACTIVE, 1, 0, 1, 5), None, "FIFO only for FREE");
    assert_eq!(slot_state(RETIRING, 0, 0, -1, 5), None);
    assert_eq!(slot_state(FREE, -1, 0, 0, 5), None);
    assert_eq!(slot_state(FREE, 0, 1, 0, 5), None);
    assert_eq!(slot_state(3, 0, 0, 0, 5), None, "no fourth state");
}

#[test]
fn slot_signature_lists_the_fixed_columns() {
    let s = slot_signature();
    assert!(s.starts_with("seq bigint p true,ordinal bigint p true,"));
    assert!(s.ends_with("queue bytea p true,chunk relay.chunk_t p true"));
}
