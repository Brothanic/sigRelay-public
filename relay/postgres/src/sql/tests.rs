#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "boundary fixtures and assertions"
)]
use super::*;

/// The only registered statements that change a setting, and the settings they may touch (none parser-relevant).
/// META042 C5a removed the legacy FULL rewrite's timeout statements with the rewrite; CANON-128 added the serial
/// index build of Tr's guarded REINDEX.
const REVIEWED_SETTING_STATEMENTS: [&str; 2] = [reg::SCAN_WORK_MEM, reg::SERIAL_INDEX_BUILD];
const REVIEWED_SETTINGS: [&str; 2] = ["work_mem", "max_parallel_maintenance_workers"];
/// Settings that change how PostgreSQL lexes or resolves statement text, or whose privileges apply.
const PARSER_OR_SECURITY_SETTINGS: [&str; 7] = [
    "standard_conforming_strings",
    "backslash_quote",
    "client_encoding",
    "search_path",
    "role",
    "session_authorization",
    "session_replication_role",
];

/// The settings a text changes with `SET [LOCAL|SESSION] <name>` or `RESET <name>` statements, lowercased; `None`
/// when it cannot be lexed. The registry test holds them to the reviewed list.
fn session_settings(text: &str) -> Option<Vec<String>> {
    let tokens = lexer::lex(text)?;
    let word = |t: &[lexer::Tok], i: usize| match t.get(i) {
        Some(lexer::Tok::Word(w)) => Some(w.clone()),
        _ => None,
    };
    let mut out = Vec::new();
    for t in tokens.split(|t| *t == lexer::Tok::Semi) {
        let at_name = match (word(t, 0).as_deref(), word(t, 1).as_deref()) {
            (Some("SET"), Some("LOCAL" | "SESSION")) => 2,
            (Some("SET" | "RESET"), _) => 1,
            _ => continue,
        };
        out.push(word(t, at_name)?.to_ascii_lowercase());
    }
    Some(out)
}

fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(120)
        .collect()
}

#[test]
fn registry_entries_are_distinct_and_disjoint_from_the_exceptions() {
    // C5a: -4 (the rewrite timeouts, the map-only locks), +12 (move T1, marker, record pair, final, miss, WAL);
    // C4b r2 moved XACT_ASSIGNED out of the registry (test-hooks builds only); CANON-128 added SERIAL_INDEX_BUILD.
    // C5b: +8 (FORCE_XID, two reservations, four step-7 reads, the information_schema names).
    // CLOCK: +2 (the R1b startup baseline write, one per record table).
    // FIX-B: +3 for startup backend exit and the expiry-aware replay copy and count.
    // FIX-A: +2 (Td's durable slot-role read, one per map table).
    // I7: sweep, recovery copy/count, authorized page and startup scan.
    // Lock-free read cuts removed ADVISORY_READ_LOCK. MD4 added ENROLLMENT to bind the current enrollment.
    assert_eq!(REGISTRY.len(), 109, "the reviewed registry size changed");
    for (i, a) in REGISTRY.iter().enumerate() {
        for b in REGISTRY.iter().skip(i + 1) {
            assert_ne!(a, b, "duplicate registry entry {:?}", one_line(a));
        }
    }
    let reindex = [guarded_reindex(0), guarded_reindex(8_043)];
    let exceptions: Vec<&str> = GUARDED_TRUNCATE
        .iter()
        .map(|(_, t, _)| *t)
        .chain([BOOTSTRAP_TRUNCATE, BOOTSTRAP_ROLES])
        .chain(reindex.iter().map(Exception::as_str))
        .collect();
    for x in &exceptions {
        assert!(
            !REGISTRY.contains(x),
            "an exception text is also registered"
        );
        assert!(matches!(check(x), Err(SqlError::Refused(UNREGISTERED))));
    }
}

#[test]
fn every_registered_statement_passes_the_test_time_gate() {
    for text in REGISTRY {
        let findings = lexer::findings(text).expect("registered text lexes");
        let settings = session_settings(text).expect("registered text lexes");
        if REVIEWED_SETTING_STATEMENTS.contains(text) {
            assert!(
                !findings.is_empty() && findings.iter().all(|f| *f == lexer::SESSION_SETTING),
                "{:?}: {findings:?}",
                one_line(text)
            );
            assert!(!settings.is_empty());
            for s in &settings {
                assert!(
                    REVIEWED_SETTINGS.contains(&s.as_str()),
                    "unreviewed setting {s}"
                );
                assert!(!PARSER_OR_SECURITY_SETTINGS.contains(&s.as_str()));
            }
        } else {
            assert!(findings.is_empty(), "{:?}: {findings:?}", one_line(text));
            assert!(settings.is_empty(), "{:?}: {settings:?}", one_line(text));
        }
    }
    for s in PARSER_OR_SECURITY_SETTINGS {
        assert!(!REVIEWED_SETTINGS.contains(&s));
    }
}

#[test]
fn every_builder_template_passes_the_gate_with_representative_parts() {
    let mut rendered: Vec<Sql> = Vec::new();
    for table in ["relay.devices", "relay_maint.h_replay", "relay_maint.map_b"] {
        for column in ["seq", "envelope", "a_1"] {
            rendered.push(statistics_zero(table, column).unwrap());
        }
    }
    for table in crate::REWRITE {
        // C5a: the mutable-rebuild copy phases and their row-count check.
        rendered.push(phase_copy(table, true).unwrap());
        rendered.push(phase_copy(table, false).unwrap());
        rendered.push(phase_counts(table).unwrap());
    }
    for (table, _, _) in crate::sql::registry::GUARDED_TRUNCATE {
        rendered.push(exclusive_lock(table).unwrap());
    }
    // C5a: free and data-slot freezes (1 and the batch maximum).
    rendered.push(slot_freeze(&[0]).unwrap());
    let freeze_batch: Vec<u32> = (0..1_000).collect();
    rendered.push(slot_freeze(&freeze_batch).unwrap());
    let slots = [0, 1, crate::pool::P_TARGET - 1, crate::pool::P_TARGET + 63];
    for i in slots {
        rendered.push(slot_table(i));
        rendered.push(slot_statistics(i));
        for pad in [0, 1, crate::pool::PAD_LEN] {
            rendered.push(slot_key(i, pad));
        }
        // C4b: admission, canonicalization's Td, Tr's lock and live-row check, Tv.
        rendered.push(slot_insert(i));
        rendered.push(slot_clear(i));
        rendered.push(slot_lock(i));
        rendered.push(slot_live(i));
        rendered.push(slot_vacuum(i));
        // C5a: a move's T1 (the old slot's SHARE lock, the copy into the FREE head, the row-count check).
        rendered.push(slot_share_lock(i));
        rendered.push(slot_copy(i, crate::pool::P_TARGET - 1));
        rendered.push(slot_counts(i, 0));
    }
    // C4b: the fetch probes and parts, the high-water count and the startup bounds, for 1, 2 and 64 slots.
    let many: Vec<u32> = (8_000..8_064).collect();
    for set in [&slots[..1], &slots[..2], &many[..]] {
        rendered.push(fetch_probe(set).unwrap());
        rendered.push(fetch_parts(set).unwrap());
        rendered.push(backlog_count(set).unwrap());
        rendered.push(slot_rows(set).unwrap());
    }
    rendered.push(freeze_slots(0..500));
    rendered.push(freeze_slots(8_000..8_066));
    let names: Vec<String> = ["pg_class", "pg_attribute", "pg_statistic"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    rendered.push(catalog_vacuum(&names).unwrap());
    rendered.push(
        information_schema_vacuum(&["sql_features".to_owned(), "sql_sizing".to_owned()]).unwrap(),
    );
    for pad in [0, 1, crate::pool::PAD_LEN] {
        rendered.push(pool_later(pad));
    }
    rendered.push(batch((0..3).map(slot_table).collect()).unwrap());
    rendered.push(batch((0..3).map(|i| slot_key(i, crate::pool::PAD_LEN)).collect()).unwrap());
    rendered.push(fixture_dead_row());
    // C5b: the burn batch at 1 and the batch maximum.
    rendered.push(burn(1).unwrap());
    rendered.push(burn(crate::round::xid::BURN_BATCH).unwrap());
    for sql in &rendered {
        let findings = lexer::findings(sql.as_str()).expect("template lexes");
        assert!(
            findings.is_empty(),
            "{:?}: {findings:?}",
            one_line(sql.as_str())
        );
        assert_eq!(session_settings(sql.as_str()), Some(Vec::new()));
    }
}

#[test]
fn the_exceptions_carry_exactly_their_findings_and_need_their_markers() {
    assert_eq!(
        lexer::findings(BOOTSTRAP_TRUNCATE),
        Some(vec![lexer::TRUNCATE])
    );
    let roles = lexer::findings(BOOTSTRAP_ROLES).unwrap();
    assert!(!roles.is_empty());
    assert!(roles
        .iter()
        .all(|f| [lexer::DO, lexer::CREATE_FUNCTION, lexer::LANGUAGE].contains(f)));
    // C5b (C5B-D3): roles.sql also creates the fixed burn procedure (its COMMIT is procedure-internal).
    assert_eq!(session_settings(BOOTSTRAP_ROLES), Some(Vec::new()));
    assert!(check_exception(&bootstrap_truncate()).is_ok());
    assert!(check_exception(&bootstrap_roles()).is_ok());
    // The guarded TRUNCATE (C4b map pair; C5a the mutable, holding and record tables: 14 fixed texts) and the
    // guarded REINDEX of one slot.
    assert_eq!(guarded_truncate("relay.bootstrap_releases").unwrap().1, 2);
    assert_eq!(
        guarded_truncate("relay_maint.h_bootstrap_releases")
            .unwrap()
            .1,
        0
    );
    for (table, text, indexes) in GUARDED_TRUNCATE {
        assert_eq!(lexer::findings(text), Some(vec![lexer::TRUNCATE]));
        let (x, n) = guarded_truncate(table).unwrap();
        assert_eq!(x.as_str(), text);
        assert_eq!(n, indexes);
        assert!(check_exception(&x).is_ok());
    }
    // C5b (C5B-D3): the burn call, exactly two integers.
    for (target, cap) in [(0, 0), (1 << 20, 1 << 18), (i64::MAX as u64, 5)] {
        let x = burn_call(target, cap).unwrap();
        assert_eq!(
            x.as_str(),
            format!("CALL relay.relay_burn({target}, {cap})")
        );
        assert_eq!(lexer::findings(x.as_str()), Some(vec!["CALL"]));
        assert!(check_exception(&x).is_ok());
    }
    assert!(burn_call(i64::MAX as u64 + 1, 1).is_err());
    for text in [
        "CALL relay.relay_burn(1, 2); SELECT 1",
        "CALL relay.relay_burn(01, 2)",
        "CALL relay.relay_burn(1,2)",
        "CALL relay.schema_bad(1, 2)",
    ] {
        let x = Exception {
            kind: Kind::Burn(1, 2),
            text: text.to_owned(),
        };
        assert!(check_exception(&x).is_err(), "{text}");
    }
    let reindex_finding = lexer::findings(GUARDED_REINDEX_PREFIX).unwrap();
    assert_eq!(reindex_finding.len(), 1);
    for i in [0, 1, crate::pool::P_TARGET + 63] {
        let x = guarded_reindex(i);
        assert_eq!(x.as_str(), format!("{GUARDED_REINDEX_PREFIX}{i}"));
        assert_eq!(lexer::findings(x.as_str()), Some(reindex_finding.clone()));
        assert!(check_exception(&x).is_ok());
    }
    // A marker never covers another text: widened, swapped or another marker's statement.
    for (kind, text) in [
        (
            Kind::BootstrapTruncate,
            BOOTSTRAP_TRUNCATE.split(',').next().unwrap().to_owned(),
        ),
        (
            Kind::BootstrapRoles,
            format!("{BOOTSTRAP_ROLES}\nSELECT 1;"),
        ),
        (Kind::BootstrapRoles, BOOTSTRAP_TRUNCATE.to_owned()),
        (Kind::GuardedTruncate, BOOTSTRAP_TRUNCATE.to_owned()),
        (
            Kind::GuardedTruncate,
            GUARDED_TRUNCATE[0]
                .1
                .replace("relay.devices", "relay.custody_s0"),
        ),
        (
            Kind::GuardedTruncate,
            format!("{}, relay_maint.map_b", GUARDED_TRUNCATE[0].1),
        ),
        (Kind::GuardedTruncate, GUARDED_TRUNCATE[0].1.to_lowercase()),
        (
            Kind::GuardedTruncate,
            format!("{} CASCADE", GUARDED_TRUNCATE[3].1),
        ),
        // A REINDEX marker covers exactly its own slot, never another slot, index or a widened text.
        (
            Kind::GuardedReindex(1),
            format!("{GUARDED_REINDEX_PREFIX}2"),
        ),
        (
            Kind::GuardedReindex(1),
            format!("{GUARDED_REINDEX_PREFIX}01"),
        ),
        (
            Kind::GuardedReindex(1),
            format!("{GUARDED_REINDEX_PREFIX}1; SELECT 1"),
        ),
        (
            Kind::GuardedReindex(1),
            GUARDED_REINDEX_PREFIX.replace("relay.custody_s", "relay.devices"),
        ),
        (
            Kind::GuardedReindex(1),
            format!("{GUARDED_REINDEX_PREFIX}1").replace(" TABLE ", " INDEX ") + "_pkey",
        ),
        (Kind::GuardedTruncate, format!("{GUARDED_REINDEX_PREFIX}1")),
    ] {
        assert!(check_exception(&Exception { kind, text }).is_err());
    }
    // A slot is never a guarded TRUNCATE table (Rule V: slots are canonicalized, never truncated).
    assert!(guarded_truncate("relay.custody_s0").is_err());
    assert!(exclusive_lock("relay.custody_s0").is_err());
    assert!(guarded_truncate("relay.custody").is_err());
}

#[test]
fn a_laundered_copy_runs_only_if_it_equals_a_registered_text() {
    // An owned copy of a registered statement's bytes is that statement (the live leaked case is in
    // tests/support/boundary.rs); a copy that differs by one byte is refused.
    let registered = String::from(reg::BACKEND_PID);
    assert!(check(registered.as_str()).is_ok());
    let spaced = format!("{} ", reg::BACKEND_PID);
    assert!(matches!(
        check(spaced.as_str()),
        Err(SqlError::Refused(UNREGISTERED))
    ));
    for file in [
        include_str!("../../backend-horizons.sql"),
        include_str!("../../heap-row-pages.sql"),
        include_str!("../../roles.sql"),
    ] {
        assert!(matches!(check(file), Err(SqlError::Refused(UNREGISTERED))));
    }
    for (i, file) in [
        include_str!("../../schema.sql"),
        include_str!("../../inventory.sql"),
    ]
    .iter()
    .enumerate()
    {
        assert!(check(file).is_ok(), "registered file {i}");
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn the_test_only_statement_is_outside_the_registry_and_passes_the_gate() {
    // C4B-SOL-02: `XACT_ASSIGNED` exists only in `test-hooks` builds (this crate's tests); it is not a registry entry,
    // `check` admits it only there, and it carries no finding.
    assert!(!REGISTRY.contains(&reg::XACT_ASSIGNED));
    assert!(check(reg::XACT_ASSIGNED).is_ok());
    assert_eq!(lexer::findings(reg::XACT_ASSIGNED), Some(Vec::new()));
    assert_eq!(session_settings(reg::XACT_ASSIGNED), Some(Vec::new()));
}
