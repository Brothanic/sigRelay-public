//! MD4: a crash while a mutable rebuild holds the enrollment and grant IDs in the holding table. After phase 2 both
//! tables hold them; after phase 3 the holding table has the only copy. Recovery must give every device and grant
//! the same ID, or live sessions lose their authority. These tests fail if a copy does not carry the last column
//! (`sql::phase_copy`, relay/postgres/src/sql/build.rs, and the holding tables in pool-later.sql), or if the resume
//! skips the copy back (`marker::resume`, relay/postgres/src/round/marker.rs).
use super::*;

type Rows = Vec<(Vec<u8>, Vec<u8>, Vec<u8>)>;

/// Every enrollment and every grant, with its key, in the live (`relay.`) or holding (`relay_maint.h_`) tables.
fn identities(h: &H, tables: &str) -> [Rows; 2] {
    let mut sql = h.c.sql("postgres");
    [
        format!("SELECT device,account,enrollment FROM {tables}devices ORDER BY 1"),
        format!("SELECT device,queue,grant_id FROM {tables}entitlements ORDER BY 1,2"),
    ]
    .map(|query| {
        let rows = sql.query(&query, &[]).unwrap();
        rows.iter()
            .map(|r| (r.get(0), r.get(1), r.get(2)))
            .collect()
    })
}

/// Crash at `point` (marker `marker`), recover from the phase `next`, and compare.
fn crash_between_the_copies(point: &'static str, marker: (i16, i16), next: &'static str) {
    const LIVE: &str = "relay.";
    const HOLDING: &str = "relay_maint.h_";
    let mut h = H::new(Config::default(), 2, DAY);
    let queue = id(2, 0);
    let device = Device {
        device: [92; 32],
        account: id(3, 0),
        generation: 2,
        enrolled_after: 0,
    };
    // The provisioned fixture devices share a fixed enrollment; this one gets fresh random IDs.
    h.owner.as_mut().unwrap().enroll(queue, &device).unwrap();
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    let principal = s
        .bind_enrollment(Principal {
            account: device.account,
            device: device.device,
            generation: device.generation,
            enrollment: [0; 16],
        })
        .unwrap();
    let read = Read {
        principal,
        queue,
        after: 0,
        limit: 64,
    };
    let mut grant = None;
    assert_eq!(s.read_page(read, &mut grant).unwrap().len(), 3);
    let before = identities(&h, LIVE);
    assert!(before[0].iter().all(|r| r.2.len() == 16));
    assert!(before[1].iter().all(|r| r.2.len() == 16));

    // Control: a round that nothing interrupts keeps the IDs.
    h.set_clock(T0 + W as u64);
    h.tick().unwrap();
    assert!(identities(&h, LIVE) == before, "uninterrupted rebuild");
    assert_eq!(s.check_page_authority(read, grant, None), Ok(()));

    h.set_clock(T0 + 2 * W as u64);
    let w = arm(&h, point);
    assert!(h.tick().is_err(), "the crashed round failed");
    crash::set_hook(None);
    assert!(w.fired.get(), "crash point {point} not reached");
    assert!(!h.m.gate().is_open());
    drop(s);
    h.owner = None;
    h.c.control("restart");
    assert_eq!(durable(&h).marker, marker);
    // Devices are table 1 and entitlements table 3 of the marker; after phase 3 only the holding copy is left.
    let table = usize::from(marker.0 == 3);
    let live = identities(&h, LIVE);
    assert!(identities(&h, HOLDING)[table] == before[table]);
    if marker.1 == 3 {
        assert!(live[table].is_empty());
    } else {
        assert!(live[table] == before[table]);
    }

    let w = recover(&mut h);
    assert_eq!(mutable_points(&w)[0], next);
    assert!(identities(&h, LIVE) == before, "recovered rebuild");
    assert!(identities(&h, HOLDING).iter().all(Vec::is_empty));
    // The IDs a session pinned before the crash still authorize it.
    let mut s = h.serving();
    assert!(s.bind_enrollment(principal).unwrap() == principal);
    assert_eq!(s.check_page_authority(read, grant, None), Ok(()));
    assert_eq!(s.read_page(read, &mut grant).unwrap().len(), 3);

    // Control: a new enrollment at the same queue does change the IDs, and the old ones are refused.
    let mut control =
        h.c.attached_control(&h.m, "postgres", support::fixed())
            .unwrap();
    control.device_removed(device.device).unwrap();
    let again = Device {
        enrolled_after: 1,
        ..device
    };
    control.enroll(queue, &again).unwrap();
    let after = identities(&h, LIVE);
    assert!(after[0] != before[0] && after[1] != before[1]);
    assert!(s.bind_enrollment(principal).unwrap() != principal);
    assert_eq!(
        s.check_page_authority(read, grant, None),
        Err(Error::Rejected)
    );
}

#[test]
fn devices_after_phase_2_keep_their_enrollments() {
    crash_between_the_copies("mutable.devices.phase2", (1, 2), "mutable.devices.phase3");
}

#[test]
fn devices_after_phase_3_keep_their_enrollments() {
    crash_between_the_copies("mutable.devices.phase3", (1, 3), "mutable.devices.phase4");
}

#[test]
fn entitlements_after_phase_2_keep_their_grants() {
    crash_between_the_copies(
        "mutable.entitlements.phase2",
        (3, 2),
        "mutable.entitlements.phase3",
    );
}

#[test]
fn entitlements_after_phase_3_keep_their_grants() {
    crash_between_the_copies(
        "mutable.entitlements.phase3",
        (3, 3),
        "mutable.entitlements.phase4",
    );
}
