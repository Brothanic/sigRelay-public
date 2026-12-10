//! Labelled test fault hooks (META042 C4b r2, C4B-SOL-02). The hook types, their installation and their execution
//! exist only with the `test-hooks` feature, which only this crate's own test builds enable (its self
//! dev-dependency); a production build has the no-op functions below and no way to install or reach a hook.
use super::*;

/// The admission hook a store carries: a callback in a `test-hooks` build, nothing otherwise.
#[cfg(feature = "test-hooks")]
pub(crate) type Slot = Option<Hook>;
#[cfg(not(feature = "test-hooks"))]
pub(crate) type Slot = ();

/// Admission stages: after the charge was reserved and before the first writing statement; after the part inserts
/// and the index widening, before the replay row (an abort there leaves dead parts, an allocation and a stale index
/// entry); at a refusal of the reservation, with whether the session's transaction had an XID; and just before an
/// admission's COMMIT is invoked, after its route unit became final (QUOTA-2; the return value is ignored there, but
/// a hook may unwind, as the driver call may).
#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Charged { slot: u32 },
    Inserted { slot: u32 },
    Refused { xid: bool },
    Committing,
}

/// A labelled test hook: returning `true` aborts the admission at that stage (an aborted attempt keeps its charge).
#[cfg(feature = "test-hooks")]
pub type Hook = std::sync::Arc<dyn Fn(Stage) -> bool + Send + Sync>;

/// After the charge: abort the admission?
#[cfg(feature = "test-hooks")]
pub(crate) fn charged(h: &Slot, slot: u32) -> bool {
    h.as_ref().is_some_and(|f| f(Stage::Charged { slot }))
}
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn charged(_: &Slot, _: u32) -> bool {
    false
}

/// After the inserts and the widening: abort the admission?
#[cfg(feature = "test-hooks")]
pub(crate) fn inserted(h: &Slot, slot: u32) -> bool {
    h.as_ref().is_some_and(|f| f(Stage::Inserted { slot }))
}
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn inserted(_: &Slot, _: u32) -> bool {
    false
}

/// Just before an admission's COMMIT is invoked (test builds only; nothing in a production build).
#[cfg(feature = "test-hooks")]
pub(crate) fn committing(h: &Slot) {
    if let Some(f) = h {
        f(Stage::Committing);
    }
}
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn committing(_: &Slot) {}

/// At a refused reservation: report whether the transaction has an XID (`XACT_ASSIGNED`, test builds only).
#[cfg(feature = "test-hooks")]
pub(crate) fn refused(h: &Slot, tx: &mut impl Exec) -> Result<(), Error> {
    if let Some(f) = h {
        let xid: bool = tx
            .row(crate::sql::reg::XACT_ASSIGNED, &[])
            .map_err(rejected)?
            .get(0);
        f(Stage::Refused { xid });
    }
    Ok(())
}
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn refused(_: &Slot, _: &mut impl Exec) -> Result<(), Error> {
    Ok(())
}
