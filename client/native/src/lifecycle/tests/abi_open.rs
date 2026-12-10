use super::*;
use sigrelay_bridge::{
    bootstrap::install, sigrelay_v2dev_abi_v1_close, sigrelay_v2dev_abi_v1_provision,
};
use std::ptr;

#[allow(unsafe_code)] // Exercise the foreign entry point with owned buffers.
fn provision(action: u64, expected: u32) -> Option<u64> {
    let mut output = [0xa5; 8];
    let mut written = usize::MAX;
    // SAFETY: input is empty. Both disjoint output ranges live through the call.
    let status = unsafe {
        sigrelay_v2dev_abi_v1_provision(
            action,
            ptr::null(),
            0,
            output.as_mut_ptr(),
            output.len(),
            &mut written,
        )
    };
    assert_eq!(status, expected);
    if expected == 0 {
        assert_eq!(written, 8);
        return Some(u64::from_le_bytes(output));
    }
    assert_eq!(written, 0);
    assert!(output == [0xa5; 8], "failed ABI Open wrote output");
    None
}

#[test]
fn abi_open_distinguishes_missing_key_from_recovery_and_preserves_ciphertext() {
    // This is the native test binary's only user of the bootstrap singleton.
    let root = Directory::new();
    let keys = Keys::default();
    install(proto::Provisioner {
        no_backup: root.0.clone(),
        keys: keys.clone(),
    })
    .unwrap();

    assert_eq!(sigrelay_v2dev_abi_v1_close(provision(1, 0).unwrap()), 0);
    let path = root.0.join("sigrelay-proto-v1/state.enc");
    let ciphertext = fs::read(&path).unwrap();
    let mut key = keys.0.lock().unwrap().remove(&NAMESPACE).unwrap();
    provision(0, 12);
    assert!(fs::read(&path).unwrap() == ciphertext);

    // Simulate a present key that rejects unwrapping this account's root.
    let context = std::mem::take(&mut key.0);
    keys.0.lock().unwrap().insert(NAMESPACE, key);
    provision(0, 16);
    assert!(fs::read(&path).unwrap() == ciphertext);

    keys.0.lock().unwrap().get_mut(&NAMESPACE).unwrap().0 = context;
    assert_eq!(sigrelay_v2dev_abi_v1_close(provision(0, 0).unwrap()), 0);
    assert!(fs::read(&path).unwrap() == ciphertext);
}
