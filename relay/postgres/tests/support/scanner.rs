//! Adapted from A0 r4 scan(): raw, hex, base64 phases, fragments, WAL deframing (across segments too).
//! Canaries stay in memory; output carries only counts and elapsed times.
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    io::Read,
    path::{Path, PathBuf},
};
pub fn random(n: usize) -> Vec<u8> {
    let mut v = vec![0; n];
    std::fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut v)
        .unwrap();
    v
}
fn files(root: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        let m = std::fs::symlink_metadata(&path).unwrap();
        assert!(!m.file_type().is_symlink(), "unscannable symlink");
        if m.is_dir() {
            files(&path, out);
        } else if m.is_file() {
            out.push(path);
        }
    }
}
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && memchr::memmem::find(haystack, needle).is_some()
}
pub fn patterns(token: &[u8]) -> Vec<Vec<u8>> {
    let hex: String = token.iter().map(|v| format!("{v:02x}")).collect();
    let mut p = vec![
        token.to_vec(),
        hex.as_bytes().to_vec(),
        hex.to_uppercase().into_bytes(),
        STANDARD.encode(token).into_bytes(),
    ];
    for offset in 0..3 {
        let b = &token[offset..];
        p.push(STANDARD.encode(&b[..b.len() / 3 * 3]).into_bytes());
    }
    if token.len() >= 32 {
        for offset in [0, 8, 16] {
            p.push(token[offset..offset + 16].to_vec());
        }
    }
    p
}
pub fn scan(folder: &Path, tokens: &[Vec<u8>]) -> Vec<usize> {
    scan_attempt(folder, tokens, false, 0)
}
/// [`scan`] of the server's write-ahead log only.
#[allow(dead_code, reason = "not every binary scans the log alone")]
pub fn scan_wal(folder: &Path, tokens: &[Vec<u8>]) -> Vec<usize> {
    scan_attempt(folder, tokens, true, 0)
}
/// The log segment written now. Later records never go to an older one, and without recycling an old one is deleted.
#[allow(dead_code, reason = "not every binary checks the log's age")]
pub fn log_now(sql: &mut postgres::Client) -> String {
    let query =
        "SELECT pg_walfile_name(pg_current_wal_insert_lsn()),current_setting('wal_recycle')";
    let row = sql.query_one(query, &[]).unwrap();
    assert_eq!(row.get::<_, String>(1), "off", "old segments are deleted");
    row.get(0)
}
/// Whether every log segment on disk is newer than `last`: nothing logged up to then is left, not even a short piece.
#[allow(dead_code, reason = "not every binary checks the log's age")]
pub fn log_is_newer(folder: &Path, last: &str) -> bool {
    let mut paths = vec![];
    files(&folder.join("data/pg_wal"), &mut paths);
    let names = paths.iter().filter_map(|p| p.file_name()?.to_str());
    let segments: Vec<&str> = names.filter(|n| n.len() == 24).collect();
    !segments.is_empty() && segments.iter().all(|n| *n > last)
}
/// The two ends of one log segment's deframed bytes, and its place: (timeline, number).
struct Segment {
    at: (u64, u64),
    head: Vec<u8>,
    tail: Vec<u8>,
}
impl Segment {
    /// `name` is the file's name, `size` its bytes on disk; `keep` bytes of each end are kept.
    fn new(name: &str, size: usize, raw: &[u8], keep: usize) -> Segment {
        let field = |i: usize| u64::from_str_radix(name.get(i..i + 8).unwrap(), 16).unwrap();
        let per_log = 0x1_0000_0000 / size.max(1) as u64;
        let keep = keep.min(raw.len());
        Segment {
            at: (field(0), field(8) * per_log + field(16)),
            head: raw[..keep].to_vec(),
            tail: raw[raw.len() - keep..].to_vec(),
        }
    }
}
/// How often a segment boundary cuts one of `patterns` in two. If both segments are there, the two parts must make the
/// whole. If one is missing, at least half of it (and 12 bytes) must lie right at the remaining segment's edge.
fn cut_at_boundaries(segments: &[Segment], patterns: &[Vec<u8>]) -> usize {
    let mut hits = 0;
    for (i, s) in segments.iter().enumerate() {
        let next = segments.get(i + 1);
        let next = next.filter(|n| n.at == (s.at.0, s.at.1 + 1));
        let first = i == 0 || segments[i - 1].at != (s.at.0, s.at.1.wrapping_sub(1));
        let (mut whole, mut lone) = (false, false);
        for p in patterns {
            let half = (p.len() / 2).max(12);
            for n in 1..p.len() {
                let (left, right) = p.split_at(n);
                let ends = s.tail.ends_with(left);
                whole |= ends && next.is_some_and(|b| b.head.starts_with(right));
                lone |= ends && next.is_none() && left.len() >= half;
                lone |= first && right.len() >= half && s.head.starts_with(right);
            }
        }
        hits += usize::from(whole) + usize::from(lone);
    }
    hits
}
fn scan_attempt(folder: &Path, tokens: &[Vec<u8>], wal: bool, attempt: u8) -> Vec<usize> {
    let mut paths = vec![];
    if wal {
        files(&folder.join("data/pg_wal"), &mut paths);
    } else {
        files(&folder.join("data"), &mut paths);
        paths.push(folder.join("server.log"));
    }
    let patterns: Vec<_> = tokens.iter().map(|t| patterns(t)).collect();
    let longest = patterns.iter().flatten().map(Vec::len).max().unwrap_or(0);
    let mut segments = vec![];
    let mut hits = vec![0; tokens.len()];
    for path in paths {
        // Concurrent unlink means rescan from a new inventory, not a zero result.
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && attempt < 3 => {
                return scan_attempt(folder, tokens, wal, attempt + 1);
            }
            Err(_) => panic!("unscannable engine file"),
        };
        assert!(
            bytes.len() <= 256 * 1024 * 1024,
            "scanner file cap exceeded"
        );
        let mut streams = vec![bytes];
        if path.parent().is_some_and(|p| p.ends_with("pg_wal"))
            && path.file_name().unwrap().len() == 24
        {
            let framed = &streams[0];
            let mut raw = vec![];
            for (i, page) in framed.chunks(8192).enumerate() {
                let header = if i == 0 { 40 } else { 24 };
                if page.len() > header {
                    raw.extend(&page[header..]);
                }
            }
            let name = path.file_name().unwrap().to_str().unwrap();
            segments.push(Segment::new(name, framed.len(), &raw, longest));
            streams.push(raw);
        }
        for (i, ps) in patterns.iter().enumerate() {
            if streams.iter().any(|s| ps.iter().any(|p| contains(s, p))) {
                hits[i] += 1;
            }
        }
    }
    // A record may start in one segment and continue in the next one.
    segments.sort_by_key(|s| s.at);
    for (i, ps) in patterns.iter().enumerate() {
        hits[i] += cut_at_boundaries(&segments, ps);
    }
    hits
}
