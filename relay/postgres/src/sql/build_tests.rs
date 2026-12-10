#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "builder fixtures and assertions"
)]
use super::*;

#[test]
fn builders_emit_their_fixed_templates() {
    assert_eq!(
        statistics_zero("relay_maint.map_b", "gen")
            .unwrap()
            .as_str(),
        "ALTER TABLE relay_maint.map_b ALTER COLUMN \"gen\" SET STATISTICS 0"
    );
    assert_eq!(
        phase_copy("replay", true).unwrap().as_str(),
        "INSERT INTO relay_maint.h_replay SELECT * FROM relay.replay"
    );
    assert_eq!(
        phase_copy("replay", false).unwrap().as_str(),
        "INSERT INTO relay.replay SELECT * FROM relay_maint.h_replay"
    );
    assert!(slot_table(17)
        .as_str()
        .starts_with("CREATE TABLE relay.custody_s17 (seq bigint NOT NULL,"));
    assert!(slot_table(17)
        .as_str()
        .contains("chunk relay.chunk_t STORAGE PLAIN NOT NULL"));
    assert!(
        !slot_table(17).as_str().contains("CHECK"),
        "construction (a): no table CHECK"
    );
    assert_eq!(
        slot_statistics(5)
            .as_str()
            .matches("SET STATISTICS 0")
            .count(),
        8
    );
    let key = slot_key(3, 4);
    assert!(key
        .as_str()
        .contains("custody_s3_pkey PRIMARY KEY (queue, seq, part) WITH (fillfactor='    90');"));
    assert_eq!(
        freeze_slots(2..4).as_str(),
        "VACUUM (FREEZE, SKIP_DATABASE_STATS) relay.custody_s2, relay.custody_s3"
    );
    assert_eq!(
        catalog_vacuum(&["pg_class".to_owned(), "pg_type".to_owned()]).unwrap().as_str(),
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.\"pg_class\", pg_catalog.\"pg_type\""
    );
    let later = pool_later(128);
    assert!(!later.as_str().contains("@PAD@"));
    assert!(later
        .as_str()
        .contains(&format!("fillfactor='{}100'", " ".repeat(128))));
}

#[test]
fn builders_refuse_every_part_outside_its_pattern() {
    assert!(
        statistics_zero("relay.custody_s0", "seq").is_err(),
        "slots are configured by slot_statistics"
    );
    assert!(statistics_zero("pg_catalog.pg_class", "relname").is_err());
    for column in ["", "Seq", "a b", "x;y", "x\"y", &"x".repeat(64)] {
        assert!(
            statistics_zero("relay.devices", column).is_err(),
            "{column:?}"
        );
    }
    // A catalog column named like a keyword is quoted, never a keyword.
    assert!(statistics_zero("relay.devices", "select")
        .unwrap()
        .as_str()
        .contains("\"select\""));
    assert!(phase_copy("custody", true).is_err());
    assert!(phase_copy("relay.devices", true).is_err());
    assert!(phase_counts("h_devices").is_err());
    assert!(exclusive_lock("relay.custody_s0").is_err());
    assert!(slot_freeze(&[]).is_err());
    let too_many: Vec<u32> = (0..1_001).collect();
    assert!(slot_freeze(&too_many).is_err());
    assert!(catalog_vacuum(&[]).is_err());
    assert!(catalog_vacuum(&["pg_class; DROP TABLE x".to_owned()]).is_err());
    assert!(
        batch(vec![phase_counts("devices").unwrap()]).is_err(),
        "batch parts end in ;"
    );
    let both = batch(vec![slot_table(0), slot_key(0, 1)]).unwrap();
    assert_eq!(both.as_str().matches(";\n").count(), 1);
}

#[test]
fn the_c4b_slot_templates() {
    assert_eq!(
        slot_insert(7).as_str(),
        "INSERT INTO relay.custody_s7 VALUES($1,$2,$3,$4,$5::int2,$6::int2,$7,$8::bytea)"
    );
    assert_eq!(
        slot_clear(7).as_str().matches("relay.custody_s7").count(),
        3,
        "Td: delete, the sentinel, delete"
    );
    assert_eq!(
        slot_vacuum(7).as_str(),
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE ON) relay.custody_s7"
    );
    assert_eq!(
        slot_lock(7).as_str(),
        "LOCK TABLE relay.custody_s7 IN ACCESS EXCLUSIVE MODE"
    );
    // The guarded texts are spelled only in the registry (the token guard counts them there).
    assert_eq!(
        guarded_reindex(7).as_str(),
        format!("{GUARDED_REINDEX_PREFIX}7")
    );
    let (map_b, indexes) = guarded_truncate("relay_maint.map_b").unwrap();
    assert_eq!(map_b.as_str(), GUARDED_TRUNCATE[11].1);
    assert_eq!(indexes, 1);
    // C5a: a move's T1 and the freezes.
    assert_eq!(
        slot_copy(4, 9).as_str(),
        "INSERT INTO relay.custody_s4 SELECT * FROM relay.custody_s9"
    );
    assert_eq!(
        slot_share_lock(9).as_str(),
        "LOCK TABLE relay.custody_s9 IN SHARE MODE"
    );
    assert_eq!(
        slot_freeze(&[2, 3]).unwrap().as_str(),
        "VACUUM (FREEZE, INDEX_CLEANUP OFF, TRUNCATE OFF, SKIP_DATABASE_STATS, PARALLEL 0) relay.custody_s2, relay.custody_s3"
    );
    assert_eq!(
        exclusive_lock("relay.directions").unwrap().as_str(),
        "LOCK TABLE relay.directions IN ACCESS EXCLUSIVE MODE"
    );
    let probe = fetch_probe(&[3, 9]).unwrap();
    assert_eq!(probe.as_str().matches("relay.custody_s3 ").count(), 2);
    assert_eq!(probe.as_str().matches("relay.custody_s9 ").count(), 2);
    assert_eq!(probe.as_str().matches("LIMIT $4").count(), 2);
    assert_eq!(probe.as_str().matches("seq<=$5").count(), 4);
    let parts = fetch_parts(&[3, 9]).unwrap();
    assert!(parts.as_str().contains("seq=ANY($2)") && parts.as_str().contains("seq=ANY($3)"));
    assert!(parts.as_str().ends_with("ORDER BY 1,2"));
    assert!(backlog_count(&[3])
        .unwrap()
        .as_str()
        .contains("seq<=$5 AND part=0"));
    // CAPMOVE round 3: the startup scan is a plain scan per slot, without grouping, ordering or aggregation.
    let rows = slot_rows(&[4, 9]).unwrap();
    assert_eq!(
        rows.as_str(),
        "SELECT 4::int4,queue,seq,octet_length(chunk) FROM relay.custody_s4 UNION ALL SELECT 9::int4,queue,seq,octet_length(chunk) FROM relay.custody_s9"
    );
}

#[test]
fn the_slot_set_builders_take_one_to_64_slots() {
    let many: Vec<u32> = (0..65).collect();
    for f in [fetch_probe, fetch_parts, backlog_count, slot_rows] {
        assert!(f(&[]).is_err());
        assert!(f(&many[..64]).is_ok());
        assert!(f(&many).is_err());
    }
    // C5a: the record pair is a guarded TRUNCATE table (no index); a slot never is.
    assert_eq!(guarded_truncate("relay_maint.round_a").unwrap().1, 0);
    assert!(guarded_truncate("relay.custody_s1").is_err());
}

/// C5b: the burn batch is exactly `k` XID-only top-level transactions, `k` in 1..=1024.
#[test]
fn the_burn_batch_repeats_one_fixed_transaction() {
    assert_eq!(
        burn(1).unwrap().as_str(),
        "BEGIN;SELECT pg_current_xact_id();COMMIT;"
    );
    let max = crate::round::xid::BURN_BATCH;
    let text = burn(max).unwrap();
    assert_eq!(
        text.as_str()
            .matches("BEGIN;SELECT pg_current_xact_id();COMMIT;")
            .count() as u64,
        max
    );
    assert_eq!(
        text.as_str().len(),
        "BEGIN;SELECT pg_current_xact_id();COMMIT;".len() * max as usize
    );
    assert!(burn(0).is_err());
    assert!(burn(max + 1).is_err());
}

/// C5b: the information_schema freeze names only validated identifiers in that schema.
#[test]
fn the_information_schema_freeze() {
    assert_eq!(
        information_schema_vacuum(&["sql_features".to_owned()])
            .unwrap()
            .as_str(),
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) information_schema.\"sql_features\""
    );
    assert!(information_schema_vacuum(&[]).is_err());
    assert!(information_schema_vacuum(&["x; DROP TABLE y".to_owned()]).is_err());
}
