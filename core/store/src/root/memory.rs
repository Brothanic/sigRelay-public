//! MemoryAccount (API freeze §7, L5 fixture): the frozen account traits over the real root on
//! any [`Fs`], with empty component heads and bounded pending directories. It keeps both shared
//! flags for a reference view or two network views, settles with steps 1-2 (plus the
//! `root.next` sweep), and publishes every commit with [`publish`]. Component reads over a
//! non-empty head are outside this fixture and fail with [`Error::Unavailable`]; component
//! changes are refused. L6 replaces it with the segmented account.
use super::{publish, seal, settle, Account, Opened, Profile, PublishError, View, NEXT};
use crate::account::{
    fs_error, Committed, Counts, Decision, Id, Lookup, State, Store, TxError, ViewUpdate,
};
use crate::fs::{Fs, FsError};
use crate::keys::PlatformKeys;
use crate::protected::Random;
use crate::{Error, History, Pending};
use sha2::{Digest, Sha384};
use sigrelay_protocol::messaging::{Fault, LogicalRecord, ReceiveRecords, SendIdentity, DAY};
use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard};

struct Inner<F: Fs, K, R> {
    fs: F,
    _lease: F::Lock,
    keys: K,
    random: R,
    namespace: [u8; 32],
    profile: Profile,
    settle_required: bool,
    ambiguous: bool,
    /// Volatile counts accumulated by Observe, per view (index by view id).
    counts: [Counts; 3],
    /// After an uncertain commit: the view whose accumulator the candidate root folded, and
    /// that root's SHA-384. Settle clears the accumulator iff the candidate won (§1).
    tagged: Option<(usize, [u8; 48])>,
}

/// One view of a shared account. Clones share the account mutex and both flags.
pub struct MemoryAccount<F: Fs, K, R> {
    shared: Arc<Mutex<Inner<F, K, R>>>,
    view: u8,
}
impl<F: Fs, K, R> Clone for MemoryAccount<F, K, R> {
    fn clone(&self) -> Self {
        Self {
            shared: self.shared.clone(),
            view: self.view,
        }
    }
}

std::thread_local! {
    /// The shared accounts this thread is inside (API freeze §6 re-entry marker).
    static ENTERED: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}
/// A scoped marker for one shared account on this thread; removed on every exit, unwind
/// included.
struct Scope(usize);
impl Scope {
    fn enter(id: usize) -> Result<Self, Error> {
        ENTERED.with(|e| {
            let mut e = e.borrow_mut();
            if e.contains(&id) {
                return Err(Error::Unavailable);
            }
            e.push(id);
            Ok(Scope(id))
        })
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        let _ = ENTERED.try_with(|e| e.borrow_mut().retain(|id| *id != self.0));
    }
}
/// The account lock held inside its re-entry scope; the guard drops before the marker.
struct Held<'a, F: Fs, K, R> {
    inner: MutexGuard<'a, Inner<F, K, R>>,
    _scope: Scope,
}
impl<F: Fs, K, R> std::ops::Deref for Held<'_, F, K, R> {
    type Target = Inner<F, K, R>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl<F: Fs, K, R> std::ops::DerefMut for Held<'_, F, K, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<F: Fs, K: PlatformKeys, R: Random> MemoryAccount<F, K, R> {
    /// Opens an existing account: both flags are set, as at every Open, and the first operation
    /// settles. Holds exclusive directory ownership until the last view drops. A second
    /// Open on that directory returns the lock error. Views follow [`Profile::views`] order.
    pub fn open(
        fs: F,
        keys: K,
        random: R,
        namespace: [u8; 32],
        profile: Profile,
    ) -> Result<Vec<Self>, Error> {
        // The fixture provisions this permanent private inode before Open. Fs::size
        // rejects missing and unsafe entries. No participant removes a permanent lock.
        // Neither call writes: an operational failure is 7, no space included.
        let lock_error = |e: FsError| match e {
            FsError::Io | FsError::Unavailable | FsError::StorageFull => Error::Unavailable,
            FsError::NotFound | FsError::Exists | FsError::Rejected => Error::Rejected,
        };
        fs.size("state.lock").map_err(lock_error)?;
        let lease = fs.lock("state.lock").map_err(lock_error)?;
        let mut inner = Inner {
            fs,
            _lease: lease,
            keys,
            random,
            namespace,
            profile,
            settle_required: true,
            ambiguous: true,
            counts: [Counts::default(); 3],
            tagged: None,
        };
        // Classify the visible account, including authenticated S, under exclusion.
        // Leave the ambiguity flags set for the supported account's first barrier.
        inner.load()?;
        let shared = Arc::new(Mutex::new(inner));
        Ok(profile
            .views()
            .iter()
            .map(|view| Self {
                shared: shared.clone(),
                view: *view,
            })
            .collect())
    }
    /// The volatile Observe counts of this view.
    pub fn counts(&self) -> Result<Counts, Error> {
        let inner = self.enter()?;
        inner
            .counts
            .get(usize::from(self.view))
            .copied()
            .ok_or(Error::Rejected)
    }
    /// The §6 entry of every method: a same-thread nested call for this account is
    /// Unavailable before locking; ordinary contention waits. A poisoned guard is recovered
    /// with both flags set and the poison cleared, so one successful settle restores the
    /// account for every handle.
    fn enter(&self) -> Result<Held<'_, F, K, R>, Error> {
        let scope = Scope::enter(Arc::as_ptr(&self.shared) as usize)?;
        let inner = self.shared.lock().unwrap_or_else(|poisoned| {
            let mut inner = poisoned.into_inner();
            inner.settle_required = true;
            inner.ambiguous = true;
            self.shared.clear_poison();
            inner
        });
        Ok(Held {
            inner,
            _scope: scope,
        })
    }
}

impl<F: Fs, K: PlatformKeys, R: Random> Inner<F, K, R> {
    fn settled(&self) -> bool {
        !self.settle_required && !self.ambiguous
    }
    /// Settles first when either flag is set.
    fn ready(&mut self) -> Result<(), Error> {
        if !self.settled() {
            self.settle()?;
        }
        Ok(())
    }
    /// Steps 1-2, the `root.next` sweep with a confirming directory sync, and the count
    /// reconciliation of an uncertain commit; the flags clear only when all of it succeeded.
    fn settle(&mut self) -> Result<(), Error> {
        settle(
            &mut self.fs,
            &mut self.ambiguous,
            &self.namespace,
            self.profile,
            &mut self.keys,
        )?;
        match self.fs.size(NEXT) {
            Ok(_) => match self.fs.remove(NEXT) {
                Ok(()) | Err(FsError::NotFound) => (),
                Err(e) => return Err(fs_error(e)),
            },
            Err(FsError::NotFound) => (),
            Err(e) => return Err(fs_error(e)),
        }
        // Unconditional: it also confirms an unlink whose directory sync failed earlier.
        self.fs.sync_dir().map_err(fs_error)?;
        if let Some((slot, candidate)) = self.tagged {
            let selected: [u8; 48] =
                Sha384::digest(super::read(&self.fs, &self.namespace, self.profile)?).into();
            if selected == candidate {
                if let Some(acc) = self.counts.get_mut(slot) {
                    *acc = Counts::default();
                }
            }
            self.tagged = None;
        }
        self.settle_required = false;
        Ok(())
    }
    fn load(&mut self) -> Result<Opened, Error> {
        let bytes = super::read(&self.fs, &self.namespace, self.profile)?;
        let wrapped = seal::parse(&bytes, &self.namespace, self.profile)?
            .wrapped
            .to_vec();
        let (account, incarnation, root) =
            seal::open(&bytes, &self.namespace, self.profile, &mut self.keys)?;
        Ok(Opened {
            account,
            incarnation,
            wrapped,
            root,
        })
    }
    /// Seals and publishes `account` over `opened`'s key, setting the flags by outcome class.
    /// An uncertain publication tags `folded`'s accumulator with the candidate root.
    fn publish(&mut self, opened: &Opened, folded: Option<usize>) -> Result<(), TxError> {
        let bytes = seal::seal(
            &opened.account,
            &self.namespace,
            &opened.incarnation,
            &opened.wrapped,
            &opened.root,
            &mut self.random,
        )
        .map_err(TxError::Refused)?;
        self.tagged = folded.map(|slot| (slot, Sha384::digest(&bytes).into()));
        match publish(&mut self.fs, &bytes) {
            Ok(()) => {
                self.tagged = None;
                Ok(())
            }
            Err(PublishError::Refused(cause)) => {
                self.tagged = None;
                self.settle_required = true;
                Err(TxError::Refused(cause))
            }
            Err(PublishError::Indeterminate) => {
                self.settle_required = true;
                self.ambiguous = true;
                Err(TxError::PublicationUnknown)
            }
        }
    }
    /// A successful Observe: its counts accumulate in memory for this view.
    fn observe(&mut self, slot: usize, counts: &Counts) -> Result<(), TxError> {
        let acc = self.counts.get_mut(slot);
        let acc = acc
            .filter(|_| counts_valid(counts))
            .ok_or(TxError::Refused(Error::Rejected))?;
        acc.q_repeats = acc.q_repeats.saturating_add(counts.q_repeats);
        acc.j_repeats = acc.j_repeats.saturating_add(counts.j_repeats);
        acc.j_unrecorded = acc.j_unrecorded.saturating_add(counts.j_unrecorded);
        Ok(())
    }
    /// A Commit: validate, build the successor of view `id` with the prior accumulator and
    /// this decision's counts staged in S, publish, and clear the accumulator once durable.
    fn commit(
        &mut self,
        mut opened: Opened,
        id: u8,
        old: &State,
        update: &ViewUpdate,
        counts: &Counts,
    ) -> Result<Committed, TxError> {
        let refused = TxError::Refused(Error::Rejected);
        let c = &update.changes;
        let components = c.history.is_some()
            || c.logical.is_some()
            || c.replay.is_some()
            || c.evidence.is_some()
            || !c.pending.as_slice().is_empty();
        if components || !counts_valid(counts) || !successor(old, &update.core, &update.cursor) {
            return Err(refused);
        }
        let slot = usize::from(id);
        let prior = self.counts.get(slot).copied().unwrap_or_default();
        let account = &mut opened.account;
        let history_total = account.view(id).ok_or(refused)?.heads.h.n;
        let revision = stage(account, id, update, &prior, counts).ok_or(refused)?;
        self.publish(&opened, Some(slot))?;
        if let Some(acc) = self.counts.get_mut(slot) {
            *acc = Counts::default();
        }
        Ok(Committed {
            revision,
            history_index: None,
            history_total,
        })
    }
}

/// Applies a validated update to view `id` of `account`: one checked revision step (and the
/// bundle revision for a network root), the new core and cursor, and the folded counters.
fn stage(
    account: &mut Account,
    id: u8,
    update: &ViewUpdate,
    prior: &Counts,
    counts: &Counts,
) -> Option<u64> {
    if account.profile == Profile::Network {
        account.bundle_revision = account.bundle_revision.checked_add(1)?;
    }
    let s = &mut account.view_mut(id)?.state;
    s.revision = s.revision.checked_add(1)?;
    s.core = update.core;
    s.cursor = update.cursor;
    let c = &mut s.counters;
    for (field, a, b) in [
        (&mut c.q_repeats, prior.q_repeats, counts.q_repeats),
        (&mut c.j_repeats, prior.j_repeats, counts.j_repeats),
        (&mut c.j_unrecorded, prior.j_unrecorded, counts.j_unrecorded),
    ] {
        *field = field.saturating_add(a.saturating_add(b));
    }
    Some(s.revision)
}

fn state(view: &View) -> State {
    State {
        revision: view.state.revision,
        core: view.state.core,
        cursor: view.state.cursor,
    }
}

/// §1 counts check: all zero, or exactly one field 1.
fn counts_valid(c: &Counts) -> bool {
    let fields = [c.q_repeats, c.j_repeats, c.j_unrecorded];
    fields.iter().all(|f| *f <= 1) && fields.iter().filter(|f| **f == 1).count() <= 1
}

/// The successor rules applicable without components: same context and direction, monotonic
/// floor, valid positions on one history, and the cursor bounded by processed.
fn successor(
    old: &State,
    core: &sigrelay_protocol::messaging::ReceiveCore,
    cursor: &sigrelay_protocol::messaging::Position,
) -> bool {
    let a = &old.core;
    core.context == a.context
        && core.direction == a.direction
        && core.floor >= a.floor
        && core.processed.is_valid()
        && cursor.is_valid()
        && core.processed.has_valid_delta_from(a.processed)
        && cursor.has_valid_delta_from(old.cursor)
        && cursor.is_consistent_with(a.processed)
        && core.processed.has_valid_delta_from(*cursor)
}

impl<F: Fs, K: PlatformKeys, R: Random> Store for MemoryAccount<F, K, R> {
    fn load(&self) -> Result<State, Error> {
        let mut inner = self.enter()?;
        let opened = inner.load()?;
        opened
            .account
            .view(self.view)
            .map(state)
            .ok_or(Error::Rejected)
    }
    fn read<T>(
        &self,
        f: impl FnOnce(&State, &dyn Lookup) -> Result<T, Error>,
    ) -> Result<(T, bool), Error> {
        let mut inner = self.enter()?;
        let opened = inner.load()?;
        let view = opened.account.view(self.view).ok_or(Error::Rejected)?;
        let t = f(&state(view), &Empty(view))?;
        Ok((t, inner.settled()))
    }
    fn transact<T>(
        &self,
        expected_view: Option<u64>,
        f: impl FnOnce(&State, &dyn Lookup) -> Result<Decision<T>, Error>,
    ) -> Result<(Option<Committed>, T, bool), TxError> {
        let mut inner = self.enter().map_err(TxError::Refused)?;
        inner.ready().map_err(TxError::Barrier)?;
        let opened = inner.load().map_err(TxError::Refused)?;
        let view = opened.account.view(self.view);
        let view = view.ok_or(TxError::Refused(Error::Rejected))?;
        let old = state(view);
        if expected_view.is_some_and(|e| e != old.revision) {
            return Err(TxError::Refused(Error::Stale));
        }
        match f(&old, &Empty(view)).map_err(TxError::Refused)? {
            Decision::Observe(t, counts) => {
                inner.observe(usize::from(self.view), &counts)?;
                Ok((None, t, inner.settled()))
            }
            Decision::Commit(update, t, counts) => {
                let committed = inner.commit(opened, self.view, &old, &update, &counts)?;
                Ok((Some(committed), t, inner.settled()))
            }
        }
    }
    fn barrier(&self) -> Result<(), Error> {
        self.enter()?.ready()
    }
    fn settled(&self) -> Result<bool, Error> {
        Ok(self.enter()?.settled())
    }
}

#[cfg(feature = "proto-network")]
impl<F: Fs, K: PlatformKeys, R: Random> crate::account::NetworkRoot for MemoryAccount<F, K, R> {
    fn network_state(&self) -> Result<crate::account::NetworkState, Error> {
        let mut inner = self.enter()?;
        let opened = inner.load()?;
        if opened.account.profile != Profile::Network {
            return Err(Error::Rejected);
        }
        Ok(crate::account::NetworkState {
            bundle_revision: opened.account.bundle_revision,
            authority: crate::network_authority::NetworkAuthority::decode(
                &opened.account.authority,
            )?,
        })
    }
    fn initialize_peer(
        &self,
        expected_bundle_revision: u64,
        key_id: [u8; 32],
        public: [u8; 1216],
    ) -> Result<u64, Error> {
        use crate::network_authority::{NetworkAuthority, Phase};
        let mut inner = self.enter()?;
        inner.ready()?;
        let mut opened = inner.load()?;
        let account = &mut opened.account;
        if account.profile != Profile::Network {
            return Err(Error::Rejected);
        }
        let mut a = NetworkAuthority::decode(&account.authority)?;
        if a.phase == Phase::Ready {
            // Completed setup: the identical record returns the current revision unwritten.
            let same = key_id == a.outgoing.key_id && a.peer_receive_public == Some(public);
            return same
                .then_some(account.bundle_revision)
                .ok_or(Error::Rejected);
        }
        if account.bundle_revision != expected_bundle_revision {
            return Err(Error::Stale);
        }
        if key_id != a.outgoing.key_id {
            return Err(Error::Rejected);
        }
        a.peer_receive_public = Some(public);
        a.phase = Phase::Ready;
        account.authority = a.encode()?;
        account.bundle_revision = account
            .bundle_revision
            .checked_add(1)
            .ok_or(Error::Rejected)?;
        let revision = account.bundle_revision;
        inner.publish(&opened, None).map_err(|e| match e {
            TxError::Refused(cause) | TxError::Barrier(cause) => cause,
            TxError::PublicationUnknown => Error::Indeterminate,
        })?;
        Ok(revision)
    }
}

#[cfg(feature = "proto-authority")]
impl<F: Fs, K: PlatformKeys, R: Random> crate::account::ReferenceRoot for MemoryAccount<F, K, R> {
    fn reference_authority(&self) -> Result<crate::development::DevelopmentAuthority, Error> {
        let mut inner = self.enter()?;
        let opened = inner.load()?;
        if opened.account.profile != Profile::Reference {
            return Err(Error::Rejected);
        }
        crate::development::DevelopmentAuthority::decode(&opened.account.authority)
    }
}

/// Lookups over one view with empty components: verified absence for an empty head, and
/// [`Error::Unavailable`] / [`Fault::Io`] for a component this fixture does not read.
struct Empty<'a>(&'a View);
impl ReceiveRecords for Empty<'_> {
    fn logical(&self, _: &[u8; 32]) -> Result<Option<LogicalRecord>, Fault> {
        self.receive_empty().map(|()| None)
    }
    fn replay_used(&self, _: &[u8; 32], _: &[u8; 32]) -> Result<bool, Fault> {
        self.receive_empty().map(|()| false)
    }
    fn payload(&self, _: &[u8; 32]) -> Result<Option<(u16, [u8; 48])>, Fault> {
        self.receive_empty().map(|()| None)
    }
}
impl Empty<'_> {
    fn receive_empty(&self) -> Result<(), Fault> {
        let h = &self.0.heads;
        (h.e.n == 0 && h.y.is_empty())
            .then_some(())
            .ok_or(Fault::Io)
    }
    fn empty(&self, empty: bool) -> Result<(), Error> {
        empty.then_some(()).ok_or(Error::Unavailable)
    }
    fn row(&self, present: bool) -> Result<Option<Pending>, Error> {
        if present {
            Err(Error::Unavailable)
        } else {
            Ok(None)
        }
    }
}
impl Lookup for Empty<'_> {
    fn records(&self) -> &dyn ReceiveRecords {
        self
    }
    fn history(&self, index: u64) -> Result<Option<History>, Error> {
        self.empty(index >= self.0.heads.h.n).map(|()| None)
    }
    fn history_len(&self) -> u64 {
        self.0.heads.h.n
    }
    fn find_payload(&self, _: &Id) -> Result<Option<(u64, History)>, Error> {
        self.empty(self.0.heads.x.is_empty()).map(|()| None)
    }
    fn quarantined(&self, _: &[u8]) -> Result<bool, Error> {
        self.empty(self.0.heads.q.n == 0).map(|()| false)
    }
    fn junk_retained(&self, _: &[u8]) -> Result<bool, Error> {
        self.empty(self.0.heads.j.n == 0).map(|()| false)
    }
    /// ≤ 256 records and ≤ 1 MiB of junk frames per receiver day (design §1.6).
    fn junk_budget_left(&self, receiver_time: u64) -> (u16, u32) {
        let s = &self.0.state;
        let day = receiver_time
            .max(s.core.floor)
            .checked_div(DAY)
            .unwrap_or(0);
        if u64::from(s.counters.j_day) != day {
            return (256, 1 << 20);
        }
        (
            256u16.saturating_sub(s.counters.j_day_records),
            (1u32 << 20).saturating_sub(s.counters.j_day_bytes),
        )
    }
    fn pending_len(&self) -> u16 {
        u16::try_from(self.0.state.directory.len()).unwrap_or(u16::MAX)
    }
    fn pending_identity_at(&self, index: u16) -> Option<SendIdentity> {
        self.0
            .state
            .directory
            .get(usize::from(index))
            .map(|e| e.identity)
    }
    fn pending(&self, logical_id: &Id) -> Result<Option<Pending>, Error> {
        let present = self
            .0
            .state
            .directory
            .iter()
            .any(|e| e.identity.logical_id == *logical_id);
        self.row(present)
    }
    fn pending_at(&self, index: u16) -> Result<Option<Pending>, Error> {
        self.row(usize::from(index) < self.0.state.directory.len())
    }
}
