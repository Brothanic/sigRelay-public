use super::*;
use crate::{Client, Emitter, SendTarget};
use sigrelay_crypto::{
    messaging::{self, DirectionSecret, MessageKey, Opened, OpenedContent},
    XWingSecret,
};
use sigrelay_store::{boundary, Pending};
use std::cell::Cell;

#[derive(Clone, Copy, Debug)]
enum Replacement {
    Confirmed,
    Refused,
    Ambiguous { installed: bool },
}

struct FaultyFiles<'a> {
    inner: Files,
    next_replace: &'a Cell<Replacement>,
    unsettled: Cell<bool>,
}

impl AtomicBlob for FaultyFiles<'_> {
    fn read(&self) -> Result<Vec<u8>, Error> {
        self.inner.read()
    }

    fn replace(&mut self, expected: Option<&[u8]>, next: &[u8]) -> Result<(), Error> {
        match self.next_replace.replace(Replacement::Confirmed) {
            Replacement::Confirmed => self.inner.replace(expected, next),
            Replacement::Refused => Err(Error::StorageFull),
            Replacement::Ambiguous { installed } => {
                if installed {
                    self.inner.replace(expected, next)?;
                }
                self.unsettled.set(true);
                Err(Error::Indeterminate)
            }
        }
    }

    fn barrier(&self, ambiguous: bool) -> Result<Vec<u8>, Error> {
        if self.unsettled.get() {
            return Err(Error::Indeterminate);
        }
        self.inner.barrier(ambiguous)
    }

    fn finish_settle(&self, current: &[u8]) -> Result<(), Error> {
        self.inner.finish_settle(current)
    }
}

const NAMESPACE: [u8; 32] = [5; 32];
const MESSAGE: &str = "synthetic protected refresh message";

struct Capture<'a> {
    directory: &'a Directory,
    keys: &'a Keys,
    submissions: Vec<Vec<u8>>,
    lose_reply: bool,
}

impl Emitter for Capture<'_> {
    fn submit(&mut self, bytes: &[u8]) -> Result<(), crate::Error> {
        let disk = Protected::open(
            self.directory.files(),
            self.keys.clone(),
            OsRandom,
            NAMESPACE,
        )
        .unwrap()
        .load()
        .unwrap();
        assert_eq!(disk.pending.len(), 1);
        assert!(
            disk.pending[0].envelope == bytes,
            "emitted before durable replacement"
        );
        self.submissions.push(bytes.to_vec());
        if self.lose_reply {
            return Err(crate::Error::Unavailable);
        }
        Ok(())
    }
}

fn open_chat(
    pending: &Pending,
    key: &MessageKey<'_>,
    private: &XWingSecret,
    direction: &DirectionSecret,
) -> OpenedContent {
    match messaging::open(&pending.envelope, key, private, direction, boundary()).unwrap() {
        Opened::Chat(chat) => Some(chat),
        Opened::NotChat { .. } => None,
    }
    .unwrap()
}

fn assert_refresh_restart(replacement: Replacement) {
    let directory = Directory::new();
    let keys = Keys::default();
    let next_replace = Cell::new(Replacement::Confirmed);
    let files = FaultyFiles {
        inner: directory.files(),
        next_replace: &next_replace,
        unsettled: Cell::new(false),
    };
    let mut initial = bundle();
    initial.snapshot.history.clear();
    let mut client = Client::new(
        ProtectedStore::create(files, keys.clone(), OsRandom, NAMESPACE, initial).unwrap(),
    )
    .unwrap();
    let old_private = XWingSecret::generate().unwrap();
    let old_public = old_private.public_key().unwrap();
    let new_private = XWingSecret::generate().unwrap();
    let new_public = new_private.public_key().unwrap();
    let old_key = MessageKey {
        context: [3; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &old_public,
    };
    let new_key = MessageKey {
        key_id: [4; 32],
        public_key: &new_public,
        ..old_key
    };
    let direction = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let mut capture = Capture {
        directory: &directory,
        keys: &keys,
        submissions: Vec::new(),
        lose_reply: true,
    };
    let sent = client
        .send(
            MESSAGE,
            SendTarget {
                key: &old_key,
                a: &direction,
                indices: [0, 0],
                sender_generation: 1,
            },
            100,
            &mut capture,
        )
        .unwrap();
    assert!(!sent.submitted && !sent.unconfirmed);
    let original = client.snapshot().unwrap().pending.pop().unwrap();
    assert_eq!(original.attempts.len(), 1);
    assert_eq!(capture.submissions.len(), 1);
    assert!(capture.submissions[0] == original.envelope);
    let first = open_chat(&original, &old_key, &old_private, &direction);
    assert!(first.header.attempt_id == original.attempts[0]);

    next_replace.set(replacement);
    let result = client.refresh(
        &sent.logical_id,
        SendTarget {
            key: &new_key,
            a: &direction,
            indices: [1, 2],
            sender_generation: 1,
        },
        || Ok(101),
        &mut capture,
    );
    let (installed, pre_restart_submissions) = match replacement {
        Replacement::Confirmed => {
            assert!(
                !result.unwrap(),
                "fixture loses the refreshed submission's reply"
            );
            (true, 2)
        }
        Replacement::Refused => {
            assert!(matches!(result, Err(crate::Error::StorageFull)));
            (false, 1)
        }
        Replacement::Ambiguous { installed } => {
            assert!(matches!(result, Err(crate::Error::Indeterminate)));
            assert!(matches!(client.barrier(), Err(crate::Error::Indeterminate)));
            (installed, 1)
        }
    };
    assert_eq!(capture.submissions.len(), pre_restart_submissions);
    drop(client);

    // A fresh open authenticates the installed ciphertext and selects its attempt.
    let store = Protected::open(directory.files(), keys.clone(), OsRandom, NAMESPACE).unwrap();
    let mut restarted = Client::new(store).unwrap();
    let state = restarted.snapshot().unwrap();
    assert_eq!(state.pending.len(), 1);
    let durable = &state.pending[0];
    assert!(durable.identity == original.identity);
    assert!(payload_equal(&durable.content, &original.content));
    if installed {
        let refreshed = open_chat(durable, &new_key, &new_private, &direction);
        assert_eq!(durable.attempts.len(), 2);
        assert!(durable.attempts[0] == first.header.attempt_id);
        assert!(durable.attempts[1] == refreshed.header.attempt_id);
        assert!(refreshed.header.attempt_id != first.header.attempt_id);
        assert!(refreshed.header.logical_id == first.header.logical_id);
        assert_eq!(refreshed.header.deadline, first.header.deadline);
        assert_eq!([refreshed.header.k_p0, refreshed.header.k_p1], [1, 2]);
        assert!(refreshed.payload().id == original.identity.payload_id);
        assert!(payload_equal(refreshed.payload().text, MESSAGE.as_bytes()));
        assert!(durable.envelope != original.envelope);
    } else {
        assert!(durable.attempts == original.attempts);
        assert!(durable.envelope == original.envelope);
    }
    if matches!(replacement, Replacement::Confirmed) {
        assert!(capture.submissions[1] == durable.envelope);
    }
    capture.lose_reply = false;
    assert!(restarted
        .retry(&sent.logical_id, || Ok(102), &mut capture)
        .unwrap());
    assert_eq!(capture.submissions.len(), pre_restart_submissions + 1);
    assert!(capture.submissions[pre_restart_submissions] == durable.envelope);
}

#[test]
fn protected_refresh_restart_retries_the_durable_attempt() {
    for replacement in [
        Replacement::Confirmed,
        Replacement::Refused,
        Replacement::Ambiguous { installed: true },
        Replacement::Ambiguous { installed: false },
    ] {
        assert_refresh_restart(replacement);
    }
}
