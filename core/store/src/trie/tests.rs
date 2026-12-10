#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic trie fixtures"
)]
//! C5 tests. Shared fixtures here; the independent vectors, malformed inputs, faults and
//! crashes (on the C3a fault model), and the randomized model check are submodules.
use super::*;
use crate::fs::model::{FaultFs, Op};
use crate::fs::Touched;
use crate::protected::Random;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

mod crashes;
mod entry;
mod faults;
mod malformed;
mod model;
mod ranges;
mod review;
mod store_fix_2;
mod vectors;

/// Reads of generation files traced by the fault model so far.
pub(super) fn reads(fs: &FaultFs) -> usize {
    fs.trace().iter().filter(|c| c.op == Op::Read).count()
}

/// The k-th nonce is k as 24 big-endian bytes (the generator's rule).
#[derive(Clone, Default)]
pub(super) struct Counter(pub u64);
impl Random for Counter {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), crate::Error> {
        let mut nonce = [0u8; 24];
        nonce[16..].copy_from_slice(&self.0.to_be_bytes());
        self.0 += 1;
        if bytes.len() != 24 {
            return Err(crate::Error::Rejected);
        }
        bytes.copy_from_slice(&nonce);
        Ok(())
    }
}

/// Run one write operation with a fresh [`Touched`], then sync what it touched, as a
/// commit does before publishing its root.
pub(super) fn commit<T>(
    fs: &mut FaultFs,
    random: &mut Counter,
    op: impl FnOnce(&mut Io<'_, FaultFs>) -> Result<T, Error>,
) -> Result<T, Error> {
    let mut touched = Touched::default();
    let out = op(&mut Io {
        fs: &mut *fs,
        random,
        touched: &mut touched,
    })?;
    touched.sync(fs)?;
    Ok(out)
}

/// Oracle: (domain, index) → (identity, status). An undefined target is an error.
#[derive(Default)]
pub(super) struct Table {
    pub rows: HashMap<(u8, u64), (Vec<u8>, Status)>,
    pub reads: RefCell<Vec<(u8, u64)>>,
}
/// The in-memory oracle ignores the directory handle; `review::LogTargets` reads real
/// records through it.
impl<F: Fs> Targets<F> for Table {
    fn same(
        &self,
        _fs: &F,
        domain: Domain,
        index: u64,
        identity: &[u8],
    ) -> Result<Option<Status>, Error> {
        self.reads.borrow_mut().push((domain.tag(), index));
        let (id, status) = self
            .rows
            .get(&(domain.tag(), index))
            .ok_or(Error::Corrupt)?;
        Ok((id.as_slice() == identity).then_some(*status))
    }
}
impl Table {
    pub fn set(
        &mut self,
        domain: Domain,
        index: u64,
        identity: &[u8],
        live: bool,
        consistent: bool,
    ) {
        self.rows.insert(
            (domain.tag(), index),
            (identity.to_vec(), Status { live, consistent }),
        );
    }
}

/// Test-only key function: an explicit identity → key table.
#[derive(Default)]
pub(super) struct KeyTable(pub HashMap<(u8, Vec<u8>), [u8; 16]>);
impl KeyFn for KeyTable {
    fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], Error> {
        self.0
            .get(&(domain.tag(), identity.to_vec()))
            .copied()
            .ok_or(Error::Invalid)
    }
}

pub(super) const CONTEXT: FileContext = FileContext {
    tuple: [0x11; 8],
    environment: [0x22; 32],
    namespace: [0x08; 32],
    incarnation: [0x01; 32],
    view: 0,
};

/// A context of a legal view, through the public constructor.
pub(super) fn context(view: u8) -> FileContext {
    let c = CONTEXT;
    FileContext::new(c.tuple, c.environment, c.namespace, c.incarnation, view).unwrap()
}

/// A context of any view, as only code inside the trie module can build one.
pub(super) fn raw_context(view: u8) -> FileContext {
    FileContext { view, ..CONTEXT }
}

pub(super) fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len().is_multiple_of(2), "odd hex");
    s.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

pub(super) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A deterministic identity of `domain` (key-data length per §1.7).
pub(super) fn ident(domain: Domain, n: u64) -> Vec<u8> {
    use sha2::{Digest, Sha384};
    let full = Sha384::digest([&[domain.tag()][..], &n.to_be_bytes()].concat());
    full.iter()
        .chain(full.iter())
        .take(domain.identity_len())
        .copied()
        .collect()
}

pub(super) fn wide() -> Ranges {
    let all = Live {
        first: 0,
        n: 1 << 40,
    };
    Ranges {
        h: all,
        q: all,
        e: all,
        j: all,
    }
}

/// Every file of the directory, by name.
pub(super) fn files(fs: &FaultFs) -> BTreeMap<String, Vec<u8>> {
    fs.names()
        .into_iter()
        .map(|n| {
            let data = fs.get(&n).unwrap();
            (n, data)
        })
        .collect()
}

/// Settle for one trie (§1.10 steps 3 and 5): the named prefix exists with its header, the
/// suffix is trimmed and synced, orphan generations are deleted and the directory synced.
pub(super) fn settle(trie: &Trie<'_>, fs: &mut FaultFs, head: &Head) -> Result<(), Error> {
    trie.trim(fs, head)?;
    for name in fs.names() {
        if trie.is_orphan(&name, head)? {
            fs.remove(&name)?;
        }
    }
    fs.sync_dir()?;
    Ok(())
}

#[test]
fn empty_trie_lookup_costs_no_io() {
    let fs = FaultFs::new(1);
    let keys = HmacKeys(&[3; 32]);
    let ctx = context(0);
    let trie = Trie {
        kind: Kind::X,
        context: &ctx,
        page_key: &[4; 32],
        keys: &keys,
    };
    let targets = Table::default();
    let id = ident(Domain::Pid, 1);
    let hit = trie
        .find(&fs, &Head::default(), &wide(), Domain::Pid, &id, &targets)
        .unwrap();
    assert!(hit.is_none());
    assert_eq!(fs.calls(), 0);
    assert!(targets.reads.borrow().is_empty());
    assert!(Head::default().encode() == [0u8; HEAD_LEN]);
}

#[test]
fn names_and_settle_helpers() {
    let ctx = context(2);
    let keys = HmacKeys(&[3; 32]);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &[4; 32],
        keys: &keys,
    };
    assert_eq!(trie.file_name(0x1a).unwrap(), "v2-y-0000001a.idx");
    let head = Head {
        generation: 3,
        committed_length: 500,
        live_bytes: 300,
        entries: 4,
        dangling_bound: 0,
        root_offset: 400,
        root_length: 96,
        root_digest: [5; 32],
    };
    let next = Head {
        generation: 4,
        ..head
    };
    assert_eq!(trie.named(&Head::default()), Ok(None));
    assert_eq!(
        trie.obsolete(&head, &next).unwrap().as_deref(),
        Some("v2-y-00000003.idx")
    );
    assert_eq!(trie.obsolete(&head, &head), Ok(None));
    assert_eq!(trie.is_orphan("v2-y-00000003.idx", &next), Ok(true));
    assert_eq!(trie.is_orphan("v2-y-00000004.idx", &next), Ok(false));
    assert_eq!(
        trie.is_orphan("v2-y-00000000.idx", &Head::default()),
        Ok(true)
    );
    for other in [
        "v2-x-00000003.idx",
        "v1-y-00000003.idx",
        "v2-y-3.idx",
        "v2-y-0000000G.idx",
        "root.enc",
    ] {
        assert_eq!(trie.is_orphan(other, &next), Ok(false), "{other}");
    }
    // Settle step 3: a missing, short or damaged named file is Corrupt; a longer one is trimmed.
    let fs = FaultFs::new(2);
    assert_eq!(trie.check_prefix(&fs, &head), Err(Error::Corrupt));
    fs.put("v2-y-00000003.idx", &[0; 499]);
    assert_eq!(trie.check_prefix(&fs, &head), Err(Error::Corrupt));
    fs.delete("v2-y-00000003.idx");
    fs.plant_other("v2-y-00000003.idx");
    assert_eq!(trie.check_prefix(&fs, &head), Err(Error::Corrupt));
    // Right length but an all-zero header: Corrupt (IMPLB-ASTRA-01).
    let mut fs = FaultFs::new(3);
    fs.put("v2-y-00000003.idx", &[0; 600]);
    assert_eq!(trie.check_prefix(&fs, &head), Err(Error::Corrupt));
    let mut file = generation_header(&ctx, Kind::Y, 3).unwrap();
    file.resize(600, 0);
    fs.put("v2-y-00000003.idx", &file);
    fs.put("v2-y-00000002.idx", &[0; 10]);
    settle(&trie, &mut fs, &head).unwrap();
    assert_eq!(fs.names(), ["v2-y-00000003.idx"]);
    assert_eq!(fs.durable("v2-y-00000003.idx").unwrap().len(), 500);
}
