//! TLS smoke comparison for forward routes 1–4 and their incoming queues 21–24.
//! Reverse routes and host device controls are PostgreSQL-only fixtures.
//! Public labels are mapped at Storage only; encrypted envelopes are untouched.
use super::*;
use sigrelay_relay_conformance::reference::{Memory, ACCOUNT, DEVICE, QUEUE, ROUTE};
use sigrelay_relay_interface::storage::{Admission as Submit, AuthorityId, Input, Read, Storage};
#[derive(Clone)]
pub(super) struct Reference {
    shared: Arc<Mutex<Vec<Memory>>>,
    principals: Arc<Vec<Principal>>,
    wake: Arc<(Mutex<u64>, std::sync::Condvar)>,
    time: Arc<FixtureClock>,
}
impl Reference {
    pub fn new(time: Arc<FixtureClock>, principals: Vec<Principal>) -> Result<Self, Error> {
        let stores = principals
            .chunks(4)
            .map(|group| {
                let mut memory = Memory::fixture()?;
                for reader in group.iter().skip(1) {
                    memory.fixture_sibling(reader.device, true)?;
                }
                Ok(memory)
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(Self {
            shared: Arc::new(Mutex::new(stores)),
            principals: Arc::new(principals),
            wake: Arc::new((Mutex::new(0), std::sync::Condvar::new())),
            time,
        })
    }
    pub fn events(&self) -> ReferenceEvents {
        ReferenceEvents {
            wake: self.wake.clone(),
            seen: 0,
        }
    }
    pub fn tick(&self) -> Result<bool, Error> {
        let mut stores = self.shared.lock().map_err(|_| Error::Disconnected)?;
        let now = self.time.now();
        for store in stores.iter_mut() {
            store.set_clock(now);
        }
        Ok(stores.iter().any(Memory::expiry_pending))
    }

    fn granted(&self, route: u8, p: Principal, sending: bool) -> bool {
        self.principals
            .chunks(4)
            .nth(usize::from(route.saturating_sub(1)))
            .is_some_and(|group| {
                group
                    .iter()
                    .enumerate()
                    .any(|(slot, member)| (slot == 0) == sending && *member == p)
            })
    }

    /// The fixture route whose public queue label `reader` may read.
    fn queue_route(&self, queue: [u8; 32], reader: Principal) -> Result<u8, Error> {
        let route = queue[0].checked_sub(20).ok_or(Error::Rejected)?;
        if !(1..=4).contains(&route)
            || queue != [route.checked_add(20).ok_or(Error::Rejected)?; 32]
            || reader.account != [recipient(route); 32]
            || !self.granted(route, reader, false)
        {
            return Err(Error::Rejected);
        }
        Ok(route)
    }
    fn reader(store: &Memory, device: [u8; 32]) -> Result<Principal, Error> {
        Ok(Principal {
            account: ACCOUNT,
            device,
            generation: 2,
            enrollment: store.enrollment(device).ok_or(Error::Rejected)?,
        })
    }

    fn restore_queue(entries: &mut [Vec<u8>], route: u8) -> Result<(), Error> {
        let queue = [route.checked_add(20).ok_or(Error::Rejected)?; 32];
        for entry in entries {
            if matches!(entry.get(6..8), Some([0x81, 0x25] | [0x81, 0x29])) {
                entry
                    .get_mut(24..56)
                    .ok_or(Error::Rejected)?
                    .copy_from_slice(&queue);
            }
        }
        Ok(())
    }

    fn at_route<T>(
        &self,
        route: u8,
        read: impl FnOnce(&mut Memory) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut stores = self.shared.lock().map_err(|_| Error::Disconnected)?;
        let index = usize::from(route).checked_sub(1).ok_or(Error::Rejected)?;
        let store = stores.get_mut(index).ok_or(Error::Rejected)?;
        store.clock = self.time.now();
        read(store)
    }
}
impl Storage for Reference {
    fn read_page(
        &mut self,
        r: Read,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        let route = self.queue_route(r.queue, r.principal)?;
        let mut entries = self.at_route(route, |store| {
            let principal = Self::reader(store, r.principal.device)?;
            store.read_page(
                Read {
                    principal,
                    queue: QUEUE,
                    ..r
                },
                grant,
            )
        })?;
        Self::restore_queue(&mut entries, route)?;
        Ok(entries)
    }

    fn check_page_authority(
        &mut self,
        r: Read,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        let route = self.queue_route(r.queue, r.principal)?;
        self.at_route(route, |store| {
            let principal = Self::reader(store, r.principal.device)?;
            store.check_page_authority(
                Read {
                    principal,
                    queue: QUEUE,
                    ..r
                },
                grant,
                first,
            )
        })
    }

    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        let principal = Principal {
            account: ACCOUNT,
            device: DEVICE,
            generation: 2,
            enrollment: [0; 16],
        };
        let (route, translated) = match input {
            Input::Submit(a) => {
                let r = a.route[0];
                if !(1..=4).contains(&r)
                    || a.route != [r; 32]
                    || a.account != [r; 32]
                    || !self.granted(
                        r,
                        Principal {
                            account: a.account,
                            device: a.device,
                            generation: a.generation,
                            enrollment: a.enrollment,
                        },
                        true,
                    )
                {
                    return Err(Error::Rejected);
                }
                (
                    r,
                    Input::Submit(Submit {
                        account: ACCOUNT,
                        device: DEVICE,
                        generation: 2,
                        enrollment: [0; 16],
                        route: ROUTE,
                        envelope: a.envelope,
                        // The edge's handle on the original route, not the translated fixture one.
                        quota: a.quota,
                    }),
                )
            }
            Input::Fetch(r) => return self.read_page(r, &mut None),
            // A streaming client that resubscribes publishes its saved cursor first
            // (V2-RECV-045).
            Input::Cursor {
                principal: reader,
                queue,
                seq,
                ordinal,
            } => {
                let route = self.queue_route(queue, reader)?;
                (
                    route,
                    Input::Cursor {
                        // The reader's own device: each one has its own cursor.
                        principal: Principal {
                            device: reader.device,
                            ..principal
                        },
                        queue: QUEUE,
                        seq,
                        ordinal,
                    },
                )
            }
            Input::HighWater {
                principal: reader,
                queue,
            } => (
                self.queue_route(queue, reader)?,
                Input::HighWater {
                    principal: Principal {
                        device: reader.device,
                        ..principal
                    },
                    queue: QUEUE,
                },
            ),
        };
        let is_submit = matches!(&translated, Input::Submit(_));
        let mut result = self.at_route(route, |store| {
            let mut input = translated;
            match &mut input {
                Input::Submit(a) => {
                    a.enrollment = Self::reader(store, a.device)?.enrollment;
                }
                Input::Cursor { principal, .. } | Input::HighWater { principal, .. } => {
                    *principal = Self::reader(store, principal.device)?;
                }
                Input::Fetch(_) => {}
            }
            store.execute(input)
        })?;
        Self::restore_queue(&mut result, route)?;
        if is_submit {
            let mut epoch = self.wake.0.lock().map_err(|_| Error::Disconnected)?;
            *epoch = epoch.wrapping_add(1);
            self.wake.1.notify_all();
        }
        Ok(result)
    }
}
pub(super) struct ReferenceEvents {
    wake: Arc<(Mutex<u64>, std::sync::Condvar)>,
    seen: u64,
}
impl sigrelay_relay_edge::http::Events for ReferenceEvents {
    fn wait(&mut self, max: Duration) -> Result<sigrelay_relay_edge::http::Wake, Error> {
        let guard = self.wake.0.lock().map_err(|_| Error::Disconnected)?;
        let (guard, _) = self
            .wake
            .1
            .wait_timeout_while(guard, max, |v| *v == self.seen)
            .map_err(|_| Error::Disconnected)?;
        if *guard != self.seen {
            self.seen = *guard;
            Ok(sigrelay_relay_edge::http::Wake::Event)
        } else {
            Ok(sigrelay_relay_edge::http::Wake::Timeout)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_host_drains_backlog_after_a_backward_sample() -> Result<(), Error> {
        use sigrelay_relay_edge::http::{Events, Wake};

        let time = Arc::new(FixtureClock::default());
        let config = HostConfig {
            socket: PathBuf::new(),
            port: 0,
            role: String::new(),
            time: time.clone(),
        };
        let (_, records) = provision(None)?;
        let sender = records.first().ok_or(Error::Rejected)?.0;
        let reader = records.get(1).ok_or(Error::Rejected)?.0;
        let public = Public {
            records: Arc::new(records),
        };
        let mut backend = backend::Backend::new(config, public.clone(), None)?;
        let (backend::Port::Reference(mut reference), _) = backend.connection()? else {
            return Err(Error::Rejected);
        };
        let mut events = reference.events();
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let deadline = time.now().checked_add(50_000).ok_or(Error::Rejected)?;
        let route = [1; 32];
        let submit = |reference: &mut Reference, id| -> Result<u16, Error> {
            let env = sigrelay_relay_conformance::suite::envelope_attempt(id, id, deadline);
            let result = reference.execute(Input::Submit(Submit {
                account: sender.account,
                device: sender.device,
                generation: sender.generation,
                enrollment: sender.enrollment,
                route,
                envelope: &env,
                quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, route),
            }))?;
            let status = result
                .first()
                .and_then(|entry| entry.get(24..26))
                .ok_or(Error::Rejected)?;
            Ok(u16::from_be_bytes(
                status.try_into().map_err(|_| Error::Rejected)?,
            ))
        };
        for id in 1..=65 {
            assert_eq!(submit(&mut reference, id)?, 0x9201);
        }
        time.offset.store(86_800_000, Ordering::SeqCst);
        assert!(backend.tick()?);
        time.offset.store(0, Ordering::SeqCst);
        let rows = reference.execute(Input::Fetch(Read {
            principal: reader,
            queue: [21; 32],
            after: 0,
            limit: 64,
        }))?;
        assert_eq!(rows.len(), 1);
        assert_eq!(submit(&mut reference, 65)?, 0x9204);
        assert!(matches!(events.wait(Duration::ZERO)?, Wake::Event));
        let cutoff = reference
            .shared
            .lock()
            .map_err(|_| Error::Disconnected)?
            .first()
            .ok_or(Error::Rejected)?
            .clock;
        let mut server =
            server::LocalServer::start_with_interval(public, backend, Duration::from_millis(10))?;
        let start = std::time::Instant::now();
        loop {
            let stores = reference.shared.lock().map_err(|_| Error::Disconnected)?;
            if stores
                .iter()
                .all(|s| s.clock >= cutoff && !s.expiry_pending())
            {
                break;
            }
            drop(stores);
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(matches!(events.wait(Duration::ZERO)?, Wake::Timeout));
        server.shutdown()
    }

    #[test]
    fn cursor_publication_is_independent_for_readers_of_the_same_queue() -> Result<(), Error> {
        let a = Principal {
            account: [recipient(1); 32],
            device: [31; 32],
            generation: 2,
            enrollment: [0; 16],
        };
        let b = Principal {
            device: [32; 32],
            ..a
        };
        let sender = Principal {
            account: [1; 32],
            device: [30; 32],
            generation: 2,
            enrollment: [0; 16],
        };
        let mut reference = Reference::new(Arc::default(), vec![sender, a, b]).unwrap();
        let limits = sigrelay_relay_conformance::limits::unmetered();
        for id in [1, 2] {
            let envelope =
                sigrelay_relay_conformance::suite::envelope_with(id, clock() + 60_000, 0);
            let route = [1; 32];
            reference.execute(Input::Submit(Submit {
                account: sender.account,
                device: sender.device,
                generation: sender.generation,
                enrollment: sender.enrollment,
                route,
                envelope: &envelope,
                quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, route),
            }))?;
        }
        let mut publish = |principal, seq, ordinal| {
            reference.execute(Input::Cursor {
                principal,
                queue: [21; 32],
                seq,
                ordinal,
            })
        };
        assert!(publish(a, 2, 2)?.is_empty());
        assert!(publish(b, 1, 1)?.is_empty());
        assert!(publish(b, 1, 1)?.is_empty());
        // Each reader still moves only forward, and only to assigned positions.
        assert!(matches!(publish(a, 1, 1), Err(Error::Rejected)));
        assert!(publish(b, 2, 2)?.is_empty());
        assert!(matches!(publish(b, 1, 1), Err(Error::Rejected)));
        assert!(matches!(publish(b, 3, 3), Err(Error::Rejected)));
        Ok(())
    }
}
