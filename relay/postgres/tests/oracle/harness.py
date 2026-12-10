"""Inert twin/deadline orchestration: injected callbacks, no process launches."""
from dataclasses import dataclass
import heapq
from pages import BLOCK, check_l


@dataclass(frozen=True)
class Event:
    name: str
    kind: str
    at: int
    residual: int


class Deadlines:
    def __init__(self):
        self.pending = []
        self.sequence = 0
        self.failed = False

    def add(self, event):
        if event.kind not in ('admission', 'abort', 'expiry') or event.residual < 0:
            raise ValueError('deadline event')
        heapq.heappush(self.pending, (event.at + event.residual, self.sequence, event))
        self.sequence += 1

    def sample_due(self, now, sample):
        """No late sample can be presented as evidence at event + R_res.

        C5b binding requirement: sample must raise on a failed comparison or
        probe. Its return value is ignored; returning False does not refuse a
        sample. Call finish() and propagate any sample/finish exception.
        """
        while self.pending and self.pending[0][0] <= now:
            deadline, _, event = heapq.heappop(self.pending)
            if now != deadline:
                self.failed = True
                raise ValueError('missed deadline')
            try:
                sample(event, deadline)
            except BaseException:
                self.failed = True
                raise

    def finish(self):
        """End-of-run obligation: even deadlines beyond the last clock must run."""
        if self.pending or self.failed:
            raise ValueError('unsampled deadlines')


def read_snapshot(path):
    """Caller owns a consistent post-block pg_class snapshot, not a live file.
    No best-effort reads or missing/truncated file => empty-success behavior.
    """
    data = path.read_bytes()
    if not data or len(data) % BLOCK:
        raise ValueError('snapshot size')
    return [data[n:n + BLOCK] for n in range(0, len(data), BLOCK)]


def post_block_l(path, slot_oids, system_oids, minimum, facts):
    return check_l(read_snapshot(path), slot_oids, system_oids, minimum, facts)


def probe(files, expired, aborted, live):
    """files includes EVERY relation fork, even outside the equality domain.
    Callers must enumerate the full relation inventory, not catalogs alone.
    Reads fail closed. Return public labels only, never marker bytes.
    """
    groups = {'expired': expired, 'aborted': aborted, 'live': live}
    markers = [(group, label, value) for group, values in groups.items() for label, value in values.items()]
    if not live or any(not value for _, _, value in markers):
        raise ValueError('physical probe controls')
    hits = set()
    overlap = max(len(value) for _, _, value in markers) - 1
    for path in files:
        tail = b''
        with path.open('rb') as source:
            while True:
                chunk = source.read(1024 * 1024)
                if not chunk:
                    break
                data = tail + chunk
                for group, label, value in markers:
                    if value in data:
                        hits.add((group, label))
                tail = data[-overlap:] if overlap else b''
    return {'ok': all((group, label) not in hits for group, label, _ in markers if group != 'live')
            and all(('live', label) in hits for label in live),
            'hits': sorted(hits)}


C4B_STUBS = (
    'pool_inventory_and_slot_states',
    'bootstrap_l_facts_and_consistent_post_block_snapshot',
    'adapter_clock_schedule_failures_and_traffic',
    'maintenance_lsn_ranges_and_pre_restart_wal_capture',
)


class TwinHarness:
    """Callback skeleton; bootstrap cloned once, identical schedule/failures.
    Production bindings are blocked until C4b; activation belongs to C5b.
    """
    def __init__(self, clone, maintenance, traffic, sample):
        self.clone = clone
        self.maintenance = maintenance
        self.traffic = traffic
        self.sample = sample
        self.twins = None

    def bootstrap(self, seed):
        if self.twins is not None:
            raise ValueError('twins already initialized')
        self.twins = (self.clone(seed, 'a'), self.clone(seed, 'b'))
        if self.twins[0] == self.twins[1]:
            raise ValueError('twins must be independent')

    def step(self, clock, schedule, failure):
        if self.twins is None:
            raise ValueError('bootstrap required')
        a, b = self.twins
        self.traffic(b, clock)  # ongoing serving; A receives none
        for twin in (a, b):
            self.maintenance(twin, clock, schedule, failure)

    def production_bindings(self):
        """C5b must raise for sampler refusal, not return a false value.

        It must explicitly fail an unplanned one-twin crash. CrashState only
        expresses the planned both-twins-crashed case; both_crashed=False
        cannot distinguish a healthy pair from a one-twin crash. Do not treat
        strict byte comparison or verdict's WAL gate as that lifecycle check.
        """
        raise NotImplementedError('production binding: binding.py driven by the Rust twin run (META042 C5b); '
                                  'covers ' + ', '.join(C4B_STUBS))
