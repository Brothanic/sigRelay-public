//! The single component-cause conversion of API freeze §6, before the publication override.
//!
//! Log, trie, pending and receive-record errors map to the store [`Error`] with `From`, and
//! log, trie and receive-record errors to the protocol read [`Fault`] with the `*_fault`
//! functions. A wrapped cause delegates to the same conversion. L6 applies the
//! publication-phase override (Indeterminate once a rename may have taken effect) after this.
use crate::fs::FsError;
use crate::{log, pending, receive_log, trie, Error};
use sigrelay_protocol::messaging::Fault;

/// A file system cause as a store error: a namespace inconsistency or a rejected file is
/// integrity (8), an operational failure is transient (7), and no space is 13.
pub(crate) fn fs_error(e: FsError) -> Error {
    match e {
        FsError::Rejected | FsError::NotFound | FsError::Exists => Error::Rejected,
        FsError::Io | FsError::Unavailable => Error::Unavailable,
        FsError::StorageFull => Error::StorageFull,
    }
}

/// A file system cause on the read side: any operational failure, including a StorageFull
/// returned by a read, is `Io`; everything else is `Corrupt`.
fn fs_fault(e: FsError) -> Fault {
    match e {
        FsError::Rejected | FsError::NotFound | FsError::Exists => Fault::Corrupt,
        FsError::Io | FsError::Unavailable | FsError::StorageFull => Fault::Io,
    }
}

impl From<log::Error> for Error {
    fn from(e: log::Error) -> Self {
        match e {
            log::Error::Corrupt | log::Error::Rollback | log::Error::Invalid => Error::Rejected,
            log::Error::Fs(e) => fs_error(e),
            log::Error::Random => Error::Unavailable,
        }
    }
}
impl From<trie::Error> for Error {
    fn from(e: trie::Error) -> Self {
        match e {
            trie::Error::Corrupt | trie::Error::Invalid => Error::Rejected,
            trie::Error::Fs(e) => fs_error(e),
            trie::Error::Random => Error::Unavailable,
        }
    }
}
impl From<pending::Error> for Error {
    fn from(e: pending::Error) -> Self {
        match e {
            pending::Error::Corrupt | pending::Error::Invalid => Error::Rejected,
            pending::Error::Fs(e) => fs_error(e),
            pending::Error::Random => Error::Unavailable,
        }
    }
}
impl From<receive_log::Error> for Error {
    fn from(e: receive_log::Error) -> Self {
        match e {
            receive_log::Error::Log(e) => e.into(),
            receive_log::Error::Trie(e) => e.into(),
        }
    }
}

/// A log failure seen through a receive-record lookup.
pub fn log_fault(e: &log::Error) -> Fault {
    match e {
        log::Error::Corrupt | log::Error::Rollback | log::Error::Invalid => Fault::Corrupt,
        log::Error::Fs(e) => fs_fault(*e),
        log::Error::Random => Fault::Io,
    }
}
/// A trie failure seen through a receive-record lookup.
pub fn trie_fault(e: &trie::Error) -> Fault {
    match e {
        trie::Error::Corrupt | trie::Error::Invalid => Fault::Corrupt,
        trie::Error::Fs(e) => fs_fault(*e),
        trie::Error::Random => Fault::Io,
    }
}
/// A receive-record failure, by its wrapped cause.
pub fn receive_log_fault(e: &receive_log::Error) -> Fault {
    match e {
        receive_log::Error::Log(e) => log_fault(e),
        receive_log::Error::Trie(e) => trie_fault(e),
    }
}
