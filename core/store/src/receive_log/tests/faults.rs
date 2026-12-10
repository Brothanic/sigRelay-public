//! Typed faults (plan L3, freeze §§3, 6): a planned `Io` on a `y` page or an `e` target gives
//! cause `Io`, a flipped stored byte gives `Corrupt`; neither is ever absent. The cause reaches
//! the protocol through classify, and staging writes nothing after a read fault.
use super::*;
use crate::fs::model::Effect;
use crate::fs::FsError;

fn populated() -> (View, Dir, ReceiveHeads) {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let mut heads = ReceiveHeads::default();
    for n in 1..=3 {
        heads = dir.processed(&log, &heads, &records(n, n, 5 * DAY));
    }
    (view, dir, heads)
}

/// The index, among calls made from now on, of the first read of a file by `op`, run on a
/// copy of the directory with the same call numbering.
fn first_read(dir: &Dir, op: impl FnOnce(&mut FaultFs)) -> impl Fn(&str) -> Option<u64> {
    let mut probe = dir.fs.fork();
    let start = probe.calls();
    op(&mut probe);
    let trace = probe.trace();
    move |name: &str| {
        trace
            .iter()
            .find(|c| c.index >= start && c.op == Op::Read && c.name == name)
            .map(|c| c.index)
    }
}

/// Each lookup, its identity and the hit it finds when nothing fails.
type Lookup = fn(&dyn ReceiveRecords) -> Result<bool, Fault>;
const LOOKUPS: [Lookup; 3] = [
    |r| r.logical(&id(2)).map(|l| l.is_some()),
    |r| r.replay_used(&id(2_000_002), &id(3_000_002)),
    |r| r.payload(&id(1_000_002)).map(|p| p.is_some()),
];

#[test]
fn a_planned_read_failure_is_io_at_page_and_target() {
    let (view, dir, heads) = populated();
    let log = view.at(0);
    for lookup in LOOKUPS {
        let at = first_read(&dir, |fs| {
            assert_eq!(lookup(&log.records(&*fs, &heads, &EMPTY)), Ok(true));
        });
        // The y root page, then the e frame of the candidate (meta first, then the segment).
        for name in [Y_FILE, "v2-e.meta", E_FILE] {
            for error in [FsError::Io, FsError::Unavailable, FsError::StorageFull] {
                let fs = dir.fs.fork();
                fs.fail_at(at(name).unwrap(), error, Effect::None);
                let r = log.records(&fs, &heads, &EMPTY);
                assert_eq!(lookup(&r), Err(Fault::Io), "{name} {error:?}");
            }
            // A named file gone at read time is corrupt, not absent.
            let fs = dir.fs.fork();
            fs.fail_at(at(name).unwrap(), FsError::NotFound, Effect::None);
            assert_eq!(
                lookup(&log.records(&fs, &heads, &EMPTY)),
                Err(Fault::Corrupt)
            );
        }
    }
}

#[test]
fn a_flipped_stored_byte_is_corrupt_at_page_and_target() {
    let (view, dir, heads) = populated();
    let log = view.at(0);
    let root = usize::try_from(heads.y.root_offset).unwrap();
    // Inside the root page frame (length, nonce, ciphertext, tag), then inside each e frame
    // and the e meta file's leaf digests.
    let mut spots: Vec<(&str, usize)> = [2, 4, 30, 100, 3 + heads.y.root_length as usize]
        .iter()
        .map(|d| (Y_FILE, root + d))
        .collect();
    for index in 0..3 {
        let record = log.e.read(&dir.fs, &heads.e, index).unwrap().unwrap();
        let offset = record.offset as usize;
        spots.push((E_FILE, offset + 2));
        spots.push((E_FILE, offset + 40 + index as usize));
    }
    spots.push(("v2-e.meta", 128 + 5));
    for lookup in LOOKUPS {
        for (name, offset) in &spots {
            let fs = dir.fs.fork();
            assert!(fs.corrupt(name, *offset, 0x01));
            let r = log.records(&fs, &heads, &EMPTY);
            let got = lookup(&r);
            // A flip in a frame this lookup never reads leaves it a hit; it is never a miss.
            assert!(
                got == Err(Fault::Corrupt) || got == Ok(true),
                "{name}@{offset}: {got:?}"
            );
        }
        // The root page is on every path.
        let fs = dir.fs.fork();
        assert!(fs.corrupt(Y_FILE, root + 30, 0x80));
        assert_eq!(
            lookup(&log.records(&fs, &heads, &EMPTY)),
            Err(Fault::Corrupt)
        );
    }
    // The candidate's own frame: a flip there is Corrupt for its logical lookup.
    let target = log.e.read(&dir.fs, &heads.e, 1).unwrap().unwrap();
    let fs = dir.fs.fork();
    assert!(fs.corrupt(E_FILE, target.offset as usize + 50, 0x04));
    assert_eq!(
        log.records(&fs, &heads, &EMPTY).logical(&id(2)).err(),
        Some(Fault::Corrupt)
    );
    // A root digest that does not match its page is corrupt too.
    let mut forged = heads.clone();
    forged.y.root_digest[0] ^= 1;
    let r = log.records(&dir.fs, &forged, &EMPTY);
    assert_eq!(r.logical(&id(1)).err(), Some(Fault::Corrupt));
}

/// A frame of the wrong shape behind a valid index entry is a layout inconsistency: the
/// replay-only frame named by an `lid` entry (a forged page cannot be built, so the index
/// entry is checked through `Frame::identity`).
#[test]
fn an_entry_naming_a_missing_component_is_corrupt() {
    let replay_only = Frame {
        logical: None,
        replay: pair_record(1, 5 * DAY),
    };
    for domain in [trie::Domain::Lid, trie::Domain::Lpl] {
        assert_eq!(
            replay_only.identity(domain, 0).err(),
            Some(trie::Error::Corrupt)
        );
    }
    assert!(replay_only.identity(trie::Domain::Rpl, 0).is_ok());
    assert_eq!(
        replay_only.identity(trie::Domain::Jnk, 0).err(),
        Some(trie::Error::Invalid)
    );
}

/// The cause reaches the protocol: receive returns ReceiveError::Fault(cause), never a
/// classification, and a wrong-id record from the fixture is caught inside classify.
#[test]
fn faults_reach_the_protocol_with_their_cause() {
    let (view, dir, heads) = populated();
    let log = view.at(0);
    let fresh = records(9, 9, 5 * DAY);
    let (h, c, a) = envelope(&fresh, 1);
    let at = first_read(&dir, |fs| {
        let r = log.records(&*fs, &heads, &EMPTY);
        assert_eq!(
            receive(&core(0, 0), &r, &h, &c, a, DAY, equal)
                .unwrap()
                .outcome,
            Outcome::Processed
        );
    });
    let fs = dir.fs.fork();
    fs.fail_at(at(Y_FILE).unwrap(), FsError::Io, Effect::None);
    let r = log.records(&fs, &heads, &EMPTY);
    let got = receive(&core(0, 0), &r, &h, &c, a, DAY, equal).err();
    assert_eq!(got, Some(ReceiveError::Fault(Fault::Io)));
    let fs = dir.fs.fork();
    assert!(fs.corrupt(Y_FILE, heads.y.root_offset as usize + 30, 0x01));
    let r = log.records(&fs, &heads, &EMPTY);
    let got = receive(&core(0, 0), &r, &h, &c, a, DAY, equal).err();
    assert_eq!(got, Some(ReceiveError::Fault(Fault::Corrupt)));

    // MemoryRecords, the freeze §7 fixture: each lookup, each cause, and a wrong id.
    let mut s = ReceiveState::empty([1; 32], 0x8300).unwrap();
    let known = records(4, 4, 5 * DAY);
    s.logical.push(known.0.clone());
    s.replay.push(known.1.clone());
    let (h, c, a) = envelope(&known, 1);
    for lookup in 0..3u8 {
        for cause in [Fault::Io, Fault::Corrupt] {
            // A known logical id answers before the other lookups: use a fresh one for those.
            let (h, c, a) = if lookup == 0 {
                envelope(&known, 1)
            } else {
                envelope(&fresh, 1)
            };
            let mut m = MemoryRecords::new(&s);
            m.fail = Some((lookup, Response::Fault(cause)));
            let got = receive(&core(0, 0), &m, &h, &c, a, DAY, equal).err();
            assert_eq!(got, Some(ReceiveError::Fault(cause)), "lookup {lookup}");
        }
    }
    let mut m = MemoryRecords::new(&s);
    m.fail = Some((0, Response::WrongId));
    let got = receive(&core(0, 0), &m, &h, &c, a, DAY, equal).err();
    assert_eq!(got, Some(ReceiveError::Fault(Fault::Corrupt)));
}

/// A read failure while staging refuses the frame before any write, with its cause.
#[test]
fn a_read_fault_while_staging_writes_nothing() {
    let (view, mut dir, heads) = populated();
    let log = view.at(0);
    let next = records(7, 2, 5 * DAY);
    let at = first_read(&dir, |fs| {
        let mut touched = Touched::default();
        let mut io = Io {
            fs,
            random: &mut Counter(50),
            touched: &mut touched,
        };
        log.stage(&mut io, &heads, &EMPTY, Some(&next.0), Some(&next.1))
            .unwrap();
    });
    for (name, error, cause) in [
        (Y_FILE, FsError::Io, Fault::Io),
        (E_FILE, FsError::Unavailable, Fault::Io),
        (E_FILE, FsError::NotFound, Fault::Corrupt),
    ] {
        let mut probe = Dir {
            fs: dir.fs.fork(),
            rng: Counter(50),
        };
        probe.fs.fail_at(at(name).unwrap(), error, Effect::None);
        let mutations = probe.mutations();
        let got = probe.stage(&log, &heads, &EMPTY, Some(&next.0), Some(&next.1));
        let err = got.unwrap_err();
        assert_eq!(
            crate::account::receive_log_fault(&err),
            cause,
            "{name} {error:?}"
        );
        assert_eq!(probe.mutations(), mutations, "{name} {error:?}");
    }
    // The unfaulted directory still stages.
    assert!(dir
        .stage(&log, &heads, &EMPTY, Some(&next.0), Some(&next.1))
        .is_ok());
}
