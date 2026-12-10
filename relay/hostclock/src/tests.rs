#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "host clock fixtures and assertions"
)]
use super::*;

const UUID: &[u8] = b"0123abcd-4567-89ef-ABCD-0123456789ef";
const BYTES: [u8; 16] = [
    0x01, 0x23, 0xab, 0xcd, 0x45, 0x67, 0x89, 0xef, 0xab, 0xcd, 0x01, 0x23, 0x45, 0x67, 0x89, 0xef,
];

#[test]
fn parse_accepts_either_case_and_one_trailing_newline() {
    assert_eq!(parse_uuid(UUID), Ok(BYTES));
    let mut nl = UUID.to_vec();
    nl.push(b'\n');
    assert_eq!(parse_uuid(&nl), Ok(BYTES));
}

#[test]
fn parse_refuses_malformed_or_nil_identities() {
    let mut two = UUID.to_vec();
    two.extend(b"\n\n");
    let mut moved = UUID.to_vec();
    moved.swap(8, 9);
    let mut nonhex = UUID.to_vec();
    nonhex[0] = b'g';
    let mut nul = UUID.to_vec();
    nul.push(0);
    for bad in [
        &b""[..],
        &UUID[..35],
        &two,
        &moved,
        &nonhex,
        &nul,
        b"0123abcd04567-89ef-ABCD-0123456789ef",
        b"00000000-0000-0000-0000-000000000000",
        b"+123abcd-4567-89ef-ABCD-0123456789ef",
    ] {
        assert_eq!(parse_uuid(bad), Err(Error::BootId), "{bad:?}");
    }
}

#[test]
fn to_ms_refuses_out_of_range_readings() {
    assert_eq!(to_ms(0, 0), Ok(0));
    assert_eq!(to_ms(12, 345_999_999), Ok(12_345));
    assert_eq!(to_ms(-1, 0), Err(Error::Clock));
    assert_eq!(to_ms(0, -1), Err(Error::Clock));
    assert_eq!(to_ms(0, 1_000_000_000), Err(Error::Clock));
    assert_eq!(to_ms(i64::MAX, 0), Err(Error::Clock));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn elapsed_is_monotonic_and_counts_from_boot() {
    let first = elapsed_ms().unwrap();
    let mut last = first;
    for _ in 0..1_000 {
        let next = elapsed_ms().unwrap();
        assert!(next >= last, "E went back: {last} -> {next}");
        last = next;
    }
    std::thread::sleep(std::time::Duration::from_millis(20));
    let later = elapsed_ms().unwrap();
    assert!(
        later >= first + 20,
        "E advanced by less than the sleep: {first} -> {later}"
    );
    // Boot-relative, not process-relative: the host has been up longer than this test process has run.
    assert!(first > 0);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn boot_id_is_stable_and_matches_the_host() {
    let a = boot_id().unwrap();
    let b = boot_id().unwrap();
    assert_eq!(a, b);
    assert_ne!(a, [0u8; 16]);
    #[cfg(target_os = "linux")]
    let text = std::fs::read("/proc/sys/kernel/random/boot_id").unwrap();
    #[cfg(target_os = "macos")]
    let text = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "kern.bootsessionuuid"])
        .output()
        .unwrap()
        .stdout;
    assert_eq!(parse_uuid(&text), Ok(a));
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[test]
fn other_targets_fail_closed() {
    assert_eq!(elapsed_ms(), Err(Error::Unsupported));
    assert_eq!(boot_id(), Err(Error::Unsupported));
}
