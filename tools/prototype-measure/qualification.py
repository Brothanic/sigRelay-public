"""Registry parity preflight only. This lane does not execute device scenarios."""
from registry import load, schedule


def plan(tier, selected=None):
    if tier not in ('fast','full'):
        raise ValueError('invalid qualification tier')
    cells = [c for c in load()['scenarios'] if tier in c['tiers']]
    ids = {c['id'] for c in cells}
    if selected is not None and set(selected)-ids:
        raise ValueError('unknown scenario')
    return [dict(id=c['id'], count=len(schedule(c)), clock=c['calibration'],
                 deadline_s=c['deadline_s'], repeats=c['repeats'],
                 backend_order=c['backend_order'])
            for c in cells if selected is None or c['id'] in selected]


def parity(fast_ids, full_ids):
    expected = {c['id'] for c in load()['scenarios']}
    if (set(fast_ids) != set(full_ids) or set(full_ids) != expected or
            len(fast_ids) != len(expected) or len(full_ids) != len(expected)):
        raise ValueError('qualification registry coverage mismatch')
    return True
