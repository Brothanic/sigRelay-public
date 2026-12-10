#![forbid(unsafe_code)]
//! U6: local-development PostgreSQL adapter. V2-META-001/011/040/043.
//! Connection configuration contains service identity only, never client identity.
use postgres::Config;
use sigrelay_relay_interface::{storage::*, *};
use sigrelay_wire::contexts::MessageHeader;
use sql::{Db as Client, Exec, Tx as Transaction};
use std::sync::Arc;
pub mod blocks;
pub mod capacity;
mod control;
pub mod crash;
pub mod custody;
pub mod defect;
pub mod events;
pub mod gate;
mod inventory;
pub mod maintenance;
mod messages;
#[cfg(feature = "test-hooks")]
pub mod observations;
mod output;
pub mod pool;
mod releases;
pub mod round;
pub mod sql;
pub const SCHEMA: &str = crate::sql::reg::SCHEMA;
pub const WINDOW_MS: i64 = 600_000;
pub const REWRITE: [&str; 5] = [
    "devices",
    "directions",
    "entitlements",
    "replay",
    "bootstrap_releases",
];
/// A caller-injected relay clock. From META042 CLOCK only the labelled test relay clock (`test-hooks` builds,
/// [`Store::set_test_clock`]) takes one; production relay time is maintenance's durable high-water clock.
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;
pub struct Store {
    client: Client<'static>,
    /// Labelled test relay clock (`test-hooks`, decision CLOCK-D3 T2(a)): this session reads relay time from it, and
    /// a maintenance started on this session uses it as its source.
    #[cfg(feature = "test-hooks")]
    test_clock: Option<Clock>,
    #[cfg(feature = "test-hooks")]
    fixture_enrollment: Option<AuthorityId>,
    /// Labelled test host for `initialize` on this session (`test-hooks`, CLOCK-D3 T2(b)).
    #[cfg(feature = "test-hooks")]
    test_host: Option<Arc<maintenance::TestHost>>,
    permit: Option<maintenance::Permit>,
    wake: Option<events::Wakeups>,
    /// The gate this session was connected under, and its identity there (C3).
    gate: Option<Arc<gate::Gate>>,
    token: Option<u64>,
    /// This session's server connection was found lost and reported once.
    lost: bool,
    /// Labelled test fixture only (`set_admission_hook`, `test-hooks` builds); nothing in production builds.
    hook: custody::hooks::Slot,
}
impl Drop for Store {
    fn drop(&mut self) {
        if let (Some(gate), Some(token)) = (&self.gate, self.token) {
            gate.deregister(token);
        }
    }
}
/// The serving permit is valid (a field-level check, usable while a transaction borrows the client).
fn healthy(permit: &Option<maintenance::Permit>) -> Result<(), Error> {
    if permit.as_ref().is_some_and(|p| p.healthy()) {
        Ok(())
    } else {
        Err(Error::Disconnected)
    }
}
fn rejected<T>(_: T) -> Error {
    Error::Rejected
}
/// Storage unavailability (V2-RELAY-022: the relay could not process the request; TRY_LATER, no entries, no state
/// change) is decided from the SQLSTATE (pinned PostgreSQL 18.6 `errcodes.txt`) at three levels: whole classes, single
/// conditions in mixed classes, and the server-reported source of the two codes PostgreSQL shares between a file
/// failure and an SQL check. Every such error ends the statement and rolls its transaction back, so the request changed
/// nothing; the serving SQL is the relay's own and binds only values checked before, so none of these conditions is a
/// property of the request, and the same request succeeds once the engine or its storage is back. Write COMMIT
/// failures never reach this classification (`NO_ANSWER`).
///
/// Whole classes (RWO-SOL-09): 08 connection exception; 53 insufficient resources; 58 system error, an OS call on a
/// server file failed (58000 system_error, 58030 io_error, 58P01 undefined_file, 58P02 duplicate_file, 58P03
/// file_name_too_long; `errcode_for_file_access` maps ENOENT, EEXIST, EIO and ENAMETOOLONG here); and XX internal
/// error (XX000 internal_error, also that mapping's code for any unlisted errno; XX001 data_corrupted, an invalid page
/// or short relation read; XX002 index_corrupted). Class XX is an outage, not a refusal, for the same reason as class
/// 58: it reports the engine's own state, and repair (REINDEX, a restore) lets the same request succeed. REJECTED is
/// final for the sender (V2-REQ-002 shows a REJECTED request as not found; V2-RECV-038 ends the send), which would turn
/// a relay fault into a lost send, while TRY_LATER retries end at the send deadline (V2-RECV-037).
const UNAVAILABLE_CLASSES: [&str; 4] = ["08", "53", "58", "XX"];
/// Single conditions of the mixed classes 25, 40, 55 and 57, whose other codes stay request errors (RWO-SOL-01, -06).
/// The timeouts marked as ending the session also close the connection, which the lost-connection path reports the
/// same way.
const UNAVAILABLE: [&str; 10] = [
    "57014", // query_canceled: statement_timeout, the gate drain's cancel
    "55P03", // lock_not_available
    "40001", // serialization_failure
    "40P01", // deadlock_detected
    "25P03", // idle_in_transaction_session_timeout (ends the session)
    "25P04", // transaction_timeout (ends the session)
    "57P01", // admin_shutdown
    "57P02", // crash_shutdown
    "57P03", // cannot_connect_now
    "57P05", // idle_session_timeout (ends the session)
];
/// The codes `errcode_for_file_access` (18.6 `elog.c`) shares with SQL checks: 42501 insufficient_privilege for EPERM,
/// EACCES and EROFS, 42809 wrong_object_type for ENOTDIR, EISDIR and ENOTEMPTY. They are storage unavailability only
/// when the server reports them from a [`FILE_LAYER`] source; from anywhere else (the privilege, row-security and
/// object checks, a PL/pgSQL raise) they stay request errors.
const FILE_ACCESS_SHARED: [&str; 2] = ["42501", "42809"];
/// The backend source files (the error's `F` field, a base name) whose file-access reports a serving statement can
/// reach in 18.6: relation storage (md.c), virtual and temporary files (fd.c, buffile.c), sort, tuplestore and
/// executor spill files, transaction status (slru.c), relation mapping and cache, dynamic shared memory, sync requests
/// and WAL. None of them raises 42501 or 42809 for an SQL check.
const FILE_LAYER: [&str; 15] = [
    "md.c",
    "fd.c",
    "buffile.c",
    "logtape.c",
    "tuplestore.c",
    "sharedtuplestore.c",
    "nodeAgg.c",
    "nodeHashjoin.c",
    "slru.c",
    "relmapper.c",
    "relcache.c",
    "dsm.c",
    "dsm_impl.c",
    "sync.c",
    "xlog.c",
];
/// An engine condition, not the request, ended a serving statement: a closed connection, an
/// [`UNAVAILABLE_CLASSES`] class, an [`UNAVAILABLE`] condition, or a [`FILE_ACCESS_SHARED`] code from the
/// [`FILE_LAYER`]. Local SQL admission refusals (`SqlError::Refused`) and every other SQLSTATE are request errors.
fn transient(e: &sql::SqlError) -> bool {
    let sql::SqlError::Db(e) = e else {
        return false;
    };
    e.is_closed()
        || e.as_db_error().is_some_and(|db| {
            let code = db.code().code();
            let file_layer = db.file().is_some_and(|f| FILE_LAYER.contains(&f));
            UNAVAILABLE_CLASSES.iter().any(|c| code.starts_with(c))
                || UNAVAILABLE.contains(&code)
                || (file_layer && FILE_ACCESS_SHARED.contains(&code))
        })
}
/// A serving SQL failure before COMMIT: an outage (`Disconnected`, container TRY_LATER, V2-RELAY-022) when
/// [`transient`], otherwise a refusal of the request.
fn sql_refusal(e: sql::SqlError) -> Error {
    if transient(&e) {
        Error::Disconnected
    } else {
        Error::Rejected
    }
}
/// Read relay time from the session's fields alone, so a transaction may borrow
/// the client meanwhile. `test` is the labelled test relay clock (`test-hooks`).
fn relay_time(permit: &Option<maintenance::Permit>, test: Option<&Clock>) -> Result<i64, Error> {
    if let Some(clock) = test {
        return number(clock());
    }
    permit
        .as_ref()
        .ok_or(Error::Disconnected)?
        .clocks
        .relay_time()
}
fn number(n: u64) -> Result<i64, Error> {
    i64::try_from(n).map_err(rejected)
}
impl Store {
    /// Only Unix peer service connections; no password, TCP or TLS-user state. Relay time is not an argument (CLOCK):
    /// an attached session reads maintenance's durable high-water clock.
    pub fn connect(
        socket: &std::path::Path,
        port: u16,
        database: &str,
        role: &str,
    ) -> Result<Self, Error> {
        Self::establish(socket, port, database, role).map_err(|(e, _)| e)
    }
    /// Labelled test relay clock (`test-hooks` builds only; decision CLOCK-D3 T2(a)): every relay-time read of this
    /// session returns `clock()`, and a maintenance started on this session reads relay time from it, as the
    /// caller-injected clock did before CLOCK. Production builds have no way to set one.
    #[cfg(feature = "test-hooks")]
    pub fn set_test_clock(&mut self, clock: Clock) {
        self.test_clock = Some(clock);
    }
    /// Labelled test host (`test-hooks` builds only; CLOCK-D3 T2(b)) for `initialize` on this session.
    #[cfg(feature = "test-hooks")]
    pub fn set_test_host(&mut self, host: Arc<maintenance::TestHost>) {
        self.test_host = Some(host);
    }
    /// The host source for this unattached session's bootstrap record.
    fn bootstrap_source(&self) -> maintenance::host::Source {
        #[cfg(feature = "test-hooks")]
        {
            if let Some(h) = &self.test_host {
                return maintenance::host::Source::Test(h.clone());
            }
            if let Some(c) = &self.test_clock {
                return maintenance::host::Source::Override(c.clone());
            }
        }
        maintenance::host::Source::Real
    }
    /// Connect and check settings. The flag says whether a failure was a lost
    /// server connection (transport loss), not an ordinary refusal.
    pub(crate) fn establish(
        socket: &std::path::Path,
        port: u16,
        database: &str,
        role: &str,
    ) -> Result<Self, (Error, bool)> {
        let mut store = Self::open(socket, port, database, role)?;
        if let Err(e) = maintenance::assert_settings_db(&mut store.client) {
            let lost = blocks::connection_lost(&mut store.client);
            return Err((e, lost));
        }
        Ok(store)
    }
    /// `establish` without the settings check (`Maintenance::connect_maintenance` runs it and keeps the reason).
    pub(crate) fn open(
        socket: &std::path::Path,
        port: u16,
        database: &str,
        role: &str,
    ) -> Result<Self, (Error, bool)> {
        let mut config = Config::new();
        config
            .host_path(socket)
            .port(port)
            .dbname(database)
            .user(role)
            .connect_timeout(std::time::Duration::from_secs(5))
            .notice_callback(|_| {});
        let client = Client::connect(&config).map_err(|e| {
            let lost = match &e {
                sql::SqlError::Db(e) => blocks::transport_lost(e),
                sql::SqlError::Refused(_) => false,
            };
            (Error::Rejected, lost)
        })?;
        Ok(Self {
            client,
            #[cfg(feature = "test-hooks")]
            test_clock: None,
            #[cfg(feature = "test-hooks")]
            fixture_enrollment: None,
            #[cfg(feature = "test-hooks")]
            test_host: None,
            permit: None,
            wake: None,
            gate: None,
            token: None,
            lost: false,
            hook: Default::default(),
        })
    }
    /// Retire a serving session before a bounded host reuses its connection slot.
    /// Client Drop sends Terminate but does not await the PostgreSQL backend exit.
    /// The maintenance observer owns a separate, already established connection.
    pub fn close_confirmed(mut self, observer: &mut Store) -> Result<(), Error> {
        let gate = self.permit.as_ref().map(|p| p.gate.clone());
        let _guard = match &gate {
            Some(g) => Some(g.read()?),
            None => None,
        };
        if self.lost {
            return Err(Error::Disconnected);
        }
        let pid: i32 = match self.client.row(crate::sql::reg::BACKEND_PID, &[]) {
            Ok(row) => row.get(0),
            Err(_) => {
                if let Some(g) = &gate {
                    self.observe_loss(g);
                }
                return Err(Error::Rejected);
            }
        };
        drop(self);
        // The observer is usually the maintenance session; its loss is a loss too.
        let observer_gate = observer.permit.as_ref().map(|p| p.gate.clone()).or(gate);
        let deadline = std::time::Instant::now()
            .checked_add(std::time::Duration::from_secs(5))
            .ok_or(Error::Disconnected)?;
        loop {
            let active: bool = observer
                .client
                .row(crate::sql::reg::BACKEND_EXISTS, &[&pid])
                .map_err(|_| {
                    if let Some(g) = &observer_gate {
                        observer.observe_loss(g);
                    }
                    Error::Rejected
                })?
                .get(0);
            if !active {
                return Ok(());
            }
            if std::time::Instant::now() >= deadline {
                return Err(Error::Disconnected);
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    /// Fresh namespace only; never resets or restores existing relay state. Creates the permanent slot pool, which
    /// holds all custody, and the metadata pairs (META-042 C4a, C4b); a failure part-way is refused at startup.
    /// Bootstrap only: refused, before any SQL, on a Store attached to a gate.
    pub fn initialize(&mut self) -> Result<(), Error> {
        self.initialize_fixture(pool::PAD_LEN, true)
    }
    /// Labelled test fixture (design 5.1, bootstrap refusal): `initialize` with another reloption pad or without
    /// the last-page fill. Anything but `(pool::PAD_LEN, true)` is refused, by the bootstrap's L check or by the
    /// closed schema.
    #[doc(hidden)]
    pub fn initialize_fixture(&mut self, pad: u16, fill_last_page: bool) -> Result<(), Error> {
        self.bootstrap_fixture(pad, fill_last_page, false)
    }
    /// Labelled test fixture (FRESH-C4A-03): `initialize` with a dead slot `pg_class` row version left before the
    /// catalog VACUUM, which that VACUUM would remove. Always refused, by the pre-vacuum raw L observation.
    #[doc(hidden)]
    pub fn initialize_fixture_dead_row(&mut self) -> Result<(), Error> {
        self.bootstrap_fixture(pool::PAD_LEN, true, true)
    }
    fn bootstrap_fixture(&mut self, pad: u16, fill: bool, dead: bool) -> Result<(), Error> {
        if self.permit.is_some() || self.gate.is_some() {
            return Err(Error::Rejected);
        }
        // CLOCK (C5a interpretation 14): the bootstrap record carries a real host reading, `cov = hw = (E, β, W, W)`,
        // so the first startup in the same boot is on time instead of counting a cross-boot miss.
        let stamp = maintenance::host::bootstrap_stamp(&self.bootstrap_source())?;
        pool::bootstrap(&mut self.client, stamp, pad, fill, dead)?;
        self.assert_schema()
    }
    /// Re-assert the asserted server settings on this store's own session (tests: the parser-relevant settings stay
    /// at their asserted values after the adapter's statements have run on it). No new statement: the startup check.
    #[doc(hidden)]
    pub fn assert_session_settings(&mut self) -> Result<(), Error> {
        maintenance::assert_settings_db(&mut self.client)
    }
    /// Labelled test fixture (META042 C4b capacity cases): observe or abort this store's admissions at their stages.
    /// Exists only with the `test-hooks` feature (this crate's own test builds; C4B-SOL-02).
    #[cfg(feature = "test-hooks")]
    pub fn set_admission_hook(&mut self, hook: Option<custody::Hook>) {
        self.hook = hook;
    }
    /// Latch this per-connection source before the first FETCH/serve call.
    pub fn events(&self) -> Result<events::Wakeups, Error> {
        self.wake.clone().ok_or(Error::Disconnected)
    }
    /// Under the read guard once attached; unattached it is operator setup.
    pub fn assert_schema(&mut self) -> Result<(), Error> {
        if self.permit.is_some() {
            self.guarded(0, |s| maintenance::assert_schema(&mut s.client))
        } else {
            maintenance::assert_schema(&mut self.client)
        }
    }
    /// Operator/test setup deliberately has no arbitrary-SQL product API.
    pub fn provision(&mut self, direction: &Direction, device: &Device) -> Result<(), Error> {
        self.provision_all(&[(direction, device)])
    }
    /// All directions/devices are installed or rolled back together.
    pub fn provision_all(&mut self, entries: &[(&Direction, &Device)]) -> Result<(), Error> {
        self.admin(|s| s.provision_inner(entries.iter().map(|&(d, dev)| (d, dev, None))))
    }

    /// Install one explicitly identified I4 relationship. Batch provisioning is also
    /// used for unrelated directions and cannot infer this binding from account IDs.
    pub fn provision_pair(
        &mut self,
        forward: (&Direction, &Device),
        reverse: (&Direction, &Device),
    ) -> Result<(), Error> {
        let (a, b) = (forward.0, reverse.0);
        if (a.direction, b.direction) != (0x8300, 0x8301)
            || a.sender != b.recipient
            || a.recipient != b.sender
            || a.queue == b.queue
            || a.context == b.context
        {
            return Err(Error::Rejected);
        }
        self.admin(|s| {
            s.provision_inner([
                (a, forward.1, Some(b.queue.as_slice())),
                (b, reverse.1, Some(a.queue.as_slice())),
            ])
        })
    }

    fn provision_inner<'a>(
        &mut self,
        entries: impl IntoIterator<Item = (&'a Direction, &'a Device, Option<&'a [u8]>)>,
    ) -> Result<(), Error> {
        // Design 3.3: only a retention of the menu (the attached maintenance's; the product menu before attachment).
        let menu = match &self.permit {
            Some(p) => p.pool.menu()?,
            None => pool::MENU.to_vec(),
        };
        let mut tx = self.client.transaction().map_err(rejected)?;
        #[cfg(feature = "test-hooks")]
        let enrollment = self.fixture_enrollment.as_ref().map(|id| id.as_slice());
        #[cfg(not(feature = "test-hooks"))]
        let enrollment: Option<&[u8]> = None;
        for (d, device, mirror_queue) in entries {
            if device.account != d.recipient || !menu.contains(&number(d.retention_ms)?) {
                return Err(Error::Rejected);
            }
            tx.exec(
                crate::sql::reg::INSERT_DIRECTION,
                &[
                    &&d.route[..],
                    &&d.queue[..],
                    &&d.sender[..],
                    &&d.recipient[..],
                    &number(d.retention_ms)?,
                    &&d.context[..],
                    &&d.item[..],
                    &&d.key_id[..],
                    &number(d.indices[0])?,
                    &number(d.indices[1])?,
                    &i32::from(d.direction),
                    &mirror_queue,
                ],
            )
            .map_err(rejected)?;
            tx.exec(
                crate::sql::reg::INSERT_DEVICE,
                &[
                    &&device.device[..],
                    &&device.account[..],
                    &number(device.generation)?,
                    &enrollment,
                ],
            )
            .map_err(rejected)?;
            tx.exec(
                crate::sql::reg::INSERT_ENTITLEMENT,
                &[
                    &&device.device[..],
                    &&d.queue[..],
                    &number(device.enrolled_after)?,
                    &0i64,
                    &0i64,
                ],
            )
            .map_err(rejected)?;
        }
        tx.commit().map_err(rejected)
    }
    /// Resolve the enrollment for an already verified device binding. The
    /// trusted host pins this value when it installs keys, or during Login.
    /// Request dispatch must use the pinned value.
    pub fn bind_enrollment(&mut self, mut p: Principal) -> Result<Principal, Error> {
        let read = |s: &mut Self| {
            let row = s
                .client
                .maybe(
                    crate::sql::reg::ENROLLMENT,
                    &[&&p.device[..], &&p.account[..], &number(p.generation)?],
                )
                .map_err(sql_refusal)?
                .ok_or(Error::Rejected)?;
            authority_id(&row, "enrollment")
        };
        p.enrollment = if self.permit.is_some() {
            self.guarded(0, read)?
        } else {
            read(self)?
        };
        Ok(p)
    }

    /// Adds a static development receiving device at the current queue head.
    /// This is a host operation. The supplied sequence floor must match that
    /// head when enrollment acquires the admission lock.
    pub fn enroll(&mut self, queue: [u8; 32], device: &Device) -> Result<(), Error> {
        self.admin(|s| s.enroll_inner(queue, device))
    }
    fn enroll_inner(&mut self, queue: [u8; 32], device: &Device) -> Result<(), Error> {
        let mut tx = self.client.transaction().map_err(rejected)?;
        tx.run(crate::sql::reg::ADVISORY_LOCK).map_err(rejected)?;
        let head = tx
            .row(crate::sql::reg::ENROLL_FLOOR, &[&&queue[..]])
            .map_err(rejected)?;
        let owner: Vec<u8> = head.get("recipient");
        let seq: i64 = head.get("seq");
        let ordinal: i64 = head.get("ordinal");
        if owner.as_slice() != device.account || seq != number(device.enrolled_after)? {
            return Err(Error::Rejected);
        }
        tx.exec(
            crate::sql::reg::INSERT_DEVICE,
            &[
                &&device.device[..],
                &&device.account[..],
                &number(device.generation)?,
                &None::<&[u8]>,
            ],
        )
        .map_err(rejected)?;
        tx.exec(
            crate::sql::reg::INSERT_ENTITLEMENT,
            &[&&device.device[..], &&queue[..], &seq, &seq, &ordinal],
        )
        .map_err(rejected)?;
        tx.commit().map_err(rejected)
    }
    /// Run one SQL-bearing operation under the read guard, after taking its XID
    /// permits. A lost server connection closes the gate (detected crash).
    fn guarded<R>(
        &mut self,
        permits: u64,
        op: impl FnOnce(&mut Self) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let gate = self
            .permit
            .as_ref()
            .ok_or(Error::Disconnected)?
            .gate
            .clone();
        if self.lost {
            // A dead session is retired: no SQL and no second loss report.
            return Err(Error::Disconnected);
        }
        let mut guard = gate.read()?;
        guard.take(permits)?;
        healthy(&self.permit)?;
        let result = op(self);
        if result.is_err() {
            self.observe_loss(&gate);
        }
        drop(guard);
        result
    }
    /// Report this session's lost connection to the gate exactly once. Unless
    /// the drain terminated it, the gate closes (detected crash or restart).
    pub(crate) fn observe_loss(&mut self, gate: &gate::Gate) {
        if !self.lost && blocks::connection_lost(&mut self.client) {
            self.lost = true;
            gate.session_lost(self.token);
        }
    }
    /// Operator writes: gated once attached; before attachment they are the
    /// bootstrap setup, which runs before maintenance starts and serving opens.
    fn admin<R>(&mut self, op: impl FnOnce(&mut Self) -> Result<R, Error>) -> Result<R, Error> {
        if self.permit.is_some() {
            self.guarded(1, op)
        } else {
            op(self)
        }
    }
    fn pool(&self) -> Result<Arc<custody::Shared>, Error> {
        Ok(self
            .permit
            .as_ref()
            .ok_or(Error::Disconnected)?
            .pool
            .clone())
    }
    /// Bracket one MVCC snapshot with relay-time readings. The maintenance
    /// share pins the serving generation and its elapsed-clock baseline.
    fn observe_read(
        &mut self,
        principal: Principal,
        queue: [u8; 32],
    ) -> Result<(postgres::Row, i64, i64), Error> {
        #[cfg(feature = "test-hooks")]
        let test = self.test_clock.as_ref();
        #[cfg(not(feature = "test-hooks"))]
        let test = None;
        let permit = &self.permit;
        let time = || relay_time(permit, test).map_err(|_| Error::Disconnected);
        let before = time()?;
        let authority = authorize(&mut self.client, principal, queue)?;
        let after = time()?;
        healthy(permit)?;
        if after < before {
            return Err(Error::Disconnected);
        }
        Ok((authority, before, after))
    }

    /// One initial read cut and at most two retries if expiry and a concurrent write overlap.
    const READ_ATTEMPTS: usize = 3;

    /// Fetch (META042 C4b, design 3.10) without waiting for the admission key.
    fn fetch(&mut self, r: Read, grant: &mut Option<AuthorityId>) -> Result<Vec<Vec<u8>>, Error> {
        if r.limit == 0 || usize::from(r.limit) > round::fetch::MAX_LIMIT {
            return Err(Error::Rejected);
        }
        let pool = self.pool()?;
        let wake = self.wake.clone().ok_or(Error::Disconnected)?;
        if !wake.bound_to(r.queue, r.principal.device)? {
            authorize(&mut self.client, r.principal, r.queue)?;
            // A commit before the selection snapshot is visible there. A
            // commit after it signals the already-bound wake source.
            wake.bind(r.queue, r.principal.device)?;
        }
        for _ in 0..Self::READ_ATTEMPTS {
            let (authority, t0, t1) = self.observe_read(r.principal, r.queue)?;
            let selected = authority_id(&authority, "grant_id")?;
            if grant.is_some_and(|pinned| pinned != selected) {
                return Err(Error::Rejected);
            }
            let enrolled: i64 = authority.get("enrolled");
            let head: i64 = authority.get("seq");
            // A cursor outside PostgreSQL's sequence range is beyond every position.
            let after = i64::try_from(r.after).unwrap_or(i64::MAX).max(enrolled);
            // Maintenance preserves custody. Serialized admissions can only
            // add positions above this committed head.
            let mirror = authority.get::<_, Option<&[u8]>>("mirror_queue").is_some();
            let read_markers = |client: &mut Client<'_>, at| {
                if mirror {
                    releases::read(client, &r.queue, after, head, at, t1)
                } else {
                    Ok(Vec::new())
                }
            };
            let markers = read_markers(&mut self.client, t0)?;
            let messages = messages::custody(&mut self.client, r, after, head, t0, &pool)?;
            let through = u64::try_from(t1).map_err(|_| Error::Disconnected)?;
            let page = output::page(r.queue, &messages, &markers, r.limit);
            let deferred = page.as_ref().ok().and_then(|(_, deferred)| *deferred);
            let relevant = |seq| deferred.is_none_or(|last| seq <= last);
            // Removing a later entry leaves the emitted prefix (including companions)
            // and its first deferred position intact under both limits. With no
            // deferred position, or no proved page, consider every candidate.
            let expired = messages
                .iter()
                .any(|m| m.expires < t1 && u64::try_from(m.seq).ok().is_none_or(relevant))
                || markers.iter().any(|m| {
                    !m.retained(through)
                        && m.entry(&r.queue)
                            .is_none_or(|entry| relevant(entry.sequence()))
                });
            let (page, _) = if expired {
                let markers = read_markers(&mut self.client, t1)?;
                let messages = messages::custody(&mut self.client, r, after, head, t1, &pool)?;
                output::page(r.queue, &messages, &markers, r.limit)
            } else {
                page
            }?;
            // A fresh authorization fences the direct Storage handoff.
            let current = authorize(&mut self.client, r.principal, r.queue)?;
            let floor: i64 = current.get("enrolled");
            if authority_id(&current, "grant_id")? != selected || floor > enrolled {
                return Err(Error::Rejected);
            }
            // The maintenance share excludes cleanup. Every serving write that
            // changes the eligible prefix must move the head or the floor.
            // With both unchanged, the second selection is exact at t1.
            if !expired || (floor == enrolled && current.get::<_, i64>("seq") == head) {
                *grant = Some(selected);
                return Ok(page);
            }
        }
        Err(NO_ANSWER)
    }

    fn high_water(
        &mut self,
        principal: Principal,
        queue: [u8; 32],
        pool: &custody::Shared,
    ) -> Result<Vec<Vec<u8>>, Error> {
        for _ in 0..Self::READ_ATTEMPTS {
            let (row, t0, t1) = self.observe_read(principal, queue)?;
            let (mut count, earliest) = messages::backlog(&mut self.client, queue, &row, t0, pool)?;
            let expired = earliest.is_some_and(|expires| expires < t1);
            if expired {
                (count, _) = messages::backlog(&mut self.client, queue, &row, t1, pool)?;
            }
            let current = authorize(&mut self.client, principal, queue)?;
            // A recount at t1 also needs the cursor from the first snapshot:
            // a concurrent CURSOR can change the count without moving the head.
            if !expired
                || ["seq", "ordinal", "cursor_seq", "cursor_ordinal"]
                    .into_iter()
                    .all(|col| current.get::<_, i64>(col) == row.get::<_, i64>(col))
            {
                return output::high(queue, &row, count);
            }
        }
        Err(NO_ANSWER)
    }
    fn dispatch(
        &mut self,
        input: Input<'_>,
        header: Option<MessageHeader>,
        stale_session: bool,
    ) -> Result<Vec<Vec<u8>>, Error> {
        let pool = self.pool()?;
        if let Input::HighWater { principal, queue } = input {
            return self.high_water(principal, queue, &pool);
        }
        let mut tx = self.client.transaction().map_err(sql_refusal)?;
        // Lock before reading state. The exclusive writers form one order.
        tx.run(crate::sql::reg::ADVISORY_LOCK)
            .map_err(sql_refusal)?;
        healthy(&self.permit)?;
        // F5-gpt-01: relay time is read once, under the lock, so the replay lookup, the deadline (V2-RECV-038) and
        // every stamp of this operation use the serialized decision point, not a reading from before the wait.
        #[cfg(feature = "test-hooks")]
        let test = self.test_clock.as_ref();
        #[cfg(not(feature = "test-hooks"))]
        let test = None;
        // Relay time unavailable: an outage before processing, not a refusal (V2-RELAY-022); the open transaction has
        // written nothing and rolls back.
        let now = relay_time(&self.permit, test).map_err(|_| Error::Disconnected)?;
        let mut admitted = None;
        let result = match input {
            Input::Submit(a) if stale_session => {
                messages::submit_direction(&mut tx, &a)?;
                Err(Error::Rejected)
            }
            Input::Submit(a) => messages::submit(
                &mut tx,
                a,
                header.ok_or(Error::Rejected)?,
                now,
                &mut admitted,
                &pool,
                &self.hook,
            ),
            Input::Fetch(_) => Err(Error::Rejected),
            Input::Cursor {
                principal,
                queue,
                seq,
                ordinal,
            } => {
                let row = authorize(&mut tx, principal, queue)?;
                let stored = |col: &str| {
                    u64::try_from(row.get::<_, i64>(col)).map_err(|_| Error::Disconnected)
                };
                if cursor_advances(
                    (stored("cursor_seq")?, stored("cursor_ordinal")?),
                    (seq, ordinal),
                    (stored("seq")?, stored("ordinal")?),
                )? {
                    let seq = number(seq)?;
                    let ordinal = number(ordinal)?;
                    // Custody of the acknowledged envelope may have ended. Only a
                    // known retained marker excludes this otherwise plausible anchor.
                    if row.get::<_, Option<&[u8]>>("mirror_queue").is_some()
                        && !releases::read(&mut tx, &queue, seq.saturating_sub(1), seq, now, now)?
                            .is_empty()
                    {
                        return Err(Error::Rejected);
                    }
                    tx.exec(
                        crate::sql::reg::DISPATCH_CURSOR,
                        &[&&principal.device[..], &&queue[..], &seq, &ordinal],
                    )
                    .map_err(sql_refusal)?;
                }
                Ok(Vec::new())
            }
            Input::HighWater { .. } => Err(Error::Rejected),
        }?;
        // COMMIT is invoked next: from here the route unit is final, also when the outcome stays unknown or the driver
        // call unwinds (design review C1, Q2-ASTRA-01). Nothing fallible runs between this point and COMMIT.
        let admitted_queue = admitted.map(|(queue, debit)| {
            debit.keep();
            queue
        });
        if admitted_queue.is_some() {
            custody::hooks::committing(&self.hook);
        }
        // A failed COMMIT of a write may still have committed (a lost acknowledgement): no
        // status describes it (V2-RELAY-022), so the exchange ends and an exact retry reconciles.
        tx.commit().map_err(|_| NO_ANSWER)?;
        // Committed: this is the outcome now. The wake is a hint and FETCH stays authoritative,
        // so a failed notification never turns the committed result into a refusal.
        if let (Some(queue), Some(permit)) = (admitted_queue, self.permit.as_ref()) {
            let _ = permit.wake.publish(Some(queue));
        }
        Ok(result)
    }
}
impl Storage for Store {
    fn read_page(
        &mut self,
        r: Read,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        if !self.permit.as_ref().is_some_and(|p| p.healthy()) {
            return Err(Error::Disconnected);
        }
        let result = self.guarded(0, |s| s.fetch(r, grant));
        match result {
            Ok(_) if !self.permit.as_ref().is_some_and(|p| p.healthy()) => Err(Error::Disconnected),
            Err(Error::Rejected) if self.lost => Err(Error::Disconnected),
            _ => result,
        }
    }

    fn check_page_authority(
        &mut self,
        r: Read,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        let result = self.guarded(0, |s| {
            let current = authorize(&mut s.client, r.principal, r.queue)?;
            let current_grant = authority_id(&current, "grant_id")?;
            if grant != Some(current_grant) {
                return Err(Error::Rejected);
            }
            let floor = u64::try_from(current.get::<_, i64>("enrolled")).map_err(rejected)?;
            if first.is_some_and(|seq| seq <= floor) {
                return Err(Error::Rejected);
            }
            healthy(&s.permit)
        });
        if self.lost {
            return Err(Error::Disconnected);
        }
        result
    }

    fn check_stale_submit(&mut self, admission: Admission<'_>) -> Result<(), Error> {
        self.execute_input(Input::Submit(admission), true).map(drop)
    }

    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        self.execute_input(input, false)
    }
}

impl Store {
    /// V2-RELAY-022: a refusal (`REJECTED`, or `TRY_LATER` for an outage) carries no entries and
    /// changes no state, so a committed SUBMIT or CURSOR always answers its committed result,
    /// even when the serving permit ended after the commit. Only reads re-check the permit after
    /// running; a read refused then changed nothing.
    fn execute_input(
        &mut self,
        input: Input<'_>,
        stale_session: bool,
    ) -> Result<Vec<Vec<u8>>, Error> {
        if let Input::Fetch(r) = input {
            return self.read_page(r, &mut None);
        }
        // Structural refusals do not depend on the serving gate or consume a permit.
        let header = match &input {
            Input::Submit(a) => Some(a.header()?),
            _ => None,
        };
        if !self.permit.as_ref().is_some_and(|p| p.healthy()) {
            return Err(Error::Disconnected);
        }
        // One permit per transaction that can assign an XID: an admission or a
        // cursor update one, reads none.
        let (permits, write) = match &input {
            Input::Submit(_) | Input::Cursor { .. } => (1, true),
            Input::Fetch(_) | Input::HighWater { .. } => (0, false),
        };
        let result = self.guarded(permits, |s| s.dispatch(input, header, stale_session));
        let healthy = self.permit.as_ref().is_some_and(|p| p.healthy());
        match result {
            Ok(_) if write || healthy => result,
            Ok(_) => Err(Error::Disconnected),
            // The server connection was lost before any COMMIT: the engine rolls the transaction
            // back, so this is an outage (TRY_LATER), not a refusal of the request.
            Err(Error::Rejected) if self.lost => Err(Error::Disconnected),
            _ => result,
        }
    }
}
pub struct Direction {
    pub route: [u8; 32],
    pub queue: [u8; 32],
    pub sender: [u8; 32],
    pub recipient: [u8; 32],
    pub retention_ms: u64,
    pub context: [u8; 32],
    pub item: [u8; 48],
    pub key_id: [u8; 32],
    pub indices: [u64; 2],
    pub direction: u16,
}
pub struct Device {
    pub device: [u8; 32],
    pub account: [u8; 32],
    pub generation: u64,
    pub enrolled_after: u64,
}
/// Statistics target 0 on every column of `table` (schema-qualified, from our static list). Every pool relation is
/// PLAIN at CREATE.
fn configure(tx: &mut Transaction<'_>, table: &str) -> Result<(), Error> {
    let rows = tx
        .rows(crate::sql::reg::CONFIGURE_COLUMNS, &[&table])
        .map_err(rejected)?;
    for row in rows {
        let name: String = row.get(0);
        // Identifiers come exclusively from our static schema/catalog, never input.
        if !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(Error::Rejected);
        }
        tx.run(&sql::statistics_zero(table, &name)?)
            .map_err(rejected)?;
    }
    Ok(())
}
fn authority_id(row: &postgres::Row, column: &str) -> Result<AuthorityId, Error> {
    row.get::<_, &[u8]>(column).try_into().map_err(rejected)
}

fn authorize(
    tx: &mut impl sql::Exec,
    p: Principal,
    queue: [u8; 32],
) -> Result<postgres::Row, Error> {
    tx.maybe(
        crate::sql::reg::AUTHORIZE,
        &[
            &&queue[..],
            &&p.device[..],
            &&p.account[..],
            &number(p.generation)?,
            &&p.enrollment[..],
        ],
    )
    .map_err(sql_refusal)?
    .ok_or(Error::Rejected)
}
