#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
use super::*;
use sigrelay_wire::codec::MAX_CONTAINER;

#[test]
fn container_body_keeps_its_initial_allocation() {
    let proof = [7; 3625];
    let other = [8; 1024];
    for entries in [&[][..], &[&proof[..]][..], &[&proof[..], &other[..]][..]] {
        let mut body = container_body_buffer(entries).unwrap();
        let allocation = (body.as_ptr(), body.capacity());
        encode_container_body(&mut body, [1; 32], Operation::Login as u16, entries).unwrap();
        let expected_len = 76 + entries.iter().map(|entry| 4 + entry.len()).sum::<usize>();
        assert_eq!(body.len(), expected_len);
        assert!(allocation == (body.as_ptr(), body.capacity()));
    }
}

#[test]
fn response_keeps_id_and_operation_binding_with_shared_a3_checks() {
    let mut body = P::TUPLE.to_vec();
    body.extend(0x9601u16.to_be_bytes());
    body.extend([2; 32]);
    let reference = object(Kind::Ref, &body).unwrap();
    let bytes = container(
        Kind::RelayRequest,
        [1; 32],
        Operation::HighWater as u16,
        &[&reference],
    )
    .unwrap();
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    let failure = container(Kind::RelayResponse, request.id, 0x9204, &[]).unwrap();
    assert!(Response::decode(&request, failure.clone()).is_ok());
    let mut wrong_id = failure.clone();
    wrong_id[56] ^= 1;
    assert!(Response::decode(&request, wrong_id).is_err());
    for status in [0x9201u16, 0x9202, 0x9205] {
        let mut wrong_status = failure.clone();
        wrong_status[88..90].copy_from_slice(&status.to_be_bytes());
        assert!(Response::decode(&request, wrong_status).is_err());
    }
    let wrong_shape = container(Kind::RelayResponse, request.id, 0x9200, &[]).unwrap();
    assert!(Response::decode(&request, wrong_shape).is_err());
}

/// D4-opus-01: a container `TRY_LATER` (refused before processing, V2-RELAY-022) is a valid answer
/// that carries no entries, and is what a storage outage maps to.
#[test]
fn try_later_is_a_valid_refusal_and_the_outage_status() {
    let mut body = P::TUPLE.to_vec();
    body.extend(0x9601u16.to_be_bytes());
    body.extend([2; 32]);
    let reference = object(Kind::Ref, &body).unwrap();
    let op = Operation::HighWater as u16;
    let bytes = container(Kind::RelayRequest, [1; 32], op, &[&reference]).unwrap();
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    let later = container(Kind::RelayResponse, request.id, 0x9203, &[]).unwrap();
    assert!(Response::decode(&request, later).is_ok());
    // The codec itself refuses a TRY_LATER that carries entries.
    assert!(container(Kind::RelayResponse, request.id, 0x9203, &[&reference]).is_err());
    assert_eq!(storage::refusal(Error::Rejected), Ok(0x9204));
    assert_eq!(storage::refusal(Error::Disconnected), Ok(0x9203));
    assert_eq!(storage::refusal(Error::Backpressure), Ok(0x9203));
    assert_eq!(
        storage::refusal(storage::NO_ANSWER),
        Err(storage::NO_ANSWER)
    );
}

/// D4-opus-07: the request framing bounds and refusals of `http`, as a table: each case is the
/// header lines after the start line, CRLF-terminated, and the expected Content-Length.
#[test]
fn request_framing_bounds_and_refusals() {
    const START: &str = "POST /srbe HTTP/1.1\r\n";
    let block = |lines: &[&str]| {
        let mut text = START.to_owned();
        for line in lines {
            text.push_str(line);
            text.push_str("\r\n");
        }
        text + "\r\n"
    };
    let parse = |text: &str| http::headers(&mut std::io::Cursor::new(text.as_bytes()), START);
    let max = format!("Content-Length: {MAX_CONTAINER}");
    let above = format!("Content-Length: {}", MAX_CONTAINER + 1);
    let host = "Host: localhost";
    // The longest accepted line is 1,024 bytes with its CRLF; 2,048 bytes of headers in total.
    let exact = format!("{host}{}", "a".repeat(1024 - host.len() - 2));
    let long = format!("{exact}a");
    let filler = format!("{host}{}", "x".repeat(900));
    let f = filler.as_str();
    let srbe = "Content-Type: application/srbe";
    let refused: [&[&str]; 17] = [
        &[above.as_str()],
        // Not 1*DIGIT (RFC 9110 8.6), including a leading '+'.
        &["Content-Length: +12"],
        &["Content-Length: -1"],
        &["Content-Length: 1 2"],
        &["Content-Length: 0x10"],
        &["Content-Length: "],
        &["Content-Length: 1\n"],
        // Missing and duplicate Content-Length.
        &[host],
        &["Content-Length: 1", "Content-Length: 1"],
        // Unknown, lower-case and Transfer-Encoding headers.
        &["Content-Length: 1", "Accept: */*"],
        &["content-length: 1"],
        &["Transfer-Encoding: chunked"],
        &["Content-Length: 1", "Transfer-Encoding: chunked"],
        &["Content-Length: 1", "Host: other"],
        // A 1,025-byte line, and headers above 2,048 bytes.
        &[long.as_str(), "Content-Length: 1"],
        &[f, f, f, "Content-Length: 1"],
        &[srbe, f, f, f],
    ];
    for lines in refused {
        assert_eq!(parse(&block(lines)), Err(Error::Rejected), "{lines:?}");
    }
    assert_eq!(parse(&block(&["Content-Length: 12"])), Ok(12));
    assert_eq!(parse(&block(&["Content-Length:  12 "])), Ok(12));
    assert_eq!(parse(&block(&[host, srbe, "Content-Length: 0"])), Ok(0));
    assert_eq!(parse(&block(&[max.as_str()])), Ok(MAX_CONTAINER));
    assert_eq!(parse(&block(&[exact.as_str(), "Content-Length: 3"])), Ok(3));
    // Another start line; a header block cut short is a disconnect, not a refusal.
    let stream = "POST /stream HTTP/1.1\r\nContent-Length: 1\r\n\r\n";
    assert_eq!(parse(stream), Err(Error::Rejected));
    let cut = block(&["Content-Length: 1"]);
    assert_eq!(parse(cut.get(..40).unwrap()), Err(Error::Disconnected));
    // The body is read exactly; a short body is a disconnect; a size above the maximum is refused.
    let body = http::read_body(&mut &b"abcdef"[..], 3);
    assert_eq!(body, Ok(b"abc".to_vec()));
    let short = http::read_body(&mut &b"ab"[..], 3);
    assert_eq!(short, Err(Error::Disconnected));
    let big = http::read_body(&mut &b""[..], MAX_CONTAINER + 1);
    assert_eq!(big, Err(Error::Rejected));
}

mod push {
    //! RECV unit 2 (independent review finding 1-2): a stream producer classifies each selection
    //! before any SUBSCRIBE response exists, and resumes above the validated last
    //! sequence, a terminal marker's included.
    use super::*;
    use sigrelay_wire::codec::{Boundary, Core};

    fn vector(name: &str) -> Vec<u8> {
        let rows = include_str!("../../../test-vectors/codecs/objects.tsv");
        let hex = rows
            .lines()
            .find_map(|line| {
                let c: Vec<_> = line.split('\t').collect();
                (c[0] == name && c[1] == P::NAME && c[2] == "ACCEPT").then_some(c[3])
            })
            .unwrap();
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(hex.get(i..i + 2).unwrap(), 16).unwrap())
            .collect()
    }
    fn header(first_seq: u64, count: u16, more: bool) -> Vec<u8> {
        let mut h = P::TUPLE.to_vec();
        h.extend([4; 32]);
        h.extend(first_seq.to_be_bytes());
        h.extend(count.to_be_bytes());
        h.extend(if more { 2u16 } else { 1u16 }.to_be_bytes());
        object(Kind::PageHeader, &h).unwrap()
    }
    fn meta(seq: u64, ordinal: Option<u64>) -> Vec<u8> {
        let mut body = P::TUPLE.to_vec();
        body.extend(seq.to_be_bytes());
        match ordinal {
            Some(value) => {
                body.extend(2u16.to_be_bytes());
                body.extend(value.to_be_bytes());
            }
            None => body.extend(1u16.to_be_bytes()),
        }
        body.extend(2u64.to_be_bytes());
        let b = Boundary {
            next_entry_is_envelope: ordinal.is_some(),
            ..boundary()
        };
        let core = Core::decode(Kind::SequencedEntry, &body, b).unwrap();
        let mut out = vec![0; body.len() + 16];
        core.encode_into(&mut out).unwrap();
        out
    }
    fn request(op: Operation) -> Vec<u8> {
        request_for(op, 0, 64)
    }
    fn request_for(op: Operation, after: u64, limit: u16) -> Vec<u8> {
        let mut f = P::TUPLE.to_vec();
        f.extend([4; 32]);
        f.extend(after.to_be_bytes());
        f.extend(limit.to_be_bytes());
        f.extend(0u32.to_be_bytes());
        let fetch = object(Kind::Fetch, &f).unwrap();
        container(Kind::RelayRequest, [3; 32], op as u16, &[&fetch]).unwrap()
    }
    fn answer(id: [u8; 32], status: u16, entries: &[Vec<u8>]) -> Vec<u8> {
        let refs: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
        container(Kind::RelayResponse, id, status, &refs).unwrap()
    }

    #[test]
    fn idle_selection_is_classified_before_any_subscribe_response() {
        let bytes = request(Operation::Subscribe);
        let r = Request::decode(MESSAGES, &bytes).unwrap();
        for more in [false, true] {
            let empty = answer(r.id, 0x9200, &[header(0, 0, more)]);
            // The SUBSCRIBE decoder refuses the empty push itself ...
            assert_eq!(
                Response::decode(&r, empty.clone()).err(),
                Some(Error::Rejected)
            );
            // ... so the producer sees an idle selection, keeping `more` for its drain.
            assert!(matches!(Push::decode(&r, empty), Ok(Push::Idle { more: m }) if m == more));
        }
    }

    #[test]
    fn a_push_ending_in_a_marker_resumes_above_the_marker() {
        let bytes = request(Operation::Subscribe);
        let r = Request::decode(MESSAGES, &bytes).unwrap();
        let mut marker = vector("release_marker");
        marker[56..64].copy_from_slice(&2u64.to_be_bytes());
        let entries = [
            header(1, 2, true),
            meta(1, Some(1)),
            vector("envelope_256"),
            meta(2, None),
            marker,
            vector("bootstrap_release"),
        ];
        let page = answer(r.id, 0x9200, &entries);
        match Push::decode(&r, page.clone()).unwrap() {
            Push::Page {
                response,
                last_seq,
                more,
            } => {
                // Not the companion's offset 24 (its direction context), not the envelope's seq.
                assert_eq!((last_seq, more), (2, true));
                assert!(response.as_bytes() == page.as_slice());
            }
            _ => panic!("expected a push"),
        }
        // Without its companion the selection is malformed: the producer cannot even form
        // the container, so it is neither a push nor an idle read.
        let refs: Vec<&[u8]> = entries[..5].iter().map(Vec::as_slice).collect();
        assert_eq!(
            container(Kind::RelayResponse, r.id, 0x9200, &refs).err(),
            Some(Error::Rejected)
        );
        // And bytes carrying such a page, framed by hand, are refused by the decoder.
        let mut cut = page.clone();
        let companion = entries[5].len() + 4;
        cut.truncate(page.len() - companion);
        let len = u32::try_from(cut.len() - 16).unwrap();
        cut[12..16].copy_from_slice(&len.to_be_bytes());
        cut[90..92].copy_from_slice(&5u16.to_be_bytes());
        assert_eq!(Push::decode(&r, cut).err(), Some(Error::Rejected));
    }

    /// RU2-SOL-02: a well-formed selection for another queue (an idle one too), at or
    /// below the exclusive bound, or above the maximum answers some other request.
    #[test]
    fn selection_is_bound_to_queue_lower_bound_and_maximum() {
        let envelope = |seq| [meta(seq, Some(seq)), vector("envelope_256")];
        let page = |first: u64, count: u64| {
            let mut entries = vec![header(first, u16::try_from(count).unwrap(), false)];
            entries.extend((first..first + count).flat_map(envelope));
            entries
        };
        let classify = |after: u64, limit: u16, entries: &[Vec<u8>]| {
            let bytes = request_for(Operation::Subscribe, after, limit);
            let r = Request::decode(MESSAGES, &bytes).unwrap();
            Push::decode(&r, answer(r.id, 0x9200, entries))
        };
        assert!(matches!(
            classify(1, 2, &page(2, 2)),
            Ok(Push::Page { last_seq: 3, .. })
        ));
        // The first sequence equals the bound, or lies below it.
        for after in [2, 3] {
            assert_eq!(classify(after, 2, &page(2, 2)).err(), Some(Error::Rejected));
        }
        // One position more than max_entries.
        assert_eq!(classify(1, 1, &page(2, 2)).err(), Some(Error::Rejected));
        // Another queue (PageHeader object offset 24), with and without entries.
        for mut entries in [page(2, 2), vec![header(0, 0, false)]] {
            entries[0][24..56].fill(5);
            assert_eq!(classify(1, 2, &entries).err(), Some(Error::Rejected));
        }
    }

    /// RU2-SOL-01: the step every producer takes. The scripted storage holds a marker at
    /// 2 and an envelope at 3, and serves one position strictly above the bound it is
    /// asked for, so it would repeat the marker if the bound had not moved past it.
    #[test]
    fn the_selection_after_a_terminal_marker_starts_strictly_above_it() {
        let mut marker = vector("release_marker");
        marker[56..64].copy_from_slice(&2u64.to_be_bytes());
        let at_marker = [
            header(2, 1, true),
            meta(2, None),
            marker,
            vector("bootstrap_release"),
        ];
        let at_envelope = [
            header(3, 1, false),
            meta(3, Some(2)),
            vector("envelope_256"),
        ];
        let mut subscription = request_for(Operation::Subscribe, 1, 1);
        let before = subscription.clone();
        let mut asked = Vec::new();
        let mut step = || {
            Push::select(&mut subscription, |r| {
                let after = storage::bounds(r)?.after;
                asked.push(after);
                Ok(match after {
                    0 | 1 => answer(r.id, 0x9200, &at_marker),
                    2 => answer(r.id, 0x9200, &at_envelope),
                    3 => answer(r.id, 0x9200, &[header(0, 0, false)]),
                    _ => answer(r.id, 0x9204, &[]),
                })
            })
            .unwrap()
        };
        match step() {
            Push::Page {
                response, last_seq, ..
            } => {
                assert_eq!(last_seq, 2);
                // The marker's exact companion bytes end the page.
                assert!(response.as_bytes().ends_with(&vector("bootstrap_release")));
            }
            _ => panic!("expected the marker push"),
        }
        assert!(matches!(step(), Push::Page { last_seq: 3, .. }));
        // An idle selection leaves the bound where the last page put it.
        assert!(matches!(step(), Push::Idle { more: false }));
        assert!(matches!(step(), Push::Idle { more: false }));
        assert_eq!(asked, [1, 2, 3, 3]);
        // Only from_seq moved: the request ID, queue and maximum are the original ones.
        assert_eq!(subscription[..152], before[..152]);
        assert_eq!(subscription[152..160], 3u64.to_be_bytes());
        assert_eq!(subscription[160..], before[160..]);
    }

    /// RU2-DELTA-SOL-01: the step refuses any other operation before it calls the
    /// responder, so a CURSOR can never reach storage through it.
    #[test]
    fn select_refuses_another_operation_before_calling_the_responder() {
        let mut body = P::TUPLE.to_vec();
        body.extend([4; 32]);
        body.extend(2u64.to_be_bytes());
        body.extend(2u64.to_be_bytes());
        let entry = object(Kind::Cursor, &body).unwrap();
        let cursor = container(
            Kind::RelayRequest,
            [3; 32],
            Operation::Cursor as u16,
            &[&entry],
        )
        .unwrap();
        for original in [cursor, request(Operation::Fetch)] {
            assert!(Request::decode(MESSAGES, &original).is_ok());
            let mut bytes = original.clone();
            let mut calls = 0;
            let result = Push::select(&mut bytes, |r| {
                calls += 1;
                Ok(answer(r.id, 0x9204, &[]))
            });
            assert_eq!(result.err(), Some(Error::Rejected));
            assert_eq!(calls, 0);
            assert!(bytes == original);
        }
    }

    #[test]
    fn refusal_ends_the_stream_and_bindings_are_checked() {
        let bytes = request(Operation::Subscribe);
        let r = Request::decode(MESSAGES, &bytes).unwrap();
        let refusal = answer(r.id, 0x9204, &[]);
        assert!(matches!(Push::decode(&r, refusal), Ok(Push::End(_))));
        let other = answer(
            [9; 32],
            0x9200,
            &[
                header(1, 1, false),
                meta(1, Some(1)),
                vector("envelope_256"),
            ],
        );
        assert_eq!(Push::decode(&r, other).err(), Some(Error::Rejected));
        let fetch = request(Operation::Fetch);
        let f = Request::decode(MESSAGES, &fetch).unwrap();
        let empty = answer(f.id, 0x9200, &[header(0, 0, false)]);
        assert_eq!(Push::decode(&f, empty).err(), Some(Error::Rejected));
    }
}
