#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic marker fixtures and assertions"
)]
use super::*;

#[test]
fn decode_encode_round_trip_and_ranges() {
    assert_eq!(decode(0, 0).unwrap(), Marker::None);
    for t in 0..TABLES {
        for p in 1..=4u8 {
            let (mt, mp) = encode(t, p).unwrap();
            assert_eq!(decode(mt, mp).unwrap(), Marker::At { table: t, phase: p });
        }
        assert_eq!(encode(t, 5).unwrap(), (0, 0));
    }
    for (mt, mp) in [(0, 1), (1, 0), (1, 5), (6, 1), (-1, 2), (2, -1), (0, 5)] {
        assert_eq!(decode(mt, mp), Err(Fault::Marker), "({mt}, {mp})");
    }
    // The fifth table is in range, and table number six (index 5) is the first that does not exist.
    assert_eq!(decode(5, 1).unwrap(), Marker::At { table: 4, phase: 1 });
    assert_eq!(encode(4, 1).unwrap(), (5, 1));
    assert_eq!(encode(5, 1), Err(Fault::Marker));
    assert_eq!(encode(0, 0), Err(Fault::Marker));
    assert!(Fault::Marker.is_operator_state());
}

#[test]
fn resume_table() {
    // (marker, resume from, forced XIDs, authority, serving)
    let rows = [
        (Marker::None, None, Holder::Mutable, true),
        (
            Marker::At { table: 1, phase: 1 },
            Some((1, 2)),
            Holder::Mutable,
            false,
        ),
        (
            Marker::At { table: 1, phase: 2 },
            Some((1, 3)),
            Holder::Mutable,
            false,
        ),
        (
            Marker::At { table: 1, phase: 3 },
            Some((1, 4)),
            Holder::Holding,
            false,
        ),
        (
            Marker::At { table: 1, phase: 4 },
            Some((1, 5)),
            Holder::Mutable,
            true,
        ),
    ];
    for (m, from, holder, serve) in rows {
        assert_eq!(resume(m), from);
        assert_eq!(authority(m), holder);
        assert_eq!(serving_may_open(m), serve, "{m:?}");
        if let Some((_, first)) = from {
            assert_eq!(xids(first).unwrap(), u64::from(6 - first));
        }
    }
    assert_eq!(xids(1).unwrap(), 5);
    assert_eq!(xids(0), Err(Fault::Marker));
    assert_eq!(xids(6), Err(Fault::Marker));
    assert_eq!(effect(1).unwrap(), Effect::TruncateHolding);
    assert_eq!(effect(5).unwrap(), Effect::TruncateHolding);
    assert_eq!(effect(0), Err(Fault::Marker));
}

/// Model M and H as row sets. Crash after every phase commit; resume from the marker; serving writes into M only
/// while `serving_may_open`. The final M always equals the original rows plus every admitted serving write, and
/// serving never runs against an empty M.
#[test]
fn crash_after_every_phase_resumes_exactly() {
    fn run(
        m: &mut Vec<u32>,
        h: &mut Vec<u32>,
        table: usize,
        from: u8,
        crash_after: Option<u8>,
    ) -> Marker {
        for phase in from..=5 {
            match effect(phase).unwrap() {
                Effect::TruncateHolding => h.clear(),
                Effect::CopyToHolding => {
                    assert!(
                        h.is_empty(),
                        "phase 2 fills the holding table that phase 1 emptied"
                    );
                    *h = m.clone();
                }
                Effect::TruncateMutable => m.clear(),
                Effect::CopyToMutable => {
                    assert!(m.is_empty());
                    *m = h.clone();
                }
            }
            let (mt, mp) = encode(table, phase).unwrap();
            let marker = decode(mt, mp).unwrap();
            if crash_after == Some(phase) {
                return marker;
            }
        }
        Marker::None
    }
    for crash in 1..=5u8 {
        let mut m = vec![1, 2, 3];
        let mut h = Vec::new();
        let marker = run(&mut m, &mut h, 2, 1, Some(crash));
        let mut expected = vec![1, 2, 3];
        // Between the crash and the resume (after R5 in production), serving writes only if permitted.
        if serving_may_open(marker) {
            assert!(!m.is_empty(), "serving never sees an empty M");
            m.push(99);
            expected.push(99);
        }
        if let Some((table, first)) = resume(marker) {
            assert_eq!(table, 2);
            assert_eq!(run(&mut m, &mut h, table, first, None), Marker::None);
        }
        assert_eq!(m, expected, "crash after phase {crash}");
        assert!(h.is_empty());
    }
}

/// Why phase 2 keeps serving closed: a write into M after phase 2 would be lost by the resumed phases 3-4.
#[test]
fn serving_write_after_phase_two_would_be_lost() {
    let mut m = vec![1u32];
    let h = m.clone(); // phase 2 committed: H equals M
    m.push(2); // a hypothetical serving write
    m.clear(); // resumed phase 3
    m.clone_from(&h); // phase 4
    assert_eq!(m, vec![1]);
    assert!(!serving_may_open(Marker::At { table: 0, phase: 2 }));
}
