//! Round-4 coverage (independent review, L3R3-ASTRA-02): a nonce failure in the `y`
//! insert pass after the `e` append, on empty heads. The failed stage leaves new files that
//! no published head names; trim has nothing to trim, so settle's orphan sweep must remove
//! them before the retry, which then succeeds.
use super::*;
use crate::fs::Fs;

/// Nonces that succeed `ok` times, then fail.
struct FailAfter(u32, Counter);
impl Random for FailAfter {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), crate::Error> {
        if self.0 == 0 {
            return Err(crate::Error::Unavailable);
        }
        self.0 -= 1;
        self.1.fill(bytes)
    }
}

/// Settle steps 3-5 for this view's `e` log and `y` trie under the published heads: prefix
/// checks, the tripwire, trimming the named tails, then sweeping orphan names and syncing.
fn settle(view: &View, fs: &mut FaultFs, heads: &ReceiveHeads) {
    let (e, y) = (e_log(), view.trie());
    e.check_prefixes(&*fs, &heads.e).unwrap();
    e.tripwire(&*fs, &heads.e).unwrap();
    y.check_prefix(&*fs, &heads.y).unwrap();
    e.trim(fs, &heads.e).unwrap();
    y.trim(fs, &heads.y).unwrap();
    for entry in fs.list().unwrap() {
        let log_orphan = log::parse_name(&entry.name)
            .map(|file| e.is_orphan(&heads.e, &file).unwrap())
            .unwrap_or(false);
        if log_orphan || y.is_orphan(&entry.name, &heads.y).unwrap() {
            fs.remove(&entry.name).unwrap();
        }
    }
    fs.sync_dir().unwrap();
}

#[test]
fn a_nonce_failure_after_the_append_on_empty_heads_is_swept_by_settle() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let empty = ReceiveHeads::default();
    let first = records(1, 1, 5 * DAY);
    // One nonce for the e frame; the y root page's nonce fails.
    let mut touched = Touched::default();
    let failed = {
        let mut io = Io {
            fs: &mut dir.fs,
            random: &mut FailAfter(1, Counter(1)),
            touched: &mut touched,
        };
        log.stage(&mut io, &empty, &EMPTY, Some(&first.0), Some(&first.1))
    };
    assert_eq!(failed, Err(Error::Trie(trie::Error::Random)));
    assert_eq!(
        crate::account::receive_log_fault(&failed.unwrap_err()),
        Fault::Io
    );
    // New files that the (empty) published heads do not name.
    let left = dir.fs.names();
    for name in [E_FILE, "v2-e.meta", Y_FILE] {
        assert!(left.iter().any(|n| n == name), "{name} in {left:?}");
    }
    // Retrying without settle refuses: the first segment and the generation already exist.
    let mut stale = Dir {
        fs: dir.fs.fork(),
        rng: Counter(9),
    };
    let retried = stale.stage(&log, &empty, &EMPTY, Some(&first.0), Some(&first.1));
    assert!(retried.is_err(), "{retried:?}");
    // Trim alone has nothing to trim on empty heads; the sweep removes the orphans.
    settle(&view, &mut dir.fs, &empty);
    assert!(dir.fs.names().is_empty(), "{:?}", dir.fs.names());
    let heads = dir.processed(&log, &empty, &first);
    let r = log.records(&dir.fs, &heads, &EMPTY);
    assert!(same_logical(&r.logical(&id(1)).unwrap().unwrap(), &first.0));
}
