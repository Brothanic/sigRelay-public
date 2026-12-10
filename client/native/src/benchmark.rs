//! Release-excluded U10 workload: ordinary synthetic text, never a wire schema.
//! Correlation and raw monotonic samples stay in bounded endpoint memory.
use sigrelay_bridge::{
    host::{Command, Host},
    AbiStatus as E,
};
use std::time::Instant;
use zeroize::Zeroizing;
pub const PREFIX: &str = "u10-benchmark-v1";
pub const ROUNDS: usize = 23;
pub const REPORT_VALUES: usize = 5 + 3 + 5 + 5 + 1 + 5;

/// Numeric fixture counters originate at native receive commit, not event/UI drain.
pub trait Observed: Host {
    fn receive_totals(&self) -> [u64; 5];
    /// Only the immediately preceding failed native Login may supply a stage.
    fn login_failure_stage(&self) -> Option<u32> {
        None
    }
}
pub fn counts_since(after: [u64; 5], before: [u64; 5]) -> Result<[u64; 5], E> {
    let mut out = [0; 5];
    for ((value, after), before) in out.iter_mut().zip(after).zip(before) {
        *value = after.checked_sub(before).ok_or(E::Unavailable)?;
    }
    Ok(out)
}

#[derive(Default)]
pub struct Stats {
    pub receive: [u64; 5], // committed, duplicate, conflict, expired, rejected
    pub submit: [u64; 3],  // attempted, admitted, unknown/rejected
    pub submit_us: Vec<u64>,
    pub unknown_submit_us: Vec<u64>,
    pub login_us: Vec<u64>,
    pub open_us: u64,
}
pub fn micros(start: Instant) -> Result<u64, E> {
    u64::try_from(start.elapsed().as_micros()).map_err(|_| E::Unavailable)
}
pub fn number(b: &[u8], at: usize, n: usize) -> Result<u64, E> {
    let end = at.checked_add(n).ok_or(E::Rejected)?;
    let mut out = [0; 8];
    out.get_mut(..n)
        .ok_or(E::Rejected)?
        .copy_from_slice(b.get(at..end).ok_or(E::Rejected)?);
    Ok(u64::from_le_bytes(out))
}
pub fn summary(samples: &[u64]) -> [u64; 5] {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    if n == 0 {
        return [0; 5];
    }
    // Nearest-rank p95; conventional midpoint median rounded down to us.
    let rank = |percent: usize| n.saturating_mul(percent).div_ceil(100).saturating_sub(1);
    let high = sorted.get(n / 2).copied().unwrap_or(0);
    let median = if n.is_multiple_of(2) {
        let low = sorted.get((n / 2).saturating_sub(1)).copied().unwrap_or(0);
        low.saturating_add(high.saturating_sub(low) / 2)
    } else {
        high
    };
    [
        u64::try_from(n).unwrap_or(u64::MAX),
        sorted.first().copied().unwrap_or(0),
        median,
        sorted.get(rank(95)).copied().unwrap_or(0),
        sorted.last().copied().unwrap_or(0),
    ]
}
impl Stats {
    pub fn attempt(&mut self) -> Result<(), E> {
        self.count_submit(0)
    }
    pub fn settle(&mut self, result: &Result<Zeroizing<Vec<u8>>, E>) -> Result<bool, E> {
        let admitted = result
            .as_ref()
            .is_ok_and(|event| number(event, 4, 4).ok() == Some(2));
        self.count_submit(if admitted { 1 } else { 2 })?;
        Ok(admitted)
    }
    fn count_submit(&mut self, slot: usize) -> Result<(), E> {
        let count = self.submit.get_mut(slot).ok_or(E::InternalFailure)?;
        *count = count.checked_add(1).ok_or(E::Unavailable)?;
        Ok(())
    }
    pub fn sample(&mut self, admitted: bool, duration: u64) {
        if admitted && self.submit_us.len() < 20 {
            self.submit_us.push(duration);
        }
        if !admitted && self.unknown_submit_us.is_empty() {
            self.unknown_submit_us.push(duration);
        }
    }
    pub fn values(&self) -> Vec<u64> {
        let mut out = Vec::with_capacity(REPORT_VALUES);
        out.extend(self.receive);
        out.extend(self.submit);
        out.extend(summary(&self.submit_us));
        out.extend(summary(&self.login_us));
        out.push(self.open_us);
        out.extend(summary(&self.unknown_submit_us));
        out
    }
}
/// Used only by the network-profile app. No timer/background worker is created:
/// the app's existing serialized foreground Fetch/Next calls drive the echo.
pub struct Phone<H> {
    login_failure: Option<u32>,
    baseline: [u64; 5],
    host: H,
    stats: Stats,
    token: Option<String>,
    next: usize,
    failed: bool,
}
impl<H: Observed> Phone<H> {
    pub fn new(host: H, open_us: u64) -> Self {
        Self {
            login_failure: None,
            baseline: host.receive_totals(),
            host,
            stats: Stats {
                open_us,
                ..Stats::default()
            },
            token: None,
            next: 0,
            failed: false,
        }
    }
    fn echo(&mut self, event: &[u8]) -> Result<(), E> {
        if number(event, 2, 2)? != 3 {
            return Ok(());
        }
        let text =
            std::str::from_utf8(event.get(64..).ok_or(E::Rejected)?).map_err(|_| E::Rejected)?;
        if !text.starts_with(PREFIX) {
            return Ok(());
        }
        if self.failed || text.len() > 128 {
            return Err(E::Rejected);
        }
        let fields: Vec<_> = text.split(' ').collect();
        if fields.len() != 4 || fields.first().copied() != Some(PREFIX) {
            return Err(E::Rejected);
        }
        let token = *fields.get(2).ok_or(E::Rejected)?;
        if token.len() != 32 || !token.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(E::Rejected);
        }
        if self.token.as_deref().is_some_and(|t| t != token) {
            return Err(E::Rejected);
        }
        let op = fields.get(1).copied().ok_or(E::Rejected)?;
        let index = fields
            .get(3)
            .ok_or(E::Rejected)?
            .parse::<usize>()
            .map_err(|_| E::Rejected)?;
        if index != self.next {
            return Err(E::Rejected);
        }
        let reply = if op == "probe" && self.next < ROUNDS {
            self.token.get_or_insert_with(|| token.to_owned());
            self.next = self.next.checked_add(1).ok_or(E::Rejected)?;
            format!("{PREFIX} echo {token} {index}")
        } else if (op == "report" && self.next == ROUNDS) || op == "measure" {
            self.token.get_or_insert_with(|| token.to_owned());
            // Report excludes this final reporting send; no raw samples/ids in it.
            let numbers = self
                .stats
                .values()
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            format!("{PREFIX} report {token} {numbers}")
        } else {
            return Err(E::Rejected);
        };
        let start = Instant::now();
        self.stats.attempt()?;
        let sent = self.host.execute(Command::Send(&reply));
        let duration = micros(start)?;
        let admitted = self.stats.settle(&sent)?;
        if op == "probe" && index >= 3 {
            self.stats.sample(admitted, duration);
        }
        if !admitted {
            self.failed = true;
            return Err(E::Unavailable);
        }
        Ok(())
    }
}
impl<H: Observed> Host for Phone<H> {
    fn execute(&mut self, command: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        self.login_failure = None;
        let receive = matches!(command, Command::Fetch | Command::Next);
        let login = matches!(command, Command::Login);
        let manual_send = matches!(command, Command::Send(_));
        let start = Instant::now();
        let result = self.host.execute(command);
        self.stats.receive = counts_since(self.host.receive_totals(), self.baseline)?;
        if login && result.is_err() {
            self.login_failure = self.host.login_failure_stage();
        }
        if manual_send {
            self.stats.attempt()?;
            self.stats.settle(&result)?;
        }
        let event = result?;
        if login && self.stats.login_us.len() < 8 {
            self.stats.login_us.push(micros(start)?);
        }
        if receive {
            // Host returns Message only after authenticated receive commit. A
            // duplicate/history read can never trigger this echo.
            if let Err(e) = self.echo(&event) {
                self.failed = true;
                return Err(e);
            }
        }
        Ok(event)
    }
    fn close(&mut self) {
        self.login_failure = None;
        self.host.close();
    }
}
impl<H: Observed> Observed for Phone<H> {
    fn receive_totals(&self) -> [u64; 5] {
        self.host.receive_totals()
    }
    fn login_failure_stage(&self) -> Option<u32> {
        self.login_failure
    }
}
#[cfg(test)]
mod tests;
