"""Overlap independent Fast/Full items, retaining result order and bounded Cargo builds.

The intermediary uses run_item's existing timeout and child supervision in its
main thread. The parent owns that intermediary through the same watchdog as
other commands; no threads or unregistered executor processes are introduced.
"""
import json
import os
import subprocess
import sys
import tempfile
import time

from . import capacity, command, common, testsrun

_CHILD = '''import json, sys
sys.dont_write_bytecode = True
sys.path.insert(0, 'scripts')
from lib import common, testsrun
item, offline, folder = json.loads(sys.argv[1])
raw = common.RawLogs(folder) if folder else None
print(json.dumps(testsrun.run_item(item, offline, raw)))
'''


def _measurement_pair(items):
    # Both run after measurement-builds. Session's Cargo command is --lib only;
    # it cannot replace the prebuilt executables read by either integration item.
    return (len(items) == 2 and [item['id'] for item in items] ==
            ['prototype-measure-session', 'prototype-measure-full'] and
            all(item.get('tier') == 'full' and item.get('kind') == 'python-unittest' and
                item.get('identity_prefix') == 'prototype-measure' for item in items))


def _solo(item):
    # PROTOTYPE-MEASURE-MARGIN: overlapped with the relay Fast pair (two libtest
    # pools at default threads plus their PostgreSQL clusters on 10 CPUs) this
    # serial item took 217-419 s against 146-164 s alone and hit its 420 s
    # watchdog in 19 of 103 recorded Fasts. Run it alone after the other items.
    return item['id'] == 'prototype-measure' and item.get('kind') == 'python-unittest'


def _products(items, offline, raw):
    rows = []
    index = 0
    while index < len(items):
        pair = items[index:index + 2]
        if _measurement_pair(pair):
            rows.extend(run_items(pair, offline, raw, overlap=True))
            index += 2
        else:
            rows.append(testsrun.run_item(items[index], offline, raw))
            index += 1
    return rows


def run_items(items, offline, raw=None, overlap=False):
    """Return in configured order; exceptions, malformed output and child death fail.

    Machinery is independent of product Cargo targets/caches. Full also overlaps
    Go vectors and pure measurement fixtures. The Fast measurement fixtures run
    alone after every other item has finished (see _solo). Relay items stay serial
    with bounded libtest threads in the tier configuration. The adjacent Full integration pair
    overlaps only after its build barrier, with private cluster state.
    """
    if any(item.get('tier') == 'full' for item in items) and not capacity.full_overlap():
        overlap = False
    if overlap and any(_solo(item) for item in items):
        others = iter(run_items([item for item in items if not _solo(item)], offline, raw, overlap=True))
        # Every overlapping intermediary has been waited for and cleaned up here.
        solo = iter([testsrun.run_item(item, offline, raw) for item in items if _solo(item)])
        return [next(solo) if _solo(item) else next(others) for item in items]
    independent = [item for item in items if (item['id'] == 'machinery' or
                    (item['id'] in ('hpke-independent-go', 'prototype-measure-pure') and
                     item.get('tier') == 'full'))
                   and item.get('kind') == 'python-unittest'] if overlap else []
    if not overlap or len(items) < 2:
        return [testsrun.run_item(item, offline, raw) for item in items]
    if not independent:
        if not _measurement_pair(items):
            return _products(items, offline, raw)
        independent = [items[0]]
    common.install_signal_handlers()
    item = independent[0]
    remaining = [other for other in items if other is not item]
    payload = json.dumps([item, offline, os.path.abspath(raw.folder) if raw else None])
    proc = None
    began = time.monotonic()
    env = dict(os.environ)
    # The intermediary must unwind its own child before the parent's escalation.
    env['SIGRELAY_RUN_GRACE'] = str(item.get('cleanup_grace', float(env.get('SIGRELAY_RUN_GRACE', '3')) / 2))
    with tempfile.TemporaryFile() as output, tempfile.TemporaryFile() as errors:
        try:
            with common.blocked_signals():
                proc = command.spawn([sys.executable, '-c', _CHILD, payload], cwd=common.ROOT,
                                     env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=errors)
            # Retain results until this item finishes, then expose the original
            # ordering to duplicate checks, quarantine evaluation and evidence.
            products = run_items(remaining, offline, raw, overlap=True)
            proc.wait(timeout=max(1, capacity.timeout(item['timeout']) + item.get('cleanup_grace', 0) + 20 - (time.monotonic() - began)))
            output.seek(0)
            errors.seek(0)
            data, diagnostic = output.read(), errors.read()
            if proc.returncode != 0 or diagnostic:
                if raw:
                    raw.save(item['id'] + '-intermediary.log', data + diagnostic)
                raise RuntimeError('%s intermediary failed (exit %d)' % (item['id'], proc.returncode))
            try:
                independent_run = json.loads(data)
            except (ValueError, UnicodeError):
                if raw:
                    raw.save(item['id'] + '-intermediary.log', data)
                raise RuntimeError('malformed %s intermediary result' % item['id'])
            by_id = {row['id']: row for row in [independent_run] + products}
            return [by_id[other['id']] for other in items]
        finally:
            if proc is not None:
                try:
                    if 'cleanup_grace' in item:
                        common.kill_group(proc, cleanup_grace=2 * item['cleanup_grace'])
                    else:
                        common.kill_group(proc)
                finally:
                    command.release(proc)
