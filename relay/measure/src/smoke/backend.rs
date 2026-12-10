use super::*;
use sigrelay_relay_edge::http::{Events, Wake};
use sigrelay_relay_interface::storage::{Admission, AuthorityId, Input, Read, Storage};
pub(super) struct Backend {
    config: HostConfig,
    pg: Option<(Maintenance, Store, Store)>,
    reference: reference::Reference,
    public: Public,
    generations: Vec<u64>,
}
impl Backend {
    pub fn new(config: HostConfig, public: Public, setup: Option<Store>) -> Result<Self, Error> {
        let pg = setup
            .map(|mut store| -> Result<_, Error> {
                let mut maintenance = Maintenance::default();
                maintenance
                    .startup(&mut store)
                    .map_err(|_| Error::Disconnected)?;
                let control = config
                    .gated(&maintenance, "relay_maintenance")
                    .map_err(|_| Error::Disconnected)?;
                Ok((maintenance, store, control))
            })
            .transpose()?;
        let reference = reference::Reference::new(
            config.time.clone(),
            public
                .records
                .iter()
                .map(|(principal, _)| *principal)
                .collect(),
        )?;
        let generations = public.records.iter().map(|(p, _)| p.generation).collect();
        Ok(Self {
            config,
            pg,
            reference,
            public,
            generations,
        })
    }
    pub fn connection(&self) -> Result<(Port, EventSource), Error> {
        if let Some((maintenance, _, _)) = &self.pg {
            let store = self
                .config
                .gated(maintenance, "relay_serving")
                .map_err(|_| Error::Disconnected)?;
            let events = store.events().map_err(|_| Error::Disconnected)?;
            Ok((Port::Postgres(store), EventSource::Postgres(events)))
        } else {
            Ok((
                Port::Reference(self.reference.clone()),
                EventSource::Reference(self.reference.events()),
            ))
        }
    }
    pub fn retire(&mut self, port: Port) -> Result<(), Error> {
        if let Port::Postgres(store) = port {
            let (_, observer, _) = self.pg.as_mut().ok_or(Error::Rejected)?;
            store.close_confirmed(observer)?;
        }
        Ok(())
    }
    /// True if another bounded maintenance pass is due.
    pub fn tick(&mut self) -> Result<bool, Error> {
        if let Some((maintenance, store, _)) = &mut self.pg {
            maintenance.tick(store)?;
            Ok(false)
        } else {
            self.reference.tick()
        }
    }
    /// Labelled fixture: the round a real round period would have run. The fixture clock moves
    /// relay time only, not the elapsed clock E, so no tick finds a round due on its own.
    /// PostgreSQL then assigns the custody windows of the new relay time; memory has no
    /// window map.
    #[allow(dead_code, reason = "labelled fixture for the setback test")]
    pub fn round(&mut self) -> Result<(), Error> {
        if let Some((maintenance, store, _)) = &mut self.pg {
            maintenance.advance_elapsed(sigrelay_relay_postgres::round::clock::ROUND_MS);
            maintenance.tick(store)?;
        }
        Ok(())
    }
    // Trusted host controls select only already verified fixture records. They
    // never accept SQL, certificates or client-supplied device identifiers.
    pub fn control(&mut self, index: usize, generation: Option<u64>) -> Result<(), Error> {
        let principal = self.public.records.get(index).ok_or(Error::Rejected)?.0;
        let (_, _, control) = self.pg.as_mut().ok_or(Error::Rejected)?;
        match generation {
            Some(value) => {
                let previous = self.generations.get_mut(index).ok_or(Error::Rejected)?;
                if value <= *previous {
                    return Err(Error::Rejected);
                }
                control.generation_changed(principal.device, value)?;
                *previous = value;
                Ok(())
            }
            None => control.device_removed(principal.device),
        }
    }

    pub fn clock(&self) -> Arc<FixtureClock> {
        self.config.time.clone()
    }
    pub fn expire(&mut self) -> Result<bool, Error> {
        self.config.time.offset.store(86_800_000, Ordering::SeqCst);
        self.tick()?;
        // Reuse the attached control Store: opening a transient serving Store
        // at full fixture fanout would exceed the qualified connection budget.
        let port: &mut dyn Storage = match &mut self.pg {
            Some((_, _, control)) => control,
            None => &mut self.reference,
        };
        for (index, queue) in [(1, 21), (5, 22), (9, 23), (13, 24)] {
            let rows = port.execute(Input::Fetch(Read {
                principal: self.public.records.get(index).ok_or(Error::Rejected)?.0,
                queue: [queue; 32],
                after: 0,
                limit: 64,
            }))?;
            if rows.len() != 1 {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
pub(super) enum Port {
    Postgres(Store),
    Reference(reference::Reference),
}
impl Storage for Port {
    fn check_stale_submit(&mut self, admission: Admission<'_>) -> Result<(), Error> {
        match self {
            Self::Postgres(s) => s.check_stale_submit(admission),
            Self::Reference(s) => s.check_stale_submit(admission),
        }
    }

    fn read_page(
        &mut self,
        r: Read,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        match self {
            Self::Postgres(s) => s.read_page(r, grant),
            Self::Reference(s) => s.read_page(r, grant),
        }
    }

    fn check_page_authority(
        &mut self,
        r: Read,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        match self {
            Self::Postgres(s) => s.check_page_authority(r, grant, first),
            Self::Reference(s) => s.check_page_authority(r, grant, first),
        }
    }

    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        match self {
            Self::Postgres(s) => s.execute(input),
            Self::Reference(s) => s.execute(input),
        }
    }
}
pub(super) enum EventSource {
    Postgres(sigrelay_relay_postgres::events::Wakeups),
    Reference(reference::ReferenceEvents),
}
impl Events for EventSource {
    fn wait(&mut self, max: Duration) -> Result<Wake, Error> {
        match self {
            Self::Postgres(e) => e.wait(max),
            Self::Reference(e) => e.wait(max),
        }
    }
}
