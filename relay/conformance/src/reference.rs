use sigrelay_relay_interface::{rate::Ledger, storage::*, *};
use sigrelay_wire::{codec::Kind, SelectedWireProfile as P};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};
pub const ACCOUNT: [u8; 32] = [1; 32];
pub const DEVICE: [u8; 32] = [2; 32];
pub const ROUTE: [u8; 32] = [3; 32];
pub const QUEUE: [u8; 32] = [4; 32];
pub const MIRROR_QUEUE: [u8; 32] = [8; 32];
pub const MIRROR_ACCOUNT: [u8; 32] = [9; 32];
pub const MIRROR_DEVICE: [u8; 32] = [10; 32];
pub const MIRROR_CONTEXT: [u8; 32] = [12; 32];
/// The second direction's private route. In the markerless fixture it belongs to another account.
pub const FOREIGN_ROUTE: [u8; 32] = [11; 32];
#[derive(Clone)]
struct Row {
    seq: u64,
    ordinal: u64,
    time: u64,
    bytes: Vec<u8>,
}
mod inbox;
use inbox::Inbox;

type RouteBinding = ([u8; 32], [u8; 32], [u8; 32]);
type QueueGrant = (u64, AuthorityId);
type Replay = BTreeMap<([u8; 32], [u8; 32]), (u64, u64, u64)>;

const RETENTION_MS: u64 = 86_400_000;
const EXPIRY_BATCH: usize = 64;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Expiring {
    Custody([u8; 32], u64),
    Replay([u8; 32], [u8; 32]),
}

#[derive(Default)]
pub struct Memory {
    queues: BTreeMap<[u8; 32], Inbox>,
    /// Route to (sender, recipient queue, sender's incoming queue).
    routes: BTreeMap<[u8; 32], RouteBinding>,
    devices: BTreeMap<[u8; 32], ([u8; 32], u64, AuthorityId)>,
    grants: BTreeMap<([u8; 32], [u8; 32]), QueueGrant>,
    replay: Replay,
    expiries: BTreeSet<(u64, Expiring)>,
    pub clock: u64,
    pub generation: u64,
    pub enabled: bool,
    pub eligible: bool,
    pub messaging: bool,
    pub enrolled_after: u64,
    pub current_indices: [u64; 2],
}
impl Memory {
    /// Whether another maintenance batch is due at the current relay time.
    pub fn expiry_pending(&self) -> bool {
        self.expiries
            .first()
            .is_some_and(|(end, _)| *end < self.clock)
    }

    // The limit counts indexed removals in this store. FETCH and HIGH_WATER can
    // still visit expired physical rows before the backlog drains.
    fn sweep_expired(&mut self) {
        for _ in 0..EXPIRY_BATCH {
            if !self.expiry_pending() {
                break;
            }
            match self.expiries.pop_first() {
                Some((_, Expiring::Custody(queue, seq))) => {
                    if let Some(inbox) = self.queues.get_mut(&queue) {
                        inbox.rows.remove(&seq);
                    }
                }
                Some((_, Expiring::Replay(route, logical))) => {
                    self.replay.remove(&(route, logical));
                }
                None => break,
            }
        }
    }

    /// Fixture ingress shared by the edge adapter and the serialized store.
    pub fn ingress(&self, principal: Principal, route: [u8; 32]) -> Result<[u8; 32], Error> {
        let &(sender, queue, incoming) = self.routes.get(&route).ok_or(Error::Rejected)?;
        if !self.eligible
            || self.authorize(principal, incoming).is_err()
            || principal.account != sender
        {
            return Err(Error::Rejected);
        }
        Ok(queue)
    }

    fn submit(&mut self, a: Admission<'_>) -> Result<Vec<Vec<u8>>, Error> {
        let h = a.header()?;
        // Live ingress precedes replay. No submitter device is retained.
        let principal = Principal {
            account: a.account,
            device: a.device,
            generation: a.generation,
            enrollment: a.enrollment,
        };
        let queue = self.ingress(principal, a.route)?;
        let inbox = self.queues.get_mut(&queue).ok_or(Error::Rejected)?;
        // Only a live record answers a replay, even with maintenance outstanding.
        let live = self
            .replay
            .get(&(a.route, h.logical_id))
            .filter(|v| self.clock <= v.2);
        if let Some((seq, ord, _)) = live {
            return result(0x9201, Some(*seq), Some(*ord), None);
        }
        if h.deadline < self.clock
            || h.deadline > self.clock.checked_add(86_700_000).ok_or(Error::Rejected)?
        {
            return result(0x9204, None, None, None);
        }
        // V2-BOOT-021: live ingress is independent of the pending event-0 key.
        // Only the paired bootstrap fixture has an inbox without a recipient key.
        if inbox.recipient_key.is_none() {
            return result(0x9203, None, None, None);
        }
        // The fixed-key fixture uses the login generation for fresh admission until MD5
        // supplies the direction's sender-control generation (V2-RECV-002 clause 5).
        if h.sender_generation != a.generation
            || h.k_p0 != self.current_indices[0]
            || h.k_p1 != self.current_indices[1]
            || h.slot != 0
            || inbox.recipient_key != Some((h.item, h.key_id))
            || h.context != inbox.context
            || h.direction != inbox.direction
        {
            // Readable I7 history alone does not establish current release authority.
            return result(0x9204, None, None, None);
        }
        // V2-META-012: the route limit, after replay, deadline and currency and before admission. A refusal is
        // inner TRY_LATER without positions and changes nothing (docs/relay-service-policy.md).
        let Ok(debit) = a.quota.reserve() else {
            return result(0x9203, None, None, None);
        };
        // Stage the whole admission (positions, custody and replay ends, the encoded result) before publishing any of
        // it (Q2-ASTRA-02): a checked-arithmetic failure returns the unit and leaves the store as it was.
        let seq = inbox.seq.checked_add(1).ok_or(Error::Rejected)?;
        let ordinal = inbox.ordinal.checked_add(1).ok_or(Error::Rejected)?;
        let custody_end = self
            .clock
            .checked_add(RETENTION_MS)
            .ok_or(Error::Rejected)?;
        let end = custody_end.max(h.deadline.checked_add(300_000).ok_or(Error::Rejected)?);
        let out = result(0x9201, Some(seq), Some(ordinal), None)?;
        let clock = self.clock;
        inbox.seq = seq;
        inbox.ordinal = ordinal;
        inbox.rows.insert(
            seq,
            Row {
                seq,
                ordinal,
                time: clock,
                bytes: a.envelope.to_vec(),
            },
        );
        self.expiries
            .insert((custody_end, Expiring::Custody(queue, seq)));
        let key = (a.route, h.logical_id);
        if let Some((_, _, old_end)) = self.replay.insert(key, (seq, ordinal, end)) {
            self.expiries
                .remove(&(old_end, Expiring::Replay(key.0, key.1)));
        }
        self.expiries.insert((end, Expiring::Replay(key.0, key.1)));
        self.sweep_expired();
        debit.keep();
        Ok(out)
    }
    fn page(&mut self, r: Read, after: u64) -> Result<Vec<Vec<u8>>, Error> {
        if !(1..=64).contains(&r.limit) {
            return Err(Error::Rejected);
        }
        // The store is exclusively borrowed for the whole selection.
        let now = self.clock;
        self.sweep_releases(now);
        let inbox = self.queues.get_mut(&r.queue).ok_or(Error::Rejected)?;
        let head = inbox.seq;
        let messages = inbox
            .rows
            .range((std::ops::Bound::Excluded(after), std::ops::Bound::Unbounded))
            .map(|(_, row)| row)
            .filter(|row| now <= row.time.saturating_add(RETENTION_MS))
            .map(|r| page::Entry::envelope(r.seq, r.ordinal, r.time, &r.bytes));
        let markers = inbox
            .releases
            .range((std::ops::Bound::Excluded(after), std::ops::Bound::Unbounded))
            .take_while(|(seq, _)| **seq <= head)
            .take(usize::from(r.limit).saturating_add(1))
            .map(|(_, release)| {
                if !release.published_by(now) {
                    return Err(Error::Disconnected);
                }
                release.entry(&r.queue).ok_or(Error::Disconnected)
            })
            .collect::<Result<Vec<_>, _>>()?;
        page::select(r.queue, r.limit, messages, markers.into_iter(), false)
    }
}
impl Storage for Memory {
    fn read_page(
        &mut self,
        r: Read,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        let (floor, selected) = self.page_grant(r)?;
        if grant.is_some_and(|pinned| pinned != selected) {
            return Err(Error::Rejected);
        }
        let page = self.page(r, r.after.max(floor))?;
        *grant = Some(selected);
        Ok(page)
    }

    fn check_page_authority(
        &mut self,
        r: Read,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        let (floor, current) = self.page_grant(r)?;
        if grant != Some(current) || first.is_some_and(|seq| seq <= floor) {
            return Err(Error::Rejected);
        }
        Ok(())
    }

    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        match input {
            Input::Submit(a) => self.submit(a),
            Input::Fetch(r) => self.read_page(r, &mut None),
            Input::Cursor {
                principal,
                queue,
                seq,
                ordinal,
            } => {
                self.publish_cursor(principal, queue, (seq, ordinal))?;
                Ok(Vec::new())
            }
            Input::HighWater { principal, queue } => {
                self.authorize(principal, queue)?;
                let inbox = self.queues.get(&queue).ok_or(Error::Rejected)?;
                let cursor = inbox.cursor(principal.device);
                let retained = inbox
                    .rows
                    .values()
                    .filter(|x| {
                        x.ordinal > cursor.1 && self.clock <= x.time.saturating_add(RETENTION_MS)
                    })
                    .count() as u64;
                let mut b = P::TUPLE.to_vec();
                b.extend(queue);
                for n in [
                    inbox.seq.checked_add(1).ok_or(Error::Rejected)?,
                    inbox.ordinal,
                    cursor.0,
                    cursor.1,
                    retained,
                ] {
                    b.extend(n.to_be_bytes());
                }
                Ok(vec![object(Kind::HighWater, &b)?])
            }
        }
    }
}
fn option(out: &mut Vec<u8>, n: Option<u64>) {
    out.extend(if n.is_some() { 2u16 } else { 1u16 }.to_be_bytes());
    if let Some(n) = n {
        out.extend(n.to_be_bytes());
    }
}
fn result(
    status: u16,
    seq: Option<u64>,
    ord: Option<u64>,
    marker: Option<u64>,
) -> Result<Vec<Vec<u8>>, Error> {
    let mut b = P::TUPLE.to_vec();
    b.extend(status.to_be_bytes());
    option(&mut b, seq);
    option(&mut b, ord);
    option(&mut b, marker);
    Ok(vec![object(Kind::SubmitResult, &b)?])
}
/// Pre-authenticated fixture port, deliberately not a fake LOGIN implementation.
/// Executable LOGIN is tested against the real edge and crypto, separately.
pub struct Reference {
    pub memory: Arc<Mutex<Memory>>,
    pub principal: Principal,
    /// The rate ledger of the fixture's serving process; `new` gives each port its own unmetered one.
    limits: Arc<Ledger>,
    connected: bool,
    authenticated: bool,
    stream: Option<(StreamId, Vec<u8>, Option<AuthorityId>)>,
    next: u64,
    ended: bool,
}
impl Reference {
    fn check_page_authority(
        &mut self,
        request: &Request<'_>,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        let r = page_read(request, self.principal)?;
        let mut memory = self.memory.lock().map_err(|_| Error::Disconnected)?;
        if !self.enrollment_current(&memory) {
            self.authenticated = false;
            return Err(Error::Rejected);
        }
        memory.check_page_authority(r, grant, first)
    }

    pub fn new(memory: Arc<Mutex<Memory>>, principal: Principal) -> Self {
        Self::with_limits(memory, principal, crate::limits::unmetered())
    }
    /// A port of a fixture process serving under `limits`, shared with its other ports (V2-META-012).
    pub fn with_limits(
        memory: Arc<Mutex<Memory>>,
        mut principal: Principal,
        limits: Arc<Ledger>,
    ) -> Self {
        let enrollment = memory
            .lock()
            .ok()
            .and_then(|store| store.enrollment(principal.device));
        if let Some(enrollment) = enrollment {
            principal.enrollment = enrollment;
        }
        Self {
            memory,
            principal,
            limits,
            connected: true,
            authenticated: enrollment.is_some(),
            stream: None,
            next: 0,
            ended: false,
        }
    }
}
impl Reference {
    fn enrollment_current(&self, memory: &Memory) -> bool {
        self.authenticated
            && memory.generation_of(self.principal.device) == Some(self.principal.generation)
            && memory.enrollment(self.principal.device) == Some(self.principal.enrollment)
    }

    /// The container answering `request`, before any operation-specific response decode.
    fn respond(
        &mut self,
        request: &Request<'_>,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<u8>, Error> {
        if !self.connected {
            return Err(Error::Disconnected);
        }
        // Pre-authenticated seam models the edge's permanent session invalidation
        // on a current-generation mismatch (V2-DEV-011, V2-RECV-002).
        let wait = if request.operation == Operation::Fetch {
            let entries = request.entries()?;
            u32::from_be_bytes(array(
                entries.first().ok_or(Error::Rejected)?.core().body(),
                50,
            )?)
            .min(MAX_WAIT_MS)
        } else {
            0
        };
        let deadline = std::time::Instant::now()
            .checked_add(std::time::Duration::from_millis(wait.into()))
            .ok_or(Error::Rejected)?;
        let outcome = loop {
            let result = {
                let mut memory = self.memory.lock().map_err(|_| Error::Disconnected)?;
                if !self.enrollment_current(&memory) {
                    self.authenticated = false;
                    break Err(Error::Rejected);
                }
                match input(request, self.principal, &self.limits)? {
                    Input::Fetch(read) => memory.read_page(read, grant),
                    input => memory.execute(input),
                }
            };
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() || !matches!(&result, Ok(v) if v.len() == 1) {
                break result;
            }
            std::thread::sleep(std::time::Duration::from_millis(5).min(remaining));
        };
        let (status, entries) = match outcome {
            Ok(v) => (0x9200, v),
            Err(error) => (refusal(error)?, Vec::new()),
        };
        let refs: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
        container(Kind::RelayResponse, request.id, status, &refs)
    }
}
impl RelayPort for Reference {
    fn exchange(&mut self, request: Request<'_>) -> Result<Response, Error> {
        if request.operation == Operation::Subscribe {
            if !self.connected {
                return Err(Error::Disconnected);
            }
            let bytes = container(Kind::RelayResponse, request.id, 0x9204, &[])?;
            return Response::decode(&request, bytes);
        }
        let mut grant = None;
        let bytes = self.respond(&request, &mut grant)?;
        Response::decode(&request, bytes)?.check_page_authority(&request, |first| {
            self.check_page_authority(&request, grant, first)
        })
    }
    fn subscribe(&mut self, r: Request<'_>) -> Result<StreamId, Error> {
        if !self.connected {
            return Err(Error::Disconnected);
        }
        if r.operation != Operation::Subscribe {
            return Err(Error::Rejected);
        }
        if self.stream.is_some() {
            return Err(Error::Backpressure);
        }
        self.next = self.next.checked_add(1).ok_or(Error::Rejected)?;
        let id = StreamId(self.next);
        self.stream = Some((id, r.as_bytes().to_vec(), None));
        Ok(id)
    }
    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, Error> {
        if self.ended {
            self.disconnect();
            return Err(Error::StreamEnded);
        }
        let (active, bytes, grant) = self.stream.as_ref().ok_or(Error::Rejected)?;
        if id != *active {
            return Err(Error::Rejected);
        }
        let mut bytes = bytes.clone();
        let mut grant = *grant;
        // V2-RELAY-039 (A6b): a push always carries at least one entry, the first one
        // included. An idle selection is classified before any SUBSCRIBE response exists.
        let push = Push::select(&mut bytes, |r| self.respond(r, &mut grant))?;
        let request = Request::decode(MESSAGES, &bytes)?;
        match push.check_authority(&request, |first| {
            self.check_page_authority(&request, grant, first)
        })? {
            Push::Idle { .. } => {
                self.stream = Some((id, bytes, grant));
                Ok(None)
            }
            Push::End(response) => {
                self.ended = true;
                Ok(Some(response))
            }
            Push::Page { response, .. } => {
                // Keeps the advanced volatile stream position, a terminal marker's
                // included. Durable CURSOR is separate.
                self.stream = Some((id, bytes, grant));
                Ok(Some(response))
            }
        }
    }
    fn cancel(&mut self, id: StreamId) {
        if self.stream.as_ref().is_some_and(|s| s.0 == id) {
            self.disconnect();
        }
    }
    fn disconnect(&mut self) {
        self.connected = false;
        self.stream = None;
    }
    fn reconnect(&mut self) -> Result<(), Error> {
        self.disconnect();
        self.ended = false;
        self.connected = true;
        Ok(())
    }
}
#[cfg(test)]
mod tests;
