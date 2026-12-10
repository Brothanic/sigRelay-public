//! C9 binding maintenance-load harness; see maint_load/README.md for measurement scope.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "bounded synthetic load fixture and assertions"
)]
#[path = "maint_load/diagnostics.rs"]
mod diagnostics;
#[path = "maint_load/fixture.rs"]
mod fixture;
#[path = "maint_load/load.rs"]
mod load;
#[path = "maint_load/physical.rs"]
mod physical;
#[allow(
    dead_code,
    reason = "shared cluster support exposes helpers for other test binaries"
)]
mod support;
#[path = "maint_load/timing.rs"]
mod timing;

fn percentile(values: &mut [u128], percent: usize) -> u128 {
    assert!(!values.is_empty());
    values.sort_unstable();
    values[(values.len() * percent).div_ceil(100).saturating_sub(1)]
}

#[test]
fn percentiles_use_nearest_rank() {
    assert_eq!(percentile(&mut [9, 1, 7, 3], 50), 3);
    assert_eq!(percentile(&mut [9, 1, 7, 3], 99), 9);
}

#[test]
#[ignore = "binding C9 load obligation; timing qualification requires an exclusive heavy slot"]
fn postgres_maint_load() {
    physical::run();
    load::run(true);
}

#[test]
#[ignore = "local smoke only; the binding Long item selects postgres_maint_load exactly"]
fn small_maint_load_smoke() {
    load::run(false);
}
