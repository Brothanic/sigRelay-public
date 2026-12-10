use super::*;
use crate::multi_device::DirectionSpec;

/// One fixture recipient and its device. Both directions index the same I7 allocation.
#[derive(Default)]
pub(super) struct Inbox {
    account: [u8; 32],
    pub(super) context: [u8; 32],
    pub(super) direction: u16,
    pub(super) recipient_key: Option<([u8; 48], [u8; 32])>,
    pub(super) seq: u64,
    pub(super) ordinal: u64,
    cursors: BTreeMap<[u8; 32], (u64, u64)>,
    pub(super) rows: BTreeMap<u64, Row>,
    pub(super) releases: BTreeMap<u64, Arc<page::Bootstrap>>,
}

impl Inbox {
    pub(super) fn cursor(&self, device: [u8; 32]) -> (u64, u64) {
        self.cursors.get(&device).copied().unwrap_or_default()
    }
}

// Live ports are process-local. Allocate across Memory instances so replacing
// a store in the same process cannot revive a port or a selected grant.
static LAST_AUTHORITY: Mutex<u128> = Mutex::new(0);

fn allocate_authorities(
    enroll: bool,
    grant: bool,
) -> Result<(Option<AuthorityId>, Option<AuthorityId>), Error> {
    if !enroll && !grant {
        return Ok((None, None));
    }
    let mut last = LAST_AUTHORITY.lock().map_err(|_| Error::Disconnected)?;
    let mut next = *last;
    let mut allocate = || {
        next = next.checked_add(1).ok_or(Error::Rejected)?;
        Ok::<_, Error>(next.to_be_bytes())
    };
    let enrollment = enroll.then(&mut allocate).transpose()?;
    let grant = grant.then(allocate).transpose()?;
    *last = next;
    Ok((enrollment, grant))
}

impl Memory {
    pub fn fixture() -> Result<Self, Error> {
        Self::resume_fixture(0, 0)
    }

    /// Start a new authority store with synthetic queue positions and no restored custody.
    pub fn resume_fixture(seq: u64, ordinal: u64) -> Result<Self, Error> {
        let (Some(enrollment), Some(grant)) = allocate_authorities(true, true)? else {
            return Err(Error::Rejected);
        };
        let inbox = Inbox {
            account: ACCOUNT,
            context: [5; 32],
            direction: 0x8300,
            recipient_key: Some(([6; 48], [7; 32])),
            seq,
            ordinal,
            ..Default::default()
        };
        Ok(Self {
            queues: BTreeMap::from([(QUEUE, inbox)]),
            routes: BTreeMap::from([
                (ROUTE, (ACCOUNT, QUEUE, QUEUE)),
                (FOREIGN_ROUTE, (MIRROR_ACCOUNT, MIRROR_QUEUE, MIRROR_QUEUE)),
            ]),
            devices: BTreeMap::from([(DEVICE, (ACCOUNT, 2, enrollment))]),
            grants: BTreeMap::from([((QUEUE, DEVICE), (0, grant))]),
            clock: 100,
            generation: 2,
            enabled: true,
            eligible: true,
            messaging: true,
            ..Self::default()
        })
    }

    /// Seed positions on a fresh fixture while preserving its enrollment and grant.
    pub fn seed_fixture_positions(&mut self, seq: u64, ordinal: u64) -> Result<(), Error> {
        let inbox = self.queues.get_mut(&QUEUE).ok_or(Error::Rejected)?;
        if inbox.seq != 0 || inbox.ordinal != 0 {
            return Err(Error::Rejected);
        }
        inbox.seq = seq;
        inbox.ordinal = ordinal;
        Ok(())
    }

    /// Construct a fresh two-account fixture with one already stored BOOTSTRAP.
    /// Each recipient starts at 1/0 with enrollment floor and cursor at 0/0.
    /// No relay operation accepts or schedules a release.
    pub fn bootstrap_fixture(
        markers: [Vec<u8>; 2],
        item: Vec<u8>,
        released_at: u64,
        retain_through: Option<u64>,
    ) -> Result<Self, Error> {
        let [forward, reverse] = markers;
        let recipient_key = (array(&forward, 68)?, array(&item, 94)?);
        let release = Arc::new(page::Bootstrap::decode(
            [
                page::Mirror {
                    queue: QUEUE,
                    seq: 1,
                    bytes: forward,
                },
                page::Mirror {
                    queue: MIRROR_QUEUE,
                    seq: 1,
                    bytes: reverse,
                },
            ],
            [[5; 32], MIRROR_CONTEXT],
            item,
            released_at,
            retain_through,
        )?);
        let mut state = Self::resume_fixture(1, 0)?;
        state.clock = released_at;
        state.routes = BTreeMap::from([
            (ROUTE, (MIRROR_ACCOUNT, QUEUE, MIRROR_QUEUE)),
            (FOREIGN_ROUTE, (ACCOUNT, MIRROR_QUEUE, QUEUE)),
        ]);
        state.queues.insert(
            MIRROR_QUEUE,
            Inbox {
                account: MIRROR_ACCOUNT,
                context: MIRROR_CONTEXT,
                direction: 0x8301,
                seq: 1,
                ..Default::default()
            },
        );
        let (Some(enrollment), Some(grant)) = allocate_authorities(true, true)? else {
            return Err(Error::Rejected);
        };
        state
            .devices
            .insert(MIRROR_DEVICE, (MIRROR_ACCOUNT, 2, enrollment));
        state
            .grants
            .insert((MIRROR_QUEUE, MIRROR_DEVICE), (0, grant));
        for (queue, inbox) in &mut state.queues {
            inbox.recipient_key = (*queue == release.publishing_queue()).then_some(recipient_key);
            inbox.releases.insert(1, Arc::clone(&release));
        }
        Ok(state)
    }

    pub(super) fn generation_of(&self, device: [u8; 32]) -> Option<u64> {
        let (_, generation, _) = self.devices.get(&device)?;
        Some(if device == DEVICE {
            self.generation
        } else {
            *generation
        })
    }

    pub fn enrollment(&self, device: [u8; 32]) -> Option<AuthorityId> {
        self.devices.get(&device).map(|d| d.2)
    }

    /// Provision both directions of an empty, fixed-key fixture relationship.
    pub fn fixture_pair(&mut self, [forward, reverse]: [DirectionSpec; 2]) -> Result<(), Error> {
        if forward.sender != reverse.recipient
            || forward.recipient != reverse.sender
            || forward.route == reverse.route
            || forward.queue == reverse.queue
            || [forward, reverse]
                .iter()
                .any(|d| self.routes.contains_key(&d.route) || self.queues.contains_key(&d.queue))
        {
            return Err(Error::Rejected);
        }
        for (out, back) in [(forward, reverse), (reverse, forward)] {
            self.routes
                .insert(out.route, (out.sender, out.queue, back.queue));
            self.queues.insert(
                out.queue,
                Inbox {
                    account: out.recipient,
                    context: out.currency.context,
                    direction: out.currency.direction,
                    recipient_key: Some((out.currency.item, out.currency.key_id)),
                    ..Inbox::default()
                },
            );
        }
        Ok(())
    }

    /// Set a sibling's queue membership. A new grant starts at the current head.
    pub fn fixture_sibling(&mut self, device: [u8; 32], granted: bool) -> Result<(), Error> {
        self.fixture_grant(QUEUE, device, granted)
    }

    pub fn fixture_grant(
        &mut self,
        queue: [u8; 32],
        device: [u8; 32],
        granted: bool,
    ) -> Result<(), Error> {
        let account = self.queues.get(&queue).ok_or(Error::Rejected)?.account;
        let existing = self.devices.get(&device);
        if existing.is_some_and(|(owner, ..)| *owner != account) {
            return Err(Error::Rejected);
        }
        let key = (queue, device);
        let (enrollment, new_grant) = allocate_authorities(
            existing.is_none(),
            granted && !self.grants.contains_key(&key),
        )?;
        let inbox = self.queues.get_mut(&queue).ok_or(Error::Rejected)?;
        if let Some(enrollment) = enrollment {
            self.devices.insert(device, (account, 2, enrollment));
        }
        if !granted {
            self.grants.remove(&key);
            inbox.cursors.remove(&device);
        } else if let Some(id) = new_grant {
            self.grants.insert(key, (inbox.seq, id));
            inbox.cursors.insert(device, (inbox.seq, inbox.ordinal));
        }
        Ok(())
    }

    pub(super) fn page_grant(&self, r: Read) -> Result<QueueGrant, Error> {
        self.authorize(r.principal, r.queue)?;
        let (mut floor, id) = *self
            .grants
            .get(&(r.queue, r.principal.device))
            .ok_or(Error::Rejected)?;
        if r.principal.device == DEVICE {
            floor = floor.max(self.enrolled_after);
        }
        Ok((floor, id))
    }

    pub(super) fn current(&self, p: Principal) -> bool {
        (p.device != DEVICE || self.enabled)
            && self.generation_of(p.device) == Some(p.generation)
            && self
                .devices
                .get(&p.device)
                .is_some_and(|d| d.0 == p.account && d.2 == p.enrollment)
    }

    pub(super) fn authorize(&self, p: Principal, queue: [u8; 32]) -> Result<(), Error> {
        if self.current(p)
            && (p.device != DEVICE || self.messaging)
            && self.grants.contains_key(&(queue, p.device))
            && self
                .queues
                .get(&queue)
                .is_some_and(|q| q.account == p.account)
        {
            Ok(())
        } else {
            Err(Error::Rejected)
        }
    }

    pub(super) fn sweep_releases(&mut self, now: u64) {
        for inbox in self.queues.values_mut() {
            inbox.releases.retain(|_, release| release.retained(now));
        }
    }

    /// Remove the fixture device's entitlement and I10 on every queue it owned.
    pub fn remove_fixture_device(&mut self, device: [u8; 32]) {
        self.devices.remove(&device);
        self.grants.retain(|(_, d), _| *d != device);
        for inbox in self.queues.values_mut() {
            inbox.cursors.remove(&device);
        }
    }

    pub(super) fn publish_cursor(
        &mut self,
        principal: Principal,
        queue: [u8; 32],
        next: (u64, u64),
    ) -> Result<(), Error> {
        self.authorize(principal, queue)?;
        let inbox = self.queues.get_mut(&queue).ok_or(Error::Rejected)?;
        let device = principal.device;
        if cursor_advances(inbox.cursor(device), next, (inbox.seq, inbox.ordinal))? {
            if inbox
                .releases
                .get(&next.0)
                .is_some_and(|r| r.retained(self.clock))
            {
                return Err(Error::Rejected);
            }
            inbox.cursors.insert(device, next);
        }
        Ok(())
    }

    /// Advance fixture time and reclaim one batch, even when there are no requests.
    pub fn set_clock(&mut self, now: u64) {
        self.clock = now;
        self.sweep_releases(now);
        self.sweep_expired();
    }
}
