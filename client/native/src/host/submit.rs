use super::*;

const MAX_DEFERRED_ADMISSIONS: usize = 256;

pub(super) struct DeferredAdmission {
    event: Event,
    pub(super) cleanup_pending: bool,
}

pub(super) struct Submit<'a, T> {
    pub port: &'a mut T,
    pub route: [u8; 32],
    pub result: Option<Result<Event, E>>,
    pub connection_lost: bool,
}
impl<T: Port> crate::Emitter for Submit<'_, T> {
    fn submit(&mut self, envelope: &[u8]) -> Result<(), crate::Error> {
        let result = (|| {
            let route = reference(0x9600, self.route)?;
            let b = request(Operation::Submit, &[&route, envelope])?;
            let r = self
                .port
                .exchange(Request::decode(MESSAGES, &b).map_err(port_error)?)
                .map_err(|error| {
                    self.connection_lost = true;
                    port_error(error)
                })?;
            let values = entries(&r)?;
            let body = values.first().ok_or(E::Rejected)?.core().body();
            let status = u16::from_be_bytes(array(body, 8).map_err(port_error)?);
            let outcome = match status {
                0x9201 => Outcome::Admitted,
                0x9202 => Outcome::StaleRefresh,
                0x9203 => Outcome::TryLater,
                0x9204 => Outcome::Rejected,
                _ => return Err(E::Rejected),
            };
            let pos = if status == 0x9201 {
                Position {
                    seq: u64::from_be_bytes(array(body, 12).map_err(port_error)?),
                    ordinal: u64::from_be_bytes(array(body, 22).map_err(port_error)?),
                }
            } else {
                Position { seq: 0, ordinal: 0 }
            };
            Ok(Event::new(EventKind::Send, outcome, [0; 32], pos))
        })();
        let ok = result.is_ok();
        self.result = Some(result);
        if ok {
            Ok(())
        } else {
            Err(crate::Error::Unavailable)
        }
    }
}
pub(super) struct Login<'a, T> {
    pub port: &'a mut T,
    pub error: Option<E>,
}
impl<T: Port> crate::login::LoginEmitter for Login<'_, T> {
    fn login(&mut self, proof: &[u8]) -> Result<(), crate::Error> {
        let result = (|| {
            let b = Zeroizing::new(request(Operation::Login, &[proof])?);
            let r = self
                .port
                .exchange(Request::decode(MESSAGES, &b).map_err(port_error)?)
                .map_err(port_error)?;
            entries(&r)?;
            Ok(())
        })();
        match result {
            Ok(()) => Ok(()),
            Err(e) => {
                self.error = Some(e);
                Err(crate::Error::Unavailable)
            }
        }
    }
}
impl<T: Port, S: Store> NativeHost<T, S> {
    fn finish_send(&mut self, id: [u8; 32], result: Option<Result<Event, E>>) -> Result<Event, E> {
        let mut event = match result {
            Some(Ok(e)) => e,
            Some(Err(E::Disconnected | E::StreamEnded)) => {
                self.clear();
                Event::simple(EventKind::Send, Outcome::Pending)
            }
            Some(Err(E::Unavailable | E::Busy)) => Event::simple(EventKind::Send, Outcome::Pending),
            Some(Err(E::Rejected)) => Event::simple(EventKind::Send, Outcome::Rejected),
            Some(Err(e)) => return Err(e),
            None => return Err(E::InternalFailure),
        };
        event.id = id;
        if matches!(event.outcome, Outcome::Admitted) && self.sender.admitted(&id).is_err() {
            // Wait to publish the receipt until the pending row cannot
            // reappear after restart. A retry here only reconciles storage.
            self.deferred_admissions.insert(
                id,
                DeferredAdmission {
                    event,
                    cleanup_pending: true,
                },
            );
            return Ok(Self::unconfirmed_send(id));
        }
        Ok(event)
    }
    fn unconfirmed_send(id: [u8; 32]) -> Event {
        let mut event = Event::simple(EventKind::Send, Outcome::Pending);
        event.id = id;
        event.flags = event::UNCONFIRMED;
        event
    }
    pub(super) fn cleanup_known_admissions(&mut self) -> Result<(), E> {
        for (id, admission) in self
            .deferred_admissions
            .iter_mut()
            .filter(|(_, admission)| admission.cleanup_pending)
        {
            self.sender
                .remove_known_admission(id)
                .map_err(local_error)?;
            // Fetch can settle storage before the caller retries this send.
            admission.cleanup_pending = false;
        }
        Ok(())
    }
    pub(super) fn pending(&mut self, index: u64) -> Result<Event, E> {
        let (total, row) = self
            .sender
            .pending_list(index, (self.clock)()?, |id| {
                self.deferred_admissions.contains_key(id)
            })
            .map_err(local_error)?;
        let Some(row) = row else {
            let mut event = Event::simple(EventKind::Idle, Outcome::None);
            event.position.ordinal = total;
            return Ok(event);
        };
        let mut event = Event::new(
            EventKind::Send,
            if row.expired {
                Outcome::Expired
            } else {
                Outcome::Pending
            },
            row.id,
            Position {
                seq: index.checked_add(1).ok_or(E::InternalFailure)?,
                ordinal: total,
            },
        );
        event.text = row.text;
        Ok(event)
    }
    pub(super) fn acknowledge_expired(&mut self, id: &[u8; 32]) -> Result<Event, E> {
        if self.deferred_admissions.contains_key(id) {
            return Err(E::Rejected);
        }
        self.sender
            .acknowledge_expired(id, (self.clock)()?)
            .map_err(local_error)?;
        Ok(Event::simple(EventKind::Idle, Outcome::None))
    }
    fn submit_message(
        &mut self,
        submit: impl FnOnce(
            &mut Client<S>,
            &Direction,
            &mut Submit<'_, T>,
        ) -> Result<([u8; 32], bool), E>,
    ) -> Result<Event, E> {
        // Reserve room for the relay result before any operation can emit.
        if self.deferred_admissions.len() >= MAX_DEFERRED_ADMISSIONS {
            return Err(E::Busy);
        }
        let mut emitter = Submit {
            port: &mut self.port,
            route: self.config.route,
            result: None,
            connection_lost: false,
        };
        let (id, unconfirmed) = submit(&mut self.sender, &self.config.outgoing, &mut emitter)?;
        if unconfirmed {
            return Ok(Self::unconfirmed_send(id));
        }
        let result = emitter.result;
        if emitter.connection_lost {
            self.clear();
        }
        self.finish_send(id, result)
    }
    pub(super) fn send(&mut self, text: &str, clock: u64) -> Result<Event, E> {
        if self.stream.is_some() {
            return Err(E::Busy);
        }
        self.submit_message(|sender, direction, emitter| {
            let key = direction.key();
            let sent = sender
                .send(text, direction.target(&key), clock, emitter)
                .map_err(local_error)?;
            Ok((sent.logical_id, sent.unconfirmed))
        })
    }
    pub(super) fn resend(
        &mut self,
        id: &[u8; 32],
        refresh: bool,
        clock: fn() -> Result<u64, E>,
    ) -> Result<Event, E> {
        if self.stream.is_some() {
            return Err(E::Busy);
        }
        if let Some(admission) = self.deferred_admissions.remove(id) {
            return Ok(admission.event);
        }
        let clock = || clock().map_err(|_| crate::Error::Unavailable);
        self.submit_message(|sender, direction, emitter| {
            let key = direction.key();
            let committed = if refresh {
                sender.refresh(id, direction.target(&key), clock, emitter)
            } else {
                sender.retry(id, clock, emitter)
            };
            let outcome = match committed {
                Ok(_) => return Ok((*id, false)),
                Err(crate::Error::Expired) => Outcome::Expired,
                Err(crate::Error::NotPending) if !refresh => Outcome::NotPending,
                Err(crate::Error::Indeterminate) => return Ok((*id, true)),
                Err(error) => return Err(local_error(error)),
            };
            emitter.result = Some(Ok(Event::simple(EventKind::Send, outcome)));
            Ok((*id, false))
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "synthetic cleanup fault fixture"
    )]
    use super::*;
    #[test]
    fn cleanup_failure_defers_admission_and_reconciles_locally() {
        let mut h = super::super::reference_fixture::memory::sender().unwrap();
        h.port.0.memory.lock().unwrap().current_indices = [1, 1];
        let sent = h.execute(Command::Send("synthetic text")).unwrap();
        let id: [u8; 32] = sent[8..40].try_into().unwrap();
        let pending = h.sender.snapshot().unwrap().pending[0].envelope.clone();
        h.port.0.memory.lock().unwrap().current_indices = [0, 0];
        let mut emitter = Submit {
            port: &mut h.port,
            route: h.config.route,
            result: None,
            connection_lost: false,
        };
        crate::Emitter::submit(&mut emitter, &pending).unwrap();
        let response = emitter.result;
        let empty = sigrelay_store::InMemory::new(
            sigrelay_store::Snapshot::empty([5; 32], 0x8300).unwrap(),
        )
        .unwrap();
        let old = std::mem::replace(&mut h.sender, Client::new(empty).unwrap());
        let mut store = old.into_store();
        store.fail_next_commit();
        h.sender = Client::new(store).unwrap();
        let event = h.finish_send(id, response).unwrap();
        assert!(matches!(event.outcome, Outcome::Pending));
        assert!(event.id == id);
        assert_eq!(event.flags, 1 << 5);
        assert_eq!(event.position.seq, 0);
        assert_eq!(h.sender.snapshot().unwrap().pending.len(), 1);
        assert!(matches!(h.pending(0).unwrap().kind, EventKind::Idle));
        let retried = h.execute(Command::Retry(&id)).unwrap();
        assert!(retried.get(4..8) == Some(2u32.to_le_bytes().as_slice()));
        assert!(h.sender.snapshot().unwrap().pending.is_empty());
    }
}
