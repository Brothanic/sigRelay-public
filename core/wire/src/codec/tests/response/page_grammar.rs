//! RECV unit 2 · independently authored malformed-page fixtures (E19, E20; WIRE-DR-02..05).
//! Each case keeps a structurally valid prefix and changes one thing in a later
//! entry, so a decoder that validated only a prefix would accept it.
use super::*;

const FETCH: u16 = 0x9103;
const SUBSCRIBE: u16 = 0x9104;
const GATED: [u16; 3] = [0x9109, 0x9110, 0x9113];

fn meta(seq: u64, ordinal: Option<u64>) -> Vec<u8> {
    let mut s = SelectedWireProfile::TUPLE.to_vec();
    s.extend(seq.to_be_bytes());
    match ordinal {
        Some(value) => {
            s.extend(2u16.to_be_bytes());
            s.extend(value.to_be_bytes());
        }
        None => s.extend(1u16.to_be_bytes()),
    }
    s.extend(2u64.to_be_bytes());
    frame(Kind::SequencedEntry, &s)
}
fn header(first_seq: u64, count: u16, more: bool) -> Vec<u8> {
    let mut h = SelectedWireProfile::TUPLE.to_vec();
    h.extend([1; 32]);
    h.extend(first_seq.to_be_bytes());
    h.extend(count.to_be_bytes());
    h.extend(if more { 2u16 } else { 1u16 }.to_be_bytes());
    frame(Kind::PageHeader, &h)
}
/// The BOOTSTRAP marker vector at `seq` (A.4 body: Tup, context, seq at object offset 56).
fn marker(seq: u64) -> Vec<u8> {
    let mut m = fixture("release_marker");
    m[56..64].copy_from_slice(&seq.to_be_bytes());
    m
}
fn item() -> Vec<u8> {
    fixture("bootstrap_release")
}
fn envelope() -> Vec<u8> {
    fixture("envelope_256")
}
/// Envelope at seq 1, then marker and companion at seq 2: the legal prefix.
fn mixed() -> Vec<Vec<u8>> {
    vec![
        header(1, 2, false),
        meta(1, Some(1)),
        envelope(),
        meta(2, None),
        marker(2),
        item(),
    ]
}
fn page_for(entries: &[Vec<u8>], op: u16) -> Result<(), crate::Error> {
    let b = boundary();
    let bytes = container(Kind::RelayResponse, entries);
    let object = Object::decode(&bytes, b)?;
    object.validate_response_for(op, b)?;
    object.fetch_page(op).map(|_| ())
}
fn rejected(entries: &[Vec<u8>]) -> bool {
    [FETCH, SUBSCRIBE]
        .iter()
        .all(|op| page_for(entries, *op).is_err())
}

#[test]
fn legal_prefix_is_the_positive_control() {
    assert!(page_for(&mixed(), FETCH).is_ok());
    assert!(page_for(&mixed(), SUBSCRIBE).is_ok());
}

#[test]
fn marker_companion_must_be_present_single_and_matching() {
    // Absent companion: the marker ends the page.
    let mut absent = mixed();
    absent.pop();
    assert!(rejected(&absent));
    // Companion of the wrong object type.
    let mut wrong_type = mixed();
    *wrong_type.last_mut().unwrap() = envelope();
    assert!(rejected(&wrong_type));
    // A second companion after the first.
    let mut extra = mixed();
    extra.push(item());
    assert!(rejected(&extra));
    // A SLOT marker cannot be released by a BOOTSTRAP item (wrong item subtype).
    let mut subtype = mixed();
    subtype[4][64..66].copy_from_slice(&0x9011u16.to_be_bytes());
    assert!(rejected(&subtype));
    // RESERVE needs a ReserveRelease, whose codec is gated: a ReleaseItem cannot stand in.
    let mut reserve = mixed();
    reserve[4][64..66].copy_from_slice(&0x9013u16.to_be_bytes());
    assert!(rejected(&reserve));
    // The marker's own seq disagrees with its pair's metadata.
    let mut seq = mixed();
    seq[4] = marker(3);
    assert!(rejected(&seq));
}

#[test]
fn a_release_item_never_takes_a_position_of_its_own() {
    let mut free = mixed();
    free.remove(4); // metadata at seq 2 now precedes the ReleaseItem directly.
    assert!(rejected(&free));
    // Nor may a companion follow an envelope.
    let mut after_envelope = vec![header(1, 1, false), meta(1, Some(1)), envelope(), item()];
    assert!(rejected(&after_envelope));
    after_envelope.pop();
    assert!(page_for(&after_envelope, FETCH).is_ok());
}

#[test]
fn malformed_last_object_count_and_trailing_entries_reject_the_page() {
    // Truncated final companion (its length prefix stays consistent).
    let mut truncated = mixed();
    truncated.last_mut().unwrap().pop();
    assert!(rejected(&truncated));
    // Truncated final envelope.
    let mut last_envelope = vec![
        header(1, 2, false),
        meta(1, Some(1)),
        envelope(),
        meta(2, Some(2)),
        envelope(),
    ];
    assert!(page_for(&last_envelope, FETCH).is_ok());
    last_envelope.last_mut().unwrap().pop();
    assert!(rejected(&last_envelope));
    // Declared counts that disagree with the pairs.
    for count in [1u16, 3] {
        let mut wrong = mixed();
        wrong[0] = header(1, count, false);
        assert!(rejected(&wrong), "declared {count}");
    }
    // First pair's seq differs from first_seq.
    let mut first = mixed();
    first[0] = header(2, 2, false);
    assert!(rejected(&first));
    // A trailing metadata entry, and a trailing envelope.
    for tail in [meta(3, Some(2)), envelope()] {
        let mut trailing = mixed();
        trailing.push(tail);
        assert!(rejected(&trailing));
    }
    // Non-increasing sequence numbers.
    let repeated = vec![
        header(1, 2, false),
        meta(1, Some(1)),
        envelope(),
        meta(1, Some(2)),
        envelope(),
    ];
    assert!(rejected(&repeated));
}

#[test]
fn ordinal_encoding_is_page_grammar_but_its_value_is_disposition() {
    // Missing envelope ordinal, and a present marker ordinal.
    let mut missing = mixed();
    missing[1] = meta(1, None);
    assert!(rejected(&missing));
    let mut present = mixed();
    present[3] = meta(2, Some(2));
    assert!(rejected(&present));
    // Option tag other than 1 (absent) or 2 (present), at the envelope and the marker.
    for (index, tag) in [(1usize, 0u16), (1, 3), (3, 0), (3, 3)] {
        let mut bad = mixed();
        bad[index][32..34].copy_from_slice(&tag.to_be_bytes());
        assert!(rejected(&bad), "entry {index} tag {tag}");
    }
    // A present ordinal of the wrong width: four octets where eight belong.
    let mut narrow = mixed();
    let mut s = SelectedWireProfile::TUPLE.to_vec();
    s.extend(1u64.to_be_bytes());
    s.extend(2u16.to_be_bytes());
    s.extend(1u32.to_be_bytes());
    s.extend(2u64.to_be_bytes());
    narrow[1] = frame(Kind::SequencedEntry, &s);
    assert!(rejected(&narrow));
    // Present zero, repeat and decrease stay visible for ordered disposition (F04).
    for ordinals in [[0u64, 1], [1, 1], [2, 1], [1, 0]] {
        let entries = vec![
            header(1, 2, false),
            meta(1, Some(ordinals[0])),
            envelope(),
            meta(2, Some(ordinals[1])),
            envelope(),
        ];
        let bytes = container(Kind::RelayResponse, &entries);
        let object = Object::decode(&bytes, boundary()).unwrap();
        let page = object.fetch_page(FETCH).unwrap();
        let seen: Vec<_> = page.positions().map(|p| p.unwrap().ordinal).collect();
        assert_eq!(seen, [Some(ordinals[0]), Some(ordinals[1])]);
    }
}

#[test]
fn empty_pages_are_fetch_answers_and_never_pushes() {
    for more in [false, true] {
        let empty = vec![header(0, 0, more)];
        let page = {
            let bytes = container(Kind::RelayResponse, &empty);
            let object = Object::decode(&bytes, boundary()).unwrap();
            object.validate_response_for(FETCH, boundary()).unwrap();
            let page = object.fetch_page(FETCH).unwrap();
            (page.count(), page.first_seq(), page.last_seq(), page.more())
        };
        assert_eq!(page, (0, None, None, more));
        assert!(page_for(&empty, SUBSCRIBE).is_err());
        for op in GATED {
            assert!(page_for(&empty, op).is_err(), "gated {op:x}");
        }
    }
    // An empty page has first_seq zero, and a zero first_seq has no pairs.
    assert!(rejected(&[header(1, 0, false)]));
    assert!(rejected(&[
        header(0, 1, false),
        meta(1, Some(1)),
        envelope()
    ]));
    // A success without a PageHeader is not a page.
    assert!(rejected(&[]));
}

#[test]
fn gated_channels_refuse_the_established_message_grammar() {
    for op in GATED {
        assert!(page_for(&mixed(), op).is_err(), "gated {op:x}");
        let bytes = container(Kind::RelayResponse, &mixed());
        let object = Object::decode(&bytes, boundary()).unwrap();
        assert!(object.validate_response_for(op, boundary()).is_err());
    }
}

fn sized_page(counts: &[(usize, &str)]) -> Vec<Vec<u8>> {
    let total: usize = counts.iter().map(|(n, _)| n).sum();
    let mut entries = vec![header(1, u16::try_from(total).unwrap(), false)];
    let mut seq = 0u64;
    for &(n, name) in counts {
        for _ in 0..n {
            seq += 1;
            entries.push(meta(seq, Some(seq)));
            entries.push(fixture(name));
        }
    }
    entries
}

#[test]
fn byte_cap_counts_companions_and_the_predicate_is_exact() {
    // No legal envelope/BOOTSTRAP geometry totals exactly 1 MiB, so the
    // equality and +1 bounds are pinned on the pure predicate.
    assert!(crate::codec::relay::page_fits(MAX_FETCH_BYTES));
    assert!(!crate::codec::relay::page_fits(MAX_FETCH_BYTES + 1));
    // 56 x 16384 + 4 x 8192 + 1024 + 256 buckets: 62 positions, 16 octets under.
    let under = sized_page(&[
        (56, "envelope_16384"),
        (4, "envelope_8192"),
        (1, "envelope_1024"),
        (1, "envelope_256"),
    ]);
    let bytes = container(Kind::RelayResponse, &under);
    assert_eq!(bytes.len(), MAX_FETCH_BYTES - 16);
    assert!(page_for(&under, FETCH).is_ok());
    // 55 x 16384 + 5 x 8192 + 4096 + 2 x 1024 + 256: 64 positions, 36 octets over.
    let over = sized_page(&[
        (55, "envelope_16384"),
        (5, "envelope_8192"),
        (1, "envelope_4096"),
        (2, "envelope_1024"),
        (1, "envelope_256"),
    ]);
    let bytes = container(Kind::RelayResponse, &over);
    assert_eq!(bytes.len(), MAX_FETCH_BYTES + 36);
    assert!(rejected(&over));
}

/// RU2-SOL-03: only the companion's own bytes decide. The page has room for one more
/// marker and its metadata, but not for the companion; without the two small
/// envelopes it has room for all three.
#[test]
fn companion_bytes_alone_take_a_page_over_the_cap() {
    let with_marker = |counts: &[(usize, &str)], companion: bool| {
        let mut entries = sized_page(counts);
        let seq = u64::try_from(entries.len() / 2 + 1).unwrap();
        entries[0] = header(1, u16::try_from(seq).unwrap(), false);
        entries.extend([meta(seq, None), marker(seq)]);
        if companion {
            entries.push(item());
        }
        entries
    };
    let size = |entries: &[Vec<u8>]| container(Kind::RelayResponse, entries).len();
    let roomy = [(58, "envelope_16384")];
    let tight = [(58, "envelope_16384"), (2, "envelope_256")];
    // The unmodified pages are accepted.
    assert!(page_for(&sized_page(&roomy), FETCH).is_ok());
    assert!(page_for(&sized_page(&tight), FETCH).is_ok());
    // Metadata (4 + 42) and marker (4 + 132) fit on the tight page with room to spare ...
    let without = size(&with_marker(&tight, false));
    assert_eq!(without, size(&sized_page(&tight)) + 182);
    assert!(without <= MAX_FETCH_BYTES);
    // ... and the companion (4 + 4,949) is all that takes it over.
    let full = with_marker(&tight, true);
    assert_eq!(size(&full), without + 4 + item().len());
    assert!(size(&full) > MAX_FETCH_BYTES);
    assert!(rejected(&full));
    // The same marker and companion on the roomier page are accepted.
    let fits = with_marker(&roomy, true);
    assert!(size(&fits) <= MAX_FETCH_BYTES);
    assert!(page_for(&fits, FETCH).is_ok());
}

#[test]
fn position_cap_counts_a_marker_and_its_companion_once() {
    let mut entries = vec![header(1, 64, false)];
    for seq in 1..=64u64 {
        entries.extend([meta(seq, None), marker(seq), item()]);
    }
    assert_eq!(entries.len(), 193);
    assert!(page_for(&entries, SUBSCRIBE).is_ok());
    // 65 positions: the header cannot declare them, and 64 cannot hold them.
    entries.extend([meta(65, None), marker(65), item()]);
    assert!(rejected(&entries));
    entries[0] = header(1, 65, false);
    assert!(rejected(&entries));
}
