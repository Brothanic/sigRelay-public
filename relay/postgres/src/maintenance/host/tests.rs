use super::*;

#[test]
fn fix_e_boot_cache_retries_a_failed_load_and_keeps_success() {
    let cache = OnceLock::new();
    assert!(cached_boot(&cache, || Err(())).is_err());
    assert!(cached_boot(&cache, || Ok::<_, ()>([7; 16])).is_ok_and(|b| b == Boot([7; 16])));
    assert!(cached_boot(&cache, || Err(())).is_ok_and(|b| b == Boot([7; 16])));
}

#[test]
fn fix_e_clock_sample_rejects_three_torn_pairs() {
    use std::cell::Cell;

    let elapsed = Cell::new(0_i64);
    let read = sample(
        || {
            let previous = elapsed.get();
            elapsed.set(previous.saturating_add(600_000));
            Ok(previous)
        },
        || Ok(Boot([7; 16])),
        || Ok(100),
    );
    assert!(read.is_err());
    assert_eq!(elapsed.get(), 6 * 600_000);
}
