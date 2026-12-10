//! The fault and power-off model of [`Fs`] (design §7). Tests only (`test-memory`).
//!
//! Every trait call is numbered from 0 and traced. A test can make call `k` fail with any
//! [`FsError`], after no, partial or full effect ([`Effect`]), or cut the power after call
//! `k` ([`FaultFs::power_off_after`]): call `k` completes and every later call fails with
//! [`FsError::Io`] without effect. [`FaultFs::reboot`] then keeps what a power loss may keep
//! ([`Crash`]): synced bytes and synced names always survive; an unsynced file suffix may be
//! dropped at a torn point; each unsynced name survives or reverts independently. A reboot
//! restarts the call numbering, so a second crash can be planned during settle or cleanup.
//!
//! Files are inodes, so a name renamed over another, or a removed name that comes back after
//! a power loss, behaves as on a POSIX directory. The model is single-process: a held lock
//! only refuses a second `lock` until its guard is dropped.
use super::{valid_name, Entry, EntryKind, Fs, FsError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The kind of a traced call.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Op {
    Lock,
    List,
    Size,
    Read,
    Create,
    Append,
    Truncate,
    Sync,
    SyncDir,
    Rename,
    Remove,
}
impl Op {
    /// A call that can change the directory: the write, sync, rename and delete points, and
    /// `lock`, which creates its file when it is absent.
    pub fn mutates(self) -> bool {
        !matches!(self, Op::List | Op::Size | Op::Read)
    }
}

/// One traced call. `name` is empty for `list` and `sync_dir`; a rename records `from`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Call {
    pub index: u64,
    pub op: Op,
    pub name: String,
}

/// What a failing call did before returning its error. The planned error is always the one the
/// call returns: `None` fails at the call boundary, before the call's own checks; `Torn` and `Full`
/// take effect only when the call could have completed, and otherwise return the planned error
/// without effect.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    /// Nothing.
    None,
    /// Part of it: a torn prefix of the data for `create` and `append`, a partial writeback for
    /// `sync`, each changed name independently for `sync_dir`. Any other call: as `Full` (`lock`
    /// creates its absent file).
    Torn,
    /// All of it.
    Full,
}

/// What survives a power loss.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Crash {
    /// Only synced bytes and synced names.
    Drop,
    /// Everything, as after an orderly shutdown.
    Keep,
    /// Each unsynced name survives or reverts independently. Each file keeps its synced prefix,
    /// then either its old synced remainder or a torn prefix of its unsynced suffix, whose tail
    /// may read back as zeros (size persisted, data not).
    Random,
}

/// Bytes of one inode. Invariant: `live[..common] == durable[..common]`.
#[derive(Clone, Debug, Default)]
struct Inode {
    live: Vec<u8>,
    durable: Vec<u8>,
    common: usize,
}
impl Inode {
    fn settled(data: Vec<u8>) -> Self {
        Self {
            live: data.clone(),
            common: data.len(),
            durable: data,
        }
    }
    fn sync_to(&mut self, end: usize) {
        let end = end.min(self.live.len()).max(self.common);
        self.durable.truncate(self.common);
        if let Some(rest) = self.live.get(self.common..end) {
            self.durable.extend_from_slice(rest);
        }
        self.common = end;
    }
    fn truncate(&mut self, len: usize) {
        self.live.truncate(len);
        self.common = self.common.min(len);
    }
    fn unsynced(&self) -> usize {
        self.live.len().saturating_sub(self.common)
    }
    fn clean(&self) -> bool {
        self.common == self.live.len() && self.common == self.durable.len()
    }
}

#[derive(Clone, Debug, Default)]
struct State {
    inodes: Vec<Inode>,
    live: BTreeMap<String, usize>,
    durable: BTreeMap<String, usize>,
    others: BTreeSet<String>,
    held: BTreeSet<String>,
    plan: BTreeMap<u64, (FsError, Effect)>,
    power_off_after: Option<u64>,
    off: bool,
    calls: u64,
    trace: Vec<Call>,
    capacity: Option<u64>,
    rng: u64,
    boot: u64,
}

/// The model. Clones share one directory, so a test keeps a handle while the store under
/// test owns another; [`FaultFs::fork`] makes an independent copy.
#[derive(Clone, Debug)]
pub struct FaultFs(Arc<Mutex<State>>);

/// A held lock of [`FaultFs`].
#[derive(Debug)]
pub struct Held {
    state: Arc<Mutex<State>>,
    name: String,
    boot: u64,
}
impl Drop for Held {
    fn drop(&mut self) {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if s.boot == self.boot {
            s.held.remove(&self.name);
        }
    }
}

impl State {
    fn next(&mut self) -> u64 {
        // SplitMix64: deterministic per seed, test randomness only.
        self.rng = self.rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng;
        z = (z ^ z.wrapping_shr(30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z.wrapping_shr(27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z.wrapping_shr(31)
    }
    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
    /// Uniform in `0..=n`.
    fn upto(&mut self, n: usize) -> usize {
        let r = self.next();
        u64::try_from(n)
            .ok()
            .and_then(|n| n.checked_add(1))
            .and_then(|m| r.checked_rem(m))
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(0)
    }
    fn dead(&self) -> bool {
        self.off || self.power_off_after.is_some_and(|k| self.calls > k)
    }
    /// Numbers and traces a call; returns its planned failure, if any.
    fn begin(&mut self, op: Op, name: &str) -> Result<Option<(FsError, Effect)>, FsError> {
        if self.dead() {
            self.off = true;
            return Err(FsError::Io);
        }
        let index = self.calls;
        self.calls = self.calls.saturating_add(1);
        self.trace.push(Call {
            index,
            op,
            name: name.to_owned(),
        });
        Ok(self.plan.remove(&index))
    }
    fn check(&self, name: &str) -> Result<(), FsError> {
        if !valid_name(name) || self.others.contains(name) {
            return Err(FsError::Rejected);
        }
        Ok(())
    }
    fn id(&self, name: &str) -> Result<usize, FsError> {
        self.check(name)?;
        self.live.get(name).copied().ok_or(FsError::NotFound)
    }
    fn inode(&self, name: &str) -> Result<&Inode, FsError> {
        let id = self.id(name)?;
        self.inodes.get(id).ok_or(FsError::Rejected)
    }
    fn inode_mut(&mut self, name: &str) -> Result<&mut Inode, FsError> {
        let id = self.id(name)?;
        self.inodes.get_mut(id).ok_or(FsError::Rejected)
    }
    /// Bytes held by the files the live names reach, each inode once.
    fn used(&self) -> Option<u64> {
        let ids: BTreeSet<usize> = self.live.values().copied().collect();
        let mut total = 0u64;
        for id in ids {
            let len = self.inodes.get(id).map_or(0, |i| i.live.len());
            total = total.checked_add(u64::try_from(len).ok()?)?;
        }
        Some(total)
    }
    fn room(&self, more: usize) -> Result<(), FsError> {
        let Some(cap) = self.capacity else {
            return Ok(());
        };
        let more = u64::try_from(more).ok();
        match self.used().zip(more).and_then(|(u, m)| u.checked_add(m)) {
            Some(total) if total <= cap => Ok(()),
            _ => Err(FsError::StorageFull),
        }
    }
    /// Every name, live or durable.
    fn all_names(&self) -> BTreeSet<String> {
        let mut names: BTreeSet<String> = self.live.keys().cloned().collect();
        names.extend(self.durable.keys().cloned());
        names
    }
    fn add(&mut self, inode: Inode) -> usize {
        self.inodes.push(inode);
        self.inodes.len().saturating_sub(1)
    }
    /// How much of `len` bytes a call with `effect` writes.
    fn written(&mut self, effect: Option<Effect>, len: usize) -> usize {
        match effect {
            None | Some(Effect::Full) => len,
            Some(Effect::None) => 0,
            Some(Effect::Torn) => self.upto(len),
        }
    }
    fn surviving_bytes(&mut self, id: usize, crash: Crash) -> Vec<u8> {
        let Some(inode) = self.inodes.get(id).cloned() else {
            return Vec::new();
        };
        match crash {
            Crash::Keep => inode.live,
            Crash::Drop => inode.durable,
            Crash::Random if inode.clean() => inode.live,
            Crash::Random => {
                if self.coin() {
                    return inode.durable;
                }
                let torn = self.upto(inode.unsynced());
                let common = inode.common;
                let mut out = inode.live;
                out.truncate(common.saturating_add(torn));
                if torn > 0 && self.coin() {
                    let zeros = self.upto(torn.saturating_sub(1));
                    if let Some(tail) = out.get_mut(common.saturating_add(zeros)..) {
                        tail.fill(0);
                    }
                }
                out
            }
        }
    }
    fn reboot(&mut self, crash: Crash) {
        let mut kept = BTreeMap::new();
        for name in self.all_names() {
            let live = self.live.get(&name).copied();
            let durable = self.durable.get(&name).copied();
            let survivor = match crash {
                Crash::Keep => live,
                Crash::Drop => durable,
                Crash::Random if live == durable => live,
                Crash::Random => {
                    if self.coin() {
                        live
                    } else {
                        durable
                    }
                }
            };
            if let Some(id) = survivor {
                kept.insert(name, id);
            }
        }
        let mut renumbered = BTreeMap::new();
        let mut inodes = Vec::new();
        let mut live = BTreeMap::new();
        for (name, id) in kept {
            let new = match renumbered.get(&id) {
                Some(new) => *new,
                None => {
                    inodes.push(Inode::settled(self.surviving_bytes(id, crash)));
                    let new = inodes.len().saturating_sub(1);
                    renumbered.insert(id, new);
                    new
                }
            };
            live.insert(name, new);
        }
        self.inodes = inodes;
        self.durable = live.clone();
        self.live = live;
        self.held.clear();
        self.plan.clear();
        self.power_off_after = None;
        self.off = false;
        self.calls = 0;
        self.trace.clear();
        self.boot = self.boot.wrapping_add(1);
    }
}

impl FaultFs {
    /// An empty directory; `seed` drives torn effects and random crashes.
    pub fn new(seed: u64) -> Self {
        Self(Arc::new(Mutex::new(State {
            rng: seed,
            ..State::default()
        })))
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// An independent copy of the directory, its plan, counters and random state; no lock is
    /// held in the copy.
    pub fn fork(&self) -> Self {
        let mut s = self.state().clone();
        s.held.clear();
        Self(Arc::new(Mutex::new(s)))
    }
    /// Restarts the random source that drives torn effects and random crashes.
    pub fn reseed(&self, seed: u64) {
        self.state().rng = seed;
    }
    /// Makes call `index` fail with `error` after `effect`.
    pub fn fail_at(&self, index: u64, error: FsError, effect: Effect) {
        self.state().plan.insert(index, (error, effect));
    }
    /// Cuts the power after call `index` completes.
    pub fn power_off_after(&self, index: u64) {
        self.state().power_off_after = Some(index);
    }
    /// Cuts the power now.
    pub fn power_off(&self) {
        self.state().off = true;
    }
    /// Removes every planned failure and power cut.
    pub fn clear_plan(&self) {
        let mut s = self.state();
        s.plan.clear();
        s.power_off_after = None;
    }
    pub fn powered_off(&self) -> bool {
        self.state().dead()
    }
    /// Applies a power loss and restarts: the surviving state becomes the whole state, locks
    /// are released, the plan is cleared and call numbering restarts at 0.
    pub fn reboot(&self, crash: Crash) {
        self.state().reboot(crash);
    }
    /// Calls made since creation or the last reboot.
    pub fn calls(&self) -> u64 {
        self.state().calls
    }
    pub fn trace(&self) -> Vec<Call> {
        self.state().trace.clone()
    }
    /// Indices of the traced calls that can change the directory (write, sync, rename, delete).
    pub fn mutation_points(&self) -> Vec<u64> {
        let s = self.state();
        let points = s.trace.iter().filter(|c| c.op.mutates());
        points.map(|c| c.index).collect()
    }
    /// Total bytes the live files may hold; `None` is unlimited. Exceeding it is StorageFull.
    pub fn set_capacity(&self, capacity: Option<u64>) {
        self.state().capacity = capacity;
    }
    /// Current names, sorted, without planted foreign entries.
    pub fn names(&self) -> Vec<String> {
        self.state().live.keys().cloned().collect()
    }
    /// Current bytes of a file.
    pub fn get(&self, name: &str) -> Option<Vec<u8>> {
        let s = self.state();
        s.inode(name).ok().map(|i| i.live.clone())
    }
    /// The bytes `name` would hold after a [`Crash::Drop`] reboot.
    pub fn durable(&self, name: &str) -> Option<Vec<u8>> {
        let s = self.state();
        let id = s.durable.get(name)?;
        s.inodes.get(*id).map(|i| i.durable.clone())
    }
    /// Sets a file's bytes and name, durably and outside the call numbering (fixtures and
    /// attacks: replacing a root, restoring an older file).
    pub fn put(&self, name: &str, data: &[u8]) {
        let mut s = self.state();
        let id = s.add(Inode::settled(data.to_vec()));
        s.live.insert(name.to_owned(), id);
        s.durable.insert(name.to_owned(), id);
    }
    /// Deletes a name durably, outside the call numbering.
    pub fn delete(&self, name: &str) {
        let mut s = self.state();
        s.live.remove(name);
        s.durable.remove(name);
    }
    /// XORs one byte of a file, in its current and its synced bytes (corruption at rest).
    /// Returns whether the offset existed.
    pub fn corrupt(&self, name: &str, offset: usize, xor: u8) -> bool {
        let mut s = self.state();
        let Ok(inode) = s.inode_mut(name) else {
            return false;
        };
        let mut hit = false;
        for bytes in [&mut inode.live, &mut inode.durable] {
            if let Some(b) = bytes.get_mut(offset) {
                *b ^= xor;
                hit = true;
            }
        }
        hit
    }
    /// Plants an entry that is not a private regular file (a directory, a link, a 0644 file).
    pub fn plant_other(&self, name: &str) {
        let mut s = self.state();
        s.live.remove(name);
        s.durable.remove(name);
        s.others.insert(name.to_owned());
    }
}

/// A call's own checks under a planned failure: the planned error wins over theirs.
fn checked<T>(fault: Option<(FsError, Effect)>, check: Result<T, FsError>) -> Result<T, FsError> {
    match (fault, check) {
        (Some((e, _)), Err(_)) => Err(e),
        (_, r) => r,
    }
}
/// The result of a call whose effect, if any, has been applied.
fn planned(fault: Option<(FsError, Effect)>) -> Result<(), FsError> {
    fault.map_or(Ok(()), |(e, _)| Err(e))
}
impl State {
    /// Numbers a call. A planned failure without effect fails here, before any check, so an
    /// injected error is never replaced by the call's own (for example NotFound).
    fn start(&mut self, op: Op, name: &str) -> Result<Option<(FsError, Effect)>, FsError> {
        match self.begin(op, name)? {
            Some((e, Effect::None)) => Err(e),
            fault => Ok(fault),
        }
    }
}

impl Fs for FaultFs {
    type Lock = Held;
    fn lock(&self, name: &str) -> Result<Held, FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Lock, name)?;
        checked(fault, s.check(name))?;
        if !s.live.contains_key(name) {
            let id = s.add(Inode::default());
            s.live.insert(name.to_owned(), id);
        }
        planned(fault)?;
        if !s.held.insert(name.to_owned()) {
            return Err(FsError::Unavailable);
        }
        Ok(Held {
            state: Arc::clone(&self.0),
            name: name.to_owned(),
            boot: s.boot,
        })
    }
    fn list(&self) -> Result<Vec<Entry>, FsError> {
        let mut s = self.state();
        planned(s.start(Op::List, "")?)?;
        let mut out = Vec::new();
        for (name, id) in &s.live {
            let len = s.inodes.get(*id).map_or(0, |i| i.live.len());
            out.push(Entry {
                name: name.clone(),
                kind: EntryKind::Private,
                len: u64::try_from(len).map_err(|_| FsError::Rejected)?,
            });
        }
        for name in &s.others {
            out.push(Entry {
                name: name.clone(),
                kind: EntryKind::Other,
                len: 0,
            });
        }
        Ok(out)
    }
    fn size(&self, name: &str) -> Result<u64, FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Size, name)?;
        let len = checked(fault, s.inode(name).map(|i| i.live.len()))?;
        planned(fault)?;
        u64::try_from(len).map_err(|_| FsError::Rejected)
    }
    fn read_at(&self, name: &str, offset: u64, buf: &mut [u8]) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Read, name)?;
        let range = |s: &State| -> Result<Vec<u8>, FsError> {
            let start = usize::try_from(offset).map_err(|_| FsError::Rejected)?;
            let end = start.checked_add(buf.len()).ok_or(FsError::Rejected)?;
            let live = &s.inode(name)?.live;
            live.get(start..end)
                .map(<[u8]>::to_vec)
                .ok_or(FsError::Rejected)
        };
        let src = checked(fault, range(&s))?;
        planned(fault)?;
        buf.copy_from_slice(&src);
        Ok(())
    }
    fn create(&mut self, name: &str, data: &[u8]) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Create, name)?;
        let allowed = |s: &State| -> Result<(), FsError> {
            if !valid_name(name) {
                return Err(FsError::Rejected);
            }
            if s.live.contains_key(name) || s.others.contains(name) {
                return Err(FsError::Exists);
            }
            s.room(data.len())
        };
        checked(fault, allowed(&s))?;
        let n = s.written(fault.map(|f| f.1), data.len());
        let id = s.add(Inode {
            live: data.get(..n).map(<[u8]>::to_vec).unwrap_or_default(),
            ..Inode::default()
        });
        s.live.insert(name.to_owned(), id);
        planned(fault)
    }
    fn append(&mut self, name: &str, offset: u64, data: &[u8]) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Append, name)?;
        let allowed = |s: &State| -> Result<(), FsError> {
            let len = s.inode(name)?.live.len();
            if usize::try_from(offset).ok() != Some(len) {
                return Err(FsError::Rejected);
            }
            s.room(data.len())
        };
        checked(fault, allowed(&s))?;
        let n = s.written(fault.map(|f| f.1), data.len());
        s.inode_mut(name)?
            .live
            .extend_from_slice(data.get(..n).unwrap_or_default());
        planned(fault)
    }
    fn truncate(&mut self, name: &str, len: u64) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Truncate, name)?;
        let allowed = |s: &State| -> Result<usize, FsError> {
            let current = s.inode(name)?.live.len();
            let len = usize::try_from(len).map_err(|_| FsError::Rejected)?;
            if len > current {
                return Err(FsError::Rejected);
            }
            Ok(len)
        };
        let len = checked(fault, allowed(&s))?;
        s.inode_mut(name)?.truncate(len);
        planned(fault)
    }
    fn sync(&mut self, name: &str) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Sync, name)?;
        let inode = s.inode(name).map(|i| (i.common, i.unsynced()));
        let (common, unsynced) = checked(fault, inode)?;
        let end = match fault {
            Some((_, Effect::Torn)) => common.saturating_add(s.upto(unsynced)),
            _ => usize::MAX,
        };
        s.inode_mut(name)?.sync_to(end);
        planned(fault)
    }
    fn sync_dir(&mut self) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::SyncDir, "")?;
        if let Some((_, Effect::Torn)) = fault {
            for name in s.all_names() {
                if s.coin() {
                    match s.live.get(&name).copied() {
                        Some(id) => s.durable.insert(name, id),
                        None => s.durable.remove(&name),
                    };
                }
            }
        } else {
            s.durable = s.live.clone();
        }
        planned(fault)
    }
    fn rename(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Rename, from)?;
        let allowed = |s: &State| -> Result<usize, FsError> {
            // Both names are checked before either is looked up (L2-ASTRA-05).
            if !valid_name(from) || !valid_name(to) {
                return Err(FsError::Rejected);
            }
            let id = s.id(from)?;
            s.check(to)?;
            Ok(id)
        };
        let id = checked(fault, allowed(&s))?;
        s.live.remove(from);
        s.live.insert(to.to_owned(), id);
        planned(fault)
    }
    fn remove(&mut self, name: &str) -> Result<(), FsError> {
        let mut s = self.state();
        let fault = s.start(Op::Remove, name)?;
        checked(fault, s.id(name))?;
        s.live.remove(name);
        planned(fault)
    }
}
