//! The pool-maintenance cadence check (META042 C5a, catalog design 6.3), which replaces today's rewrite-cycle
//! assertion: every mutable table's phase-marker rebuild completes within the round bound that replaces
//! `REWRITE_BOUND` (including the interval across the restart), the map pair and the record pair are rebuilt in every
//! round, and the counters for moves, expiry canonicalizations, rounds and raw L checks are collected.
use sigrelay_relay_postgres::{
    maintenance::{Maintenance, PoolStats},
    REWRITE,
};
use std::time::Instant;
pub struct Cadence {
    last: [Option<Instant>; REWRITE.len()],
    stats: PoolStats,
    /// Completed mutable rebuild intervals checked against the bound.
    pub rebuilds: u32,
    pub expiries: u64,
    pub moves: u64,
    pub rounds: u64,
    pub layout_checks: u64,
}
impl Cadence {
    pub fn new(m: &Maintenance) -> Self {
        let last = m.round_completions();
        assert!(last.iter().all(Option::is_some), "startup rebuild missing");
        Self {
            last,
            stats: m.pool_stats(),
            rebuilds: 0,
            expiries: 0,
            moves: 0,
            rounds: 0,
            layout_checks: 0,
        }
    }
    pub fn check(&mut self, m: &Maintenance) {
        let stats = m.pool_stats();
        let rounds = stats.rounds - self.stats.rounds;
        assert!(
            stats.record_rebuilds - self.stats.record_rebuilds >= rounds,
            "a round without its record-pair rebuild"
        );
        assert!(
            stats.map_rebuilds - self.stats.map_rebuilds >= rounds,
            "a round without its map-pair rebuild"
        );
        self.expiries += stats.expired - self.stats.expired;
        self.moves += stats.moves - self.stats.moves;
        self.rounds += rounds;
        self.layout_checks += stats.raw_checks - self.stats.raw_checks;
        self.stats = stats;
        let bound = m.round_bound();
        for (i, next) in m.round_completions().into_iter().enumerate() {
            let next = next.expect("rebuild completion missing");
            let previous = self.last[i].expect("startup completion missing");
            if next > previous {
                let interval = next.duration_since(previous);
                assert!(interval <= bound, "round rebuild bound exceeded");
                println!(
                    "u6_event rebuild relation={} interval_ms={}",
                    i,
                    interval.as_millis()
                );
                self.last[i] = Some(next);
                self.rebuilds += 1;
            } else {
                assert!(
                    previous.elapsed() < bound,
                    "host tick gap exceeded the round bound"
                );
            }
        }
    }
}
