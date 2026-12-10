#![allow(
    clippy::indexing_slicing,
    reason = "bounded synthetic ABI output buffers"
)]
use super::*;
use sigrelay_bridge::{
    host::{register, EVENT_CAPACITY},
    sigrelay_v2dev_abi_v1_close, sigrelay_v2dev_abi_v1_fetch, sigrelay_v2dev_abi_v1_retry,
    sigrelay_v2dev_abi_v1_send,
};
use std::sync::{Arc, Mutex};

type FaultHost = NativeHost<CursorFault, CommitFault>;

struct RegisteredHost {
    handle: u64,
    host: Arc<Mutex<FaultHost>>,
}

struct SharedHost(Arc<Mutex<FaultHost>>);

impl Host for SharedHost {
    fn execute(&mut self, command: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        self.0.lock().unwrap().execute(command)
    }

    fn close(&mut self) {
        self.0.lock().unwrap().close();
    }
}

type Export = unsafe extern "C" fn(u64, *const u8, usize, *mut u8, usize, *mut usize) -> u32;

impl RegisteredHost {
    fn new() -> Self {
        let host = Arc::new(Mutex::new(
            reference_fixture::memory::sender_with(CursorFault::new, CommitFault::new).unwrap(),
        ));
        let handle = register(SharedHost(host.clone())).unwrap();
        Self { handle, host }
    }

    #[allow(unsafe_code)] // Exercise the foreign entry point with owned buffers.
    fn call(&self, export: Export, input: &[u8], expected: u32) -> Zeroizing<Vec<u8>> {
        let mut output = Zeroizing::new(vec![0xa5; EVENT_CAPACITY]);
        let mut written = usize::MAX;
        // SAFETY: all ranges are live, correctly sized and disjoint for the call.
        let status = unsafe {
            export(
                self.handle,
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                output.len(),
                &mut written,
            )
        };
        assert_eq!(status, expected);
        if expected == 0 {
            assert!((64..=output.len()).contains(&written));
        } else {
            assert_eq!(written, 0);
            assert!(
                output.iter().all(|&byte| byte == 0xa5),
                "error wrote output"
            );
        }
        output.truncate(written);
        output
    }
}

impl Drop for RegisteredHost {
    fn drop(&mut self) {
        let _ = sigrelay_v2dev_abi_v1_close(self.handle);
    }
}

const MESSAGE: &[u8] = b"synthetic ABI fault message";

#[test]
fn storage_full_send_preserves_abi_output_and_does_not_submit() {
    let abi = RegisteredHost::new();
    abi.host.lock().unwrap().sender.store.storage_full = true;
    abi.call(sigrelay_v2dev_abi_v1_send, MESSAGE, 13);
    {
        let host = abi.host.lock().unwrap();
        assert!(host.sender.snapshot().unwrap().pending.is_empty());
        assert_eq!(host.port.submits, 0);
    }
    let admitted = abi.call(sigrelay_v2dev_abi_v1_send, MESSAGE, 0);
    assert!(admitted[4..8] == 2u32.to_le_bytes());
    assert_eq!(abi.host.lock().unwrap().port.submits, 1);
}

#[test]
fn storage_full_fetch_preserves_abi_output_and_does_not_publish_cursor() {
    let abi = RegisteredHost::new();
    let admitted = abi.call(sigrelay_v2dev_abi_v1_send, MESSAGE, 0);
    assert!(admitted[4..8] == 2u32.to_le_bytes());
    abi.host.lock().unwrap().receiver.store.storage_full = true;
    abi.call(sigrelay_v2dev_abi_v1_fetch, &[], 13);
    {
        let host = abi.host.lock().unwrap();
        let state = host.receiver.snapshot().unwrap();
        assert!(state.history.is_empty());
        assert_eq!(state.cursor.seq, 0);
        assert_eq!(state.cursor.ordinal, 0);
        assert_eq!(host.port.cursors, 0);
    }
    let delivered = abi.call(sigrelay_v2dev_abi_v1_fetch, &[], 0);
    assert!(delivered[2..4] == 3u16.to_le_bytes());
    assert!(delivered[64..] == *MESSAGE);
    let host = abi.host.lock().unwrap();
    let state = host.receiver.snapshot().unwrap();
    assert_eq!(state.history.len(), 1);
    assert_eq!(state.cursor.seq, 1);
    assert_eq!(state.cursor.ordinal, 1);
    assert_eq!(host.port.cursors, 1);
}

#[test]
fn unresolved_pending_write_returns_abi_indeterminate_before_submission() {
    let abi = RegisteredHost::new();
    abi.host.lock().unwrap().sender.store.fail_revision = Some(0);
    let pending = abi.call(sigrelay_v2dev_abi_v1_send, MESSAGE, 0);
    let id = &pending[8..40];
    assert!(pending[4..8] == 1u32.to_le_bytes());
    assert!(pending[60..64] == 33u32.to_le_bytes());
    {
        let host = abi.host.lock().unwrap();
        let state = host.sender.snapshot().unwrap();
        assert_eq!(state.pending.len(), 1);
        assert!(state.pending[0].identity.logical_id == id);
        assert_eq!(host.port.submits, 0);
    }
    abi.call(sigrelay_v2dev_abi_v1_retry, id, 15);
    {
        let mut host = abi.host.lock().unwrap();
        assert_eq!(host.port.submits, 0);
        assert_eq!(host.port.cursors, 0);
        host.sender.store.barrier_ready = true;
    }
    let admitted = abi.call(sigrelay_v2dev_abi_v1_retry, id, 0);
    assert!(admitted[4..8] == 2u32.to_le_bytes());
    assert!(&admitted[8..40] == id);
    let host = abi.host.lock().unwrap();
    assert_eq!(host.port.submits, 1);
    assert!(host.sender.snapshot().unwrap().pending.is_empty());
}
