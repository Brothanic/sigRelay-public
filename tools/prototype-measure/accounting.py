"""Transient run-local observations; retain failures in all denominators."""
from dataclasses import dataclass
import math


@dataclass(frozen=True)
class Observation:
    ordinal: int
    kind: str
    bucket: int
    direction: str
    receiver: str
    attempted: bool
    admitted: object
    eligible: bool
    latency_ms: object = None
    duplicate: bool = False
    conflict: bool = False
    processed: bool = False
    phase: str = 'sample'
    state: str = 'foreground'
    answer: str = 'unspecified'


def percentile(values, p):
    return sorted(values)[max(0, math.ceil(len(values) * p) - 1)] if values else None


def summarize(rows, deadline_ms):
    if not math.isfinite(deadline_ms) or deadline_ms <= 0:
        raise ValueError('invalid deadline')
    seen, admissions = set(), {}
    for r in rows:
        key = (r.ordinal, r.receiver)
        if key in seen or r.ordinal < 0 or (r.admitted and not r.attempted):
            raise ValueError('invalid observation')
        seen.add(key)
        if (r.answer not in ('unspecified','admitted','rejected','try_later','stale_refresh','unknown') or
                (r.answer in ('rejected','try_later','stale_refresh') and not (r.attempted and r.admitted is False)) or
                (r.answer == 'admitted' and r.admitted is not True) or
                (r.answer == 'unknown' and r.admitted is not None)):
            raise ValueError('invalid admission answer')
        state = (r.attempted, r.admitted, r.answer)
        if r.ordinal in admissions and admissions[r.ordinal] != state:
            raise ValueError('inconsistent admission observation')
        admissions[r.ordinal] = state
        if (type(r.attempted) is not bool or (r.admitted is not None and type(r.admitted) is not bool) or
                any(type(v) is not bool for v in (r.eligible,r.duplicate,r.conflict,r.processed)) or
                (r.processed and not (r.admitted and r.eligible))):
            raise ValueError('invalid observation')
        if r.latency_ms is not None and (not math.isfinite(r.latency_ms) or r.latency_ms < 0 or
                                       not (r.admitted and r.eligible and r.processed)):
            raise ValueError('invalid observation')
    unique = {r.ordinal for r in rows}
    attempted = {r.ordinal for r in rows if r.attempted}
    admitted = {r.ordinal for r in rows if r.admitted}
    rejected = {r.ordinal for r in rows if r.attempted and r.admitted is False and r.answer in ('unspecified','rejected')}
    try_later = {r.ordinal for r in rows if r.answer == 'try_later'}
    stale_refresh = {r.ordinal for r in rows if r.answer == 'stale_refresh'}
    unknown = {r.ordinal for r in rows if r.attempted and r.admitted is None}
    eligible = [r for r in rows if r.eligible and r.admitted]
    processed = [r for r in eligible if r.processed and not r.conflict]
    completed = [r.latency_ms for r in processed if r.latency_ms is not None]
    on_time = [v for v in completed if v <= deadline_ms]
    return dict(scheduled=len(unique), attempted=len(attempted), admitted=len(admitted),
                rejected=len(rejected), try_later=len(try_later), stale_refresh=len(stale_refresh), admission_unknown=len(unknown),
                unattempted=len(unique-attempted), eligible=len(eligible), completed=len(processed),
                on_time=len(on_time), timeout=len(eligible)-len(on_time),
                late=len(completed)-len(on_time), missing=len(eligible)-len(processed),
                uncalibrated=len(processed)-len(completed),
                duplicates=sum(r.duplicate for r in rows), conflicts=sum(r.conflict for r in rows),
                completed_only=dict(n=len(completed), p50_ms=percentile(completed, .5),
                                    p95_ms=percentile(completed, .95),
                                    p99_ms=percentile(completed, .99) if len(completed) >= 100 else None))


def fanout(rows, receivers, deadline_ms):
    """All-receiver completion lag; no complete-only denominator hides a missing peer."""
    if not receivers or len(set(receivers)) != len(receivers):
        raise ValueError('invalid receiver set')
    summarize(rows,deadline_ms)  # same validation and duplicate-row rejection
    messages = {}
    for row in rows:
        if row.receiver not in receivers:
            raise ValueError('unexpected receiver')
        messages.setdefault(row.ordinal,{})[row.receiver] = row
    lags, admitted, missing = [], 0, 0
    for observations in messages.values():
        sample = next(iter(observations.values()))
        if not sample.admitted:
            continue
        admitted += 1
        if set(observations) != set(receivers) or any(not r.eligible for r in observations.values()):
            missing += 1
            continue
        if any(not r.processed or r.conflict or r.latency_ms is None for r in observations.values()):
            missing += 1
            continue
        lags.append(max(r.latency_ms for r in observations.values()))
    return dict(admitted=admitted,all_completed=len(lags),missing=missing,
                timeout=missing+sum(v>deadline_ms for v in lags),
                completed_only=dict(n=len(lags),p50_ms=percentile(lags,.5),p95_ms=percentile(lags,.95),
                                    p99_ms=percentile(lags,.99) if len(lags)>=100 else None))


def lifecycle_counts(rows, cell, repeat, state=None):
    """Separate snapshots: post-resume counts are cumulative, never added to pre.

    Drivers must emit every scheduled receiver opportunity in each phase,
    including missing rows, so zero before resume cannot hide a failed drain.
    """
    from registry import load, schedule, receivers
    if repeat not in range(cell['repeats']):
        raise ValueError('invalid repeat')
    if cell['family'] == 'background':
        states = {r: load()['background_states'][r][repeat] for r in cell['receivers']}
        phases = cell['phases']
    elif cell['family'] in ('reconnect', 'stop-restart'):
        if cell['family'] == 'stop-restart' and state not in cell['states']:
            raise ValueError('invalid lifecycle state')
        states = {r: state or 'outage' for r in cell['receivers']}
        phases = ['post-resume']
    else:
        raise ValueError('invalid lifecycle cell')
    expected = {(i,k,b,d,r) for _,i,k,b,d in schedule(cell) for r in receivers(d,cell)}
    result = []
    for phase in phases:
        subset = [r for r in rows if r.phase == phase]
        actual = {(r.ordinal,r.kind,r.bucket,r.direction,r.receiver) for r in subset}
        if actual != expected or any(r.state != states[r.receiver] for r in subset):
            raise ValueError('incomplete lifecycle observations')
        for receiver in cell['receivers']:
            group = [r for r in subset if r.receiver == receiver]
            result.append(dict(phase=phase,state=states[receiver],receiver=receiver,
                               counts=summarize(group,cell['deadline_s']*1000)))
    if any(r.phase not in phases for r in rows):
        raise ValueError('invalid lifecycle phase')
    return result
