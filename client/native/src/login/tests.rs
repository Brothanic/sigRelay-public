#![allow(clippy::unwrap_used, reason = "fixed public clock values")]
use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

#[test]
fn continuous_budget_boundary_sleep_rollback_and_new_attempt() {
    static NOW: AtomicU64 = AtomicU64::new(10_000_000_000);
    let clock = || Ok(NOW.load(Ordering::SeqCst));
    let budget = AttemptBudget::with_clock(clock).unwrap();
    NOW.store(69_999_999_999, Ordering::SeqCst);
    assert!(budget.elapsed_ms().unwrap() == 59_999);
    // A fake suspend advances the continuous source even without active execution.
    NOW.store(70_000_000_000, Ordering::SeqCst);
    assert!(matches!(budget.elapsed_ms(), Err(Error::Rejected)));
    NOW.store(9_999_999_999, Ordering::SeqCst);
    assert!(matches!(budget.elapsed_ms(), Err(Error::Unavailable)));
    NOW.store(100_000_000_000, Ordering::SeqCst);
    let replacement = AttemptBudget::with_clock(clock).unwrap();
    assert!(replacement.elapsed_ms().unwrap() == 0);
    assert!(budget.elapsed_ms().is_err());
}

#[test]
fn late_response_and_clock_failure_never_accept_locally() {
    static NOW: AtomicU64 = AtomicU64::new(0);
    struct LateResponse;
    impl LoginEmitter for LateResponse {
        fn login(&mut self, _: &[u8]) -> Result<(), Error> {
            NOW.store(60_000_000_000, Ordering::SeqCst);
            Ok(())
        }
    }
    let attempt = LoginAttempt {
        proof: Zeroizing::new(Vec::new()),
        budget: AttemptBudget::with_clock(|| Ok(NOW.load(Ordering::SeqCst))).unwrap(),
    };
    let mut stage = 6;
    assert!(attempt
        .submit_observed(&mut LateResponse, |s| stage = s)
        .is_err());
    assert!(stage == 10);
    assert!(AttemptBudget::with_clock(|| Err(Error::Unavailable)).is_err());
}

#[test]
fn platform_continuous_source_is_available_and_nondecreasing() {
    let first = crate::login_clock::now().unwrap();
    let next = crate::login_clock::now().unwrap();
    assert!(next >= first);
}
