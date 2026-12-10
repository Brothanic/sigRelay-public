//! Tests and bounds for exact test-hook observations of gate pauses and reader waits.
use sigrelay_relay_postgres::gate::{Gate, TIMES};
use std::time::Duration;

/// Catalog design §5.4 bounds block-pause p99 by B_wait minus one second.
/// C9 applies the same bound to both p99 and maximum observed reader hold wait.
pub fn pause_limit_us() -> u128 {
    (TIMES.wait - Duration::from_secs(1)).as_micros()
}

#[test]
fn observations_distinguish_waiting_from_uncontended_readers() {
    use sigrelay_relay_postgres::observations::{self, Event};
    use std::time::Instant;

    let gate = Gate::new(TIMES);
    gate.open(1);
    observations::start(1);
    drop(gate.read().unwrap());
    assert_eq!(observations::finish(), (vec![], 0));

    let mut hold = gate.request().unwrap();
    assert!(hold.drain(Duration::from_secs(1)));
    std::thread::scope(|scope| {
        let reader = scope.spawn(|| {
            observations::start(1);
            drop(gate.read().unwrap());
            observations::finish()
        });
        let until = Instant::now() + Duration::from_secs(2);
        while gate.stats().waiting == 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        let waited = gate.stats().waiting > 0;
        hold.finish(None);
        let (events, lost) = reader.join().unwrap();
        assert!(waited, "reader reached the hold");
        assert_eq!(lost, 0);
        assert!(matches!(events.as_slice(), [Event::ReadHoldWait(_)]));
    });
}

#[test]
fn complete_pause_includes_drain_and_gap_records_counter_use() {
    use sigrelay_relay_postgres::observations::{self, Event};
    use std::time::Duration;
    let gate = Gate::new(sigrelay_relay_postgres::gate::TIMES);
    gate.open(1);
    gate.set_gap(100);
    let mut reader = gate.read().unwrap();
    reader.take(3).unwrap();
    observations::start(32);
    std::thread::scope(|scope| {
        scope.spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            drop(reader);
        });
        let mut hold = gate.request().unwrap();
        assert!(hold.drain(Duration::from_secs(1)));
        std::thread::sleep(Duration::from_millis(10));
        hold.finish(Some(200));
    });
    let (events, lost) = observations::finish();
    assert_eq!(lost, 0);
    assert!(events.contains(&Event::Gap(Some(100), 3)));
    assert!(events
        .iter()
        .any(|event| matches!(event, Event::Pause(us) if *us >= 30_000)));
}

#[test]
fn numeric_buffer_overflow_is_reported() {
    use sigrelay_relay_postgres::observations;
    observations::start(1);
    let gate = Gate::new(sigrelay_relay_postgres::gate::TIMES);
    gate.set_gap(100);
    gate.cap_gap(10);
    let (events, lost) = observations::finish();
    assert_eq!(events.len(), 1);
    assert_eq!(lost, 1);
}
