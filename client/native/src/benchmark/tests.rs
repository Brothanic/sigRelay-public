#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "bounded synthetic workload fixtures"
)]
use super::*;
use crate::host::{Event, EventKind, Outcome};
use sigrelay_bridge::host::EVENT_VERSION;
use std::sync::{Arc, Mutex};
struct Fake {
    totals: [u64; 5],
    event: Option<Zeroizing<Vec<u8>>>,
    sent: Arc<Mutex<Vec<String>>>,
    admitted: bool,
}
impl Fake {
    fn count_receive(&mut self, event: &[u8]) -> Result<(), E> {
        if number(event, 0, 2)? != u64::from(EVENT_VERSION) {
            return Err(E::Rejected);
        }
        let kind = number(event, 2, 2)?;
        if kind == 3 || kind == 4 {
            let index = match number(event, 4, 4)? {
                6 => 0,
                7 => 1,
                8 => 2,
                9 => 3,
                5 => 4,
                _ => return Err(E::Rejected),
            };
            let count = self.totals.get_mut(index).ok_or(E::InternalFailure)?;
            *count = count.checked_add(1).ok_or(E::Unavailable)?;
        }
        Ok(())
    }
}
impl Observed for Fake {
    fn receive_totals(&self) -> [u64; 5] {
        self.totals
    }
}
impl Host for Fake {
    fn execute(&mut self, c: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        if let Command::Send(text) = c {
            self.sent.lock().unwrap().push(text.to_owned());
            Event::simple(
                EventKind::Send,
                if self.admitted {
                    Outcome::Admitted
                } else {
                    Outcome::Pending
                },
            )
            .encode()
        } else {
            let event = self
                .event
                .take()
                .unwrap_or(Event::simple(EventKind::Idle, Outcome::None).encode()?);
            if matches!(c, Command::Fetch | Command::Next) {
                self.count_receive(&event)?;
            }
            Ok(event)
        }
    }
    fn close(&mut self) {}
}
fn event(text: &str) -> Zeroizing<Vec<u8>> {
    let mut e = Event::simple(EventKind::Message, Outcome::Processed);
    e.text = Zeroizing::new(text.as_bytes().to_vec());
    e.encode().unwrap()
}
fn phone(text: &str) -> (Phone<Fake>, Arc<Mutex<Vec<String>>>) {
    let sent = Arc::new(Mutex::new(Vec::new()));
    (
        Phone::new(
            Fake {
                totals: [0; 5],
                event: Some(event(text)),
                sent: sent.clone(),
                admitted: true,
            },
            42,
        ),
        sent,
    )
}
#[test]
fn foreground_committed_receive_echoes_once_and_history_never_echoes() {
    let text = format!("{PREFIX} probe {} 0", "ab".repeat(16));
    let (mut p, sent) = phone(&text);
    p.execute(Command::History(0)).unwrap();
    assert!(sent.lock().unwrap().is_empty());
    p.host.event = Some(event(&text));
    p.execute(Command::Fetch).unwrap();
    assert!(sent.lock().unwrap().len() == 1);
    assert!(p.stats.receive == [1, 0, 0, 0, 0]);
    p.host.event = Some(
        Event::simple(EventKind::Receive, Outcome::Duplicate)
            .encode()
            .unwrap(),
    );
    p.execute(Command::Next).unwrap();
    assert!(sent.lock().unwrap().len() == 1);
    assert!(p.stats.receive == [1, 1, 0, 0, 0]);
}
#[test]
fn foreign_token_out_of_order_and_unknown_admission_stop_without_retry() {
    let valid = format!("{PREFIX} probe {} 0", "ab".repeat(16));
    for bad in [
        format!("{PREFIX} probe {} 2", "ab".repeat(16)),
        format!("{PREFIX} probe {} 1", "cd".repeat(16)),
    ] {
        let (mut p, sent) = phone(&valid);
        p.execute(Command::Fetch).unwrap();
        p.host.event = Some(event(&bad));
        assert!(p.execute(Command::Fetch).is_err());
        assert!(sent.lock().unwrap().len() == 1);
    }
    let (mut p, sent) = phone(&valid);
    p.host.admitted = false;
    assert!(p.execute(Command::Fetch).is_err());
    p.host.event = Some(event(&valid));
    assert!(p.execute(Command::Fetch).is_err());
    assert!(sent.lock().unwrap().len() == 1);
    assert!(p.stats.submit == [1, 0, 1]);
}
#[test]
fn serial_rounds_exclude_warmup_and_report_only_aggregates() {
    let token = "ab".repeat(16);
    let (mut p, sent) = phone("ordinary manual text");
    p.execute(Command::Fetch).unwrap();
    for i in 0..23 {
        p.host.event = Some(event(&format!("{PREFIX} probe {token} {i}")));
        p.execute(Command::Fetch).unwrap();
    }
    assert!(p.stats.submit_us.len() == 20);
    p.host.event = Some(event(&format!("{PREFIX} report {token} 23")));
    p.execute(Command::Fetch).unwrap();
    assert!(sent.lock().unwrap().len() == 24);
    let values = p.stats.values();
    assert!(values.len() == 24 && values[0] == 25 && values[8] == 20);
    for outcome in [Outcome::Conflict, Outcome::Expired, Outcome::Rejected] {
        p.host.event = Some(Event::simple(EventKind::Receive, outcome).encode().unwrap());
        p.execute(Command::Next).unwrap();
    }
    assert!(p.stats.receive == [25, 0, 1, 1, 1]);
}
#[test]
fn nearest_rank_summary_and_empty_are_explicit() {
    assert!(summary(&[]) == [0; 5]);
    assert!(summary(&[1, 9]) == [2, 1, 5, 9, 9]);
    assert!(summary(&(1..=20).collect::<Vec<_>>()) == [20, 1, 10, 19, 20]);
}

#[test]
fn unknown_timed_submit_is_separate_from_admitted_samples_and_never_retried() {
    let token = "ab".repeat(16);
    let (mut p, sent) = phone("ordinary manual text");
    for i in 0..3 {
        p.host.event = Some(event(&format!("{PREFIX} probe {token} {i}")));
        p.execute(Command::Fetch).unwrap();
    }
    p.host.admitted = false;
    p.host.event = Some(event(&format!("{PREFIX} probe {token} 3")));
    assert!(p.execute(Command::Fetch).is_err());
    assert!(p.stats.submit_us.is_empty() && p.stats.unknown_submit_us.len() == 1);
    assert!(sent.lock().unwrap().len() == 4);
}

struct CounterFailure(u64);
impl Observed for CounterFailure {
    fn receive_totals(&self) -> [u64; 5] {
        [self.0; 5]
    }
    fn login_failure_stage(&self) -> Option<u32> {
        Some(4)
    }
}
impl Host for CounterFailure {
    fn execute(&mut self, _: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        self.0 = 0;
        Err(E::Rejected)
    }
    fn close(&mut self) {}
}
#[test]
fn wrapper_counter_failure_does_not_reuse_a_native_stage() {
    let mut phone = Phone::new(CounterFailure(1), 0);
    assert!(matches!(phone.execute(Command::Login), Err(E::Unavailable)));
    assert_eq!(phone.login_failure_stage(), None);
    assert!(phone.stats.login_us.is_empty());
}
