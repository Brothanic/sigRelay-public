#![allow(
    clippy::unwrap_used,
    clippy::arithmetic_side_effects,
    reason = "public timer fixtures"
)]
use super::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
#[test]
fn setup_deadline_is_replaced_and_pending_input_survives() {
    let (_tx, input) = std::sync::mpsc::sync_channel(1);
    let mut r = TimedInput {
        input,
        pending: std::io::Cursor::new(Zeroizing::new(vec![7])),
        deadline: Instant::now() - Duration::from_secs(1),
        eof: false,
        interrupt: None,
    };
    let mut b = [0; 1];
    assert!(r.read(&mut b).unwrap_err().kind() == std::io::ErrorKind::TimedOut);
    r.session().unwrap();
    assert!(r.deadline.duration_since(Instant::now()) > SESSION_WINDOW - Duration::from_secs(1));
    assert!(r.read(&mut b).unwrap() == 1 && b == [7]);
}
#[test]
fn server_completion_interrupts_blocked_control_input() {
    let (_tx, input) = std::sync::mpsc::sync_channel(1);
    let flag = Arc::new(AtomicBool::new(false));
    let mut r = TimedInput {
        input,
        pending: std::io::Cursor::new(Zeroizing::new(Vec::new())),
        deadline: Instant::now() + SESSION_WINDOW,
        eof: false,
        interrupt: None,
    };
    r.interrupt_when(flag.clone());
    let notify = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        flag.store(true, Ordering::SeqCst);
    });
    let start = Instant::now();
    assert!(r.read(&mut [0; 1]).unwrap_err().kind() == std::io::ErrorKind::ConnectionAborted);
    assert!(start.elapsed() < Duration::from_secs(1));
    notify.join().unwrap();
}

/// Static pair-record construction and field checks.
mod pair {
    use super::super::*;
    use sigrelay_crypto::{
        login::{client::LoginSigner, rotation::signing::certificate as sign},
        XWingSecret,
    };
    /// A generation-2 public record for `device`, certified from a synthetic generation-1 pin.
    fn record(seed: u8, device: [u8; 32], incoming: u16) -> Record {
        let signer = LoginSigner::from_seed(Zeroizing::new([seed; 64])).unwrap();
        let share = XWingSecret::from_seed(Zeroizing::new([seed; 32]));
        let key = signer.public_key();
        let predecessor =
            AuthPin::proto_fixture_generation_one(device, [6; 32], key, boundary()).unwrap();
        let mut core = P::TUPLE.to_vec();
        core.extend(device);
        core.extend(1u64.to_be_bytes());
        core.extend(2u64.to_be_bytes());
        core.extend(2u64.to_be_bytes());
        core.extend([3; 32]);
        core.extend(share.public_key().unwrap());
        core.extend([5; 32]);
        core.extend(signer.public_key());
        core.extend(0u64.to_be_bytes());
        core.extend(1u16.to_be_bytes());
        let certificate = sign(&core, &signer, &signer, &predecessor, boundary()).unwrap();
        Record {
            account: [seed; 32],
            device,
            enabled: true,
            messaging: true,
            control: true,
            generation: 2,
            predecessor,
            certificate: certificate.to_vec(),
            incoming: Descriptor {
                context: [seed.wrapping_add(1); 32],
                direction: incoming,
                item: [seed.wrapping_add(2); 48],
                key_id: [seed.wrapping_add(3); 32],
                slot: 0,
            },
            receive_public: share.public_key().unwrap(),
            route: [seed.wrapping_add(4); 32],
            queue: [seed.wrapping_add(5); 32],
        }
    }
    fn p0() -> Record {
        record(0x10, [0x1f; 32], 0x8301)
    }
    fn p1() -> Record {
        record(0x20, [0x2f; 32], 0x8300)
    }
    #[test]
    fn admit_matches_device_route_account_and_generation_in_the_pair_records() {
        let (a, b) = (p0(), p1());
        let (own, peer_route) = (a.principal(), b.route);
        let own_route = a.route;
        let pair = Pair::new(a, b).unwrap();
        assert_eq!(pair.admit(own, own_route), Ok(()));
        // Clause 2: the peer's route is owned by the other account.
        assert_eq!(pair.admit(own, peer_route), Err(Error::Rejected));
        assert_eq!(pair.admit(own, [0x77; 32]), Err(Error::Rejected));
        let other_account = Principal {
            account: [0x20; 32],
            ..own
        };
        assert_eq!(pair.admit(other_account, own_route), Err(Error::Rejected));
        // Clause 1: the current generation of an enabled, known device.
        let stale = Principal {
            generation: 3,
            ..own
        };
        assert_eq!(pair.admit(stale, own_route), Err(Error::Rejected));
        let unknown = Principal {
            device: [0x77; 32],
            ..own
        };
        assert_eq!(pair.admit(unknown, own_route), Err(Error::Rejected));
    }
    #[test]
    fn a_record_without_messaging_or_enablement_is_refused_at_construction() {
        // Clause 3 and clause 1 at the setup boundary: neither record can become a pair member.
        for disable in [0, 1] {
            let mut a = p0();
            if disable == 0 {
                a.messaging = false;
            } else {
                a.enabled = false;
            }
            assert!(a.pins().is_err());
            assert!(a.encode().is_err());
            assert!(Pair::new(a, p1()).is_err());
        }
    }
    #[test]
    fn pair_new_refuses_shared_identities_and_wrong_incoming_directions() {
        assert!(Pair::new(p0(), p1()).is_ok());
        assert!(Pair::new(p1(), p0()).is_err(), "swapped directions");
        let same_device = record(0x20, [0x1f; 32], 0x8300);
        assert!(Pair::new(p0(), same_device).is_err());
        type Change = fn(&mut Record, &Record);
        let changes: [(&str, Change); 9] = [
            ("account", |b, a| b.account = a.account),
            ("route", |b, a| b.route = a.route),
            ("queue", |b, a| b.queue = a.queue),
            ("own route is own queue", |b, _| b.route = b.queue),
            ("context", |b, a| b.incoming.context = a.incoming.context),
            ("item", |b, a| b.incoming.item = a.incoming.item),
            ("key id", |b, a| b.incoming.key_id = a.incoming.key_id),
            ("receive key", |b, a| b.receive_public = a.receive_public),
            ("incoming direction", |b, _| b.incoming.direction = 0x8301),
        ];
        for (name, change) in changes {
            let a = p0();
            let mut b = p1();
            change(&mut b, &a);
            assert!(Pair::new(a, b).is_err(), "{name}");
        }
    }
}
