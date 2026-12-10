#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "synthetic conversion vectors"
)]
//! API freeze §7: table-driven vectors of the §6 conversion for every component variant and
//! every file system cause, before the publication override.
use super::*;
use crate::fs::FsError;
use crate::{log, pending, receive_log, trie};
use sigrelay_protocol::messaging::Fault;

const FS: [FsError; 6] = [
    FsError::NotFound,
    FsError::Exists,
    FsError::Rejected,
    FsError::StorageFull,
    FsError::Io,
    FsError::Unavailable,
];

/// §6, per file system cause: (store error, read fault).
fn fs_row(e: FsError) -> (Error, Fault) {
    match e {
        FsError::NotFound | FsError::Exists | FsError::Rejected => {
            (Error::Rejected, Fault::Corrupt)
        }
        FsError::StorageFull => (Error::StorageFull, Fault::Io),
        FsError::Io | FsError::Unavailable => (Error::Unavailable, Fault::Io),
    }
}

fn log_table() -> Vec<(log::Error, Error, Fault)> {
    let mut t = vec![
        (log::Error::Corrupt, Error::Rejected, Fault::Corrupt),
        (log::Error::Rollback, Error::Rejected, Fault::Corrupt),
        (log::Error::Invalid, Error::Rejected, Fault::Corrupt),
        (log::Error::Random, Error::Unavailable, Fault::Io),
    ];
    t.extend(FS.map(|f| (log::Error::Fs(f), fs_row(f).0, fs_row(f).1)));
    t
}
fn trie_table() -> Vec<(trie::Error, Error, Fault)> {
    let mut t = vec![
        (trie::Error::Corrupt, Error::Rejected, Fault::Corrupt),
        (trie::Error::Invalid, Error::Rejected, Fault::Corrupt),
        (trie::Error::Random, Error::Unavailable, Fault::Io),
    ];
    t.extend(FS.map(|f| (trie::Error::Fs(f), fs_row(f).0, fs_row(f).1)));
    t
}

#[test]
fn log_causes_map_by_the_table() {
    for (cause, store, fault) in log_table() {
        assert_eq!(Error::from(cause), store, "{cause:?}");
        assert_eq!(log_fault(&cause), fault, "{cause:?}");
    }
    // Every variant is covered: 4 plain causes and 6 file system causes.
    assert_eq!(log_table().len(), 10);
}

#[test]
fn trie_causes_map_by_the_table() {
    for (cause, store, fault) in trie_table() {
        assert_eq!(Error::from(cause), store, "{cause:?}");
        assert_eq!(trie_fault(&cause), fault, "{cause:?}");
    }
    assert_eq!(trie_table().len(), 9);
}

#[test]
fn pending_causes_map_by_the_table() {
    let mut t = vec![
        (pending::Error::Corrupt, Error::Rejected),
        (pending::Error::Invalid, Error::Rejected),
        (pending::Error::Random, Error::Unavailable),
    ];
    t.extend(FS.map(|f| (pending::Error::Fs(f), fs_row(f).0)));
    for (cause, store) in t {
        assert_eq!(Error::from(cause), store, "{cause:?}");
    }
}

/// The receive-record wrapper keeps its cause and delegates to the same conversions.
#[test]
fn receive_log_causes_delegate() {
    for (cause, store, fault) in log_table() {
        let wrapped = receive_log::Error::from(cause);
        assert_eq!(wrapped, receive_log::Error::Log(cause));
        assert_eq!(Error::from(wrapped), store);
        assert_eq!(receive_log_fault(&wrapped), fault);
    }
    for (cause, store, fault) in trie_table() {
        let wrapped = receive_log::Error::from(cause);
        assert_eq!(wrapped, receive_log::Error::Trie(cause));
        assert_eq!(Error::from(wrapped), store);
        assert_eq!(receive_log_fault(&wrapped), fault);
    }
}

#[test]
fn a_view_update_starts_from_empty_changes() {
    let core = sigrelay_protocol::messaging::ReceiveCore {
        context: [1; 32],
        direction: 0x8300,
        floor: 0,
        processed: Position { seq: 0, ordinal: 0 },
    };
    let u = ViewUpdate::new(core, core.processed, Changes::default());
    let c = &u.changes;
    assert!(c.history.is_none() && c.logical.is_none() && c.replay.is_none());
    assert!(c.evidence.is_none() && c.pending.as_slice().is_empty());
    let zero = Counts {
        q_repeats: 0,
        j_repeats: 0,
        j_unrecorded: 0,
    };
    assert_eq!(Counts::default(), zero);
}
