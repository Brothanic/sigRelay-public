#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "public synthetic ABI boundary fixtures"
)]
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

const LIMITS: TypedOperationLimits = TypedOperationLimits {
    maximum_input_length: 4,
    required_output_capacity: 4,
};

#[test]
fn status_values_are_exact() {
    assert_eq!(AbiStatus::Ok.code(), 0);
    assert_eq!(AbiStatus::InvalidArgument.code(), 1);
    assert_eq!(AbiStatus::InvalidCanonicalInput.code(), 2);
    assert_eq!(AbiStatus::OutputTooSmall.code(), 3);
    assert_eq!(AbiStatus::InternalFailure.code(), 4);
    assert_eq!(AbiStatus::StorageFull.code(), 13);
    assert_eq!(AbiStatus::Indeterminate.code(), 15);
    assert_eq!(AbiStatus::KeyRecovery.code(), 16);
    assert_eq!(AbiStatus::FormatResetRequired.code(), 18);
}

#[test]
fn successful_call_copies_once_and_writes_only_actual_output() {
    let input = [1_u8, 2, 3, 4];
    let mut output = [0xAA_u8; 8];
    let mut output_length = usize::MAX;
    let status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |owned_input| {
                let mut result = owned_input.to_vec();
                result.reverse();
                Ok(Zeroizing::new(result))
            },
        )
    };

    assert_eq!(status, AbiStatus::Ok.code());
    assert_eq!(output_length, 4);
    assert_eq!(&output[..4], &[4, 3, 2, 1]);
    assert_eq!(&output[4..], &[0xAA; 4]);
}

#[test]
fn output_too_small_reports_required_capacity_without_execution() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let input = [1_u8; 4];
    let mut output = [0xAA_u8; 3];
    let mut output_length = usize::MAX;
    let status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| {
                CALLS.fetch_add(1, Ordering::SeqCst);
                Ok(Zeroizing::new(vec![0; 4]))
            },
        )
    };

    assert_eq!(status, AbiStatus::OutputTooSmall.code());
    assert_eq!(output_length, 4);
    assert_eq!(output, [0xAA; 3]);
    assert_eq!(CALLS.load(Ordering::SeqCst), 0);
}

#[test]
fn canonical_failure_and_panic_are_coarse_and_leave_output_untouched() {
    let input = [1_u8; 4];
    let mut output = [0xAA_u8; 4];
    let mut output_length = usize::MAX;

    let canonical_status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| Err(AbiStatus::InvalidCanonicalInput),
        )
    };
    assert_eq!(canonical_status, AbiStatus::InvalidCanonicalInput.code());
    assert_eq!(output_length, 0);
    assert_eq!(output, [0xAA; 4]);

    output_length = usize::MAX;
    let panic_status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| -> Result<Zeroizing<Vec<u8>>, AbiStatus> { panic!("contained test panic") },
        )
    };
    assert_eq!(panic_status, AbiStatus::InternalFailure.code());
    assert_eq!(output_length, 0);
    assert_eq!(output, [0xAA; 4]);
}

#[test]
fn oversized_input_rejects_before_execution() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let input = [1_u8; 5];
    let mut output = [0xAA_u8; 4];
    let mut output_length = usize::MAX;
    let status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| {
                CALLS.fetch_add(1, Ordering::SeqCst);
                Ok(Zeroizing::new(Vec::new()))
            },
        )
    };

    assert_eq!(status, AbiStatus::InvalidCanonicalInput.code());
    assert_eq!(output_length, 0);
    assert_eq!(output, [0xAA; 4]);
    assert_eq!(CALLS.load(Ordering::SeqCst), 0);
}

#[test]
fn nulls_wraparound_and_aliases_reject_before_slice_construction() {
    let mut output = [0xAA_u8; 4];
    let mut output_length = usize::MAX;

    let null_status = unsafe {
        invoke_typed_operation(
            ptr::null(),
            1,
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| Ok(Zeroizing::new(Vec::new())),
        )
    };
    assert_eq!(null_status, AbiStatus::InvalidArgument.code());
    assert_eq!(output_length, usize::MAX);

    output_length = usize::MAX;
    let wrapping_pointer = (usize::MAX - 1) as *const u8;
    let wrap_status = unsafe {
        invoke_typed_operation(
            wrapping_pointer,
            4,
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| Ok(Zeroizing::new(Vec::new())),
        )
    };
    assert_eq!(wrap_status, AbiStatus::InvalidArgument.code());
    assert_eq!(output_length, usize::MAX);

    let mut shared = [7_u8; 4];
    output_length = usize::MAX;
    let alias_status = unsafe {
        invoke_typed_operation(
            shared.as_ptr(),
            shared.len(),
            shared.as_mut_ptr(),
            shared.len(),
            &mut output_length,
            LIMITS,
            |_| Ok(Zeroizing::new(Vec::new())),
        )
    };
    assert_eq!(alias_status, AbiStatus::InvalidArgument.code());
    assert_eq!(output_length, usize::MAX);
    assert_eq!(shared, [7; 4]);
}

#[test]
fn aliased_output_length_is_rejected_without_touching_output() {
    let input = [1_u8; 4];
    let mut output_and_length = usize::MAX;
    let pointer = &mut output_and_length as *mut usize;
    let status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            pointer.cast::<u8>(),
            std::mem::size_of::<usize>(),
            pointer,
            TypedOperationLimits {
                maximum_input_length: 4,
                required_output_capacity: std::mem::size_of::<usize>(),
            },
            |_| Ok(Zeroizing::new(vec![0; std::mem::size_of::<usize>()])),
        )
    };

    assert_eq!(status, AbiStatus::InvalidArgument.code());
    assert_eq!(output_and_length, usize::MAX);
}

#[test]
fn operation_cannot_exceed_its_declared_output_maximum() {
    let input = [1_u8; 4];
    let mut output = [0xAA_u8; 8];
    let mut output_length = usize::MAX;
    let status = unsafe {
        invoke_typed_operation(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut output_length,
            LIMITS,
            |_| Ok(Zeroizing::new(vec![0; 5])),
        )
    };

    assert_eq!(status, AbiStatus::InternalFailure.code());
    assert_eq!(output_length, 0);
    assert_eq!(output, [0xAA; 8]);
}

struct CountingHost(std::sync::Arc<AtomicUsize>);
impl host::Host for CountingHost {
    fn execute(&mut self, c: host::Command<'_>) -> Result<Zeroizing<Vec<u8>>, AbiStatus> {
        self.0.fetch_add(1, Ordering::SeqCst);
        if matches!(c, host::Command::Send("")) {
            return Err(AbiStatus::Rejected);
        }
        Ok(Zeroizing::new(vec![0; 64]))
    }
    fn close(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}
#[test]
fn every_export_sizes_without_host_execution_and_close_invalidates_handle() {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let handle = host::register(CountingHost(calls.clone())).unwrap();
    let functions = [
        sigrelay_v2dev_abi_v1_login,
        sigrelay_v2dev_abi_v1_send,
        sigrelay_v2dev_abi_v1_retry,
        sigrelay_v2dev_abi_v1_refresh,
        sigrelay_v2dev_abi_v1_acknowledge_expired,
        sigrelay_v2dev_abi_v1_fetch,
        sigrelay_v2dev_abi_v1_subscribe,
        sigrelay_v2dev_abi_v1_next,
        sigrelay_v2dev_abi_v1_high_water,
        sigrelay_v2dev_abi_v1_status,
        sigrelay_v2dev_abi_v1_cancel,
        sigrelay_v2dev_abi_v1_reconnect,
        sigrelay_v2dev_abi_v1_invitation,
        sigrelay_v2dev_abi_v1_history,
        sigrelay_v2dev_abi_v1_pending,
    ];
    for f in functions {
        let mut size = 0;
        assert_eq!(
            unsafe { f(handle, ptr::null(), 0, ptr::null_mut(), 0, &mut size) },
            3
        );
        assert_eq!(size, host::EVENT_CAPACITY);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let mut output = vec![0; host::EVENT_CAPACITY];
    let mut size = 0;
    assert_eq!(
        unsafe {
            sigrelay_v2dev_abi_v1_cancel(
                handle,
                ptr::null(),
                0,
                output.as_mut_ptr(),
                output.len(),
                &mut size,
            )
        },
        0
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(sigrelay_v2dev_abi_v1_close(handle), 0);
    assert_eq!(sigrelay_v2dev_abi_v1_close(handle), 5);
    assert_eq!(
        unsafe {
            sigrelay_v2dev_abi_v1_status(
                handle,
                ptr::null(),
                0,
                output.as_mut_ptr(),
                output.len(),
                &mut size,
            )
        },
        5
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
#[test]
fn typed_input_null_alignment_overlap_and_length_fail_without_calling_host() {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let h = host::register(CountingHost(calls.clone())).unwrap();
    let mut out = vec![0; host::EVENT_CAPACITY];
    let mut n = 0;
    let f = sigrelay_v2dev_abi_v1_send;
    assert_eq!(
        unsafe { f(h, ptr::null(), 1, out.as_mut_ptr(), out.len(), &mut n) },
        1
    );
    assert_eq!(
        unsafe {
            f(
                h,
                out.as_ptr(),
                isize::MAX as usize + 1,
                ptr::null_mut(),
                0,
                &mut n,
            )
        },
        1
    );
    assert_eq!(
        unsafe { f(h, out.as_ptr(), 16385, ptr::null_mut(), 0, &mut n) },
        2
    );
    assert_eq!(
        unsafe { f(h, out.as_ptr(), 1, out.as_mut_ptr(), out.len(), &mut n) },
        1
    );
    assert_eq!(
        unsafe {
            f(
                h,
                ptr::null(),
                0,
                out.as_mut_ptr(),
                out.len(),
                ptr::null_mut(),
            )
        },
        1
    );
    let mut slots = [0usize; 3];
    let misaligned = unsafe { slots.as_mut_ptr().cast::<u8>().add(1).cast::<usize>() };
    assert_eq!(
        unsafe { f(h, ptr::null(), 0, out.as_mut_ptr(), out.len(), misaligned) },
        1
    );
    assert_eq!(
        unsafe { f(h, [0xff].as_ptr(), 1, out.as_mut_ptr(), out.len(), &mut n) },
        2
    );
    assert_eq!(
        unsafe {
            sigrelay_v2dev_abi_v1_retry(
                h,
                [1; 31].as_ptr(),
                31,
                out.as_mut_ptr(),
                out.len(),
                &mut n,
            )
        },
        2
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(sigrelay_v2dev_abi_v1_close(h), 0);
}
#[test]
fn empty_send_is_rejected_only_after_capacity_preflight() {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let handle = host::register(CountingHost(calls.clone())).unwrap();
    let mut out = vec![0xAA; host::EVENT_CAPACITY];
    let mut written = usize::MAX;
    let send = sigrelay_v2dev_abi_v1_send;
    // SAFETY: null corresponds to a zero-length range; the writable ranges are disjoint.
    let sizing = unsafe { send(handle, ptr::null(), 0, ptr::null_mut(), 0, &mut written) };
    assert_eq!(sizing, AbiStatus::OutputTooSmall.code());
    assert_eq!(written, host::EVENT_CAPACITY);
    // SAFETY: empty input and live, disjoint output ranges.
    let status = unsafe {
        send(
            handle,
            ptr::null(),
            0,
            out.as_mut_ptr(),
            out.len(),
            &mut written,
        )
    };
    assert_eq!(status, AbiStatus::InvalidCanonicalInput.code());
    assert_eq!(written, 0);
    assert!(out.iter().all(|byte| *byte == 0xAA));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(sigrelay_v2dev_abi_v1_close(handle), 0);
}

#[test]
fn concurrent_operation_and_close_return_busy_instead_of_waiting() {
    use std::sync::mpsc;
    struct Blocking {
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl host::Host for Blocking {
        fn execute(&mut self, _: host::Command<'_>) -> Result<Zeroizing<Vec<u8>>, AbiStatus> {
            self.entered.send(()).unwrap();
            self.release.recv().unwrap();
            Ok(Zeroizing::new(vec![]))
        }
        fn close(&mut self) {}
    }
    let (a, b) = mpsc::channel();
    let (c, d) = mpsc::channel();
    let h = host::register(Blocking {
        entered: a,
        release: d,
    })
    .unwrap();
    let thread = std::thread::spawn(move || host::execute(h, host::Command::Status).is_ok());
    b.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    assert!(matches!(
        host::execute(h, host::Command::Status),
        Err(AbiStatus::Busy)
    ));
    assert_eq!(sigrelay_v2dev_abi_v1_close(h), 6);
    c.send(()).unwrap();
    assert!(thread.join().unwrap());
    assert_eq!(sigrelay_v2dev_abi_v1_close(h), 0);
}
#[test]
fn empty_ranges_do_not_alias_and_error_preflight_never_writes_an_aliased_length() {
    let mut word = usize::MAX;
    let p = &mut word as *mut usize;
    let status = unsafe {
        invoke_typed_operation(
            p.cast(),
            0,
            ptr::null_mut(),
            0,
            p,
            TypedOperationLimits {
                maximum_input_length: 0,
                required_output_capacity: 0,
            },
            |_| Ok(Zeroizing::new(vec![])),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(word, 0);
    word = usize::MAX;
    let status = unsafe {
        invoke_typed_operation(p.cast(), 8, ptr::null_mut(), 1, p, LIMITS, |_| {
            Ok(Zeroizing::new(vec![]))
        })
    };
    assert_eq!(status, 1);
    assert_eq!(word, usize::MAX);
}

#[test]
fn poisoned_host_fails_closed_and_can_be_destroyed() {
    struct Panicking;
    impl host::Host for Panicking {
        fn execute(&mut self, _: host::Command<'_>) -> Result<Zeroizing<Vec<u8>>, AbiStatus> {
            panic!("fixed public fixture panic")
        }
        fn close(&mut self) {}
    }
    let h = host::register(Panicking).unwrap();
    let mut out = vec![0; host::EVENT_CAPACITY];
    let mut n = 0;
    assert_eq!(
        unsafe {
            sigrelay_v2dev_abi_v1_status(h, ptr::null(), 0, out.as_mut_ptr(), out.len(), &mut n)
        },
        4
    );
    assert_eq!(
        unsafe {
            sigrelay_v2dev_abi_v1_status(h, ptr::null(), 0, out.as_mut_ptr(), out.len(), &mut n)
        },
        4
    );
    assert_eq!(sigrelay_v2dev_abi_v1_close(h), 0);
}

#[cfg(unix)]
#[test]
fn installed_factory_maps_actions_and_retires_each_engine_host() {
    use std::sync::{Arc, Mutex};
    struct Issued {
        events: Arc<Mutex<Vec<u8>>>,
        _lease: file_lock::ExclusiveLock,
    }
    impl host::Host for Issued {
        fn execute(
            &mut self,
            _: host::Command<'_>,
        ) -> Result<zeroize::Zeroizing<Vec<u8>>, AbiStatus> {
            Ok(zeroize::Zeroizing::new(Vec::new()))
        }
        fn close(&mut self) {
            self.events.lock().unwrap().push(3);
        }
    }
    struct Recording(Arc<Mutex<Vec<u8>>>, std::path::PathBuf);
    impl bootstrap::Factory for Recording {
        fn provision(&mut self, create: bool) -> Result<Box<dyn host::Host>, AbiStatus> {
            self.0.lock().unwrap().push(u8::from(create));
            let file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&self.1)
                .unwrap();
            let lease = file_lock::try_lock_exclusive(file).map_err(|_| AbiStatus::Busy)?;
            Ok(Box::new(Issued {
                events: self.0.clone(),
                _lease: lease,
            }))
        }
        fn reset(&mut self) -> Result<(), AbiStatus> {
            self.0.lock().unwrap().push(2);
            Ok(())
        }
    }
    let events = Arc::new(Mutex::new(Vec::new()));
    let path = std::env::temp_dir().join(format!("sigrelay-factory-{}.lock", std::process::id()));
    bootstrap::install(Recording(events.clone(), path.clone())).unwrap();
    let mut out = [0xAA; 8];
    let mut written = usize::MAX;
    let call = |action, input: *const u8, n, cap, written: &mut usize, out: &mut [u8; 8]| unsafe {
        sigrelay_v2dev_abi_v1_provision(action, input, n, out.as_mut_ptr(), cap, written)
    };
    assert_eq!(
        call(1, ptr::null(), 0, 7, &mut written, &mut out),
        AbiStatus::OutputTooSmall.code()
    );
    assert_eq!(written, 8);
    assert!(out.iter().all(|b| *b == 0xAA));
    assert_eq!(
        call(1, b"x".as_ptr(), 1, 8, &mut written, &mut out),
        AbiStatus::InvalidCanonicalInput.code()
    );
    assert_eq!(written, 0);
    assert_eq!(
        call(3, ptr::null(), 0, 8, &mut written, &mut out),
        AbiStatus::InvalidCanonicalInput.code()
    );
    assert!(events.lock().unwrap().is_empty());
    assert_eq!(call(1, ptr::null(), 0, 8, &mut written, &mut out), 0);
    let first = u64::from_le_bytes(out);
    assert_ne!(first, 0);
    assert_eq!(*events.lock().unwrap(), [1]);
    // Activity recreation: ignored replacement configuration, retired old host.
    let ignored = Arc::new(Mutex::new(Vec::new()));
    bootstrap::install(Recording(ignored.clone(), path.clone())).unwrap();
    assert_eq!(
        sigrelay_v2dev_abi_v1_close(first),
        AbiStatus::InvalidHandle.code()
    );
    assert_eq!(*events.lock().unwrap(), [1, 3]);
    assert_eq!(call(0, ptr::null(), 0, 8, &mut written, &mut out), 0);
    let second = u64::from_le_bytes(out);
    assert_ne!(second, first);
    assert_eq!(*events.lock().unwrap(), [1, 3, 0]);
    // A new provision also replaces an unclosed host in the same process.
    assert_eq!(call(0, ptr::null(), 0, 8, &mut written, &mut out), 0);
    assert_eq!(
        sigrelay_v2dev_abi_v1_close(second),
        AbiStatus::InvalidHandle.code()
    );
    assert_eq!(call(2, ptr::null(), 0, 8, &mut written, &mut out), 0);
    assert_eq!(out, [0; 8]);
    assert_eq!(written, 8);
    assert_eq!(*events.lock().unwrap(), [1, 3, 0, 3, 0, 3, 2]);
    assert!(ignored.lock().unwrap().is_empty());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn provisioning_without_factory_is_unsupported() {
    // A fresh process avoids racing the test that installs the global factory.
    const CHILD: &str = "SIGRELAY_TEST_NO_FACTORY";
    if std::env::var_os(CHILD).is_none() {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::provisioning_without_factory_is_unsupported",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(result.status.success(), "isolated no-factory test failed");
        let output = String::from_utf8(result.stdout).unwrap();
        assert!(output.contains("1 passed"), "isolated test did not execute");
        return;
    }
    for action in 0..=2 {
        let mut out = [0xAA; 8];
        let mut written = usize::MAX;
        // SAFETY: all buffers are live, disjoint and correctly sized.
        let status = unsafe {
            sigrelay_v2dev_abi_v1_provision(
                action,
                ptr::null(),
                0,
                out.as_mut_ptr(),
                out.len(),
                &mut written,
            )
        };
        assert_eq!(status, AbiStatus::Unsupported.code());
        assert_eq!(written, 0);
        assert!(out.iter().all(|byte| *byte == 0xAA));
    }
}

mod admission;
