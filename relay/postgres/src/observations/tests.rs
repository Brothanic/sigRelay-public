use super::*;

#[test]
fn records_precondition_and_block_body_refusals() {
    start(4);
    block_outcome::<()>(
        Some(1),
        &Err(Error::Rejected),
        &Ok(()),
        0,
        BackendCheck::Refused(Offence::Worker),
    );
    block_outcome::<()>(
        Some(2),
        &Ok(Err(Error::Disconnected)),
        &Ok(()),
        0,
        BackendCheck::Passed,
    );
    block_outcome(Some(3), &Ok(Ok(())), &Ok(()), 0, BackendCheck::Passed);
    let (events, lost) = finish();
    assert_eq!(lost, 0);
    assert_eq!(
        events,
        [
            Event::BlockRefused(Some(1), Error::Rejected, Some(Offence::Worker)),
            Event::BlockRefused(Some(2), Error::Disconnected, None),
        ]
    );
}
