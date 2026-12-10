use super::*;
use std::{
    fs,
    path::PathBuf,
    process,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("sigrelay-full-registry-{}-{nonce}", process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct RecordingFactory {
    calls: Arc<AtomicUsize>,
    state: PathBuf,
}

impl bootstrap::Factory for RecordingFactory {
    fn provision(&mut self, create: bool) -> Result<Box<dyn host::Host>, AbiStatus> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if create {
            fs::write(&self.state, b"synthetic factory side effect").unwrap();
            Ok(Box::new(CountingHost(Arc::new(AtomicUsize::new(0)))))
        } else {
            Err(AbiStatus::Rejected)
        }
    }

    fn reset(&mut self) -> Result<(), AbiStatus> {
        Ok(())
    }
}

#[test]
fn provisioning_checks_registry_capacity_before_factory() {
    const CHILD: &str = "SIGRELAY_TEST_FULL_REGISTRY";
    if std::env::var_os(CHILD).is_none() {
        let result = process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::admission::provisioning_checks_registry_capacity_before_factory",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let output = String::from_utf8(result.stdout).unwrap();
        assert!(
            result.status.success() && output.contains("1 passed"),
            "{output}"
        );
        return;
    }

    let root = TestDirectory::new();
    let state = root.0.join("state.enc");
    let calls = Arc::new(AtomicUsize::new(0));
    bootstrap::install(RecordingFactory {
        calls: calls.clone(),
        state: state.clone(),
    })
    .unwrap();
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles: Vec<_> = (0..64)
        .map(|_| host::register(CountingHost(counter.clone())).unwrap())
        .collect();
    let mut output = [0xAA; 8];
    let mut written = usize::MAX;
    // SAFETY: empty input and live, disjoint output ranges.
    let full = unsafe {
        sigrelay_v2dev_abi_v1_provision(
            1,
            ptr::null(),
            0,
            output.as_mut_ptr(),
            output.len(),
            &mut written,
        )
    };
    assert_eq!(full, AbiStatus::Busy.code());
    assert_eq!(written, 0);
    assert_eq!(output, [0xAA; 8]);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(!state.exists());

    assert_eq!(sigrelay_v2dev_abi_v1_close(handles.pop().unwrap()), 0);
    assert!(matches!(bootstrap::run(0), Err(AbiStatus::Rejected)));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    handles.push(host::register(CountingHost(counter)).unwrap());
    for handle in handles {
        assert_eq!(sigrelay_v2dev_abi_v1_close(handle), 0);
    }
}
