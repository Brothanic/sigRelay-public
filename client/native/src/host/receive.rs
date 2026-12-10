use super::*;

mod page;
pub(super) use page::ActiveStream;
use page::{Authority, IntakePage, Purpose, Scope};

impl<T: Port, S: Store> NativeHost<T, S> {
    fn receive_authority(&self) -> Result<Authority, E> {
        let incoming = &self.config.incoming;
        if !self.authenticated || !incoming.policy.entitled || incoming.policy.removed {
            return Err(E::Rejected);
        }
        let share = &self.config.identity.share;
        Ok(Authority {
            queue: self.config.queue,
            direction_context: incoming.direction.context,
            device: share.device,
            generation: share.generation,
            // The fixed-key host is enrolled from origin. The segmented host
            // supplies its independently verified entitlement floor at integration.
            entitled_after: 0,
        })
    }

    fn fetch_object(&self, after: u64, limit: u16) -> Result<Vec<u8>, E> {
        let mut b = P::TUPLE.to_vec();
        b.extend(self.config.queue);
        b.extend(after.to_be_bytes());
        b.extend(limit.to_be_bytes());
        b.extend(0u32.to_be_bytes());
        object(Kind::Fetch, &b).map_err(port_error)
    }

    fn fetch_response(&mut self, from_seq: u64, limit: u16) -> Result<(Response, Scope), E> {
        let authority = self.receive_authority()?;
        let fetch = self.fetch_object(from_seq, limit)?;
        let bytes = request(Operation::Fetch, &[&fetch])?;
        let request = Request::decode(MESSAGES, &bytes).map_err(port_error)?;
        let scope = Scope::from_request(&request, authority, Purpose::Intake)?;
        let result = self.port.exchange(request);
        Ok((self.port_result(result)?, scope))
    }

    pub(super) fn fetch(&mut self, stream: bool) -> Result<Event, E> {
        if self.stream.is_some() || !self.events.is_empty() {
            return Err(E::Busy);
        }
        if stream {
            let settled = self.settle_cursor()?;
            let authority = self.receive_authority()?;
            let fetch = self.fetch_object(settled.seq, page::PAGE_POSITIONS)?;
            let bytes = request(Operation::Subscribe, &[&fetch])?;
            let request = Request::decode(MESSAGES, &bytes).map_err(port_error)?;
            let scope = Scope::from_request(&request, authority, Purpose::Intake)?;
            let result = self.port.subscribe(request);
            let id = self.port_result(result)?;
            self.stream = Some(ActiveStream { id, scope });
            return Ok(Event::new(
                EventKind::State,
                Outcome::None,
                [0; 32],
                settled,
            ));
        }

        let durable_cursor = self.receiver.snapshot().map_err(local_error)?.cursor;
        let (response, scope) = self.fetch_response(durable_cursor.seq, page::PAGE_POSITIONS)?;
        let page = page::validate(&response, scope, self.receive_authority()?)?.into_intake()?;
        let pos = self.commit_page(page)?.unwrap_or(durable_cursor);
        // An empty page classifies nothing. The origin cursor needs no CURSOR; a
        // nonzero committed cursor is (re)published when this session owes it.
        if pos.seq == 0 {
            return self.next();
        }
        if let Err(error) = self.publish_cursor(pos) {
            self.events.clear();
            return Err(error);
        }
        self.next()
    }

    /// Finish cursor work an earlier run left owed, before a stream opens (V2-RECV-045):
    /// an idle stream delivers no page that could do it later. The local commit comes
    /// first and is skipped when nothing is owed. A nonzero cursor that this session has
    /// not published then goes out on the ordinary request connection.
    fn settle_cursor(&mut self) -> Result<Position, E> {
        self.receive_authority()?;
        let settled = match self.receiver.advance_cursor().map_err(local_error)? {
            Some(position) => position,
            None => self.receiver.snapshot().map_err(local_error)?.cursor,
        };
        if settled.seq != 0 {
            self.publish_cursor(settled)?;
        }
        Ok(settled)
    }

    pub(super) fn next(&mut self) -> Result<Event, E> {
        if let Some(e) = self.events.pop_front() {
            return Ok(e);
        }
        if let Some(stream) = self.stream {
            if let Err(error) = self.receive_push(stream) {
                self.clear_stream();
                return Err(error);
            }
        }
        Ok(self
            .events
            .pop_front()
            .unwrap_or_else(|| Event::simple(EventKind::Idle, Outcome::None)))
    }

    fn receive_push(&mut self, stream: ActiveStream) -> Result<(), E> {
        if !stream.scope.authorized_by(self.receive_authority()?) {
            return Err(E::Rejected);
        }
        let result = self.port.next_page(stream.id);
        let Some(response) = self.port_result(result)? else {
            return Ok(());
        };
        let page =
            page::validate(&response, stream.scope, self.receive_authority()?)?.into_intake()?;
        let end = page.last_seq().ok_or(E::Rejected)?;
        self.commit_page(page)?;
        if let Some(active) = self.stream.as_mut() {
            active.scope.push_intaken(end);
        }
        Ok(())
    }

    /// Process a validated page, then commit the local cursor. An empty FETCH page has
    /// no interval and processes nothing (V2-RECV-042), but still repairs a cursor owed
    /// by an earlier receive whose history committed and whose cursor commit failed:
    /// `advance_cursor` writes only then, so an ordinary empty page stays write-free.
    fn commit_page(&mut self, page: IntakePage<'_>) -> Result<Option<Position>, E> {
        let processed = if page.last_seq().is_none() {
            Ok(())
        } else {
            self.process_page(page)
        };
        let result = processed.and_then(|()| self.receiver.advance_cursor().map_err(local_error));
        if result.is_err() {
            self.events.clear();
            self.clear_stream();
        }
        result
    }

    fn process_page(&mut self, page: IntakePage<'_>) -> Result<(), E> {
        // The fixed-key driver has no marker disposition. The segmented driver
        // consumes the same strictly validated marker and companion spans.
        if page
            .positions()
            .iter()
            .any(|entry| entry.kind != Kind::MessageEnvelope)
        {
            return Err(E::Rejected);
        }
        for entry in page.positions() {
            let position = Position {
                seq: entry.seq,
                ordinal: entry.ordinal.ok_or(E::Rejected)?,
            };
            let event = self.receive_one(entry.object, position, entry.admitted_at)?;
            let blocked = matches!(event.outcome, Outcome::Rejected | Outcome::Conflict);
            self.events.push_back(event);
            if blocked {
                self.clear_stream();
                break;
            }
        }
        Ok(())
    }

    fn clear_stream(&mut self) {
        if let Some(stream) = self.stream.take() {
            self.port.cancel(stream.id);
            self.authenticated = false;
        }
    }
    fn receive_one(
        &mut self,
        bytes: &[u8],
        position: Position,
        admitted_at: u64,
    ) -> Result<Event, E> {
        let d = &self.config.incoming;
        let key = d.direction.key();
        let admission = Admission {
            position,
            admitted_at,
            ..d.policy
        };
        let result = self
            .receiver
            .receive(
                bytes,
                ReceiveTarget {
                    key: &key,
                    private: &d.private,
                    a: &d.direction.a,
                    admission,
                },
                (self.clock)()?,
            )
            .map_err(local_error)?;
        use sigrelay_protocol::messaging::Outcome as O;
        let outcome = match result.outcome {
            O::Processed => Outcome::Processed,
            O::Duplicate => Outcome::Duplicate,
            O::Conflict => Outcome::Conflict,
            O::Expired => Outcome::Expired,
            O::Rejected(_) => Outcome::Rejected,
        };
        // Count each classified entry, including replays and re-served entries that
        // need no new commit. Count before cursor publication or event draining.
        #[cfg(feature = "proto-network")]
        {
            let index = match result.outcome {
                O::Processed => 0,
                O::Duplicate => 1,
                O::Conflict => 2,
                O::Expired => 3,
                O::Rejected(_) => 4,
            };
            let count = self
                .receive_totals
                .get_mut(index)
                .ok_or(E::InternalFailure)?;
            *count = count.checked_add(1).ok_or(E::Unavailable)?;
        }
        if let Some(index) = result.history_index {
            if !result.committed {
                return Err(E::InternalFailure);
            }
            let mut event = self.history(index)?;
            if !matches!(event.kind, EventKind::Message) {
                return Err(E::InternalFailure);
            }
            event.position.ordinal = result.history_total;
            return Ok(event);
        }
        let mut event = Event::new(EventKind::Receive, outcome, [0; 32], position);
        event.flags = result.flags;
        Ok(event)
    }
    fn publish_cursor(&mut self, pos: Position) -> Result<(), E> {
        if self
            .published_cursor
            .is_some_and(|previous| previous.seq >= pos.seq && previous.ordinal >= pos.ordinal)
        {
            return Ok(());
        }
        let mut b = P::TUPLE.to_vec();
        b.extend(self.config.queue);
        b.extend(pos.seq.to_be_bytes());
        b.extend(pos.ordinal.to_be_bytes());
        let value = object(Kind::Cursor, &b).map_err(port_error)?;
        let r = self.exchange(Operation::Cursor, &[&value])?;
        entries(&r)?;
        self.published_cursor = Some(pos);
        Ok(())
    }
    pub(super) fn high_water(&mut self) -> Result<Event, E> {
        if self.stream.is_some() {
            return Err(E::Busy);
        }
        let q = reference(0x9601, self.config.queue)?;
        let r = self.exchange(Operation::HighWater, &[&q])?;
        let values = entries(&r)?;
        let body = values.first().ok_or(E::Rejected)?.core().body();
        if array::<32>(body, 8).map_err(port_error)? != self.config.queue {
            return Err(E::Rejected);
        }
        let high = u64::from_be_bytes(array(body, 48).map_err(port_error)?);
        let retained = u64::from_be_bytes(array(body, 72).map_err(port_error)?);
        let cursor = u64::from_be_bytes(array(body, 64).map_err(port_error)?);
        // retained_above is defined relative to the relay's acknowledged cursor.
        // A differing cursor makes this response insufficient to count gaps.
        if cursor
            != self
                .receiver
                .snapshot()
                .map_err(local_error)?
                .cursor
                .ordinal
        {
            return Err(E::Unavailable);
        }
        let missed = high
            .checked_sub(cursor)
            .and_then(|n| n.checked_sub(retained))
            .ok_or(E::Unavailable)?;
        Ok(Event::new(
            EventKind::Gap,
            Outcome::None,
            [0; 32],
            Position {
                seq: 0,
                ordinal: missed,
            },
        ))
    }
}

#[cfg(test)]
mod tests;
