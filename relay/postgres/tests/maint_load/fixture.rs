//! Synthetic fixtures only. SQL below is never used on an external database.
use crate::{diagnostics, support::Cluster};
use sigrelay_relay_interface::storage::*;
use sigrelay_relay_postgres::{Device, Direction, Store};
use sigrelay_wire::{codec::Kind, contexts::MessageHeader};
pub const T0: u64 = 1_000_000;
pub const DAY: i64 = 86_400_000;
pub const ACCOUNT: [u8; 32] = [3; 32];
fn device(queue: [u8; 32]) -> [u8; 32] {
    let mut id = [4; 32];
    id[0] = queue[0];
    id
}
pub const QUEUE: [u8; 32] = [2; 32];

pub fn provision(owner: &mut Store, route: [u8; 32], queue: [u8; 32]) {
    owner.use_fixed_fixture_enrollment();
    diagnostics::relay(
        "fixture_provision",
        owner.provision(
            &Direction {
                route,
                queue,
                sender: ACCOUNT,
                recipient: ACCOUNT,
                retention_ms: 30 * DAY as u64,
                context: [5; 32],
                item: [6; 48],
                key_id: [7; 32],
                indices: [0; 2],
                direction: 0x8300,
            },
            &Device {
                device: device(queue),
                account: ACCOUNT,
                generation: 2,
                enrolled_after: 0,
            },
        ),
    );
}
pub fn read(queue: [u8; 32]) -> Read {
    Read {
        principal: Principal {
            account: ACCOUNT,
            device: device(queue),
            generation: 2,
            enrollment: [0; 16],
        },
        queue,
        after: 0,
        limit: 16,
    }
}
pub fn envelope(id: u32, now: u64) -> Vec<u8> {
    // Valid 4-KiB ciphertext bucket, including its real wire header, signature and framing.
    let mut logical = [0xa5; 32];
    logical[..4].copy_from_slice(&id.to_be_bytes());
    let header = MessageHeader {
        context: [5; 32],
        direction: 0x8300,
        item: [6; 48],
        slot: 0,
        key_id: [7; 32],
        k_p0: 0,
        k_p1: 0,
        sender_generation: 2,
        logical_id: logical,
        attempt_id: logical,
        deadline: now + 50_000,
        bucket: 0x8702,
    };
    let mut body = header
        .encode(sigrelay_relay_interface::boundary())
        .unwrap()
        .to_vec();
    body.extend([1; 1120]);
    body.extend(4188u32.to_be_bytes());
    body.extend([2; 4188]);
    body.extend([1; 48]); // placeholder; `sealed` writes the digest
    let env = sigrelay_relay_interface::object(Kind::MessageEnvelope, &body).unwrap();
    sigrelay_relay_conformance::suite::sealed(env)
}
pub fn phi(c: &Cluster, slot: u32) -> u64 {
    let query = format!("SELECT pg_relation_size('relay.custody_s{slot}','main')+pg_relation_size('relay.custody_s{slot}','fsm')+pg_relation_size('relay.custody_s{slot}','vm')+pg_relation_size('relay.custody_s{slot}_pkey','main')+pg_relation_size('relay.custody_s{slot}_pkey','fsm')");
    diagnostics::sql("physical_phi", c.sql("postgres").query_one(&query, &[])).get::<_, i64>(0)
        as u64
}

/// WAL insertion position and the completed checkpoint statistics visible at a query boundary.
#[derive(Clone, Copy)]
pub struct Wal {
    bytes: i64,
    timed: i64,
    requested: i64,
}

impl Wal {
    pub fn read(c: &Cluster) -> Self {
        // This client must go away before any maintenance hold (strict backend check).
        let row = diagnostics::sql("wal_sample", c.sql("postgres").query_one(
            "SELECT pg_wal_lsn_diff(pg_current_wal_insert_lsn(),'0/0')::int8,num_timed,num_requested FROM pg_stat_checkpointer",
            &[],
        ));
        Self {
            bytes: row.get(0),
            timed: row.get(1),
            requested: row.get(2),
        }
    }

    pub fn report_since(self, before: Self, phase: &str, attempt: u64) {
        println!(
            "C9 wal phase={phase} attempt={attempt} wal_bytes={} timed_checkpoints={} requested_checkpoints={}",
            self.bytes - before.bytes,
            self.timed - before.timed,
            self.requested - before.requested
        );
    }
}
