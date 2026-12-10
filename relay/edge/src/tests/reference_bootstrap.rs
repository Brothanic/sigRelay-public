use sigrelay_relay_conformance::reference::{Memory, Reference, ACCOUNT, DEVICE, MIRROR_DEVICE};
use sigrelay_relay_interface::storage::Principal;
use std::sync::{Arc, Mutex};

#[path = "../../../conformance/tests/support/signed_bootstrap.rs"]
mod signed_bootstrap;

#[test]
fn signed_bootstrap_memory_through_default_storage_port() {
    use signed_bootstrap::{reader, Signed, END, RELEASED_AT};

    let signed = Signed::new();
    let memory = Memory::bootstrap_fixture(
        signed.markers.clone(),
        signed.item.clone(),
        RELEASED_AT,
        Some(END),
    )
    .unwrap();
    let principal = Principal {
        account: ACCOUNT,
        device: DEVICE,
        generation: 2,
        enrollment: memory.enrollment(DEVICE).unwrap(),
    };
    let peer = Principal {
        enrollment: memory.enrollment(MIRROR_DEVICE).unwrap(),
        ..reader::peer()
    };
    let memory = Arc::new(Mutex::new(memory));
    // Login is PROTO-only. The default profile exercises real storage here.
    reader::serve(
        || Reference::new(Arc::clone(&memory), principal),
        &signed,
        |envelope| reader::append_from_peer(&mut *memory.lock().unwrap(), &signed, envelope, peer),
    );
}
