use super::*;
use sigrelay_relay_conformance::reference::QUEUE;
use sigrelay_relay_interface::Error as PortError;

#[derive(Clone, Copy, Debug)]
enum SubmitFault {
    Outer(u16),
    Inner(u16),
    Transport(PortError),
}

struct ScriptedPort {
    inner: reference_fixture::ReferencePort,
    submit: Option<SubmitFault>,
    attempts: Vec<Vec<u8>>,
    high_water: Option<[u64; 5]>,
}

impl ScriptedPort {
    fn new(inner: reference_fixture::ReferencePort) -> Self {
        Self {
            inner,
            submit: None,
            attempts: Vec::new(),
            high_water: None,
        }
    }
}

impl Port for ScriptedPort {
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        self.inner.exporter()
    }
}

impl RelayPort for ScriptedPort {
    fn exchange(&mut self, req: Request<'_>) -> Result<Response, PortError> {
        if req.operation == Operation::Submit {
            let entries = req.entries()?;
            self.attempts.push(entries[1].as_bytes().to_vec());
            match self.submit.take() {
                Some(SubmitFault::Outer(status)) => {
                    return Response::decode(
                        &req,
                        container(Kind::RelayResponse, req.id, status, &[])?,
                    );
                }
                Some(SubmitFault::Inner(status)) => {
                    let mut body = P::TUPLE.to_vec();
                    body.extend(status.to_be_bytes());
                    for _ in 0..3 {
                        body.extend(1u16.to_be_bytes()); // absent seq, ordinal and marker
                    }
                    let result = object(Kind::SubmitResult, &body)?;
                    return Response::decode(
                        &req,
                        container(Kind::RelayResponse, req.id, 0x9200, &[&result])?,
                    );
                }
                Some(SubmitFault::Transport(error)) => {
                    self.inner.disconnect();
                    return Err(error);
                }
                None => {}
            }
        }
        if let (Operation::HighWater, Some(counters)) = (req.operation, self.high_water) {
            let mut body = P::TUPLE.to_vec();
            body.extend(QUEUE);
            for value in counters {
                body.extend(value.to_be_bytes());
            }
            let value = object(Kind::HighWater, &body)?;
            return Response::decode(
                &req,
                container(Kind::RelayResponse, req.id, 0x9200, &[&value])?,
            );
        }
        self.inner.exchange(req)
    }

    fn subscribe(&mut self, req: Request<'_>) -> Result<StreamId, PortError> {
        self.inner.subscribe(req)
    }

    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, PortError> {
        self.inner.next_page(id)
    }

    fn cancel(&mut self, id: StreamId) {
        self.inner.cancel(id);
    }

    fn disconnect(&mut self) {
        self.inner.disconnect();
    }

    fn reconnect(&mut self) -> Result<(), PortError> {
        self.inner.reconnect()
    }
}

fn position(event: &[u8]) -> (u64, u64) {
    (
        u64::from_le_bytes(event[40..48].try_into().unwrap()),
        u64::from_le_bytes(event[48..56].try_into().unwrap()),
    )
}

#[test]
fn submit_refusal_layers_preserve_the_exact_pending_attempt() {
    let cases = [
        (SubmitFault::Outer(0x9203), 1, true),
        (SubmitFault::Inner(0x9203), 4, true),
        (SubmitFault::Outer(0x9204), 5, true),
        (SubmitFault::Inner(0x9204), 5, true),
        (SubmitFault::Transport(PortError::Rejected), 5, false),
        (SubmitFault::Transport(PortError::Disconnected), 1, false),
    ];
    for (fault, outcome, authenticated) in cases {
        let mut host =
            reference_fixture::memory::sender_with(ScriptedPort::new, |store| store).unwrap();
        host.port.submit = Some(fault);
        let refused = host.execute(Command::Send("synthetic text")).unwrap();
        assert_eq!(refused[2..4], 2u16.to_le_bytes(), "{fault:?}");
        assert_eq!(field(&refused, 4), outcome, "{fault:?}");
        assert_eq!(position(&refused), (0, 0), "{fault:?}");
        assert_eq!(field(&refused, 56), 0, "{fault:?}");
        assert_eq!(refused.len(), 64, "{fault:?}");
        assert_eq!(
            field(&refused, 60) & 1,
            u32::from(authenticated),
            "{fault:?}"
        );
        let status = host.execute(Command::Status).unwrap();
        assert_eq!(
            field(&status, 60) & 1,
            u32::from(authenticated),
            "{fault:?}"
        );

        let id: [u8; 32] = refused[8..40].try_into().unwrap();
        let pending = host.sender.snapshot().unwrap().pending;
        assert_eq!(pending.len(), 1, "{fault:?}");
        assert!(id == pending[0].identity.logical_id, "{fault:?}");
        assert_eq!(host.port.attempts.len(), 1, "{fault:?}");
        assert!(host.port.attempts[0] == pending[0].envelope, "{fault:?}");

        if !authenticated {
            assert!(matches!(
                host.execute(Command::Retry(&id)),
                Err(E::Rejected)
            ));
            assert_eq!(host.port.attempts.len(), 1, "{fault:?}");
            host.execute(Command::Reconnect).unwrap();
            // The reference fixture is explicitly pre-authenticated.
            host.authenticated = true;
        }
        let admitted = host.execute(Command::Retry(&id)).unwrap();
        assert_eq!(admitted[2..4], 2u16.to_le_bytes(), "{fault:?}");
        assert_eq!(field(&admitted, 4), 2, "{fault:?}");
        assert!(admitted[8..40] == id, "{fault:?}");
        assert_eq!(position(&admitted), (1, 1), "{fault:?}");
        assert_eq!(field(&admitted, 56), 0, "{fault:?}");
        assert_eq!(field(&admitted, 60) & 1, 1, "{fault:?}");
        assert_eq!(host.port.attempts.len(), 2, "{fault:?}");
        assert!(host.port.attempts[1] == pending[0].envelope, "{fault:?}");
        assert!(
            host.sender.snapshot().unwrap().pending.is_empty(),
            "{fault:?}"
        );
    }
}

#[test]
fn high_water_reports_missed_count_and_rejects_inconsistent_counters() {
    let mut host =
        reference_fixture::memory::sender_with(ScriptedPort::new, |store| store).unwrap();
    for _ in 0..4 {
        host.execute(Command::Send("synthetic text")).unwrap();
        host.execute(Command::Fetch).unwrap();
    }
    assert_eq!(host.receiver.snapshot().unwrap().cursor.ordinal, 4);
    // Next seq, lifetime ordinal, acknowledged seq and ordinal, retained above.
    host.port.high_water = Some([11, 10, 4, 4, 2]);
    let gap = host.execute(Command::HighWater).unwrap();
    assert_eq!(gap[2..4], 7u16.to_le_bytes());
    assert_eq!(field(&gap, 4), 0);
    assert_eq!(position(&gap), (0, 4));

    for counters in [
        [11, 10, 5, 5, 2], // Different acknowledged cursor.
        [11, 3, 4, 4, 0],  // Lifetime ordinal below cursor.
        [11, 10, 4, 4, 7], // Retained ordinal count above delta.
    ] {
        host.port.high_water = Some(counters);
        assert!(
            matches!(host.execute(Command::HighWater), Err(E::Unavailable)),
            "{counters:?}"
        );
    }
}
