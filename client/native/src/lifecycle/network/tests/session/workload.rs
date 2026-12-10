//! Real peer control v2 + native phone echo on the existing owned TLS/PG fixture.
use super::*;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
struct Borrowed<'a, H>(&'a mut H);
impl<H: Host> Host for Borrowed<'_, H> {
    fn execute(&mut self, c: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        self.0.execute(c)
    }
    fn close(&mut self) {
        self.0.close();
    }
}
fn reply(peer: &mut ChildGuard, op: u8) -> Vec<u64> {
    let mut bytes = [0; 463];
    peer.0
        .stdout
        .as_mut()
        .unwrap()
        .read_exact(&mut bytes)
        .unwrap();
    assert!(
        bytes[..7] == [b'U', b'1', b'0', b'R', 2, op, 1],
        "numeric workload reply"
    );
    bytes[7..]
        .chunks_exact(8)
        .map(|v| u64::from_be_bytes(v.try_into().unwrap()))
        .collect()
}
fn call(peer: &mut ChildGuard, op: u8) -> Vec<u64> {
    peer.0.stdin.as_mut().unwrap().write_all(&[op]).unwrap();
    peer.0.stdin.as_mut().unwrap().flush().unwrap();
    reply(peer, op)
}
impl<H: crate::benchmark::Observed> crate::benchmark::Observed for Borrowed<'_, H> {
    fn receive_totals(&self) -> [u64; 5] {
        self.0.receive_totals()
    }
}
pub(super) fn exercise(peer: &mut ChildGuard, host: &mut impl crate::benchmark::Observed) {
    peer.0
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"\x05U10P\x02")
        .unwrap();
    peer.0.stdin.as_mut().unwrap().flush().unwrap();
    reply(peer, 0);
    let mut phone = crate::benchmark::Phone::new(Borrowed(host), 1);
    // All setup/polling is real native TLS. History does not trigger echoes.
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let thread = scope.spawn(|| {
            let start = Instant::now();
            while !stop.load(Ordering::Acquire) && start.elapsed() < Duration::from_secs(90) {
                let event = phone.execute(Command::Fetch).unwrap();
                if event[2] != 5 {
                    for _ in 0..64 {
                        if phone.execute(Command::Next).unwrap()[2] == 5 {
                            break;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        // Existing peer already logged in via the legacy path. A measurement
        // request precedes 3 warmups and 20 serial timed rounds.
        let initial = call(peer, 6);
        assert!(initial[56] == 1 && initial[26] > 0);
        for _ in 0..23 {
            call(peer, 4);
        }
        let final_values = call(peer, 5);
        stop.store(true, Ordering::Release);
        thread.join().unwrap();
        assert!(final_values[0..4] == [23, 23, 0, 20]);
        assert!(final_values[16] == 20 && final_values[40] == 20);
        assert!(final_values[56] == 1);
        assert!(final_values[8] == 25 && final_values[32] == 25);
        for index in [9, 10, 11, 12, 33, 34, 35, 36] {
            assert!(final_values[index] == 0);
        }
    });
}
