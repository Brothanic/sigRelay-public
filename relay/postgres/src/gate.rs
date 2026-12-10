//! META042 C3 serving gate (catalog design r3 3.4-3.6; accepted design 2.2).
//!
//! An in-process, writer-preferring reader/writer gate with a per-gap XID
//! permit counter. Every SQL-bearing serving, control and admin operation runs
//! under a [`ReadGuard`]; one that can write takes its permits before its SQL.
//! Maintenance holds the gate exclusively for one block at a time ([`Hold`]).
//! Serving is refused while the gate is closed: at process start, and from the
//! instant a server crash or restart is detected until startup succeeds again.
//! A failed catalog VACUUM epilogue also bars readers until a block cleans up.
//! A new gate's first gap is unlimited. Maintenance's XID alignment sets a
//! bounded startup gap and the budget of each later gap.
use sigrelay_relay_interface::Error;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Bounded waits. `wait` is `B_wait`, `drain` is `B_drain`, and `escalate` is
/// the pause between cancellation and termination of stuck serving backends.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    pub wait: Duration,
    pub drain: Duration,
    pub escalate: Duration,
}
/// META042 C5b (C5B-SOL-01): permits of every gap held back from serving for maintenance's own gap-charged
/// transactions (the tick's sweep). Serving may take at most `budget − MAINTENANCE_RESERVE` permits of a gap;
/// maintenance's `charge` may use the whole budget, so the gap's proven bound is never exceeded and an exhausted
/// serving share cannot block maintenance. 64 covers one sweep per tick for 64 ticks between two positioned blocks.
/// The longest such gap is a tail, one round period (30 minutes); at the supported minimum tick interval of 30 s
/// (decision B2-D2) it sees at most 61 sweeps, a margin of 3 (`gate_tests`).
pub const MAINTENANCE_RESERVE: u64 = 64;

/// The accepted values: `B_wait` 5 s, `B_drain` 2 s, terminate after 1 s.
pub const TIMES: Times = Times {
    wait: Duration::from_secs(5),
    drain: Duration::from_secs(2),
    escalate: Duration::from_secs(1),
};

#[derive(Debug, Default)]
struct State {
    readers: u64,
    writer: bool,
    writer_waiting: bool,
    open: bool,
    catalog_dirty: bool,
    /// Increments at every block completion; a new gap starts there.
    epoch: u64,
    /// Remaining-capable XID permits of the current gap; `None` is unlimited.
    budget: Option<u64>,
    used: u64,
    /// FIXC-ASTRA-03: permits held by live read guards. A guard's XID, if any, is assigned before the guard drops, so
    /// these are the only granted permits whose XIDs a sample of `N` may not include yet.
    outstanding: u64,
    /// `pg_postmaster_start_time()` (microseconds) observed when serving opened.
    server_start: Option<i64>,
    /// Gated connections by unique token, with the backend pid each was
    /// admitted with and whether the drain terminated it (an expected loss).
    sessions: Vec<Session>,
    next_token: u64,
    refusals: u64,
    permit_refusals: u64,
    /// Exclusive holds released (positioned blocks and unpositioned holds alike).
    holds: u64,
    /// Readers currently waiting in `read` for a hold or request to end.
    waiting: u64,
}

impl State {
    fn admits_reads(&self) -> bool {
        self.open && !self.catalog_dirty
    }
    /// C5B-SOL-01: serving's share stops short of the maintenance reserve: may serving take `n` permits now?
    fn serves(&self, n: u64) -> bool {
        self.used.checked_add(n).is_some_and(|want| {
            self.budget
                .is_none_or(|b| want <= b.saturating_sub(MAINTENANCE_RESERVE))
        })
    }
}

/// A backend incarnation: its pid and `backend_start` in microseconds. A pid
/// can be reused by a later backend, which normally starts at a different
/// time. `backend_start` is wall-clock time, so after a clock rollback a
/// reused pid can repeat the pair: the pair is unique except under clock
/// rollback. Duplicates are therefore marked ambiguous and never exempt.
pub type Backend = (i32, i64);

/// One gated connection. The token identifies the connection in this process;
/// `backend` is the server-side incarnation it was admitted with, read in its
/// own session, and the only key the drain's termination is matched on.
#[derive(Debug)]
struct Session {
    token: u64,
    backend: Backend,
    exemption: Exemption,
    /// Another registration had the same pair: never exempt (fail closed).
    ambiguous: bool,
    /// B4-opus-01: the server instance (`pg_postmaster_start_time()`) serving was open on when this connection
    /// registered, the one its admission had just validated in its own session; `None` if serving closed meanwhile.
    instance: Option<i64>,
    /// The Store was dropped while a termination was provisional; the entry is
    /// kept until that termination's outcome is resolved.
    dropped: bool,
}

impl Session {
    /// B4-opus-01: registered on a known server instance other than `current`, the one serving is open on. Instances
    /// follow one another on the endpoint, and serving reopens only after a startup validated the new one, so this
    /// connection's backend ended with its own instance. An ambiguous pair is never attributed.
    fn earlier_instance(&self, current: Option<i64>) -> bool {
        let other = matches!((self.instance, current), (Some(own), Some(open)) if own != open);
        !self.ambiguous && other
    }
}

/// Exemption of one connection's loss from crash closure. Only the drain's own
/// successful termination confers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exemption {
    None,
    /// The drain is terminating this connection; its outcome is not known yet.
    /// A loss reported meanwhile is held (`loss`) until the outcome decides.
    Provisional {
        loss: bool,
    },
    /// The drain's `pg_terminate_backend` for this exact incarnation returned
    /// true: this connection's loss is expected, however often reported.
    Confirmed,
}

/// The drain's handle on one provisional termination (`begin_termination`).
#[derive(Debug, PartialEq, Eq)]
pub struct Termination(u64);

/// Counters for tests and qualification; no identifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub readers: u64,
    pub open: bool,
    pub epoch: u64,
    pub budget: Option<u64>,
    pub used: u64,
    /// FIXC-ASTRA-03: permits held by live read guards.
    pub outstanding: u64,
    pub refusals: u64,
    pub permit_refusals: u64,
    /// C5b: exclusive holds released. An unpositioned hold (the cut, the sweep) keeps its gap, so `epoch` counts only
    /// positioned blocks.
    pub holds: u64,
    /// Readers currently waiting in `read` for a hold or request to end (diagnostics; FIX-A tests use it to
    /// observe a serving call parked behind a block).
    pub waiting: u64,
}

pub struct Gate {
    state: Mutex<State>,
    cv: Condvar,
    times: Times,
}

fn remaining(deadline: Instant) -> Option<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
}

impl Gate {
    /// A new gate is closed, with an unlimited first gap.
    pub fn new(times: Times) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State::default()),
            cv: Condvar::new(),
            times,
        })
    }
    pub fn times(&self) -> Times {
        self.times
    }
    fn lock(&self) -> MutexGuard<'_, State> {
        // Release paths must run even after a panic elsewhere; state stays consistent
        // because every critical section only adjusts counters.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// One condition-variable wait bounded by `deadline`. `false` only when no time was left before waiting; a wait
    /// that started in time returns `true` even if it timed out, so every caller re-checks its condition once more
    /// after its deadline (a guard that dropped just after the timeout still counts).
    fn wait_until<'a>(
        &self,
        state: MutexGuard<'a, State>,
        deadline: Instant,
    ) -> (MutexGuard<'a, State>, bool) {
        match remaining(deadline) {
            None => (state, false),
            Some(left) => {
                let (state, _) = self
                    .cv
                    .wait_timeout(state, left)
                    .unwrap_or_else(PoisonError::into_inner);
                (state, true)
            }
        }
    }
    /// Enter as a reader. Refuses at once while closed; otherwise waits at most
    /// `B_wait` while maintenance holds or requests the gate, then refuses with
    /// the retryable `Disconnected`.
    pub fn read(self: &Arc<Self>) -> Result<ReadGuard, Error> {
        let deadline = Instant::now()
            .checked_add(self.times.wait)
            .ok_or(Error::Disconnected)?;
        let mut state = self.lock();
        #[cfg(feature = "test-hooks")]
        let mut hold_wait_started = None;
        loop {
            if !state.admits_reads() {
                state.refusals = state.refusals.saturating_add(1);
                return Err(Error::Disconnected);
            }
            if !state.writer && !state.writer_waiting {
                state.readers = state.readers.checked_add(1).ok_or(Error::Disconnected)?;
                #[cfg(feature = "test-hooks")]
                if let Some(start) = hold_wait_started {
                    crate::observations::record(crate::observations::Event::ReadHoldWait(
                        u64::try_from(Instant::now().duration_since(start).as_micros())
                            .unwrap_or(u64::MAX),
                    ));
                }
                return Ok(ReadGuard {
                    gate: self.clone(),
                    held: true,
                    taken: 0,
                    deadline,
                });
            }
            #[cfg(feature = "test-hooks")]
            hold_wait_started.get_or_insert_with(Instant::now);
            state.waiting = state.waiting.saturating_add(1);
            let (next, waited) = self.wait_until(state, deadline);
            state = next;
            state.waiting = state.waiting.saturating_sub(1);
            if !waited {
                state.refusals = state.refusals.saturating_add(1);
                return Err(Error::Disconnected);
            }
        }
    }
    /// Maintenance requests the exclusive hold: new readers wait from now on.
    /// At most one hold or request exists at a time.
    pub fn request(self: &Arc<Self>) -> Result<Hold, Error> {
        #[cfg(feature = "test-hooks")]
        let requested = Instant::now();
        let mut state = self.lock();
        if state.writer || state.writer_waiting {
            return Err(Error::Rejected);
        }
        state.writer_waiting = true;
        Ok(Hold {
            gate: self.clone(),
            held: false,
            #[cfg(feature = "test-hooks")]
            requested,
        })
    }
    /// Close serving (startup, detected crash or restart). Waiting readers and
    /// permit waiters are refused at once.
    pub fn close(&self) {
        let mut state = self.lock();
        state.open = false;
        state.server_start = None;
        self.cv.notify_all();
    }
    /// Open serving after a successful startup, remembering the server instance.
    pub fn open(&self, server_start: i64) {
        let mut state = self.lock();
        state.open = true;
        state.server_start = Some(server_start);
        self.cv.notify_all();
    }
    /// Block admission after a failed epilogue, or clear it after the leading
    /// VACUUM succeeds. Maintenance changes this while holding the gate.
    pub(crate) fn set_catalog_dirty(&self, dirty: bool) {
        self.lock().catalog_dirty = dirty;
        self.cv.notify_all();
    }
    pub fn is_open(&self) -> bool {
        self.lock().admits_reads()
    }
    /// The startup identity also applies while catalog cleanup bars readers.
    pub(crate) fn server_start(&self) -> Option<i64> {
        self.lock().server_start
    }
    /// Whether `start` is the server instance serving was opened on. A different
    /// instance means a restart happened; the caller closes the gate.
    pub fn same_server(&self, start: i64) -> bool {
        self.server_start() == Some(start)
    }
    /// Register a newly admitted connection with its own backend incarnation and the server instance serving is
    /// open on; the returned token identifies it until `deregister`.
    pub fn register(&self, backend: Backend) -> u64 {
        let mut state = self.lock();
        state.next_token = state.next_token.wrapping_add(1);
        let token = state.next_token;
        let instance = state.server_start;
        // A pair already held by another live registration (clock rollback):
        // mark every holder ambiguous, so no later drain can exempt any of them.
        // Any exemption of the holders is withdrawn (fail closed); a loss already
        // held by a provisional termination therefore closes now.
        let mut ambiguous = false;
        let mut held_loss = false;
        for s in state.sessions.iter_mut().filter(|s| s.backend == backend) {
            held_loss |= s.exemption == (Exemption::Provisional { loss: true });
            s.ambiguous = true;
            s.exemption = Exemption::None;
            ambiguous = true;
        }
        if held_loss {
            Self::close_locked(&mut state);
            self.cv.notify_all();
        }
        state.sessions.push(Session {
            token,
            backend,
            exemption: Exemption::None,
            ambiguous,
            dropped: false,
            instance,
        });
        token
    }
    /// The connection is gone from this process (its Store was dropped). A
    /// connection whose termination is still provisional is kept, marked
    /// dropped, until `finish_termination` resolves it.
    pub fn deregister(&self, token: u64) {
        let mut state = self.lock();
        if let Some(s) = state.sessions.iter_mut().find(|s| s.token == token) {
            if matches!(s.exemption, Exemption::Provisional { .. }) {
                s.dropped = true;
                return;
            }
        }
        state.sessions.retain(|s| s.token != token);
    }
    /// The drain is about to terminate exactly this backend incarnation (pid
    /// and `backend_start` from its sample). Only a unique, unambiguous match
    /// becomes provisional; with no match, or several (a clock-rollback
    /// collision), there is no handle and the loss will close the gate. The
    /// exemption takes effect only through `finish_termination(.., true)`.
    pub fn begin_termination(&self, backend: Backend) -> Option<Termination> {
        let mut state = self.lock();
        let mut matches = state.sessions.iter_mut().filter(|s| s.backend == backend);
        match (matches.next(), matches.next()) {
            (Some(only), None) if !only.ambiguous && only.exemption == Exemption::None => {
                only.exemption = Exemption::Provisional { loss: false };
                Some(Termination(only.token))
            }
            _ => None,
        }
    }
    /// The outcome of the drain's own `pg_terminate_backend` for that exact
    /// incarnation. `true` (the signal was sent) confirms the exemption. Any
    /// other outcome (no row, false, an SQL error, unknown) withdraws it, and
    /// a loss reported meanwhile closes the gate now. This never opens it.
    pub fn finish_termination(&self, termination: Termination, signalled: bool) {
        let mut state = self.lock();
        let Some(i) = state.sessions.iter().position(|s| s.token == termination.0) else {
            return;
        };
        let held_loss = matches!(
            state.sessions.get(i).map(|s| s.exemption),
            Some(Exemption::Provisional { loss: true })
        );
        let dropped = state.sessions.get(i).is_some_and(|s| s.dropped);
        if let Some(s) = state.sessions.get_mut(i) {
            s.exemption = if signalled && !s.ambiguous {
                Exemption::Confirmed
            } else {
                Exemption::None
            };
        }
        let confirmed = state
            .sessions
            .get(i)
            .is_some_and(|s| s.exemption == Exemption::Confirmed);
        if dropped {
            state.sessions.swap_remove(i);
        }
        if held_loss && !confirmed {
            Self::close_locked(&mut state);
            self.cv.notify_all();
        }
    }
    /// A relay session lost its server connection. A confirmed exemption (the
    /// drain's own successful termination of `token`) is ignored; during a
    /// provisional termination the report is held until its outcome. The loss
    /// of a connection proven to belong to an earlier server instance than the
    /// one serving is open on is ignored too (B4-opus-01): it reports the crash
    /// that the startup which opened serving has recovered from. Anything else
    /// (unregistered `None`, unknown or unexempt tokens, an ambiguous or
    /// unknown instance, the current instance) is a detected crash or restart
    /// and closes at once.
    pub fn session_lost(&self, token: Option<u64>) {
        let mut state = self.lock();
        let current = state.server_start;
        let session = token.and_then(|t| state.sessions.iter_mut().find(|s| s.token == t));
        match session.map(|s| (s.exemption, s)) {
            Some((Exemption::Confirmed, _)) => return,
            Some((Exemption::Provisional { .. }, s)) => {
                s.exemption = Exemption::Provisional { loss: true };
                return;
            }
            Some((Exemption::None, s)) if s.earlier_instance(current) => return,
            _ => {}
        }
        Self::close_locked(&mut state);
        self.cv.notify_all();
    }
    fn close_locked(state: &mut State) {
        state.open = false;
        state.server_start = None;
    }
    /// Pre-burn cap: from now on the current gap grants at most `cap` more permits.
    pub fn cap_gap(&self, cap: u64) {
        let mut state = self.lock();
        #[cfg(feature = "test-hooks")]
        let before = state.budget;
        let limit = state.used.saturating_add(cap);
        state.budget = Some(state.budget.map_or(limit, |b| b.min(limit)));
        #[cfg(feature = "test-hooks")]
        crate::observations::record(crate::observations::Event::Cap(
            before,
            state.used,
            state.budget.unwrap_or(0),
        ));
    }
    /// META042 C5b: a maintenance transaction outside a block's positioned statements (the tick's sweep) takes `n`
    /// permits of the current gap (design 3.4), from the whole budget including `MAINTENANCE_RESERVE`, which serving
    /// cannot take (C5B-SOL-01). `false` means even the reserve is spent.
    pub fn charge(&self, n: u64) -> bool {
        let mut state = self.lock();
        match state.used.checked_add(n) {
            Some(want) if state.budget.is_none_or(|b| want <= b) => {
                state.used = want;
                true
            }
            _ => false,
        }
    }
    /// META042 C5b: start a new gap of `budget` permits outside a hold (startup, while serving is closed).
    pub fn set_gap(&self, budget: u64) {
        let mut state = self.lock();
        #[cfg(feature = "test-hooks")]
        crate::observations::record(crate::observations::Event::Gap(state.budget, state.used));
        state.epoch = state.epoch.wrapping_add(1);
        state.budget = Some(budget);
        state.used = 0;
        self.cv.notify_all();
    }
    /// META042 C5b: the current gap's total budget becomes `budget` (the attempt ended: the gap since its last block
    /// is the tail, whose budget is computed from that block's end, design 3.4 and errata r4).
    pub fn set_budget(&self, budget: u64) {
        let mut state = self.lock();
        state.budget = Some(budget);
        #[cfg(feature = "test-hooks")]
        crate::observations::record(crate::observations::Event::Tail(budget, state.used));
        self.cv.notify_all();
    }
    /// META042 FIXC-ASTRA-03, GR-ASTRA-01: restart the current gap at a sample of `N` taken outside a hold, at a clean
    /// boundary. First positive grants close (serving permits and maintenance charges; reads with `take(0)` go on).
    /// Then the permits outstanding at that moment drain: their guards drop once their transactions have ended, so
    /// their XIDs, if any, are assigned. Only then does `sample` read `N` and return the gap's budget counted from it
    /// (design 3.4, for example the tail), or `None` when `N` could not be observed. Every permit granted in the gap
    /// has its XID below that `N`, and none is granted between the boundary and the publication, so the new count
    /// starts empty and the new budget's bound holds, its maintenance reserve included. The drain waits `B_drain` and
    /// then re-checks once, as `Hold::drain` does (`wait_until`): permits that drained by that re-check count as
    /// drained, even if their last guard dropped just after `B_drain` (safe: the count is then 0, so every granted
    /// XID is assigned). If they have not drained by the re-check, or there is no sample, positive grants stay closed
    /// until the next gap (fail closed). A gap
    /// restarted meanwhile (a block completed or startup set a gap) is kept. `sample` runs without the gate's lock.
    /// Charges are not tracked as outstanding: maintenance calls this on its own thread, where no charged transaction
    /// is in flight. Returns whether the new budget was published.
    pub fn rebase(&self, sample: impl FnOnce() -> Option<u64>) -> bool {
        let mut state = self.lock();
        let epoch = state.epoch;
        // The boundary: from here `serves` and `charge` refuse every positive request.
        let closed = state.budget.map_or(state.used, |b| b.min(state.used));
        state.budget = Some(closed);
        let used = state.used;
        let deadline = Instant::now().checked_add(self.times.drain);
        while state.outstanding > 0 {
            let Some(deadline) = deadline else {
                return false;
            };
            let (next, waited) = self.wait_until(state, deadline);
            state = next;
            if !waited || state.epoch != epoch {
                return false;
            }
        }
        drop(state);
        let budget = sample();
        let mut state = self.lock();
        if state.epoch != epoch {
            return false;
        }
        let Some(budget) = budget else {
            return false;
        };
        // Nothing positive can be granted while closed; anything counted since the boundary would still count.
        state.used = state.used.saturating_sub(used);
        state.budget = Some(budget);
        // C9B-D1: the published tail, as `set_budget` records end_plan's tail on the other path.
        #[cfg(feature = "test-hooks")]
        crate::observations::record(crate::observations::Event::Tail(budget, state.used));
        self.cv.notify_all();
        true
    }
    /// Test observation of a maintenance request while a read guard is held.
    #[cfg(feature = "test-hooks")]
    pub fn writer_waiting(&self) -> bool {
        self.lock().writer_waiting
    }

    pub fn stats(&self) -> Stats {
        let s = self.lock();
        Stats {
            readers: s.readers,
            open: s.admits_reads(),
            epoch: s.epoch,
            budget: s.budget,
            used: s.used,
            outstanding: s.outstanding,
            refusals: s.refusals,
            permit_refusals: s.permit_refusals,
            holds: s.holds,
            waiting: s.waiting,
        }
    }
}

/// One serving operation's share of the gate. Dropping it releases the share.
pub struct ReadGuard {
    gate: Arc<Gate>,
    held: bool,
    /// FIXC-ASTRA-03: permits this guard took; outstanding until it drops.
    taken: u64,
    deadline: Instant,
}
impl ReadGuard {
    /// Take `n` XID permits of the current gap before any SQL. When the gap
    /// cannot grant them, release the share so the next block can run, wait
    /// within the same `B_wait` until the gap can grant them (a later gap, or
    /// more room in this one), then refuse with `Disconnected`. `n = 0` (a
    /// read-only operation, which assigns no XID) is never refused by the permit
    /// ceiling, only while the gate does not admit reads.
    pub fn take(&mut self, n: u64) -> Result<(), Error> {
        if !self.held {
            return Err(Error::Disconnected);
        }
        let gate = self.gate.clone();
        let mut state = gate.lock();
        loop {
            if !state.admits_reads() {
                state.permit_refusals = state.permit_refusals.saturating_add(1);
                return Err(Error::Disconnected);
            }
            // META042 audit V3-3: a zero-permit read takes no XID (design 3.4: read-only fetches take none), so a
            // gap whose serving share is spent (or whose reserve a sweep charged) does not refuse it.
            if n == 0 {
                return Ok(());
            }
            let want = state.used.checked_add(n).ok_or(Error::Disconnected)?;
            if state.serves(n) {
                let outstanding = state
                    .outstanding
                    .checked_add(n)
                    .ok_or(Error::Disconnected)?;
                let taken = self.taken.checked_add(n).ok_or(Error::Disconnected)?;
                state.used = want;
                state.outstanding = outstanding;
                self.taken = taken;
                return Ok(());
            }
            state.readers = state.readers.saturating_sub(1);
            self.held = false;
            gate.cv.notify_all();
            let epoch = state.epoch;
            loop {
                // META042 audit A2-astra-06: a later gap, or this gap widened (`set_budget`, `rebase`), lets the
                // waiter retry; writer preference holds, since it re-enters only while no hold is held or requested.
                let ready = state.admits_reads()
                    && (state.epoch != epoch || state.serves(n))
                    && !state.writer
                    && !state.writer_waiting;
                if ready {
                    break;
                }
                let (next, waited) = gate.wait_until(state, self.deadline);
                state = next;
                if !waited || !state.admits_reads() {
                    state.permit_refusals = state.permit_refusals.saturating_add(1);
                    return Err(Error::Disconnected);
                }
            }
            state.readers = state.readers.checked_add(1).ok_or(Error::Disconnected)?;
            self.held = true;
        }
    }
}
impl Drop for ReadGuard {
    fn drop(&mut self) {
        if self.held || self.taken > 0 {
            let mut state = self.gate.lock();
            state.outstanding = state.outstanding.saturating_sub(self.taken);
            if self.held {
                state.readers = state.readers.saturating_sub(1);
            }
            self.gate.cv.notify_all();
        }
    }
}

/// Maintenance's request for, and then hold of, the exclusive gate. Dropping
/// it withdraws the request or releases the hold without starting a new gap.
pub struct Hold {
    gate: Arc<Gate>,
    held: bool,
    #[cfg(feature = "test-hooks")]
    requested: Instant,
}
impl Hold {
    /// Wait at most `timeout` for in-flight readers to leave. On success the
    /// hold is exclusive; on timeout new readers still wait (writer preference).
    pub fn drain(&mut self, timeout: Duration) -> bool {
        if self.held {
            return true;
        }
        let Some(deadline) = Instant::now().checked_add(timeout) else {
            return false;
        };
        let mut state = self.gate.lock();
        loop {
            if state.readers == 0 && !state.writer {
                state.writer = true;
                state.writer_waiting = false;
                self.held = true;
                return true;
            }
            let (next, waited) = self.gate.wait_until(state, deadline);
            state = next;
            if !waited {
                return false;
            }
        }
    }
    pub fn held(&self) -> bool {
        self.held
    }
    /// The block completed: start the next gap with `budget` permits (`None`
    /// is unlimited) and release. Permit waiters may now proceed.
    pub fn finish(self, budget: Option<u64>) {
        if self.held {
            let mut state = self.gate.lock();
            #[cfg(feature = "test-hooks")]
            crate::observations::record(crate::observations::Event::Gap(state.budget, state.used));
            state.epoch = state.epoch.wrapping_add(1);
            state.budget = budget;
            state.used = 0;
        }
        // Drop releases the hold and wakes waiters.
    }
}
impl Drop for Hold {
    fn drop(&mut self) {
        let mut state = self.gate.lock();
        if self.held {
            state.writer = false;
            state.holds = state.holds.wrapping_add(1);
        } else {
            state.writer_waiting = false;
        }
        drop(state);
        self.gate.cv.notify_all();
        #[cfg(feature = "test-hooks")]
        crate::observations::record(crate::observations::Event::Pause(
            u64::try_from(self.requested.elapsed().as_micros()).unwrap_or(u64::MAX),
        ));
    }
}

#[cfg(test)]
#[path = "gate_tests.rs"]
mod tests;
