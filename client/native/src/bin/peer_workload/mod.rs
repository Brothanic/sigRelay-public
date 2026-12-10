//! Version 2 local control; bounded numeric-only replies. No content/ids leave
//! this endpoint over its control pipe. Legacy opcodes remain unchanged.
use sigrelay_bridge::{host::Command, AbiStatus as E};
use sigrelay_native::benchmark::{
    counts_since, micros, number, summary, Observed, Stats, PREFIX, REPORT_VALUES, ROUNDS,
};
use std::{
    io::{Read, Write},
    time::{Duration, Instant},
};

struct Workload {
    baseline: [u64; 5],
    stats: Stats,
    phone: Vec<u64>,
    token: String,
    started: u64,
    completed: u64,
    timeouts: u64,
    samples: Vec<u64>,
}
impl Workload {
    fn new(open_us: u64, baseline: [u64; 5]) -> Result<Self, E> {
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).map_err(|_| E::Unavailable)?;
        Ok(Self {
            baseline,
            stats: Stats {
                open_us,
                ..Stats::default()
            },
            phone: Vec::new(),
            token: nonce.iter().map(|b| format!("{b:02x}")).collect(),
            started: 0,
            completed: 0,
            timeouts: 0,
            samples: Vec::new(),
        })
    }
    fn send(&mut self, host: &mut impl Observed, text: &str, measured: bool) -> Result<(), E> {
        let start = Instant::now();
        self.stats.attempt()?;
        let result = host.execute(Command::Send(text));
        let duration = micros(start)?;
        let admitted = self.stats.settle(&result)?;
        if measured {
            self.stats.sample(admitted, duration);
        }
        if admitted {
            Ok(())
        } else {
            Err(E::Unavailable)
        }
    }
    fn drain(
        &mut self,
        host: &mut impl Observed,
        expected: Option<&str>,
    ) -> Result<Option<(String, Instant)>, E> {
        let mut matched = None;
        let result = host.execute(Command::Fetch);
        self.stats.receive = counts_since(host.receive_totals(), self.baseline)?;
        let mut event = result?;
        for _ in 0..65 {
            let kind = number(&event, 2, 2)?;
            if kind == 5 || kind == 1 {
                return Ok(matched);
            }
            if kind == 3 {
                let text = std::str::from_utf8(event.get(64..).ok_or(E::Rejected)?)
                    .map_err(|_| E::Rejected)?;
                if let Some(expected) = expected {
                    if text == expected || (expected.ends_with(' ') && text.starts_with(expected)) {
                        if matched.is_some() {
                            return Err(E::Rejected);
                        }
                        matched = Some((text.to_owned(), Instant::now()));
                    } else if text.starts_with(PREFIX) {
                        return Err(E::Rejected);
                    }
                }
            }
            let result = host.execute(Command::Next);
            self.stats.receive = counts_since(host.receive_totals(), self.baseline)?;
            event = result?;
        }
        Err(E::Rejected)
    }
    fn wait(&mut self, host: &mut impl Observed, expected: &str) -> Result<(String, Instant), E> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(30) {
            if let Some(text) = self.drain(host, Some(expected))? {
                return Ok(text);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.timeouts = self.timeouts.checked_add(1).ok_or(E::Unavailable)?;
        Err(E::Unavailable)
    }
    fn command(&mut self, host: &mut impl Observed, op: u8) -> Result<(), E> {
        match op {
            1 => {
                if self.stats.login_us.len() >= 8 {
                    return Err(E::Rejected);
                }
                let start = Instant::now();
                host.execute(Command::Login)?;
                self.stats.login_us.push(micros(start)?);
            }
            2 => self.send(host, "synthetic peer manual message", false)?,
            3 => {
                self.drain(host, None)?;
            }
            4 => {
                if self.started >= ROUNDS as u64 {
                    return Err(E::Rejected);
                }
                self.phone.clear();
                let index = self.started;
                self.started = self.started.checked_add(1).ok_or(E::Unavailable)?;
                let text = format!("{PREFIX} probe {} {index}", self.token);
                let expected = format!("{PREFIX} echo {} {index}", self.token);
                let start = Instant::now();
                self.send(host, &text, index >= 3)?;
                let (_, committed) = self.wait(host, &expected)?;
                if index >= 3 {
                    self.samples.push(
                        u64::try_from(committed.duration_since(start).as_micros())
                            .map_err(|_| E::Unavailable)?,
                    );
                }
                self.completed = self.completed.checked_add(1).ok_or(E::Unavailable)?;
            }
            5 | 6 => {
                if op == 5 && self.completed != ROUNDS as u64 {
                    return Err(E::Rejected);
                }
                let operation = if op == 5 { "report" } else { "measure" };
                let text = format!("{PREFIX} {operation} {} {}", self.token, self.started);
                let expected = format!("{PREFIX} report {} ", self.token);
                self.send(host, &text, false)?;
                let (reply, _) = self.wait(host, &expected)?;
                let numbers = reply.strip_prefix(&expected).ok_or(E::Rejected)?;
                if numbers.len() > 512 {
                    return Err(E::Rejected);
                }
                self.phone = numbers
                    .split(' ')
                    .map(|v| v.parse::<u64>().map_err(|_| E::Rejected))
                    .collect::<Result<_, _>>()?;
                if self.phone.len() != REPORT_VALUES {
                    return Err(E::Rejected);
                }
            }
            _ => return Err(E::Rejected),
        }
        Ok(())
    }
    fn reply(&self, op: u8, ok: bool) -> Result<(), E> {
        let mut values = vec![self.started, self.completed, self.timeouts];
        values.extend(summary(&self.samples));
        values.extend(self.stats.values());
        values.extend(if self.phone.is_empty() {
            vec![0; REPORT_VALUES]
        } else {
            self.phone.clone()
        });
        values.push(u64::from(!self.phone.is_empty()));
        let mut frame = b"U10R\x02".to_vec();
        frame.extend([op, u8::from(ok)]);
        for value in values {
            frame.extend(value.to_be_bytes());
        }
        std::io::stdout()
            .write_all(&frame)
            .and_then(|()| std::io::stdout().flush())
            .map_err(|_| E::Unavailable)
    }
}
pub fn run(host: &mut impl Observed, input: &mut impl Read, open_us: u64) -> Result<(), E> {
    let mut version = [0; 5];
    input.read_exact(&mut version).map_err(|_| E::Rejected)?;
    if version != *b"U10P\x02" {
        return Err(E::Rejected);
    }
    let mut workload = Workload::new(open_us, host.receive_totals())?;
    workload.reply(0, true)?;
    loop {
        let mut op = [0; 1];
        input.read_exact(&mut op).map_err(|_| E::Unavailable)?;
        let op = op.first().copied().ok_or(E::Rejected)?;
        if op == 0 {
            return Ok(());
        }
        let result = workload.command(host, op);
        workload.reply(op, result.is_ok())?;
        result?;
    }
}
