//! V2-RELAY-035/037/039 through the shared black-box runners.
use super::*;

pub(super) fn authorized_fetch_bounds<F: Fixture>(f: &F) {
    let mut reader = f.port();
    let mut sender = f.port();
    assert_eq!(outcome(&submit(&mut sender, 1)).1, Some(1));
    f.clock(101);
    assert_eq!(outcome(&submit(&mut sender, 2)).1, Some(2));
    assert_eq!(status(&cursor(&mut reader, 2, 2)), 0x9200);

    let mut other = f.port();
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let ready = &start;
        let writer = scope.spawn(move || {
            ready.wait();
            submit(&mut other, 3)
        });
        start.wait();
        let selected = positions(&mut reader, 2, 64);
        assert!(selected.is_empty() || selected == [(3, 101)]);
        assert_eq!(outcome(&writer.join().unwrap()).1, Some(3));
    });
    assert_eq!(outcome(&submit(&mut sender, 4)).1, Some(4));

    let expected = [5, 4, 2, 2, 2];
    assert_eq!(high_water(&mut reader), expected);
    // Cursor is at 2; an exclusive start above it returns 4, while a
    // one-entry repair below it still returns 1 with its original timestamp.
    assert_eq!(positions(&mut reader, 3, 64), [(4, 101)]);
    assert_eq!(positions(&mut reader, 0, 1), [(1, 100)]);
    assert_eq!(positions(&mut reader, 2, 64), [(3, 101), (4, 101)]);

    f.enrolled_after(1);
    assert_eq!(positions(&mut reader, 0, 1), [(2, 101)]);
    assert_eq!(high_water(&mut reader), expected);
    f.enrolled_after(0);

    // Re-fetch does not renew custody. At expiry equality row 1 is still
    // eligible, and one tick later row 2 is the first retained row.
    f.clock(100 + 86_400_000);
    assert_eq!(positions(&mut reader, 0, 1), [(1, 100)]);
    f.clock(101 + 86_400_000);
    assert_eq!(positions(&mut reader, 0, 1), [(2, 101)]);
    assert_eq!(high_water(&mut reader), expected);
    f.clock(102 + 86_400_000);
    assert!(positions(&mut reader, 0, 1).is_empty());
    assert_eq!(high_water(&mut reader), [5, 4, 2, 2, 0]);
}

fn positions(port: &mut impl RelayPort, after: u64, limit: u16) -> Vec<(u64, u64)> {
    let bytes = exchange(port, &fetch(Operation::Fetch, QUEUE, after, limit));
    let response = Object::decode(&bytes, boundary()).unwrap();
    let page = response.fetch_page(Operation::Fetch as u16).unwrap();
    // The page answers the requested queue, whatever its positions.
    assert_eq!(page.queue(), QUEUE);
    page.positions()
        .map(|entry| {
            let entry = entry.unwrap();
            (entry.seq, entry.admitted_at)
        })
        .collect()
}
