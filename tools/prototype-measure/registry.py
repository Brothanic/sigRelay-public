"""Canonical workload definitions; no device/adapter-specific schedules."""
import hashlib
import json
from pathlib import Path

PATH = Path(__file__).with_name('scenarios.json')


def load():
    data = json.loads(PATH.read_text())
    ids = [s['id'] for s in data['scenarios']]
    if len(set(ids)) != len(ids) or data['schema'] != 1:
        raise ValueError('invalid registry')
    return data


def digest():
    return hashlib.sha384(PATH.read_bytes()).hexdigest()


def scenario(name):
    return next(s for s in load()['scenarios'] if s['id'] == name)


def schedule(cell, duration_s=None):
    """(relative ns, ordinal, kind, bucket, direction); source pacing never skips.

    Joint bucket/direction cycle has ten entries, each combination once. Stream
    ordinary interference and updates both use the registered 256-byte bucket.
    """
    duration = cell['duration_s'] if duration_s is None else duration_s
    rows = []
    for kind, rate in cell['rates'].items():
        count = round(duration * rate)
        for n in range(count):
            bucket = cell['buckets'][(n // 2) % len(cell['buckets'])] if kind == 'ordinary' else 256
            direction = cell['directions'][n % len(cell['directions'])]
            rows.append((round(n * 1e9 / rate), kind, bucket, direction))
    return [(t, i, k, b, d) for i, (t, k, b, d) in enumerate(sorted(rows))]


def receivers(direction, cell=None):
    """Eligible physical role opportunities, never a sender-visible device enumeration."""
    if cell is not None:
        return tuple(cell['receiver_map'][direction])
    return {'A-B':('B','W'),'B-A':('A',),'M-Y':('A','B','W')}[direction]
