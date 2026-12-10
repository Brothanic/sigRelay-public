use super::*;

#[test]
fn failed_login_reports_the_executed_stage_and_clears_authority() {
    for expected in [1, 2, 3, 6] {
        let mut h = login_host(if expected == 6 { [9; 32] } else { [8; 32] });
        h.port.connect_fault = expected == 1;
        h.port.exporter_fault = expected == 3;
        if expected == 2 {
            h.port.fault = Some(sigrelay_relay_interface::Error::Rejected);
        }
        assert!(h.execute(Command::Login).is_err());
        assert_eq!(h.login_stage, expected);
        assert!(!h.authenticated && h.port.disconnected);
    }
}

#[test]
fn proof_preparation_failure_is_distinct_from_opening_the_challenge() {
    let mut h = login_host([8; 32]);
    h.config.identity.signer = LoginSigner::generate().unwrap();
    assert!(h.execute(Command::Login).is_err());
    assert_eq!(h.login_stage, 5);
}

struct ReadFault {
    inner: sigrelay_store::InMemory,
    fail: Arc<std::sync::atomic::AtomicBool>,
}
impl Store for ReadFault {
    fn load(&self) -> Result<sigrelay_store::Snapshot, sigrelay_store::Error> {
        if self.fail.load(std::sync::atomic::Ordering::SeqCst) {
            Err(sigrelay_store::Error::Unavailable)
        } else {
            self.inner.load()
        }
    }
    fn commit(
        &mut self,
        rev: u64,
        next: sigrelay_store::Snapshot,
    ) -> Result<u64, sigrelay_store::Error> {
        self.inner.commit(rev, next)
    }
}
#[test]
fn local_read_failure_after_relay_acceptance_is_distinct() {
    for direct in [true, false] {
        let fail = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut h = login_host_store([8; 32], |inner| ReadFault {
            inner,
            fail: fail.clone(),
        });
        fail.store(true, std::sync::atomic::Ordering::SeqCst);
        if direct {
            assert!(h.login().is_err());
            assert!(h.port.accepted); // relay accepted before the failing read
            h.clear();
        } else {
            assert!(h.execute(Command::Login).is_err());
        }
        assert_eq!(h.login_stage, 7);
        assert!(!h.authenticated && h.port.disconnected);
    }
}

#[test]
fn network_app_native_and_phone_failures_stay_errors() {
    use crate::benchmark::{Observed, Phone};
    let mut h = login_host([8; 32]);
    h.port.connect_fault = true;
    assert!(matches!(h.execute(Command::Login), Err(E::Disconnected)));
    assert_eq!(h.login_failure_stage(), Some(1));
    let mut phone = Phone::new(h, 0);
    assert!(matches!(
        phone.execute(Command::Login),
        Err(E::Disconnected)
    ));
    assert_eq!(phone.login_failure_stage(), Some(1));
    assert!(phone.execute(Command::Status).is_ok());
    assert_eq!(phone.login_failure_stage(), None);
}

#[test]
fn busy_login_and_clock_failures_are_not_relay_refusals() {
    use crate::benchmark::Observed;
    let mut h = login_host([8; 32]);
    h.execute(Command::Login).unwrap();
    h.execute(Command::Subscribe).unwrap();
    assert!(matches!(h.execute(Command::Login), Err(E::Busy)));
    assert_eq!(h.login_failure_stage(), Some(8));
    assert!(h.authenticated && !h.port.disconnected);
    h.close();
    assert_eq!(h.login_failure_stage(), None);
    let mut h = login_host([8; 32]);
    h.login_clock = || Err(crate::Error::Unavailable);
    assert!(matches!(h.execute(Command::Login), Err(E::Unavailable)));
    assert_eq!(h.login_failure_stage(), Some(9));
    assert!(!h.authenticated && h.port.disconnected);
}

#[test]
fn submit_clock_and_local_expiry_are_distinct_from_submission() {
    use crate::benchmark::Observed;
    use std::sync::atomic::{AtomicU64, Ordering};
    static CLOCK_CALLS: AtomicU64 = AtomicU64::new(0);
    for expired in [false, true] {
        let mut h = login_host([8; 32]);
        CLOCK_CALLS.store(0, Ordering::SeqCst);
        h.login_clock = if expired {
            || {
                Ok(if CLOCK_CALLS.fetch_add(1, Ordering::SeqCst) < 4 {
                    0
                } else {
                    60_000_000_000
                })
            }
        } else {
            || {
                if CLOCK_CALLS.fetch_add(1, Ordering::SeqCst) < 4 {
                    Ok(0)
                } else {
                    Err(crate::Error::Unavailable)
                }
            }
        };
        assert!(h.execute(Command::Login).is_err());
        assert_eq!(h.login_failure_stage(), Some(if expired { 10 } else { 9 }));
        assert!(!h.authenticated && h.port.disconnected);
    }
}
