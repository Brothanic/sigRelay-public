//! A small SQL lexer and the banned-operation rules. Since C4a round 7 it is a **test-time gate** over the fixed,
//! reviewed statement texts (the registry, the exceptions and the rendered builder templates, see `sql::tests`); the
//! runtime boundary is the registry allowlist in `sql`. It follows PostgreSQL 18.6's scanner
//! (`src/backend/parser/scan.l`):
//! - whitespace is `[ \t\n\r\f\v]`; a `--` comment ends at LF or CR; `/* */` comments nest;
//! - keywords are compared case-insensitively; identifiers continue with letters, digits, `_` and `$`;
//! - single-quoted strings (and `E'…'` with backslash escapes), double-quoted identifiers and dollar-quoted strings
//!   (`$tag$ … $tag$`, closed only by the identical tag) are opaque values: their contents are never code;
//! - `$n` is a parameter; any other `$` (a malformed or unmatched delimiter) refuses;
//! - an unterminated comment, string, identifier or dollar string refuses the whole text.
//!
//! **Matching is position-free (META042-C4A-SOL-02 F2e).** After strings, quoted identifiers and comments are
//! removed, a banned word or word sequence counts wherever it appears as a bare token, never only at a statement's
//! start: no wrapper (`EXPLAIN`, a CTE, a rule, a prepared statement) can move an operation out of reach. The only
//! permitted occurrences are fixed adjacent-token shapes that PostgreSQL's grammar makes non-executable: the VACUUM
//! option `(… TRUNCATE ON|OFF …)`, the privilege `EXECUTE ON`, and `INSERT INTO`.
//!
//! Statement wrappers and procedural code are refused outright, not analysed: `EXPLAIN` (any options),
//! `CREATE … TABLE … AS`, `CREATE MATERIALIZED VIEW`, `SELECT … INTO`, a data-modifying statement inside parentheses
//! (a `WITH` query's `INSERT`/`UPDATE`/`DELETE`/`MERGE`), `CREATE [OR REPLACE] RULE`, a `DO` block,
//! `CREATE [OR REPLACE] FUNCTION/PROCEDURE`, any `LANGUAGE` clause, `CALL`, `PREPARE` and `EXECUTE`. The adapter's only
//! executable bodies are created by its exact `roles` exception (see `sql::check_exception`).

/// A lexical unit: an uppercased word (keyword or unquoted identifier), a statement separator, the punctuation the
/// rules look at, a quoted identifier, a string form whose meaning depends on session state or encoding (a finding
/// in itself), or anything else (operators, plain strings, dollar strings, parameters).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Tok {
    Word(String),
    Semi,
    Open,
    Close,
    Comma,
    Quoted,
    Flag(&'static str),
    Other,
}

/// An ordinary string with a backslash: its end depends on `standard_conforming_strings` (FRESH-C4A-02).
pub(crate) const BACKSLASH_STRING: &str = "backslash_string";
/// An `E''` string (backslash escapes).
pub(crate) const ESCAPE_STRING: &str = "escape_string";
/// A `U&''` string or `U&""` identifier (Unicode escapes can spell keywords and depend on the encoding).
pub(crate) const UNICODE_ESCAPE: &str = "unicode_escape";
/// A quoted identifier inside a utility statement's option list: PostgreSQL accepts `VACUUM ("full")` (FRESH-C4A-01).
pub(crate) const QUOTED_OPTION: &str = "quoted_option";
/// A change of a session, transaction or default setting (`SET`, `RESET`, `set_config`, `ALTER SYSTEM/DATABASE/ROLE`).
pub(crate) const SESSION_SETTING: &str = "session_setting";

/// `ident_start` (and the digits that start numbers, which are words here).
fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// `ident_cont`: identifiers continue with `$` too.
fn word_cont(b: u8) -> bool {
    word_byte(b) || b == b'$'
}

/// PostgreSQL's `space`.
fn space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0x0b)
}

/// The end of a quoted run starting at `i` (the opening quote), honouring doubled quotes and, when `backslash`,
/// backslash escapes. `None` when unterminated.
fn quoted_end(b: &[u8], i: usize, quote: u8, backslash: bool) -> Option<usize> {
    let mut j = i.checked_add(1)?;
    loop {
        let c = *b.get(j)?;
        if backslash && c == b'\\' {
            j = j.checked_add(2)?;
        } else if c == quote {
            if b.get(j.checked_add(1)?) == Some(&quote) {
                j = j.checked_add(2)?;
            } else {
                return j.checked_add(1);
            }
        } else {
            j = j.checked_add(1)?;
        }
    }
}

/// The length of a dollar-quote delimiter (`$$` or `$tag$`, `dolqdelim`) at `i`, if one starts there.
fn dollar_tag(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i.checked_add(1)?;
    if b.get(j).is_some_and(|c| c.is_ascii_digit()) {
        return None;
    }
    while b.get(j).is_some_and(|c| word_byte(*c)) {
        j = j.checked_add(1)?;
    }
    (b.get(j) == Some(&b'$')).then(|| j.saturating_sub(i).saturating_add(1))
}

/// The end of a dollar-quoted string whose opening delimiter is `b[i..i + len]`: just past the next occurrence of
/// the identical delimiter. `None` when it never closes.
fn dollar_end(b: &[u8], i: usize, len: usize) -> Option<usize> {
    let open = b.get(i..i.checked_add(len)?)?;
    let body = i.checked_add(len)?;
    let rest = b.get(body..)?;
    let at = rest.windows(len).position(|w| w == open)?;
    body.checked_add(at)?.checked_add(len)
}

fn skip_block_comment(b: &[u8], mut i: usize) -> Option<usize> {
    let mut depth = 0usize;
    loop {
        match (b.get(i), b.get(i.checked_add(1)?)) {
            (Some(b'/'), Some(b'*')) => {
                depth = depth.checked_add(1)?;
                i = i.checked_add(2)?;
            }
            (Some(b'*'), Some(b'/')) => {
                depth = depth.checked_sub(1)?;
                i = i.checked_add(2)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            (Some(_), _) => i = i.checked_add(1)?,
            (None, _) => return None,
        }
    }
}

/// The token starting at `i` (if any) and the index after it; `None` refuses the text.
fn step(b: &[u8], i: usize) -> Option<(Option<Tok>, usize)> {
    let c = *b.get(i)?;
    let next = b.get(i.checked_add(1)?).copied();
    Some(match c {
        b'-' if next == Some(b'-') => {
            let rest = b.get(i..)?;
            let end = rest
                .iter()
                .position(|v| *v == b'\n' || *v == b'\r')
                .unwrap_or(rest.len());
            (None, i.checked_add(end)?)
        }
        b'/' if next == Some(b'*') => (None, skip_block_comment(b, i)?),
        b'\'' => {
            let end = quoted_end(b, i, b'\'', false)?;
            let backslash = b.get(i..end)?.contains(&b'\\');
            let tok = if backslash {
                Tok::Flag(BACKSLASH_STRING)
            } else {
                Tok::Other
            };
            (Some(tok), end)
        }
        b'"' => (Some(Tok::Quoted), quoted_end(b, i, b'"', false)?),
        b'$' if next.is_some_and(|v| v.is_ascii_digit()) => {
            let mut j = i.checked_add(1)?;
            while b.get(j).is_some_and(|v| v.is_ascii_digit()) {
                j = j.checked_add(1)?;
            }
            (Some(Tok::Other), j)
        }
        b'$' => {
            let len = dollar_tag(b, i)?;
            (Some(Tok::Other), dollar_end(b, i, len)?)
        }
        b';' => (Some(Tok::Semi), i.checked_add(1)?),
        b'(' => (Some(Tok::Open), i.checked_add(1)?),
        b')' => (Some(Tok::Close), i.checked_add(1)?),
        b',' => (Some(Tok::Comma), i.checked_add(1)?),
        _ if word_byte(c) => {
            let after = i.checked_add(2).and_then(|j| b.get(j)).copied();
            if (c == b'e' || c == b'E') && next == Some(b'\'') {
                (
                    Some(Tok::Flag(ESCAPE_STRING)),
                    quoted_end(b, i.checked_add(1)?, b'\'', true)?,
                )
            } else if (c == b'u' || c == b'U')
                && next == Some(b'&')
                && matches!(after, Some(b'\'' | b'"'))
            {
                let quote = after?;
                (
                    Some(Tok::Flag(UNICODE_ESCAPE)),
                    quoted_end(b, i.checked_add(2)?, quote, false)?,
                )
            } else {
                let mut j = i;
                while b.get(j).is_some_and(|v| word_cont(*v)) {
                    j = j.checked_add(1)?;
                }
                let w = String::from_utf8_lossy(b.get(i..j)?).to_ascii_uppercase();
                (Some(Tok::Word(w)), j)
            }
        }
        _ if space(c) => (None, i.checked_add(1)?),
        _ => (Some(Tok::Other), i.checked_add(1)?),
    })
}

/// Lex `text`; `None` when anything is unterminated or a `$` is malformed.
pub(crate) fn lex(text: &str) -> Option<Vec<Tok>> {
    let b = text.as_bytes();
    let (mut i, mut out) = (0usize, Vec::new());
    while i < b.len() {
        let (tok, j) = step(b, i)?;
        out.extend(tok);
        i = j;
    }
    Some(out)
}

fn word(t: &[Tok], i: usize) -> Option<&str> {
    match t.get(i) {
        Some(Tok::Word(w)) => Some(w.as_str()),
        _ => None,
    }
}

/// Whether the words `seq` start at `i`.
fn at(t: &[Tok], i: usize, seq: &[&str]) -> bool {
    seq.iter()
        .enumerate()
        .all(|(k, w)| i.checked_add(k).and_then(|j| word(t, j)) == Some(*w))
}

/// The finding labels the three exceptions carry (shared with `sql::check_exception`).
pub(crate) const FULL: &str = "FULL";
pub(crate) const TRUNCATE: &str = "TRUNCATE";
pub(crate) const DO: &str = "do";
pub(crate) const CREATE_FUNCTION: &str = "create_function";
pub(crate) const LANGUAGE: &str = "language";

/// Banned wherever they appear as a bare word (the label is the word itself).
const SINGLE: [&str; 8] = [
    "CLUSTER",
    "REINDEX",
    "COPY",
    "SAVEPOINT",
    FULL,
    // Statement wrappers and procedural entry points (F2d, F2e).
    "EXPLAIN",
    "CALL",
    "PREPARE",
];

/// Banned wherever they appear as consecutive bare words: `(label, words)`.
const SEQUENCES: [(&str, &[&str]); 21] = [
    ("ROLLBACK", &["ROLLBACK", "TO"]),
    ("EXCEPTION", &["EXCEPTION", "WHEN"]),
    ("CREATE", &["CREATE", "INDEX"]),
    ("CREATE", &["CREATE", "UNIQUE", "INDEX"]),
    ("CREATE", &["CREATE", "DATABASE"]),
    ("REFRESH", &["REFRESH", "MATERIALIZED", "VIEW"]),
    ("FOR", &["FOR", "UPDATE"]),
    ("FOR", &["FOR", "SHARE"]),
    ("FOR", &["FOR", "KEY", "SHARE"]),
    ("FOR", &["FOR", "NO", "KEY", "UPDATE"]),
    ("SET", &["SET", "LOGGED"]),
    ("SET", &["SET", "UNLOGGED"]),
    ("SET", &["SET", "TABLESPACE"]),
    ("SET", &["SET", "ACCESS", "METHOD"]),
    (CREATE_FUNCTION, &["CREATE", "FUNCTION"]),
    (CREATE_FUNCTION, &["CREATE", "PROCEDURE"]),
    (CREATE_FUNCTION, &["CREATE", "OR", "REPLACE", "FUNCTION"]),
    (CREATE_FUNCTION, &["CREATE", "OR", "REPLACE", "PROCEDURE"]),
    (
        "create_materialized_view",
        &["CREATE", "MATERIALIZED", "VIEW"],
    ),
    ("create_rule", &["CREATE", "RULE"]),
    ("create_rule", &["CREATE", "OR", "REPLACE", "RULE"]),
];

/// The table-creating prefixes `CREATE [GLOBAL|LOCAL] [TEMP|TEMPORARY|UNLOGGED] TABLE`.
const CREATE_TABLE: [&[&str]; 8] = [
    &["CREATE", "TABLE"],
    &["CREATE", "UNLOGGED", "TABLE"],
    &["CREATE", "TEMP", "TABLE"],
    &["CREATE", "TEMPORARY", "TABLE"],
    &["CREATE", "GLOBAL", "TEMP", "TABLE"],
    &["CREATE", "GLOBAL", "TEMPORARY", "TABLE"],
    &["CREATE", "LOCAL", "TEMP", "TABLE"],
    &["CREATE", "LOCAL", "TEMPORARY", "TABLE"],
];

/// Data-modifying statements: refused directly inside parentheses (a `WITH` query's body).
const MODIFYING: [&str; 4] = ["INSERT", "UPDATE", "DELETE", "MERGE"];

/// `TRUNCATE` is permitted only as the VACUUM option shape `( TRUNCATE ON|OFF )` or `, TRUNCATE ON|OFF ,`: an
/// option-list delimiter, the word, a fixed boolean and another delimiter. That shape is never a TRUNCATE statement.
fn truncate_option(t: &[Tok], i: usize) -> bool {
    let before = i.checked_sub(1).and_then(|j| t.get(j));
    let value = i.checked_add(1).and_then(|j| word(t, j));
    let after = i.checked_add(2).and_then(|j| t.get(j));
    matches!(before, Some(Tok::Open | Tok::Comma))
        && matches!(value, Some("ON" | "OFF"))
        && matches!(after, Some(Tok::Comma | Tok::Close))
}

/// Utility statements whose parenthesized option list follows the keyword directly.
const OPTION_HEADS: [&str; 6] = [
    "VACUUM", "ANALYZE", "ANALYSE", "EXPLAIN", "CLUSTER", "REINDEX",
];
/// Statements and sequences that change session, transaction or default settings.
const SETTING_SEQUENCES: [&[&str]; 8] = [
    &["SET", "LOCAL"],
    &["SET", "SESSION"],
    &["ALTER", "SYSTEM"],
    &["ALTER", "DATABASE"],
    &["ALTER", "ROLE"],
    &["ALTER", "USER"],
    &["DISCARD"],
    &["LOAD"],
];

/// Quoted identifiers inside an option list that directly follows an `OPTION_HEADS` keyword.
fn quoted_options(t: &[Tok]) -> usize {
    let mut found = 0usize;
    let mut i = 0usize;
    while i < t.len() {
        let head = word(t, i).is_some_and(|w| OPTION_HEADS.contains(&w));
        let open = i.checked_add(1).and_then(|j| t.get(j)) == Some(&Tok::Open);
        if head && open {
            let mut depth = 0usize;
            let mut j = i.saturating_add(1);
            while let Some(tok) = t.get(j) {
                match tok {
                    Tok::Open => depth = depth.saturating_add(1),
                    Tok::Close => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            break;
                        }
                    }
                    Tok::Quoted => found = found.saturating_add(1),
                    _ => {}
                }
                j = j.saturating_add(1);
            }
            i = j;
        }
        i = i.saturating_add(1);
    }
    found
}

/// Every finding in one statement, wherever it sits in the statement's tokens.
fn statement_findings(t: &[Tok]) -> Vec<&'static str> {
    let mut out = Vec::new();
    let setting = matches!(word(t, 0), Some("SET" | "RESET"));
    out.extend(setting.then_some(SESSION_SETTING));
    out.extend(std::iter::repeat_n(QUOTED_OPTION, quoted_options(t)));
    for i in 0..t.len() {
        if let Some(Tok::Flag(f)) = t.get(i) {
            out.push(*f);
        }
        if word(t, i) == Some("SET_CONFIG") || SETTING_SEQUENCES.iter().any(|seq| at(t, i, seq)) {
            out.push(SESSION_SETTING);
        }
        let w = word(t, i);
        let previous = i.checked_sub(1).and_then(|j| t.get(j));
        let previous_word = i.checked_sub(1).and_then(|j| word(t, j));
        let next = i.checked_add(1).and_then(|j| word(t, j));
        if let Some(found) = SINGLE.iter().find(|s| w == Some(**s)) {
            out.push(*found);
        }
        if let Some((label, _)) = SEQUENCES.iter().find(|(_, seq)| at(t, i, seq)) {
            out.push(*label);
        }
        match w {
            Some("TRUNCATE") if !truncate_option(t, i) => out.push(TRUNCATE),
            Some("LANGUAGE") => out.push(LANGUAGE),
            Some("DO") => out.push(DO),
            // `GRANT/REVOKE EXECUTE ON …` is a privilege; any other EXECUTE runs a prepared statement or a function.
            Some("EXECUTE") if next != Some("ON") => out.push("execute"),
            // Only `INSERT INTO`; `SELECT … INTO` creates a table.
            Some("INTO") if previous_word != Some("INSERT") => out.push("INTO"),
            Some(m) if MODIFYING.contains(&m) && previous == Some(&Tok::Open) => {
                out.push("with_modifying")
            }
            _ => {}
        }
    }
    // Statement-scoped pairs, in either order and at any position.
    let has = |w: &str| t.iter().any(|x| matches!(x, Tok::Word(v) if v == w));
    let anywhere = |seq: &[&str]| (0..t.len()).any(|i| at(t, i, seq));
    if CREATE_TABLE.iter().any(|seq| anywhere(seq)) && has("AS") {
        out.push("create_table_as");
    }
    if anywhere(&["ALTER", "TABLE"]) && has("TYPE") {
        out.push("alter_table_type");
    }
    out
}

/// Every finding in `text`, statement by statement; `None` when the text cannot be lexed (unterminated input or a
/// malformed `$`).
pub(crate) fn findings(text: &str) -> Option<Vec<&'static str>> {
    let tokens = lex(text)?;
    Some(
        tokens
            .split(|t| *t == Tok::Semi)
            .flat_map(statement_findings)
            .collect(),
    )
}

/// The first finding in `text`, or `"unterminated"` when the text cannot be lexed.
pub(crate) fn banned(text: &str) -> Option<&'static str> {
    match findings(text) {
        None => Some("unterminated"),
        Some(all) => all.first().copied(),
    }
}
