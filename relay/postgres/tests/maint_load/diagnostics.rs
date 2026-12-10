//! Fixed-label failure diagnostics. Never print SQL text, envelopes or wire replies.
use sigrelay_relay_interface::Error;
use sigrelay_relay_postgres::{
    maintenance::Maintenance,
    observations::{self, Event},
};

#[track_caller]
pub fn relay<T>(phase: &str, result: Result<T, Error>) -> T {
    result.unwrap_or_else(|error| {
        eprintln!("C9 refusal phase={phase} block_index=none error={error:?}");
        panic!("C9 relay operation refused");
    })
}

#[track_caller]
pub fn sql<T>(phase: &str, result: Result<T, postgres::Error>) -> T {
    result.unwrap_or_else(|error| {
        let class = error
            .code()
            .map_or("connection_or_client", |code| code.code());
        eprintln!("C9 refusal phase={phase} block_index=none sqlstate={class}");
        panic!("C9 fixture SQL failed");
    })
}

/// Finish the trace and print every failed block before checking the operation outcome.
/// Some startup and cut/sweep checks have no positioned block index.
pub fn finish(
    phase: &str,
    m: &Maintenance,
    result: Result<(), Error>,
) -> (Result<(), Error>, Vec<Event>) {
    let (events, lost) = observations::finish();
    for event in &events {
        if let Event::BlockRefused(index, error, offence) = event {
            eprintln!(
                "C9 refusal phase={phase} block_index={index:?} error={error:?} backend_offence={offence:?}"
            );
        }
    }
    if let Err(error) = result {
        eprintln!(
            "C9 refusal phase={phase} block_index=none failed_step={:?} operator={:?} error={error:?}",
            m.failed_step(),
            m.operator_state()
        );
    }
    if lost != 0 {
        eprintln!(
            "C9 refusal phase={phase} block_index=none error=observation_overflow lost={lost}"
        );
    }
    assert_eq!(lost, 0, "numeric observation buffer overflow");
    (result, events)
}

pub fn binding(phase: &str, m: &Maintenance, result: Result<(), Error>) -> Vec<Event> {
    let (result, events) = finish(phase, m, result);
    relay(phase, result);
    check_blocks(phase, &events);
    healthy(phase, m);
    events
}

pub fn check_blocks(phase: &str, events: &[Event]) {
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::BlockRefused(..))),
        "a block was refused during {phase}"
    );
}

pub fn healthy(phase: &str, m: &Maintenance) {
    let stats = m.pool_stats();
    let gate = m.gate().stats();
    let workers = m.worker_refused_blocks();
    if !m.healthy()
        || stats.capacity_alarms != 0
        || stats.fetch_alarms != 0
        || stats.dirty_epilogues != 0
        || stats.xid_failures != 0
        || gate.refusals != 0
        || gate.permit_refusals != 0
        || workers != 0
    {
        eprintln!(
            "C9 refusal phase={phase} block_index=none error=health_check_failed operator={:?} failed_step={:?} pool_stats={stats:?} gate={gate:?} worker_refusals={workers}",
            m.operator_state(),
            m.failed_step()
        );
        panic!("C9 health criterion failed");
    }
}
