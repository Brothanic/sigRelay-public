//! SQL text guard (defense in depth; the boundary is the registry allowlist). From META042 C5a the FULL/CLUSTER ban is
//! absolute (the legacy FULL rewrite and its exception are gone). The single bootstrap TRUNCATE of the META-042 pool
//! (C4a), the guarded TRUNCATE of the fourteen mutable, holding and pair tables (C4b map pair, C5a the rest) and the
//! guarded REINDEX prefix of a slot (Rule V, design 3.2) are allowed only as those exact literals. All are
//! marker-keyed exception entries in `src/sql/registry.rs`.
// Keep words in SQL literals too: EXECUTE format(...) must obey the same ban.
fn tokens(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let (mut i, mut clean) = (0, String::new());
    while i < b.len() {
        if b.get(i..i + 2) == Some(b"--") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b.get(i..i + 2) == Some(b"/*") {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b.get(i..i + 2) == Some(b"/*") {
                    depth += 1;
                    i += 2;
                } else if b.get(i..i + 2) == Some(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            assert!(depth == 0, "unterminated SQL comment");
            clean.push(' ');
        } else {
            clean.push(char::from(b[i]));
            i += 1;
        }
    }
    clean
        .replace(';', " ; ")
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != ';')
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_uppercase)
        .collect()
}

// Rust comments, escaped quotes and raw literals cannot hide product SQL.
fn literals(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let (mut i, mut out) = (0, Vec::new());
    while i < b.len() {
        if b.get(i..i + 2) == Some(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b.get(i..i + 2) == Some(b"/*") {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b.get(i..i + 2) == Some(b"/*") {
                    depth += 1;
                    i += 2;
                } else if b.get(i..i + 2) == Some(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            assert!(depth == 0);
        } else if b[i] == b'r' && b.get(i + 1).is_some_and(|v| *v == b'#' || *v == b'"') {
            i += 1;
            let start = i;
            while b.get(i) == Some(&b'#') {
                i += 1;
            }
            let hashes = i - start;
            if b.get(i) != Some(&b'"') {
                continue;
            }
            i += 1;
            let start = i;
            while i < b.len()
                && !(b[i] == b'"'
                    && b.get(i + 1..i + 1 + hashes)
                        .is_some_and(|s| s.iter().all(|v| *v == b'#')))
            {
                i += 1;
            }
            assert!(i < b.len());
            out.push(String::from_utf8(b[start..i].to_vec()).unwrap());
            i += 1 + hashes;
        } else if b[i] == b'"' {
            i += 1;
            let mut value = String::new();
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                    match b[i] {
                        b'n' | b't' | b'r' => value.push(' '),
                        b'\n' => {}
                        b'x' | b'u' => {
                            panic!("encoded SQL literals require explicit token-guard support")
                        }
                        v => value.push(char::from(v)),
                    }
                } else {
                    value.push(char::from(b[i]));
                }
                i += 1;
            }
            assert!(i < b.len());
            i += 1;
            out.push(value);
        } else if b[i] == b'\'' && b.get(i + 2) == Some(&b'\'') {
            i += 3;
        } else {
            i += 1;
        }
    }
    out
}
fn forbidden(t: &[String]) -> bool {
    let has = |words: &[&str]| {
        t.windows(words.len())
            .any(|w| w.iter().map(String::as_str).eq(words.iter().copied()))
    };
    has(&["CLUSTER"])
        || has(&["REINDEX"])
        || has(&["COPY"])
        || has(&["SAVEPOINT"])
        || has(&["ROLLBACK", "TO"])
        || has(&["EXCEPTION", "WHEN"])
        || has(&["CREATE", "INDEX"])
        || has(&["CREATE", "UNIQUE", "INDEX"])
        || has(&["CREATE", "DATABASE"])
        || t.iter().enumerate().any(|(i, w)| {
            w == "INTO"
                && t.get(i.wrapping_sub(1)).is_none_or(|v| v != "INSERT")
                && t.get(i + 1).is_none_or(|v| v != "STRICT")
        })
        || has(&["REFRESH", "MATERIALIZED", "VIEW"])
        || has(&["FOR", "UPDATE"])
        || has(&["FOR", "SHARE"])
        || has(&["FOR", "KEY", "SHARE"])
        || has(&["FOR", "NO", "KEY", "UPDATE"])
        || has(&["SET", "LOGGED"])
        || has(&["SET", "UNLOGGED"])
        || has(&["SET", "TABLESPACE"])
        || has(&["SET", "ACCESS", "METHOD"])
        || t.iter().enumerate().any(|(i, w)| {
            w == "TRUNCATE"
                && (t.get(i + 1).is_none_or(|v| v != "ON" && v != "OFF") || !has(&["VACUUM"]))
        })
        || (has(&["ALTER", "TABLE"]) && has(&["TYPE"]))
        || t.iter().enumerate().any(|(i, w)| {
            w == "CREATE" && {
                let tail: Vec<_> = t
                    .iter()
                    .skip(i + 1)
                    .take_while(|s| s.as_str() != ";")
                    .map(String::as_str)
                    .collect();
                let table = tail.first() == Some(&"TABLE")
                    || (["UNLOGGED", "TEMP", "TEMPORARY"]
                        .iter()
                        .any(|v| tail.first() == Some(v))
                        && tail.get(1) == Some(&"TABLE"));
                table && tail.contains(&"AS")
            }
        })
        || has(&["FULL"])
        // META042 C5b (decision C5B-D3, conditions 4 and 7): no procedure call (a statement starting with CALL)
        // except the one registered prefix.
        || t.iter()
            .enumerate()
            .any(|(i, w)| w == "CALL" && (i == 0 || t.get(i.wrapping_sub(1)).is_some_and(|v| v == ";")))
}
fn source_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        assert!(
            !kind.is_symlink(),
            "source symlinks require explicit scan support"
        );
        if kind.is_dir() {
            source_files(&entry.path(), out);
        } else {
            out.push(entry.path());
        }
    }
}
fn product_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    source_files(&root.join("src"), &mut out);
    out.extend(
        std::fs::read_dir(root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_file()),
    );
    out
}
const BOOTSTRAP_TRUNCATE: &str = "TRUNCATE relay.devices, relay.directions, relay.entitlements, relay.replay, relay.bootstrap_releases, relay_maint.h_devices, relay_maint.h_directions, relay_maint.h_entitlements, relay_maint.h_replay, relay_maint.h_bootstrap_releases, relay_maint.round_a, relay_maint.round_b, relay_maint.map_a, relay_maint.map_b";
/// Source with comments, string, byte-string, raw-string and char literals blanked: only code remains.
fn code_only(text: &str) -> String {
    let b = text.as_bytes();
    let (mut i, mut out) = (0, String::new());
    while i < b.len() {
        if b.get(i..i + 2) == Some(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b.get(i..i + 2) == Some(b"/*") {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b.get(i..i + 2) == Some(b"/*") {
                    depth += 1;
                    i += 2;
                } else if b.get(i..i + 2) == Some(b"*/") {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if (b[i] == b'r' || (b[i] == b'b' && b.get(i + 1) == Some(&b'r')))
            && !b
                .get(i.wrapping_sub(1))
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
            && {
                let k = if b[i] == b'b' { i + 2 } else { i + 1 };
                let mut h = k;
                while b.get(h) == Some(&b'#') {
                    h += 1;
                }
                b.get(h) == Some(&b'"')
            }
        {
            let k = if b[i] == b'b' { i + 2 } else { i + 1 };
            let mut h = k;
            while b.get(h) == Some(&b'#') {
                h += 1;
            }
            let hashes = h - k;
            i = h + 1;
            while i < b.len()
                && !(b[i] == b'"'
                    && b.get(i + 1..i + 1 + hashes)
                        .is_some_and(|s| s.iter().all(|v| *v == b'#')))
            {
                i += 1;
            }
            i += 1 + hashes;
            out.push_str("\"\"");
        } else if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
            out.push_str("\"\"");
        } else if b[i] == b'\'' && (b.get(i + 2) == Some(&b'\'') || b.get(i + 1) == Some(&b'\\')) {
            i += 1;
            while i < b.len() && b[i] != b'\'' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
            out.push_str("' '");
        } else {
            out.push(char::from(b[i]));
            i += 1;
        }
    }
    out
}
/// Defense in depth only (META042-C4A-SOL-02): the guarantee is the runtime check in `sql.rs` on the final text of
/// every statement, behind wrappers that keep the raw client private. This byte-level source scan additionally
/// refuses direct `postgres` statement calls outside `src/sql*`, `concat!` and leaked strings, other `Exec` impls,
/// and builder `format!` calls without a literal template. It is not complete (token spacing, callable references
/// and macros can evade it) and is not relied on. Returns the findings.
fn unchecked_assembly(text: &str, sql_module: bool) -> Vec<String> {
    let code = code_only(text);
    let mut found = Vec::new();
    let mut deny = |needle: &str| {
        if code.contains(needle) {
            found.push(needle.to_owned());
        }
    };
    for needle in ["concat!", "leak(", "from_utf8_unchecked", "transmute"] {
        deny(needle);
    }
    if !sql_module {
        for needle in [
            "impl Exec for",
            "impl crate::sql::Exec for",
            "impl sql::Exec for",
        ] {
            deny(needle);
        }
    }
    if !sql_module {
        for call in [
            "batch_execute(",
            "query(",
            "query_one(",
            "query_opt(",
            "query_raw(",
            "query_typed(",
            "query_typed_raw(",
            "execute(",
            "execute_raw(",
            "prepare(",
            "prepare_typed(",
            "simple_query(",
            "copy_in(",
            "copy_out(",
            "query_portal(",
        ] {
            for prefix in [".", "::"] {
                let needle = format!("{prefix}{call}");
                // `bind` needs a prepared `Statement`, and `prepare` is refused above.
                let hits = code.matches(&needle);
                if hits.count() > 0 {
                    found.push(needle);
                }
            }
        }
    } else {
        for (at, _) in code.match_indices("format!(") {
            let rest = code.get(at + 8..).unwrap_or("").trim_start();
            if !rest.starts_with("\"\"") {
                found.push("format! without a literal template".to_owned());
            }
        }
    }
    found
}
fn guarded_chunks(p: &std::path::Path) -> Vec<String> {
    let text = std::fs::read_to_string(p).unwrap();
    if p.extension().unwrap() == "rs" {
        literals(&text)
    } else {
        vec![text]
    }
}
#[test]
fn product_sql_has_no_new_rewrite_or_subtransaction_operations() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut bootstrap, mut guarded, mut burn) = (0, 0, 0);
    for p in product_files(root) {
        if !matches!(p.extension().and_then(|s| s.to_str()), Some("rs" | "sql")) {
            continue;
        }
        let sql_module = p.ends_with("src/sql.rs") || p.to_string_lossy().contains("/src/sql/");
        for chunk in guarded_chunks(&p) {
            // C4a r7: the exception texts are marker-keyed entries of the statement registry. META042 C5a: the
            // legacy FULL rewrite exception is gone, so the FULL/CLUSTER ban has no exception anywhere.
            if chunk == BOOTSTRAP_TRUNCATE && p.ends_with("src/sql/registry.rs") {
                bootstrap += 1;
                continue;
            }
            // C4b/C5a: the guarded Rule V statements (design 3.2), each one fixed literal: TRUNCATE of the fourteen
            // mutable, holding and pair tables, and the REINDEX prefix of a slot.
            let rule_v = [
                "TRUNCATE relay.devices",
                "TRUNCATE relay.directions",
                "TRUNCATE relay.entitlements",
                "TRUNCATE relay.replay",
                "TRUNCATE relay.bootstrap_releases",
                "TRUNCATE relay_maint.h_devices",
                "TRUNCATE relay_maint.h_directions",
                "TRUNCATE relay_maint.h_entitlements",
                "TRUNCATE relay_maint.h_replay",
                "TRUNCATE relay_maint.h_bootstrap_releases",
                "TRUNCATE relay_maint.round_a",
                "TRUNCATE relay_maint.round_b",
                "TRUNCATE relay_maint.map_a",
                "TRUNCATE relay_maint.map_b",
                "REINDEX TABLE relay.custody_s",
            ];
            if rule_v.contains(&chunk.as_str()) && p.ends_with("src/sql/registry.rs") {
                guarded += 1;
                continue;
            }
            // C5b (C5B-D3): the burn procedure's call prefix, once, as the `Burn` exception's registered literal; and
            // the boundary's own exception fixtures (accepted and refused spellings) in its unit tests.
            if chunk == "CALL relay.relay_burn(" && p.ends_with("src/sql/registry.rs") {
                burn += 1;
                continue;
            }
            if (chunk == "CALL" || chunk.starts_with("CALL relay."))
                && p.ends_with("src/sql/tests.rs")
            {
                continue;
            }
            // The runtime lexer's own keyword table: single uppercase words, only in that file.
            if p.ends_with("src/sql/lexer.rs")
                && !chunk.is_empty()
                && chunk.bytes().all(|b| b.is_ascii_uppercase())
            {
                continue;
            }
            assert!(!forbidden(&tokens(&chunk)), "banned SQL in {}", p.display());
        }
        if p.extension().unwrap() == "rs" {
            let text = std::fs::read_to_string(&p).unwrap();
            let found = unchecked_assembly(&text, sql_module);
            assert!(
                found.is_empty(),
                "unchecked SQL assembly in {}: {found:?}",
                p.display()
            );
        }
    }
    assert!(
        bootstrap == 1,
        "the pool bootstrap TRUNCATE is allowed once"
    );
    assert!(burn == 1, "the burn CALL prefix is allowed once (C5B-D3)");
    assert!(
        guarded == 15,
        "the guarded TRUNCATE (fourteen fixed tables) and REINDEX prefix are allowed once each"
    );
}
#[test]
fn token_guard_recognizes_banned_operations() {
    for sql in [
        "CLUSTER x",
        "FULL",
        "VACUUM (FULL) x",
        "TRUNCATE x",
        "REINDEX x",
        "CREATE INDEX x ON y(z)",
        "ALTER TABLE x ALTER COLUMN y TYPE int",
        "CREATE TABLE x AS SELECT 1",
        "CREATE TABLE IF NOT EXISTS public.x AS SELECT 1",
        "CREATE UNLOGGED TABLE x AS SELECT 1",
        "SELECT value INTO x FROM y",
        "TRUNCATE",
        "CALL relay.relay_burn(1, 2)",
        "CALL x()",
        "SELECT 1; CALL x()",
        "SELECT INTO x",
        "COPY x TO STDOUT",
        "SAVEPOINT x",
        "ROLLBACK TO x",
        "EXCEPTION WHEN others THEN",
        "SELECT * FROM x FOR KEY SHARE",
    ] {
        assert!(forbidden(&tokens(sql)));
    }
    assert!(!forbidden(&tokens("VACUUM (FREEZE) x; -- CLUSTER x")));
    assert!(!forbidden(&tokens(
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.pg_class"
    )));
    assert!(forbidden(&tokens("TRUNCATE OFF")));
    assert!(forbidden(&tokens(BOOTSTRAP_TRUNCATE)));
}

#[test]
fn token_guard_reads_raw_escaped_literals_and_nested_comments() {
    let source = r###"// "CLUSTER x"
let sql = r#"SELECT 1; CLUSTER x"#;
let sql = "SELECT \"x\"; REINDEX x";
"###;
    let values = literals(source);
    assert!(values.len() == 2);
    assert!(values.iter().all(|s| forbidden(&tokens(s))));
    assert!(forbidden(&tokens(
        "CREATE /* nested /* comment */ end */ INDEX hidden ON x(y)"
    )));
}

#[test]
fn token_guard_refuses_options_split_across_literals() {
    let values = literals(r#"format!("VACUUM ({opts}) x"); let opts = "FULL";"#);
    assert!(values.iter().any(|s| forbidden(&tokens(s))));
}
#[test]
fn token_guard_scans_nested_source_directories() {
    let root = std::env::temp_dir().join(format!("sigrelay-sql-guard-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src/nested/deeper")).unwrap();
    let path = root.join("src/nested/deeper/operation.rs");
    std::fs::write(&path, r#"let sql = "FULL";"#).unwrap();
    let found = product_files(&root);
    assert!(found.contains(&path));
    assert!(found
        .iter()
        .any(|p| literals(&std::fs::read_to_string(p).unwrap())
            .iter()
            .any(|s| forbidden(&tokens(s)))));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn source_check_refuses_every_assembly_route_outside_the_builders() {
    // the independent reviewer's C4a r2 fixtures: none of these contains a banned literal, and each is refused.
    let cases = [
        // A nine-fragment compile-time run.
        r#"let q = concat!("C", "", "", "", "", "", "", "", "LUSTER relay.devices"); c.run(q)?;"#,
        // Identifiers in reverse source order, assembled by format!.
        r#"let suffix = "TER relay.devices"; let prefix = "CLUS"; let q = format!("{prefix}{suffix}"); c.batch_execute(&q)?;"#,
        // Non-adjacent `+` concatenation.
        r#"let a = "CLU"; let x = 1; let q = a.to_owned() + "S" + "TER relay.devices"; c.query(&q, &[])?;"#,
        // push_str, then a direct call.
        r#"let mut q = String::from("CLU"); q.push_str("STER x"); tx.execute(&q, &[])?;"#,
        // A leaked String smuggled into the typed API.
        r#"let q = format!("{p}{s}"); c.run(Box::leak(q.into_boxed_str()))?;"#,
        // Fully qualified calls.
        r#"postgres::Client::batch_execute(c, &q)?;"#,
        r#"<postgres::Transaction as GenericClient>::query_one(&mut tx, q.as_str(), &[])?;"#,
        // Another implementation of the checked statement trait.
        r#"impl crate::sql::Exec for Raw { }"#,
        r#"impl Exec for Raw { }"#,
        r#"let s = c.prepare(&q)?;"#,
    ];
    for case in cases {
        assert!(!unchecked_assembly(case, false).is_empty(), "{case}");
    }
    // Inside the builder module only literal templates may be formatted.
    assert!(!unchecked_assembly(r#"let t = "CLUS"; Sql(format!(t))"#, true).is_empty());
    assert!(unchecked_assembly(
        r#"Sql(format!("DROP TABLE relay.custody_w{window}"))"#,
        true
    )
    .is_empty());
    // The typed entry points pass the source check; comments and literals are not code.
    assert!(unchecked_assembly(
        r#"c.run("SELECT 1")?; // c.batch_execute(x)
        let s = "c.query(q)"; tx.rows(&sql::slot_table(1), &[])?;"#,
        false
    )
    .is_empty());
}
