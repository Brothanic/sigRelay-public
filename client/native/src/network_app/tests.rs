#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "bounded public config tests"
)]
use super::*;
#[test]
fn network_app_config_rejects_truncation_mutation_and_trailing_bytes() {
    let b = include_bytes!(concat!(env!("OUT_DIR"), "/network-config.bin"));
    assert!(Config::decode(b).is_ok());
    for n in 0..b.len() {
        assert!(Config::decode(&b[..n]).is_err());
    }
    for i in [0, 10, 18, 50, 51] {
        let mut bad = b.to_vec();
        bad[i] ^= 0xff;
        assert!(Config::decode(&bad).is_err());
    }
    let mut bad = b.to_vec();
    bad.extend([0]);
    assert!(Config::decode(&bad).is_err());
}
#[test]
fn network_app_create_open_login_state_and_no_reference_fallback() {
    use crate::lifecycle::tests::{Directory, Keys};
    use sigrelay_bridge::host::Command;
    // Event flags in sigrelay.h: the compiled profile (bit 3) is settled
    // (bit 6) on both Create and Open, before authentication or subscription.
    const SETTLED_NETWORK_STATUS: u32 = (1 << 3) | (1 << 6);
    let root = Directory::new();
    let keys = Keys::default();
    let mut p = Provisioner {
        no_backup: root.0.clone(),
        keys,
    };
    assert!(p.provision(false).is_err());
    let mut h = p.provision(true).unwrap();
    let e = h.execute(Command::Status).unwrap();
    assert_eq!(
        u32::from_le_bytes(e[60..64].try_into().unwrap()),
        SETTLED_NETWORK_STATUS
    );
    let file = root.0.join(export::DIRECTORY).join(export::FILE);
    let b = std::fs::read(&file).unwrap();
    assert!(Record::decode(&b).is_ok());
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(!root.0.join("sigrelay-proto-v1").exists());
    // Build-only fixture selects an Android endpoint unavailable on the Mac. The fresh
    // account's first Login crosses NativeHost -> Phone -> NetworkHost and
    // returns a diagnostic, never an authenticated/reference fallback.
    let e = h.execute(Command::Login).unwrap();
    assert_eq!(u16::from_le_bytes(e[2..4].try_into().unwrap()), 8);
    assert_eq!(u64::from_le_bytes(e[40..48].try_into().unwrap()), 1);
    assert_eq!(u64::from_le_bytes(e[48..56].try_into().unwrap()), 8);
    assert_eq!(u32::from_le_bytes(e[60..64].try_into().unwrap()), 8);
    assert!(e[8..40].iter().all(|b| *b == 0));

    h.close();
    drop(h);
    assert!(!file.exists());
    let mut h = p.provision(false).unwrap();
    let e = h.execute(Command::Status).unwrap();
    assert_eq!(
        u32::from_le_bytes(e[60..64].try_into().unwrap()),
        SETTLED_NETWORK_STATUS
    );
    assert!(!file.exists());
    h.close();
    drop(h);
    p.reset().unwrap();
    assert!(p.provision(false).is_err());
}

#[test]
fn network_app_association_binds_whole_public_config_and_shared_trust_digest() {
    use crate::lifecycle::tests::{Directory, Keys};
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/network-config.bin"));
    let c = Config::decode(bytes).unwrap();
    let original = c.setup.association;
    assert!(
        original.config
            == crate::host::network::endpoint_digest(&c.endpoint, c.ca.as_ref()).unwrap()
    );
    let root = Directory::new();
    let keys = Keys::default();
    let account = NetworkAccount::create(&root.0, keys.clone(), c.setup).unwrap();
    drop(account);
    // Keep CA/endpoint fixed, but change token, incoming descriptor, route or queue.
    // Neither Open nor the native factory may accept such foreign public config.
    for offset in [103, 143, 259, 291] {
        let mut changed = bytes.to_vec();
        changed[offset] ^= 1;
        let next = Config::decode(&changed).unwrap();
        assert!(next.setup.association.config == original.config);
        assert!(next.setup.association.session != original.session);
        assert!(NetworkAccount::open(&root.0, keys.clone(), next.setup.association).is_err());
    }
    let mut changed = bytes.to_vec();
    changed[71] = if changed[71] == b'a' { b'b' } else { b'a' };
    let next = Config::decode(&changed).unwrap();
    assert!(next.setup.association.config != original.config);
    assert!(NetworkAccount::open(&root.0, keys, next.setup.association).is_err());
    changed[103..135].fill(0);
    assert!(Config::decode(&changed).is_err());
}

#[test]
fn network_app_phone_host_rejects_an_endpoint_different_from_compiled() {
    use crate::lifecycle::tests::{Directory, Keys};
    let c = Config::compiled().unwrap();
    let root = Directory::new();
    let account = NetworkAccount::create(&root.0, Keys::default(), c.setup).unwrap();
    account.initialize_public_peer(0, &c.peer).unwrap();
    // Both constructors are local/deferred. The checked host factory accepts
    // only the compiled endpoint; no connection or reference fallback is used.
    let mut host = account.host_endpoint(c.endpoint, c.ca.clone()).unwrap();
    host.close();
    drop(host);
    assert!(matches!(
        account.host(([127, 0, 0, 1], 1).into(), c.ca),
        Err(E::Rejected)
    ));
}

struct WrapperFault(bool);
impl Host for WrapperFault {
    fn execute(&mut self, _: Command<'_>) -> Result<zeroize::Zeroizing<Vec<u8>>, E> {
        if self.0 {
            Err(E::Unavailable)
        } else {
            Ok(zeroize::Zeroizing::new(Vec::new()))
        }
    }
    fn close(&mut self) {}
}
impl crate::benchmark::Observed for WrapperFault {
    fn receive_totals(&self) -> [u64; 5] {
        [0; 5]
    }
}
#[test]
fn network_app_wrapper_errors_have_their_own_record() {
    for fail in [true, false] {
        let mut h = NetworkHost {
            host: WrapperFault(fail),
            export: PathBuf::new(),
        };
        let e = h.execute(Command::Login).unwrap();
        assert_eq!(u64::from_le_bytes(e[40..48].try_into().unwrap()), 11);
        assert_eq!(
            u64::from_le_bytes(e[48..56].try_into().unwrap()),
            if fail { 7 } else { 4 }
        );
        assert_eq!(u32::from_le_bytes(e[60..64].try_into().unwrap()), 8);
    }
}

#[test]
fn network_app_endpoint_grammar_version_and_digest() {
    let name = "sr-u10-0123456789abcdef0123456789abcdef";
    for bad in [
        "",
        "sr-u10-",
        "@sr-u10-0123456789abcdef0123456789abcdef",
        "sr-u10-0123456789ABCDEF0123456789abcdef",
        "sr-u10-0123456789abcdef0123456789abcde\0",
    ] {
        assert!(SessionEndpoint::android_abstract(bad).is_err());
    }
    let a = SessionEndpoint::android_abstract(name).unwrap();
    let b = SessionEndpoint::android_abstract("sr-u10-1123456789abcdef0123456789abcdef").unwrap();
    let tcp = SessionEndpoint::tcp(([127, 0, 0, 1], 12345).into()).unwrap();
    let digest =
        |e: &SessionEndpoint, ca: &[u8]| crate::host::network::endpoint_digest(e, ca).unwrap();
    assert!(digest(&a, b"ca") != digest(&b, b"ca"));
    assert!(digest(&a, b"ca") != digest(&tcp, b"ca"));
    assert!(digest(&a, b"ca") != digest(&a, b"other-ca"));
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/network-config.bin"));
    let mut bad = bytes.to_vec();
    bad[9] = 1;
    assert!(Config::decode(&bad).is_err());
    bad = bytes.to_vec();
    bad[59] = 9;
    assert!(Config::decode(&bad).is_err());
    bad = bytes.to_vec();
    bad[64] = 0;
    assert!(Config::decode(&bad).is_err());
}

#[test]
fn network_app_python_cross_encoding_and_kind_one_decode() {
    let root = std::path::PathBuf::from(std::env::var("SIGRELAY_TEST_TLS").unwrap());
    let bytes = std::fs::read(root.join("tcp-config.bin")).unwrap();
    let vectors = std::fs::read(root.join("trust-vectors.bin")).unwrap();
    assert!(vectors.len() == 66);
    let port = u16::from_be_bytes(vectors[..2].try_into().unwrap());
    let c = Config::decode(&bytes).unwrap();
    assert!(
        c.setup.association.config
            == crate::host::network::config_digest(([127, 0, 0, 1], port).into(), c.ca.as_ref())
                .unwrap()
    );
    assert!(c.setup.association.config.as_slice() == &vectors[2..34]);
    let abstract_bytes = include_bytes!(concat!(env!("OUT_DIR"), "/network-config.bin"));
    let abstract_config = Config::decode(abstract_bytes).unwrap();
    assert!(abstract_config.setup.association.config.as_slice() == &vectors[34..66]);
    // Re-encode both native endpoints and compare their canonical kind/length/body
    // to the independently generated Python config, without printing either.
    for (config, source) in [
        (&c, bytes.as_slice()),
        (&abstract_config, abstract_bytes.as_slice()),
    ] {
        let (kind, endpoint) = config.endpoint.canonical();
        let mut encoded = vec![kind];
        encoded.extend(u32::try_from(endpoint.len()).unwrap().to_be_bytes());
        encoded.extend(endpoint);
        assert!(source[59..].starts_with(&encoded));
    }
    let mut bad = bytes.clone();
    bad[68..70].fill(0);
    assert!(Config::decode(&bad).is_err());
    let mut bad = bytes.clone();
    bad[64] = 126;
    assert!(Config::decode(&bad).is_err());
    for length in [0u32, 5, 7] {
        let mut bad = bytes.clone();
        bad[60..64].copy_from_slice(&length.to_be_bytes());
        assert!(Config::decode(&bad).is_err());
    }
    let mut bad = bytes;
    bad[59] = 2;
    assert!(Config::decode(&bad).is_err());
}
