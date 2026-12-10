//! META042 C3: block-scoped exclusive holds on the maintenance session, and the
//! per-block backend and worker check (catalog design r3 3.5; accepted 2.2).
use super::*;
use gate::{Gate, Hold};
use std::time::{Duration, Instant};

/// Which foreign engine activity refuses a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendPolicy {
    /// Accepted design 2.2: every other relay session (serving and control) is
    /// idle, outside a transaction, and holds no `backend_xid` or `backend_xmin`.
    Relay,
    /// Catalog design 3.5, additionally: no autovacuum or logical-replication
    /// process anywhere in the cluster, no client backend of another role in the
    /// database, and no other database backend with a `backend_xid` or
    /// `backend_xmin`. Requires `autovacuum = off`, asserted from C4a on.
    Strict,
}

/// Why a block was refused. No pid, role name or query text is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offence {
    RelayBusy,
    Worker,
    ForeignClient,
    Horizon,
}

/// One row of `public.relay_backend_horizons()`, reduced to what the check needs.
#[derive(Clone, Debug, Default)]
pub struct Backend {
    pub relay_role: bool,
    pub backend_type: String,
    pub idle: bool,
    pub in_xact: bool,
    pub xid: bool,
    pub xmin: bool,
    pub own: bool,
}

/// Pure decision over a sample; the block session itself is exempt.
pub fn classify(rows: &[Backend], policy: BackendPolicy) -> Result<(), Offence> {
    for b in rows.iter().filter(|b| !b.own) {
        let worker = b.backend_type.starts_with("autovacuum")
            || b.backend_type.starts_with("logical replication");
        if b.relay_role {
            if b.in_xact || b.xid || b.xmin || !b.idle {
                return Err(Offence::RelayBusy);
            }
        } else if policy == BackendPolicy::Strict {
            if worker {
                return Err(Offence::Worker);
            }
            if b.backend_type == "client backend" {
                return Err(Offence::ForeignClient);
            }
            if b.xid || b.xmin {
                return Err(Offence::Horizon);
            }
        }
    }
    Ok(())
}

/// One sample through the fixed helper on a caller's session (tests): the raw client is only wrapped.
pub fn backend_offence(
    c: &mut postgres::Client,
    policy: BackendPolicy,
) -> Result<Option<Offence>, Error> {
    backend_offence_db(&mut sql::Db::borrow(c), policy)
}

/// One sample through the fixed helper. `Ok(None)` means the check passes.
fn backend_offence_db(c: &mut Client, policy: BackendPolicy) -> Result<Option<Offence>, Error> {
    let rows = c
        .rows(crate::sql::reg::BACKEND_SAMPLE, &[])
        .map_err(rejected)?;
    let sample: Vec<Backend> = rows
        .iter()
        .map(|r| Backend {
            relay_role: r.get::<_, Option<bool>>(0).unwrap_or(false),
            backend_type: r.get(1),
            idle: r.get::<_, Option<bool>>(2).unwrap_or(false),
            in_xact: r.get(3),
            xid: r.get(4),
            xmin: r.get(5),
            own: r.get(6),
        })
        .collect();
    Ok(classify(&sample, policy).err())
}

/// The outcome of a block's backend and worker check (C6: the persistent worker refusal of design 3.5 counts
/// consecutive `Refused(Worker)` blocks).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackendCheck {
    /// The block was refused (or failed) before its check ran.
    #[default]
    NotRun,
    Passed,
    /// The offence that persisted for the whole drain bound.
    Refused(Offence),
}

/// A labelled test seam (`test-hooks` builds only; C6 round 2, C6-SOL-02): called once per block's backend check on
/// this thread, before the real sample. `Some(offence)` refuses the block at once as if that offence had persisted
/// for the drain bound (no live autovacuum or replication worker can exist under the asserted settings); `None`
/// leaves the real check in place.
#[cfg(feature = "test-hooks")]
pub type BackendHook = Box<dyn FnMut() -> Option<Offence>>;
#[cfg(feature = "test-hooks")]
thread_local! {
    static BACKEND_HOOK: std::cell::RefCell<Option<BackendHook>> = const { std::cell::RefCell::new(None) };
}
/// Labelled test fixture (`test-hooks`): install (or clear) the backend-check seam for maintenance on this thread.
#[cfg(feature = "test-hooks")]
pub fn set_backend_hook(f: Option<BackendHook>) {
    BACKEND_HOOK.with(|h| *h.borrow_mut() = f);
}
#[cfg(feature = "test-hooks")]
fn forced_offence() -> Option<Offence> {
    BACKEND_HOOK.with(|h| h.borrow_mut().as_mut().and_then(|f| f()))
}
#[cfg(not(feature = "test-hooks"))]
fn forced_offence() -> Option<Offence> {
    None
}

/// Poll until a clean sample, at most `bound`. Fails closed on a persistent
/// offence and on unavailable observation.
fn await_backends(
    c: &mut Client,
    policy: BackendPolicy,
    bound: Duration,
    check: &mut BackendCheck,
) -> Result<(), Error> {
    // META042 C7b defect 8, second stage (`test-hooks` only): the check is not run.
    if crate::defect::on(crate::defect::Defect::NoBackendCheck) {
        *check = BackendCheck::Passed;
        return Ok(());
    }
    let offence = match forced_offence() {
        Some(offence) => Some(offence),
        None => poll_backends(bound, || backend_offence_db(c, policy))?,
    };
    if let Some(offence) = offence {
        *check = BackendCheck::Refused(offence);
        return Err(Error::Rejected);
    }
    *check = BackendCheck::Passed;
    Ok(())
}

fn poll_backends(
    bound: Duration,
    mut sample: impl FnMut() -> Result<Option<Offence>, Error>,
) -> Result<Option<Offence>, Error> {
    let deadline = Instant::now().checked_add(bound).ok_or(Error::Rejected)?;
    loop {
        let offence = sample()?;
        if offence.is_none() || Instant::now() >= deadline {
            return Ok(offence);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Microseconds of `pg_postmaster_start_time()`: identifies the server instance.
pub(crate) fn server_start(c: &mut Client) -> Result<i64, Error> {
    c.row(crate::sql::reg::SERVER_START, &[])
        .map_err(rejected)
        .map(|r| r.get(0))
}

/// After a failed operation: is the session's server connection gone? A probe
/// that only timed out is not counted as a loss.
pub(crate) fn connection_lost(c: &mut Client) -> bool {
    if c.is_closed() {
        return true;
    }
    let probe = Duration::from_secs(2);
    let start = Instant::now();
    match c.is_valid(probe) {
        Ok(()) => false,
        Err(_) => c.is_closed() || start.elapsed() < probe,
    }
}

/// A failed connection attempt: transport loss (no server, closed, reset or
/// timed out, or the server shutting down or starting up) as opposed to an
/// ordinary refusal by a running server (authentication, database, limits).
pub(crate) fn transport_lost(e: &postgres::Error) -> bool {
    use postgres::error::SqlState;
    match e.as_db_error() {
        None => true,
        Some(db) => [
            SqlState::ADMIN_SHUTDOWN,
            SqlState::CRASH_SHUTDOWN,
            SqlState::CANNOT_CONNECT_NOW,
        ]
        .contains(db.code()),
    }
}

/// Drain in-flight readers (accepted 2.2): `B_drain`, then cancel serving
/// backends with an open transaction, then terminate them after 1 s. If they
/// still hold the gate, the step is abandoned and retried at the next tick.
fn drain(
    c: &mut Client,
    gate: &Gate,
    hold: &mut Hold,
    signal: &mut Signal<'_>,
) -> Result<(), Error> {
    let times = gate.times();
    if hold.drain(times.drain) {
        return Ok(());
    }
    c.rows(crate::sql::reg::DRAIN_CANCEL, &[])
        .map_err(rejected)?;
    if hold.drain(times.escalate) {
        return Ok(());
    }
    terminate_stuck_with_db(c, gate, signal)?;
    if hold.drain(times.escalate) {
        return Ok(());
    }
    Err(Error::Disconnected)
}

/// A labelled test seam (`test-hooks` builds only; POSTC8-ASTRA-02): called with each exit sample of the startup
/// drain (`true`: an incarnation this drain signalled is still present) on this thread; it returns the value the
/// drain uses, so a test can make the first sample positive and observe that R0 waits for an absent one.
#[cfg(feature = "test-hooks")]
pub type PresenceHook = Box<dyn FnMut(bool) -> bool>;
#[cfg(feature = "test-hooks")]
thread_local! {
    static PRESENCE_HOOK: std::cell::RefCell<Option<PresenceHook>> = const { std::cell::RefCell::new(None) };
}
/// Labelled test fixture (`test-hooks`): install (or clear) the startup drain's exit-sample seam on this thread.
#[cfg(feature = "test-hooks")]
pub fn set_presence_hook(f: Option<PresenceHook>) {
    PRESENCE_HOOK.with(|h| *h.borrow_mut() = f);
}
#[cfg(feature = "test-hooks")]
fn presence(sampled: bool) -> bool {
    PRESENCE_HOOK.with(|h| h.borrow_mut().as_mut().map_or(sampled, |f| f(sampled)))
}
#[cfg(not(feature = "test-hooks"))]
fn presence(sampled: bool) -> bool {
    sampled
}

/// R0 is closed to new readers. Before taking the custody snapshot, wait for the old guards and any backend
/// transactions whose caller disconnected. Confirm that backends signalled by this drain have exited.
pub(crate) fn drain_startup(c: &mut Client, gate: &Arc<Gate>) -> Result<(), Error> {
    let mut hold = gate.request()?;
    let mut terminated = Vec::new();
    drain(c, gate, &mut hold, &mut |c, backend| {
        let signalled = signal_incarnation(c, backend)?;
        if signalled {
            terminated.push(backend);
        }
        Ok(signalled)
    })?;
    let (pids, starts): (Vec<i32>, Vec<i64>) = terminated.into_iter().unzip();
    let offence = poll_backends(gate.times().drain, || {
        let busy = backend_offence_db(c, BackendPolicy::Relay)?;
        if busy.is_some() || pids.is_empty() {
            return Ok(busy);
        }
        let present: bool = c
            .row(crate::sql::reg::DRAIN_PRESENT, &[&pids, &starts])
            .map_err(rejected)?
            .get(0);
        Ok(presence(present).then_some(Offence::RelayBusy))
    })?;
    if offence.is_some() {
        return Err(Error::Disconnected);
    }
    Ok(())
}

/// The drain's termination step: every serving backend still in an open
/// transaction is terminated. A uniquely registered incarnation (pid and
/// `backend_start`) is made provisional first; it becomes an expected loss only
/// if this drain's own `pg_terminate_backend` for that exact incarnation
/// returned true. No row, false, or an SQL error withdraws it (fail closed), and
/// a loss reported meanwhile then closes the gate. The second sample narrows,
/// but does not close, the window between sampling and the pid-based signal.
pub fn terminate_stuck(c: &mut postgres::Client, gate: &Gate) -> Result<(), Error> {
    terminate_stuck_db(&mut sql::Db::borrow(c), gate)
}

fn terminate_stuck_db(c: &mut Client, gate: &Gate) -> Result<(), Error> {
    terminate_stuck_with_db(c, gate, &mut signal_incarnation)
}

/// The drain's signalling statement for one incarnation: `Ok(true)` only if
/// the signal was sent to exactly that incarnation.
pub type Signal<'a> = dyn FnMut(&mut Client<'_>, (i32, i64)) -> Result<bool, Error> + 'a;

/// `terminate_stuck` with the signalling statement supplied, so tests can make
/// its outcome and timing deterministic. Production passes `signal_incarnation`.
/// The caller's raw client (tests) is only wrapped; the signal receives the wrapped session.
#[doc(hidden)]
pub fn terminate_stuck_with(
    c: &mut postgres::Client,
    gate: &Gate,
    signal: &mut Signal<'_>,
) -> Result<(), Error> {
    terminate_stuck_with_db(&mut sql::Db::borrow(c), gate, signal)
}

fn terminate_stuck_with_db(
    c: &mut Client,
    gate: &Gate,
    signal: &mut Signal<'_>,
) -> Result<(), Error> {
    let stuck = c
        .rows(crate::sql::reg::DRAIN_STUCK, &[])
        .map_err(rejected)?;
    let mut result = Ok(());
    for row in stuck {
        let backend: (i32, i64) = (row.get(0), row.get(1));
        let provisional = gate.begin_termination(backend);
        let outcome = signal(c, backend);
        if let Some(termination) = provisional {
            gate.finish_termination(termination, matches!(outcome, Ok(true)));
        }
        if let Err(e) = outcome {
            if result.is_ok() {
                result = Err(e);
            }
        }
    }
    result
}

/// Signal exactly this incarnation: true only if one row matched and
/// `pg_terminate_backend` reported that the signal was sent.
#[doc(hidden)]
pub fn signal_incarnation(c: &mut Client, backend: (i32, i64)) -> Result<bool, Error> {
    let rows = c
        .rows(crate::sql::reg::DRAIN_TERMINATE, &[&backend.0, &backend.1])
        .map_err(rejected)?;
    Ok(match rows.as_slice() {
        [only] => only.try_get::<_, bool>(0).unwrap_or(false),
        _ => false,
    })
}

/// How a block's hold ends (META042 C5b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Release {
    /// An unpositioned hold (the cut, the sweep): the current gap and its budget continue.
    Keep,
    /// A positioned block completed: a new gap with this many permits (design 3.4 gap budgets).
    Gap(u64),
}

/// META042 C5b: the XID alignment of one block around the hold (design 3.4). `before` runs outside the gate (the
/// segment-start permit cap and pre-burn); `under` runs under the exclusive hold after the drain and the server
/// check, before the backend check (the reservation, the burn and `N = t_i`); `release` chooses the next gap.
pub(crate) trait Align {
    fn before(&mut self, c: &mut Client, gate: &Gate) -> Result<(), Error>;
    fn under(&mut self, c: &mut Client, gate: &Gate) -> Result<(), Error>;
    fn release(&mut self, c: &mut Client) -> Release;
}

/// An unpositioned hold: no burn, and the gap continues.
pub(crate) struct Unpositioned;
impl Align for Unpositioned {
    fn before(&mut self, _: &mut Client, _: &Gate) -> Result<(), Error> {
        Ok(())
    }
    fn under(&mut self, _: &mut Client, _: &Gate) -> Result<(), Error> {
        Ok(())
    }
    fn release(&mut self, _: &mut Client) -> Release {
        Release::Keep
    }
}

/// Run `op` as one maintenance block: align's pre-burn, request the exclusive gate, drain, check the server
/// instance, align's burn, check the engine's other backends, run, then release into the gap align chooses.
/// An `Err` is a gate, alignment or check failure before `op` ran; `op`'s own result is returned inside `Ok`.
pub(crate) fn block<R>(
    c: &mut Client,
    gate: &Arc<Gate>,
    policy: BackendPolicy,
    align: &mut dyn Align,
    check: &mut BackendCheck,
    op: impl FnOnce(&mut Client) -> R,
) -> Result<R, Error> {
    align.before(c, gate)?;
    let mut hold = gate.request()?;
    let ready = (|| {
        drain(c, gate, &mut hold, &mut signal_incarnation)?;
        if let Some(start) = gate.server_start() {
            if server_start(c)? != start {
                // Detected restart: serving stays closed until startup succeeds again.
                gate.close();
                return Err(Error::Disconnected);
            }
        }
        align.under(c, gate)?;
        await_backends(c, policy, gate.times().drain, check)
    })();
    let result = ready.map(|()| op(c));
    match align.release(c) {
        Release::Gap(budget) => hold.finish(Some(budget)),
        Release::Keep => drop(hold),
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn relay(idle: bool, in_xact: bool, xid: bool) -> Backend {
        Backend {
            relay_role: true,
            backend_type: "client backend".into(),
            idle,
            in_xact,
            xid,
            ..Backend::default()
        }
    }
    fn other(kind: &str, xmin: bool) -> Backend {
        Backend {
            backend_type: kind.into(),
            xmin,
            ..Backend::default()
        }
    }
    #[test]
    fn relay_policy_refuses_only_busy_relay_sessions() {
        use BackendPolicy::*;
        let idle = relay(true, false, false);
        assert_eq!(classify(std::slice::from_ref(&idle), Relay), Ok(()));
        for busy in [
            relay(false, false, false),
            relay(true, true, false),
            relay(true, false, true),
        ] {
            assert_eq!(
                classify(&[idle.clone(), busy], Relay),
                Err(Offence::RelayBusy)
            );
        }
        let own = Backend {
            own: true,
            ..relay(false, true, true)
        };
        assert_eq!(classify(&[own], Strict), Ok(()));
        let workers = [
            other("autovacuum launcher", false),
            other("client backend", true),
        ];
        assert_eq!(classify(&workers, Relay), Ok(()));
    }
    #[test]
    fn strict_policy_refuses_each_foreign_backend_type() {
        use BackendPolicy::Strict;
        for (row, offence) in [
            (other("autovacuum launcher", false), Offence::Worker),
            (other("autovacuum worker", false), Offence::Worker),
            (
                other("logical replication launcher", false),
                Offence::Worker,
            ),
            (
                other("logical replication apply worker", false),
                Offence::Worker,
            ),
            (other("client backend", false), Offence::ForeignClient),
            (other("parallel worker", true), Offence::Horizon),
        ] {
            assert_eq!(
                classify(&[relay(true, false, false), row], Strict),
                Err(offence)
            );
        }
        assert_eq!(classify(&[other("checkpointer", false)], Strict), Ok(()));
    }
}
