//! QUOTA-07/08: table memory under key turnover, the service memory budget, and bounded sweep chunks.
use super::*;
use std::{mem::size_of, time::Instant};

type Entry = ([u8; 32], VecDeque<u64>);
/// The capacity std gives a key table sized for `n` entries on the pinned toolchain.
fn cap_for(n: usize) -> usize {
    HashMap::<[u8; 32], VecDeque<u64>>::with_capacity(n).capacity()
}
/// Buckets behind a std map of `capacity`: load factor 7/8 over a power of two, and `capacity + 1` below eight.
fn buckets(capacity: usize) -> usize {
    match capacity {
        0 => 0,
        c if c < 8 => c + 1,
        c => c / 7 * 8,
    }
}
fn map_bytes(capacity: usize) -> usize {
    buckets(capacity) * (size_of::<Entry>() + 1)
}
/// Bytes a table holds now: both key tables and every timestamp slot.
fn table_bytes(t: &Table) -> usize {
    let slots: usize = t
        .keys
        .values()
        .chain(t.pending.values())
        .map(VecDeque::capacity)
        .sum();
    map_bytes(t.keys.capacity()) + map_bytes(t.pending.capacity()) + 8 * slots
}
/// The documented worst case of one keyspace: two tables sized for `max_keys` (the live table and the one a pass
/// moved aside) and `2 * max_debits + 4 * max_keys` timestamp slots.
fn budget(l: &Limits) -> usize {
    2 * map_bytes(cap_for(l.max_keys)) + 8 * (2 * l.max_debits + 4 * l.max_keys)
}
fn key(id: u64) -> [u8; 32] {
    let mut k = [0; 32];
    k[..8].copy_from_slice(&id.to_le_bytes());
    k
}

#[test]
fn the_service_policy_fits_its_memory_budget() {
    let p = Policy::service();
    let spaces = [&p.route, &p.account, &p.login];
    let total: usize = spaces.iter().map(|l| budget(l)).sum();
    eprintln!(
        "service ledger worst case: route {} + account {} + login {} = {} bytes",
        budget(&p.route),
        budget(&p.account),
        budget(&p.login),
        total
    );
    assert!(total <= 70 * 1024 * 1024, "over the documented 70 MiB");
}

#[test]
fn key_turnover_at_constant_occupancy_stays_within_the_memory_budget() {
    // QUOTA-07: 64 new keys a second replace the 64 that expire, at a full 4,096-key ceiling, for 256 sweep passes
    // (the review's 1,024-of-65,536 churn, scaled down 16 times). A table that kept its tombstones doubles; a
    // rebuilt one stays at its sized capacity.
    let (keys, batch) = (4_096usize, 64u64);
    let policy = Policy {
        login: limits(vec![window(64_000, 6)], keys, 6 * keys),
        ..small(8)
    };
    let (budget, steady) = (budget(&policy.login), cap_for(keys));
    let (l, clock) = ledger(policy);
    let mut next = 0u64;
    for step in 0..(64 + 256u64) {
        clock.at(step * 1_000);
        l.reclaim();
        for _ in 0..batch {
            l.charge(Keyspace::Login, key(next)).unwrap();
            next += 1;
        }
        let t = l.login.lock().unwrap();
        if step >= 63 {
            assert_eq!(t.keys.len() + t.pending.len(), keys, "constant occupancy");
        }
        assert!(t.pending.is_empty(), "reclaim finishes its pass");
        assert!(
            t.keys.capacity() <= steady,
            "the live table outgrew its sized capacity at step {step}"
        );
        assert!(table_bytes(&t) <= budget, "over budget at step {step}");
    }
    // Every key expires: the next two passes free the table entirely.
    let end = (64 + 256) * 1_000 + 64_000;
    for t in [end, end + 1_000] {
        clock.at(t);
        l.reclaim();
    }
    let t = l.login.lock().unwrap();
    assert_eq!((t.keys.len(), t.debits), (0, 0));
    assert_eq!(
        t.keys.capacity() + t.pending.capacity(),
        0,
        "an emptied keyspace keeps no table"
    );
}

#[test]
fn a_sweep_holds_the_lock_for_at_most_one_chunk() {
    // QUOTA-08: a pass over 65,536 expired keys takes one lock acquisition per SWEEP_CHUNK keys. The test drives
    // the pass as reclaim does, one chunk per hold, and measures each hold.
    let keys = 65_536usize;
    let policy = Policy {
        login: limits(vec![window(60_000, 6)], keys, 6 * keys),
        ..small(8)
    };
    let (l, clock) = ledger(policy);
    clock.at(0);
    for id in 0..keys as u64 {
        l.charge(Keyspace::Login, key(id)).unwrap();
    }
    let now = 60_000;
    let mut holds = Vec::new();
    loop {
        let mut t = l.login.lock().unwrap();
        t.advance(now).unwrap();
        let start = Instant::now();
        let more = t.sweep_chunk(now);
        holds.push(start.elapsed());
        drop(t);
        if !more {
            break;
        }
    }
    assert_eq!(holds.len(), keys / SWEEP_CHUNK, "one acquisition per chunk");
    assert_eq!(held(&l), (0, 0));
    let worst = holds.iter().max().copied().unwrap_or_default();
    let total: std::time::Duration = holds.iter().sum();
    eprintln!(
        "sweep chunk hold over {} chunks of {SWEEP_CHUNK} keys: worst {worst:?}, whole pass {total:?}",
        holds.len()
    );
    // A coarse sanity bound for a loaded debug build; the chunk count above is the structural bound.
    assert!(worst < std::time::Duration::from_secs(1));
}

#[test]
fn a_charge_sweeps_at_most_one_chunk() {
    let policy = Policy {
        login: limits(vec![window(60_000, 6)], 8_192, 6 * 8_192),
        ..small(8)
    };
    let (l, clock) = ledger(policy);
    clock.at(0);
    for id in 0..4_096 {
        l.charge(Keyspace::Login, key(id)).unwrap();
    }
    // All expired; one charge starts the due pass and visits one chunk only.
    clock.at(60_000);
    l.charge(Keyspace::Login, key(99_999)).unwrap();
    {
        let t = l.login.lock().unwrap();
        assert_eq!(t.pending.len(), 4_096 - SWEEP_CHUNK);
    }
    l.reclaim();
    assert_eq!(held(&l), (1, 1));
}
