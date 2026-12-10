//! The adapter's only execution boundary (META042-C4A-SOL-02), an allowlist since C4a round 7.
//!
//! **Guarantee (runtime).** The adapter holds its PostgreSQL connection only inside [`Db`] and its transactions only
//! inside [`Tx`], whose fields are private to this module; no other module can reach `query`, `execute`,
//! `batch_execute`, `prepare`, `copy_*` or `simple_query`. Only reviewed statement texts can execute. Every [`Exec`]
//! method takes a [`Statement`] and admits it **before** anything is sent:
//! - a `&str` only if it equals an entry of the compile-time registry ([`registry`], one const per statement)
//!   exactly; a leaked or laundered copy of a registered text is that registered statement, and every other text
//!   (dynamic strings, `include_str!` of unregistered files, unregistered literals) is refused;
//! - a builder's [`Sql`] by provenance: its constructor is private to this module, and every builder is a fixed
//!   template plus validated parts ([`build`]);
//! - an [`Exception`] only through [`Exec::run_exception`], with its marker, as exactly its registered text.
//!
//! Each method takes the statement once and sends exactly the admitted text (F2a). A refusal is
//! [`SqlError::Refused`] and nothing executes.
//!
//! **Test-time gate.** The lexer ([`lexer`]) no longer guards adversarial input at runtime. `sql::tests` runs it over
//! every registry entry, every exception and every builder template rendered with representative parts, and proves
//! that none carries a banned operation, a statement wrapper, procedural code, an unreviewed session-setting change
//! or a quoted-keyword, Unicode-escape or backslash string form. The SQL token test remains defense in depth.
//!
//! ```compile_fail
//! // No raw client is reachable from a `Db`, so a method taken as a callable reference cannot be applied.
//! fn f(db: &mut sigrelay_relay_postgres::sql::Db<'_>) {
//!     let send = postgres::Client::batch_execute;
//!     let _ = send(&mut db.client, "SELECT 1");
//! }
//! ```
//! ```compile_fail
//! // `Db` has no raw statement methods.
//! fn f(db: &mut sigrelay_relay_postgres::sql::Db<'_>) {
//!     let _ = db.batch_execute("SELECT 1");
//! }
//! ```
//! ```compile_fail
//! // Exceptions cannot be forged outside this module.
//! let _ = sigrelay_relay_postgres::sql::Exception { kind: todo!(), text: String::new() };
//! ```
//! ```compile_fail
//! // Builder output cannot be forged outside this module either.
//! let _ = sigrelay_relay_postgres::sql::Sql(String::from("VACUUM (\"full\") relay.devices"));
//! ```
//! ```compile_fail
//! // A statement is a `&str`, a builder's `Sql` or nothing: a stateful `AsRef<str>` is not accepted (F2a).
//! use sigrelay_relay_postgres::sql::Exec;
//! struct Flip;
//! impl AsRef<str> for Flip {
//!     fn as_ref(&self) -> &str {
//!         "SELECT 1"
//!     }
//! }
//! fn f(db: &mut sigrelay_relay_postgres::sql::Db<'_>) {
//!     let _ = db.run(Flip);
//! }
//! ```
use postgres::{types::ToSql, Client, Config, IsolationLevel, NoTls, Row, Transaction};
mod build;
pub(crate) mod lexer;
pub(crate) mod registry;
pub use build::*;
pub(crate) use registry as reg;
use registry::{
    BOOTSTRAP_ROLES, BOOTSTRAP_TRUNCATE, BURN_CALL_PREFIX, GUARDED_REINDEX_PREFIX,
    GUARDED_TRUNCATE, REGISTRY,
};

/// A statement produced by one of the builders: a fixed template plus validated parts. Its field is private to
/// this module, so no other code can wrap arbitrary text in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sql(String);

impl Sql {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    BootstrapTruncate,
    BootstrapRoles,
    /// The guarded TRUNCATE of a mutable, holding or pair table (C4b map pair; C5a mutable phases, record pair).
    GuardedTruncate,
    /// A slot's guarded REINDEX (C4b), for exactly this slot.
    GuardedReindex(u32),
    /// META042 C5b: the call of the fixed XID burn procedure with exactly these two integers (pending decision
    /// C5B-D3).
    Burn(u64, u64),
}

/// One of the marker-keyed exceptions (bootstrap TRUNCATE and roles, guarded TRUNCATE and REINDEX); constructible
/// only by its builder. The legacy FULL rewrite exception is gone with META042 C5a: the FULL/CLUSTER ban is absolute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception {
    kind: Kind,
    text: String,
}

impl Exception {
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// Why a statement did not run.
#[derive(Debug)]
pub enum SqlError {
    /// The boundary refused the statement; nothing was sent.
    Refused(&'static str),
    Db(postgres::Error),
}

impl SqlError {
    pub fn code(&self) -> Option<&postgres::error::SqlState> {
        match self {
            SqlError::Db(e) => e.code(),
            SqlError::Refused(_) => None,
        }
    }
}

impl From<postgres::Error> for SqlError {
    fn from(e: postgres::Error) -> SqlError {
        SqlError::Db(e)
    }
}

/// The refusal label of an unregistered text.
pub const UNREGISTERED: &str = "unregistered";

/// Admission of a `&str`: exactly a registered statement, or refused.
pub fn check(text: &str) -> Result<(), SqlError> {
    if REGISTRY.contains(&text) || test_registered(text) {
        Ok(())
    } else {
        Err(SqlError::Refused(UNREGISTERED))
    }
}

/// The test-time gate (not a runtime guard): the lexer's first finding in `text`, if any. Used by the tests over the
/// registry, the exceptions and the rendered builder templates, and by the lexer's own fixtures.
#[doc(hidden)]
pub fn lint(text: &str) -> Result<(), SqlError> {
    match lexer::banned(text) {
        Some(op) => Err(SqlError::Refused(op)),
        None => Ok(()),
    }
}

/// The test-only statement of a `test-hooks` build (C4B-SOL-02).
#[cfg(feature = "test-hooks")]
fn test_registered(text: &str) -> bool {
    text == registry::XACT_ASSIGNED
}
#[cfg(not(feature = "test-hooks"))]
fn test_registered(_: &str) -> bool {
    false
}

/// An exception passes only with its own marker and only as exactly its registered text.
fn check_exception(x: &Exception) -> Result<(), SqlError> {
    let exact = match x.kind {
        Kind::BootstrapTruncate => x.text == BOOTSTRAP_TRUNCATE,
        Kind::BootstrapRoles => x.text == BOOTSTRAP_ROLES,
        Kind::GuardedTruncate => GUARDED_TRUNCATE.iter().any(|(_, t, _)| *t == x.text),
        Kind::GuardedReindex(slot) => x
            .text
            .strip_prefix(GUARDED_REINDEX_PREFIX)
            .is_some_and(|n| n == slot.to_string()),
        Kind::Burn(target, cap) => {
            target <= i64::MAX as u64
                && cap <= i64::MAX as u64
                && x.text == format!("{BURN_CALL_PREFIX}{target}, {cap})")
        }
    };
    if exact {
        Ok(())
    } else {
        Err(SqlError::Refused("exception"))
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for &str {}
    impl Sealed for super::Sql {}
    impl Sealed for &super::Sql {}
}

/// What an [`Exec`] method accepts: a registered text (`&str`) or a builder's [`Sql`]. Sealed.
pub trait Statement: sealed::Sealed {
    /// The text to send, once admitted; a refusal sends nothing.
    fn admitted(&self) -> Result<&str, SqlError>;
}

impl Statement for &str {
    fn admitted(&self) -> Result<&str, SqlError> {
        check(self)?;
        Ok(self)
    }
}

impl Statement for Sql {
    fn admitted(&self) -> Result<&str, SqlError> {
        Ok(&self.0)
    }
}

impl Statement for &Sql {
    fn admitted(&self) -> Result<&str, SqlError> {
        Ok(&self.0)
    }
}

type Params<'a> = &'a [&'a (dyn ToSql + Sync)];

/// The admitted statement methods of [`Db`] and [`Tx`]. Each admits the statement before anything is sent.
pub trait Exec {
    fn run(&mut self, sql: impl Statement) -> Result<(), SqlError>;
    fn rows(&mut self, sql: impl Statement, params: Params<'_>) -> Result<Vec<Row>, SqlError>;
    fn row(&mut self, sql: impl Statement, params: Params<'_>) -> Result<Row, SqlError>;
    fn maybe(&mut self, sql: impl Statement, params: Params<'_>) -> Result<Option<Row>, SqlError>;
    fn exec(&mut self, sql: impl Statement, params: Params<'_>) -> Result<u64, SqlError>;
    /// One of the exceptions, accepted only with its marker.
    fn run_exception(&mut self, x: &Exception) -> Result<(), SqlError>;
}

/// Both wrappers expose the same admitted methods over their private inner client.
macro_rules! checked_methods {
    ($inner:ident) => {
        // Each method admits the statement exactly once and sends that same admitted text (F2a).
        fn run(&mut self, sql: impl Statement) -> Result<(), SqlError> {
            let text: &str = sql.admitted()?;
            Ok(postgres::GenericClient::batch_execute(self.$inner(), text)?)
        }
        fn rows(&mut self, sql: impl Statement, params: Params<'_>) -> Result<Vec<Row>, SqlError> {
            let text: &str = sql.admitted()?;
            Ok(postgres::GenericClient::query(self.$inner(), text, params)?)
        }
        fn row(&mut self, sql: impl Statement, params: Params<'_>) -> Result<Row, SqlError> {
            let text: &str = sql.admitted()?;
            Ok(postgres::GenericClient::query_one(
                self.$inner(),
                text,
                params,
            )?)
        }
        fn maybe(
            &mut self,
            sql: impl Statement,
            params: Params<'_>,
        ) -> Result<Option<Row>, SqlError> {
            let text: &str = sql.admitted()?;
            Ok(postgres::GenericClient::query_opt(
                self.$inner(),
                text,
                params,
            )?)
        }
        fn exec(&mut self, sql: impl Statement, params: Params<'_>) -> Result<u64, SqlError> {
            let text: &str = sql.admitted()?;
            Ok(postgres::GenericClient::execute(
                self.$inner(),
                text,
                params,
            )?)
        }
        fn run_exception(&mut self, x: &Exception) -> Result<(), SqlError> {
            check_exception(x)?;
            Ok(postgres::GenericClient::batch_execute(
                self.$inner(),
                &x.text,
            )?)
        }
    };
}

enum Holder<'a> {
    Owned(Box<Client>),
    Borrowed(&'a mut Client),
}

/// The adapter's connection. Owned by a `Store`, or borrowed from a caller for the duration of a check.
pub struct Db<'a> {
    client: Holder<'a>,
    /// META042 C5b: the forced-XID cursor while a positioned block's statements run.
    forced: Option<Forced>,
}

/// A positioned block's forced-XID cursor (catalog design 3.3; 3.4 check 4). While it is set, every transaction this
/// session opens first runs `FORCE_XID`, whose XID must equal `base + next`; `next` then counts it. XIDs a block
/// statement takes outside a transaction (Tv's truncation lock) are counted with [`Db::account`]. The block's
/// `c_b` is `next` when the cursor is taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forced {
    pub base: u64,
    pub next: u64,
    /// A forced XID differed from its position: the fixed alarm, and the attempt fails.
    pub mismatch: bool,
}

/// The refusal label of a forced XID that differs from its position.
pub const FORCED_MISMATCH: &str = "forced_xid";

impl Db<'static> {
    /// Connect with the given configuration (the only way the adapter opens a session).
    pub fn connect(config: &Config) -> Result<Db<'static>, SqlError> {
        Ok(Db {
            client: Holder::Owned(Box::new(config.connect(NoTls)?)),
            forced: None,
        })
    }
}

impl<'a> Db<'a> {
    /// Wrap a caller's raw client (test or operator sessions handed to a public check); the adapter never unwraps it.
    pub fn borrow(client: &'a mut Client) -> Db<'a> {
        Db {
            client: Holder::Borrowed(client),
            forced: None,
        }
    }
    fn inner(&mut self) -> &mut Client {
        match &mut self.client {
            Holder::Owned(c) => c.as_mut(),
            Holder::Borrowed(c) => c,
        }
    }
    pub fn transaction(&mut self) -> Result<Tx<'_>, SqlError> {
        let forced = &mut self.forced;
        let client = match &mut self.client {
            Holder::Owned(c) => c.as_mut(),
            Holder::Borrowed(c) => &mut **c,
        };
        let mut tx = client.transaction()?;
        if let Some(f) = forced.as_mut() {
            let xid: i64 = tx.query_one(registry::FORCE_XID, &[])?.get(0);
            let want = f.base.checked_add(f.next);
            f.next = f.next.saturating_add(1);
            if u64::try_from(xid).ok() != want {
                f.mismatch = true;
                return Err(SqlError::Refused(FORCED_MISMATCH));
            }
        }
        Ok(Tx { tx })
    }
    /// META042 C5b: start (`Some(t_i)`) or end (`None`) a positioned block's forced-XID cursor; returns the cursor
    /// that was set, with its count.
    pub fn position(&mut self, base: Option<u64>) -> Option<Forced> {
        let was = self.forced.take();
        self.forced = base.map(|base| Forced {
            base,
            next: 0,
            mismatch: false,
        });
        was
    }
    /// Count `n` XIDs a positioned statement took outside a transaction (Tv's truncation lock XID).
    pub fn account(&mut self, n: u64) {
        if let Some(f) = self.forced.as_mut() {
            f.next = f.next.saturating_add(n);
        }
    }
    /// The positioned block's XID count differs from its design `c_b` (design 3.7: a Tv without its truncation-lock
    /// XID): its end-of-block check fails as for a forced-XID mismatch. No effect on an unpositioned block.
    pub fn mismatch(&mut self) {
        if let Some(f) = self.forced.as_mut() {
            f.mismatch = true;
        }
    }
    /// Connection liveness, no statement text (C3's loss observation): whether the connection is closed.
    pub fn is_closed(&self) -> bool {
        match &self.client {
            Holder::Owned(c) => c.is_closed(),
            Holder::Borrowed(c) => c.is_closed(),
        }
    }
    /// Connection liveness probe, no statement text: `postgres::Client::is_valid`, an empty simple query bounded
    /// by `timeout` (C3's loss observation).
    pub fn is_valid(&mut self, timeout: std::time::Duration) -> Result<(), SqlError> {
        Ok(self.inner().is_valid(timeout)?)
    }
    /// A read-only repeatable-read transaction (one snapshot for R1a).
    pub fn snapshot(&mut self) -> Result<Tx<'_>, SqlError> {
        let tx = self
            .inner()
            .build_transaction()
            .isolation_level(IsolationLevel::RepeatableRead)
            .read_only(true)
            .start()?;
        Ok(Tx { tx })
    }
}

impl Exec for Db<'_> {
    checked_methods!(inner);
}

/// A transaction of a [`Db`].
pub struct Tx<'a> {
    tx: Transaction<'a>,
}

impl<'a> Tx<'a> {
    fn inner(&mut self) -> &mut Transaction<'a> {
        &mut self.tx
    }
    pub fn commit(self) -> Result<(), SqlError> {
        Ok(self.tx.commit()?)
    }
}

impl Exec for Tx<'_> {
    checked_methods!(inner);
}

#[cfg(test)]
mod tests;
