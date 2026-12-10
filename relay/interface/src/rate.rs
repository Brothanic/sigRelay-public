//! V2-META-010/012: the relay's rate counters, in process memory only. One [`Ledger`] serves a whole relay
//! process: the host builds it once at startup and shares it across every TLS accept and storage instance, so a
//! reconnect, a second connection or a database reconnect never starts a fresh count. A process exit clears it.
//! Ceilings and refusal layers: docs/relay-service-policy.md.
//!
//! Each key keeps the exact elapsed times of its debits that are still inside its longest window, oldest first.
//! A debit taken at `t` counts in a window of width `W` while `now < t + W`, so every window is exactly
//! `(now - W, now]`. A charge debits every window of the key at the same instant, so one list serves all of them.
//! At expiry a debit stops counting toward its key's windows; it still occupies an entry until the key is pruned
//! or swept. A key ceiling and an entry ceiling per keyspace bound memory; a full keyspace refuses and never evicts.
//!
//! Memory follows what is held. After pruning, a key's list is compacted whenever its capacity exceeds twice its
//! length plus four, so a keyspace keeps at most `2 * max_debits + 4 * max_keys` timestamp slots. The key table
//! is rebuilt by every sweep pass: the pass moves the table aside as `pending`, visits its keys into a new table
//! sized for them, and frees the old allocation when it ends. Keys are removed only by a pass, so the live table
//! grows by insertion alone and never by tombstones. At any moment the two tables together hold at most twice the
//! allocation `max_keys` entries need.
//!
//! The host starts [`Ledger::spawn_reclaimer`] once. Its thread calls [`Ledger::reclaim`] every
//! [`RECLAIM_INTERVAL`], independent of the serving loop and of backend work. A pass starts at most once per
//! [`SWEEP_MS`] per keyspace and visits at most [`SWEEP_CHUNK`] keys per lock acquisition, releasing the lock in
//! between; a charge does at most one chunk. With a healthy clock, expired state is gone after at most
//! `SWEEP_MS + RECLAIM_INTERVAL` (1.5 s, the nominal cadence) plus the pass's own run time, the lock waits behind
//! serving (one key's charge, plus at most one chunk) and OS scheduling. On a failed or backward clock reclaim
//! changes nothing.
//!
//! No type here implements `Debug`, `Display` or serialization, and nothing is logged (V2-META-030).
use crate::Error;
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::Duration,
};

/// A suspend-counting monotonic elapsed clock in milliseconds (hostclock `E` in a serving process). `None` when
/// the clock fails. Wall clock, relay time and request timestamps never feed the windows.
pub trait Elapsed: Send + Sync {
    fn elapsed_ms(&self) -> Option<u64>;
}

/// One sliding window: at most `limit` debits in any `(now - width_ms, now]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub width_ms: u64,
    pub limit: u32,
}

/// The windows of one keyspace, the most keys it holds at once and the most debits all its keys hold together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub windows: Vec<Window>,
    pub max_keys: usize,
    pub max_debits: usize,
}

/// The three keyspaces of V2-META-012. "Nothing else."
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// Per established sending route.
    pub route: Limits,
    /// Per sending account, request-phase sends only.
    pub account: Limits,
    /// Per presented `DeviceRef`, `LOGIN_CHALLENGE` attempts.
    pub login: Limits,
}

const MINUTE_MS: u64 = 60_000;
const HOUR_MS: u64 = 3_600_000;
/// Login keys (docs/relay-service-policy.md): room for a spray of distinct presented refs.
const SERVICE_KEYS: usize = 65_536;
/// Route and account keys: authenticated senders only, sized so the whole ledger fits its memory budget.
const SENDER_KEYS: usize = 16_384;
/// Debits per route or account keyspace: 8 MiB of 8-octet times, binding only above 1,048,576 debits an hour
/// across all keys of the keyspace (docs/relay-service-policy.md).
const SERVICE_DEBITS: usize = 1_048_576;
/// A sweep pass starts at most this often per keyspace, so a burst of requests cannot buy a full scan each.
pub const SWEEP_MS: u64 = 1_000;
/// Keys a sweep visits per lock acquisition, so serving never waits for a whole-table sweep.
pub const SWEEP_CHUNK: usize = 1_024;
/// How often the reclaimer thread of [`Ledger::spawn_reclaimer`] calls [`Ledger::reclaim`].
pub const RECLAIM_INTERVAL: Duration = Duration::from_millis(500);

impl Policy {
    /// The signed service ceilings (owner decisions 2026-11-24; docs/relay-service-policy.md), with exact windows.
    /// The login debit ceiling equals 6 per key, so only its key ceiling can bind.
    pub fn service() -> Self {
        let window = |width_ms, limit| Window { width_ms, limit };
        Self {
            route: Limits {
                windows: vec![window(MINUTE_MS, 120), window(HOUR_MS, 3_000)],
                max_keys: SENDER_KEYS,
                max_debits: SERVICE_DEBITS,
            },
            account: Limits {
                windows: vec![window(MINUTE_MS, 20), window(HOUR_MS, 100)],
                max_keys: SENDER_KEYS,
                max_debits: SERVICE_DEBITS,
            },
            login: Limits {
                windows: vec![window(MINUTE_MS, 6)],
                max_keys: SERVICE_KEYS,
                // 6 per key times SERVICE_KEYS.
                max_debits: 393_216,
            },
        }
    }
}

/// Which counter a charge debits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyspace {
    Route,
    Account,
    Login,
}

/// Why a charge was refused. Every reason maps to the same generic `TRY_LATER`; none names a key or a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A window of this key is at its limit.
    Limit,
    /// The keyspace holds its most keys or entries. Held entries can include debits that have expired but not
    /// been reclaimed yet; no entry is evicted to make room.
    Full,
    /// The elapsed clock failed or went backwards, or the ledger lock was poisoned. Fails closed; nothing resets.
    Clock,
}

/// One relay process's rate counters.
pub struct Ledger {
    clock: Box<dyn Elapsed>,
    route: Mutex<Table>,
    account: Mutex<Table>,
    login: Mutex<Table>,
}

impl Ledger {
    pub fn new(policy: Policy, clock: Box<dyn Elapsed>) -> Result<Self, Error> {
        Ok(Self {
            clock,
            route: Mutex::new(Table::new(policy.route)?),
            account: Mutex::new(Table::new(policy.account)?),
            login: Mutex::new(Table::new(policy.login)?),
        })
    }

    /// Debit one unit for `key` in every window of `space`, or refuse and change nothing.
    pub fn charge(&self, space: Keyspace, key: [u8; 32]) -> Result<(), Refused> {
        self.reserve(space, key).map(Debit::keep)
    }

    /// `charge`, held as a provisional [`Debit`] until the caller keeps it.
    fn reserve(&self, space: Keyspace, key: [u8; 32]) -> Result<Debit<'_>, Refused> {
        // A poisoned lock fails closed and is never reset.
        let mut table = self.table(space).lock().map_err(|_| Refused::Clock)?;
        // Read the clock under the lock, so the times one table sees never decrease between its operations.
        let now = self.clock.elapsed_ms().ok_or(Refused::Clock)?;
        table.charge(key, now)?;
        Ok(Debit {
            ledger: self,
            space,
            key,
            at: now,
            kept: false,
        })
    }

    fn table(&self, space: Keyspace) -> &Mutex<Table> {
        match space {
            Keyspace::Route => &self.route,
            Keyspace::Account => &self.account,
            Keyspace::Login => &self.login,
        }
    }

    /// Start the thread that calls [`Ledger::reclaim`] every `interval` (hosts pass [`RECLAIM_INTERVAL`]), so idle
    /// cleanup never waits for the serving loop or backend work (V2-META-010). The thread holds only a weak
    /// reference: it ends within one interval after the last strong reference to the ledger is dropped.
    pub fn spawn_reclaimer(
        ledger: &Arc<Self>,
        interval: Duration,
    ) -> Result<JoinHandle<()>, Error> {
        let weak = Arc::downgrade(ledger);
        std::thread::Builder::new()
            .name("rate-reclaim".into())
            .spawn(move || loop {
                std::thread::sleep(interval);
                match weak.upgrade() {
                    Some(ledger) => ledger.reclaim(),
                    None => break,
                }
            })
            .map_err(|_| Error::Rejected)
    }

    /// Run every due sweep pass to completion, one keyspace after the other. Each lock acquisition visits at most
    /// [`SWEEP_CHUNK`] keys, then releases the lock so charges interleave. A failed clock, a backward clock or a
    /// poisoned lock leaves that keyspace as it is.
    pub fn reclaim(&self) {
        for table in [&self.route, &self.account, &self.login] {
            loop {
                let Ok(mut t) = table.lock() else { break };
                let Some(now) = self.clock.elapsed_ms() else {
                    break;
                };
                if t.advance(now).is_err() || !t.sweep_chunk(now) {
                    break;
                }
            }
        }
    }
}

/// One `SUBMIT`'s handle on the serving process's ledger (V2-META-012, V2-RECV-003): it can reserve one unit for
/// the route the request names, and nothing else. It travels with [`crate::storage::Admission`] from the edge
/// that accepted the request, so every storage instance charges that edge's ledger.
#[derive(Clone, Copy)]
pub struct RouteQuota<'a> {
    ledger: &'a Ledger,
    route: [u8; 32],
}

impl<'a> RouteQuota<'a> {
    pub fn new(ledger: &'a Ledger, route: [u8; 32]) -> Self {
        Self { ledger, route }
    }

    /// Reserve one unit in both route windows, or refuse and change nothing. The backend calls it inside its
    /// serialized admission, after the replay, deadline and currency checks and before volume and custody
    /// (V2-RECV-032 between steps 5 and 6; docs/relay-service-policy.md).
    pub fn reserve(&self) -> Result<Debit<'a>, Refused> {
        self.ledger.reserve(Keyspace::Route, self.route)
    }
}

/// A provisional debit. Dropping it returns the unit, for an admission refused or rolled back before COMMIT (a
/// refusal changes no counter: V2-RECV-004/038). [`Debit::keep`] makes it final; the backend calls it immediately
/// before invoking COMMIT, so it stays when the outcome is unknown (quota design review C1, Q2-ASTRA-01). The
/// return needs no clock reading.
#[must_use]
pub struct Debit<'a> {
    ledger: &'a Ledger,
    space: Keyspace,
    key: [u8; 32],
    at: u64,
    kept: bool,
}

impl Debit<'_> {
    pub fn keep(mut self) {
        self.kept = true;
    }
}

impl Drop for Debit<'_> {
    fn drop(&mut self) {
        // A poisoned lock keeps the debit: the conservative direction.
        if !self.kept {
            if let Ok(mut table) = self.ledger.table(self.space).lock() {
                table.refund(self.key, self.at);
            }
        }
    }
}

struct Table {
    limits: Limits,
    /// Per key, the elapsed times of its debits, oldest first: every key the current sweep pass has visited, plus
    /// every key charged since the pass began. Nothing is ever removed from it, so it grows by insertion alone
    /// and holds no tombstones until the next pass replaces it.
    keys: HashMap<[u8; 32], VecDeque<u64>>,
    /// Keys the current pass has not visited yet: the previous `keys` allocation. Never inserted into, and freed
    /// when the pass ends, so table memory is rebuilt every pass and no peak or tombstone outlives it.
    pending: HashMap<[u8; 32], VecDeque<u64>>,
    /// Entries held by all keys together, including debits that expired since their key was last pruned.
    debits: usize,
    longest: u64,
    last: u64,
    next_sweep: u64,
}

impl Table {
    fn new(limits: Limits) -> Result<Self, Error> {
        let valid = |w: &Window| w.width_ms > 0 && w.limit > 0;
        if limits.max_keys == 0 || limits.max_debits == 0 || !limits.windows.iter().all(valid) {
            return Err(Error::Rejected);
        }
        let longest = limits.windows.iter().map(|w| w.width_ms).max();
        Ok(Self {
            longest: longest.ok_or(Error::Rejected)?,
            limits,
            keys: HashMap::new(),
            pending: HashMap::new(),
            debits: 0,
            last: 0,
            next_sweep: 0,
        })
    }

    /// Accept `now` only if time has not gone backwards for this table.
    fn advance(&mut self, now: u64) -> Result<(), Refused> {
        if now < self.last {
            return Err(Refused::Clock);
        }
        self.last = now;
        Ok(())
    }

    fn charge(&mut self, key: [u8; 32], now: u64) -> Result<(), Refused> {
        self.advance(now)?;
        // At most one bounded chunk of sweeping per charge.
        self.sweep_chunk(now);
        // A key the pass has not reached yet moves to the live map; that is its visit.
        if let Some(times) = self.pending.remove(&key) {
            self.keys.insert(key, times);
        }
        if let Some(times) = self.keys.get_mut(&key) {
            let before = times.len();
            prune(times, now, self.longest);
            self.debits = self
                .debits
                .saturating_sub(before.saturating_sub(times.len()));
        }
        // A key left without debits stays until the next pass removes it, so `keys` sees no removals.
        self.admit(key, now)
    }

    /// Check every window of `key`, then record one debit at `now`, or refuse and record nothing.
    fn admit(&mut self, key: [u8; 32], now: u64) -> Result<(), Refused> {
        static EMPTY: VecDeque<u64> = VecDeque::new();
        let held = self.keys.len().saturating_add(self.pending.len());
        let times = match self.keys.get(&key) {
            Some(times) => times,
            None if held >= self.limits.max_keys => return Err(Refused::Full),
            None => &EMPTY,
        };
        for window in &self.limits.windows {
            let limit = usize::try_from(window.limit).unwrap_or(usize::MAX);
            if live(times, now, window.width_ms) >= limit {
                return Err(Refused::Limit);
            }
        }
        if self.debits >= self.limits.max_debits {
            return Err(Refused::Full);
        }
        self.keys.entry(key).or_default().push_back(now);
        self.debits = self.debits.checked_add(1).ok_or(Refused::Full)?;
        Ok(())
    }

    /// Remove one debit of `key` taken at `at`, the newest such, wherever the key is during a sweep pass (the live
    /// map or `pending`). Keys stay in place, as only a pass removes them, and the list keeps the compaction bound
    /// of [`prune`]. A debit already aged out and swept is gone.
    fn refund(&mut self, key: [u8; 32], at: u64) {
        let times = match self.keys.get_mut(&key) {
            Some(times) => Some(times),
            None => self.pending.get_mut(&key),
        };
        if let Some(times) = times {
            if let Some(i) = times.iter().rposition(|&t| t == at) {
                times.remove(i);
                self.debits = self.debits.saturating_sub(1);
                if times.capacity() > slot_bound(times.len()) {
                    times.shrink_to_fit();
                }
            }
        }
    }

    /// One bounded step of a sweep pass: start a pass if one is due, then visit at most [`SWEEP_CHUNK`] keys the
    /// pass has not reached, dropping their aged-out debits and every key left without one. Returns whether the
    /// pass has more keys to visit. A pass starts at most once per [`SWEEP_MS`].
    fn sweep_chunk(&mut self, now: u64) -> bool {
        if self.pending.is_empty() {
            if now < self.next_sweep {
                return false;
            }
            // Start a pass: the live map becomes `pending`, and a new one sized for it takes its place.
            let size = self.keys.len();
            self.pending = std::mem::replace(&mut self.keys, HashMap::with_capacity(size));
            self.next_sweep = now.saturating_add(SWEEP_MS);
        }
        let chunk: Vec<[u8; 32]> = self.pending.keys().take(SWEEP_CHUNK).copied().collect();
        for key in chunk {
            if let Some(mut times) = self.pending.remove(&key) {
                let before = times.len();
                prune(&mut times, now, self.longest);
                self.debits = self
                    .debits
                    .saturating_sub(before.saturating_sub(times.len()));
                if !times.is_empty() {
                    self.keys.insert(key, times);
                }
            }
        }
        if self.pending.is_empty() {
            // Free the previous allocation with the pass, whatever peak it reached.
            self.pending = HashMap::new();
            return false;
        }
        true
    }
}

/// Remove debits outside the longest window, those taken at or before `now - longest`, then give back memory a
/// past peak left behind: a list keeps at most `2 * len + 4` slots.
fn prune(times: &mut VecDeque<u64>, now: u64, longest: u64) {
    if let Some(cutoff) = now.checked_sub(longest) {
        while times.front().is_some_and(|&t| t <= cutoff) {
            times.pop_front();
        }
    }
    if times.capacity() > slot_bound(times.len()) {
        times.shrink_to_fit();
    }
}

/// The most slots a list of `len` debits keeps: growth doubles capacity, and pruning compacts past this bound.
fn slot_bound(len: usize) -> usize {
    len.saturating_mul(2).saturating_add(4)
}

/// Debits inside `(now - width, now]`.
fn live(times: &VecDeque<u64>, now: u64, width: u64) -> usize {
    match now.checked_sub(width) {
        Some(cutoff) => times
            .len()
            .saturating_sub(times.partition_point(|&t| t <= cutoff)),
        None => times.len(),
    }
}

#[cfg(test)]
mod tests;
