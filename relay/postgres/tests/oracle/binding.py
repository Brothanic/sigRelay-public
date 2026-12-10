"""META042 C5b: the production binding of the C7a oracle for the extended postgres-residual twin run.

The Rust twin run (`tests/residual.rs`, `twin_catalog_oracle_at_production_cadence`) drives two clones of one
bootstrapped template through identical maintenance with an injected relay clock; only twin B serves traffic. Between
maintenance ticks (no block runs, so the catalogs are inert, design 3.5) it checkpoints both twins, clones their
`global` and `base` trees and writes one manifest per sample. This module is the only code that reads them:

- `facts MANIFEST`: raw L on twin A's bootstrap snapshot, before any maintenance; records the immutable L facts.
- `sample MANIFEST`: the twin comparison (catalog pages, FREE slot files, file sets, relmappers, `pg_control`,
  `pg_internal.init`), raw L on both twins against the bootstrap facts, the physical canary probe on B (expired and
  aborted canaries absent from every relation file, live canaries present) and the absence of every canary from A,
  plus the LSN diagnostic. Any failure raises: exit status 1 with a result file of labels, paths and counts only.
- `finish EVENTS`: replays the run's canary events and samples through `harness.Deadlines`, so every deadline was
  sampled exactly at event + R_res and no deadline is left pending.

No engine is started here, nothing is written outside the caller's output paths, and no page or marker bytes are
printed. A one-twin crash cannot reach this binding: the twin run has no crash and fails on any maintenance outcome
that differs between the twins before it samples.
"""
import json
import os
import pathlib
import re
import subprocess
import sys
from collections.abc import Mapping

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import crashcap  # noqa: E402
from crash import CrashState  # noqa: E402
from files import classify_file  # noqa: E402
from harness import Deadlines, Event, probe  # noqa: E402
from oracle import compare, verdict  # noqa: E402
from pages import BLOCK, lsn_diagnostic  # noqa: E402
from lcheck import check_l  # noqa: E402

RELATION = re.compile(r'([1-9][0-9]*)(?:_(fsm|vm|init))?(?:\.([1-9][0-9]*))?\Z')


class Files(Mapping):
    """Every file below a snapshot's `global` and `base` trees, keyed by its data-directory-relative path; bytes are
    read on access only (the comparison touches catalog and FREE-slot files, the probe every relation file)."""

    def __init__(self, root):
        self.root = pathlib.Path(root)
        self.paths = {}
        for top in ('global', 'base'):
            base = self.root / top
            if not base.is_dir():
                raise ValueError('snapshot tree missing')
            for path in sorted(base.rglob('*')):
                if path.is_symlink():
                    raise ValueError('snapshot symlink')
                if path.is_file():
                    self.paths[str(path.relative_to(self.root))] = path

    def __getitem__(self, key):
        return self.paths[key].read_bytes()

    def __iter__(self):
        return iter(self.paths)

    def __len__(self):
        return len(self.paths)

    def relation_files(self):
        return [p for rel, p in self.paths.items()
                if re.fullmatch(r'(global|base/[1-9][0-9]*)', str(pathlib.PurePosixPath(rel).parent))
                and RELATION.fullmatch(pathlib.PurePosixPath(rel).name)]


def server_include():
    pg_config = crashcap.pg_bin('pg_config')
    out = subprocess.run([str(pg_config), '--includedir-server'], stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL, check=True, timeout=30)
    return out.stdout.decode().strip()


def init_abi(work):
    """The two variable `parse_init` inputs of the qualified build, compiled against its pinned server headers,
    after `abi.c`'s static offset assertions compile on the same headers (README: never guessed)."""
    work = pathlib.Path(work).resolve()
    cached = work / 'abi.json'
    if cached.is_file():
        return json.loads(cached.read_text())
    include = server_include()
    cc = os.environ.get('CC', 'cc')
    subprocess.run([cc, '-fsyntax-only', '-I', include, str(HERE / 'abi.c')], check=True, timeout=120,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    source = work / 'abi_sizes.c'
    # postgres.h maps printf to the server's pg_printf; the probe uses libc's.
    source.write_text('#include "postgres.h"\n#include "utils/rel.h"\n#include "catalog/pg_attribute.h"\n'
                      '#undef printf\n#include <stdio.h>\nint main(void) { printf("%zu %zu\\n", sizeof(RelationData), '
                      '(size_t) ATTRIBUTE_FIXED_PART_SIZE); return 0; }\n')
    binary = work / 'abi_sizes'
    subprocess.run([cc, '-I', include, '-o', str(binary), str(source)], check=True, timeout=120,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    sizes = subprocess.run([str(binary)], stdout=subprocess.PIPE, check=True, timeout=30).stdout.split()
    abi = {'relation_size': int(sizes[0]), 'attribute_size': int(sizes[1])}
    cached.write_text(json.dumps(abi))
    return abi


def pages(data):
    if len(data) % BLOCK:
        raise ValueError('pg_class size')
    return [data[n:n + BLOCK] for n in range(0, len(data), BLOCK)]


def pg_class_images(files, path):
    """Every segment of pg_class's main fork, in block order."""
    images, segment = [], 0
    while True:
        key = path if segment == 0 else '%s.%d' % (path, segment)
        if key not in files:
            break
        images.extend(pages(files[key]))
        segment += 1
    if not images:
        raise ValueError('pg_class missing from snapshot')
    return images


def canonical(facts):
    """L facts in a JSON-stable form (dict keys and tuples normalized)."""
    return json.loads(json.dumps({
        'ctids': sorted([oid, list(ctid)] for oid, ctid in facts['ctids'].items()),
        'xmins': sorted([oid, xmin] for oid, xmin in facts['xmins'].items()),
        'layouts': sorted([block, list(layout[:5]), list(layout[5])] for block, layout in facts['layouts'].items()),
        'digest': facts['digest'],
        'min_later_aligned': facts['min_later_aligned'],
        'max_residual': facts['max_residual'],
    }))


def raw_l(files, m, reference):
    l = m['l']
    result = check_l(pg_class_images(files, m['pg_class']), set(l['slot_oids']), set(l['system_oids']),
                     l['min_later'])
    violations = [list(v) for v in result['violations']]
    current = canonical(result['facts'])
    if reference is not None and current != reference:
        violations.append([None, 'bootstrap facts changed'])
    return {'ok': not violations, 'violations': violations[:20], 'facts': current}


def markers(m, groups):
    return {group: {label: bytes.fromhex(value) for label, value in m['canaries'].get(group, {}).items()}
            for group in groups}


def absent(files, everything):
    """Twin A received no traffic: no canary may appear in any of its relation files."""
    if not everything:
        return {'ok': True, 'hits': []}
    hits = set()
    overlap = max(len(v) for v in everything.values()) - 1
    for path in files:
        tail = b''
        with path.open('rb') as source:
            while True:
                chunk = source.read(1024 * 1024)
                if not chunk:
                    break
                data = tail + chunk
                hits.update(label for label, value in everything.items() if value in data)
                tail = data[-overlap:] if overlap else b''
    return {'ok': not hits, 'hits': sorted(hits)}


def inventory(m, twin):
    return {path: (kind, slot) for path, (kind, slot) in m['inventory_' + twin].items()}


def write(path, result):
    pathlib.Path(path).write_text(json.dumps(result, indent=1, sort_keys=True))


def cmd_facts(m):
    files = Files(m['a'])
    result = raw_l(files, m, None)
    write(m['out'], {'label': m['label'], 'raw_l': {k: v for k, v in result.items() if k != 'facts'}})
    if not result['ok']:
        raise SystemExit('bootstrap raw L refused')
    pathlib.Path(m['facts_out']).write_text(json.dumps(result['facts']))


def lsn_report(files, m, inventory_b):
    """Design 5.2 item 7, diagnostic only (owner LSN exception): catalog pages of B whose LSN is older than the
    previous sample, by relation and fork, with their age in WAL bytes. Never a pass/fail input."""
    names = m.get('names', {})
    entries = []
    for path in sorted(files):
        kind = classify_file(path, inventory_b, {int(k): v for k, v in m['states'].items()})
        if kind != 'catalog':
            continue
        relation, fork, segment = crashcap.relation_key(path)
        data = files[path]
        if len(data) % BLOCK:
            continue
        for entry in lsn_diagnostic([data[n:n + BLOCK] for n in range(0, len(data), BLOCK)], m['lsn_since']):
            entries.append({'relation': names.get(relation, relation), 'fork': fork,
                            'block': segment * 131072 + entry['block'], 'age': entry['distance']})
    entries.sort(key=lambda e: -e['age'])
    return {'old_pages': len(entries), 'relations': len({(e['relation'], e['fork']) for e in entries}),
            'oldest': entries[:40]}


def expectation(expect, checks, differences, planted_ok, hits=(), crash_gate=None):
    """A defect run's stated check (design 5.2 table): every named check must fail, every `ok` check pass, and each
    difference pattern must match at least one difference. Returns the unmet items (empty = met)."""
    unmet = []
    # A check that did not apply (None: e.g. no crash claim) neither fails nor passes as stated.
    for name in expect.get('fail', ()):
        if checks.get(name) is not False:
            unmet.append('expected failure: ' + name)
    for name in expect.get('ok', ()):
        if checks.get(name) is not True:
            unmet.append('expected pass: ' + name)
    rendered = ['|'.join(str(x) for x in d) for d in differences]
    for pattern in expect.get('differences', ()):
        if not any(re.search(pattern, d) for d in rendered):
            unmet.append('no difference matching ' + pattern)
    if expect.get('plants') and not planted_ok:
        unmet.append('planted crash cases')
    if expect.get('interrupted_block') and not (crash_gate and crash_gate.get('ok')
                                                and all(crash_gate.get('interrupted') or [None])):
        unmet.append('the interrupted block has no own range')
    if 'physical_hits' in expect and sorted(map(list, expect['physical_hits'])) != sorted(map(list, hits)):
        unmet.append('physical probe hits differ from the stated set')
    return unmet


def cmd_sample(m):
    a, b = Files(m['a']), Files(m['b'])
    reference = json.loads(pathlib.Path(m['facts']).read_text())
    states = {int(slot): state for slot, state in m['states'].items()}
    groups = markers(m, ('expired', 'aborted', 'live'))
    all_markers = {label: value for group in groups.values() for label, value in group.items()}
    every = markers(m, ('all',))['all']
    canaries = sorted(set(every.values()) | set(all_markers.values()))
    inv_a, inv_b = inventory(m, 'a'), inventory(m, 'b')
    # C7b crash gating and provenance (design 5.2): a crash claim is honoured only with both twins' complete
    # pre-restart captures; otherwise nothing is classified and the claim itself fails the run.
    state, images, spans, crash_gate = CrashState(), (), (), None
    pair = {'pair': m.get('pair'), 'endpoints': m.get('endpoints'), 'generation': m.get('crash_generation', 0)}
    if m.get('crash') is not None or pair['generation']:
        # A crashed pair's samples carry its claim (the Rust Run injects it); a claim needs a crashed pair.
        try:
            state, images, spans, records = crashcap.evidence(m.get('crash'), pair)
            # ASTRA-03: the interrupted block of the latest generation, bound by each twin's crash hook at the named
            # point; it counts only when its own range covers decoded WAL (`interrupted_covered`).
            interrupted = [crashcap.MARK_NAMES['block.start'] % {'attempt': r['interrupted'][0],
                                                                 'target': r['interrupted'][1]}
                           if r.get('interrupted') and r.get('interrupted_covered') is True else None
                           for r in records[-2:]]
            crash_gate = {'ok': True, 'generations': pair['generation'], 'redo': list(state.redo_lsn),
                          'end': [r['end'] for r in records], 'images': len(images), 'ranges': len(spans),
                          'interrupted': interrupted}
        except crashcap.CrashRefused as e:
            crash_gate = {'ok': False, 'reason': str(e)}
    page_types = m.get('page_types', {})
    abi = init_abi(m['work'])
    options = dict(pg_class_paths=(m['pg_class'],), live_heap_oids=frozenset(m['live_heap_oids']),
                   retire_all=m['retire_all'], init_abi=abi, catalog_oids=frozenset(m['catalog_oids']),
                   canaries=canaries, gap=None if m['retire_all'] else m['gap'], page_types=page_types)
    comparison = compare(a, b, inv_a, inv_b, states, crash=state, images=images, ranges=spans, **options)
    raw_a, raw_b = raw_l(a, m, reference), raw_l(b, m, reference)
    if m['retire_all']:
        # After retire-all no canary may remain anywhere (the live ones are retired too).
        physical_b = absent(b.relation_files(), every)
    else:
        physical_b = probe(b.relation_files(), groups['expired'], groups['aborted'], groups['live'])
    physical_a = absent(a.relation_files(), every)
    lsn = lsn_report(b, m, inv_b)
    init = sorted(path for path in a if path.endswith('pg_internal.init'))
    plants, planted_ok = [], False
    if m.get('plants'):
        if crash_gate and crash_gate['ok']:
            catalog_paths = [p for p in a if classify_file(p, inv_a, states) == 'catalog']
            run = lambda fa, fb, imgs: compare(fa, fb, inv_a, inv_b, states, crash=state, images=imgs,
                                               ranges=spans, **options)
            plants, planted_ok = crashcap.planted(a, b, catalog_paths, page_types, state, images, spans, run)
        else:
            plants = [{'case': 'all', 'ok': False, 'note': 'no crash evidence'}]
    # Requested plants bind on their outcome (SOL-05): they must have run and behaved, expectation or not.
    plants_failed = bool(m.get('plants')) and not planted_ok
    init_plants = init_planted(a, b, inv_a, inv_b, states, options) if m.get('plants_init') else []
    checks = {'comparison': comparison['comparison_accepted'], 'raw_l_a': raw_a['ok'], 'raw_l_b': raw_b['ok'],
              'physical_b': physical_b['ok'], 'physical_a': physical_a['ok'],
              'crash_gate': None if crash_gate is None else crash_gate['ok']}
    if m.get('plants_init'):
        checks['init_plants'] = bool(init_plants) and all(c['ok'] for c in init_plants)
        plants_failed = plants_failed or not checks['init_plants']
    passed = verdict(comparison, raw_a, raw_b, physical_a, physical_b) and checks['crash_gate'] is not False
    names = m.get('names', {})

    def named(d):
        """`name|path|detail`: the relation's name (system and relay names only) before each difference."""
        if d[0] == 'file_set_or_inventory':
            return [d[0], *d]
        return [names.get(crashcap.relation_key(d[0])[0], d[0]), *d]
    result = {
        'label': m['label'], 'pass': passed, 'retire_all': m['retire_all'], 'checks': checks,
        'logical_equal': comparison['logical_equal'], 'comparison_accepted': comparison['comparison_accepted'],
        'n_differences': len(comparison['differences']),
        'differences': [named(list(d)) for d in comparison['differences'][:40]],
        'crash_gate': crash_gate,
        'crash_zero_fill': len(comparison['crash_zero_fill']),
        'crash_pages': [{'page': list(e['page']), 'differing_bytes': e['differing_bytes'],
                         'images': [{'twin': i.twin, 'lsn': i.lsn, 'hole_offset': i.hole_offset,
                                     'hole_length': i.hole_length, 'range': name} for i, name in e['images']]}
                        for e in comparison['crash_zero_fill']],
        'plants': plants,
        'init_plants': init_plants,
        'raw_l_a': {'ok': raw_a['ok'], 'violations': raw_a['violations']},
        'raw_l_b': {'ok': raw_b['ok'], 'violations': raw_b['violations']},
        'physical_b': {'ok': physical_b['ok'], 'hits': [list(h) if isinstance(h, tuple) else h
                                                         for h in physical_b['hits']]},
        'physical_a': physical_a,
        'probe_groups': {group: sorted(values) for group, values in groups.items()},
        'lsn_diagnostic': lsn,
        'lsn_old_pg_class_pages': len(lsn_diagnostic(pg_class_images(b, m['pg_class']), m['lsn_since'])),
        'init_files_a': init, 'init_files_b': sorted(path for path in b if path.endswith('pg_internal.init')),
        'files': [len(a), len(b)],
    }
    expect = m.get('expect')
    if expect is not None:
        rendered = [named(list(d)) for d in comparison['differences']]
        unmet = expectation(expect, checks, rendered, planted_ok,
                            [list(h) for h in physical_b['hits'] if isinstance(h, (list, tuple))], crash_gate)
        result['expectation'] = {'stated': expect, 'unmet': unmet, 'met': not unmet}
    result['plants_failed'] = plants_failed
    write(m['out'], result)
    if plants_failed:
        raise SystemExit('requested plants did not run or misbehaved: ' + m['label'])
    if expect is not None:
        if unmet:
            raise SystemExit('expectation not met: ' + m['label'])
    elif not passed:
        raise SystemExit('twin sample refused: ' + m['label'])


def init_planted(a, b, inv_a, inv_b, states, options):
    """Defect 10's init-file view on this real sample (decision D2): in B's relcache init files, the first relation's
    `relpages` (an item ANALYZE writes, rd_rel bytes 96-99) is changed: the init predicate must refuse exactly that
    file with `init_catalog_fields`; a byte inside the excluded RelationData of that relation is changed: the
    predicate must still accept (the control that the refusal comes from a catalog-derived item, not from framing).
    Both the shared (`global`) and the database init file must be present on both sides (SOL-11)."""
    cases = []
    paths = sorted(p for p in set(a) | set(b) if p.endswith('pg_internal.init'))
    if not any(p == 'global/pg_internal.init' for p in paths) or not any(p.startswith('base/') for p in paths):
        return [{'ok': False, 'note': 'shared or database init file missing'}]
    for path in paths:
        if path not in a or path not in b:
            cases.append({'path': path, 'ok': False, 'note': 'init file missing on one side'})
            continue
        data = b[path]
        relation_size = options['init_abi']['relation_size']
        form_at = 4 + 8 + relation_size + 8
        # The files always differ in excluded process pointers; the precondition is that the predicate accepts them.
        if len(data) < form_at + 144 or not compare({path: a[path]}, {path: data}, inv_a, inv_b, states,
                                                    **options)['comparison_accepted']:
            cases.append({'path': path, 'ok': False, 'note': 'init predicate already refuses or file too short'})
            continue
        for name, offset, want_refused in (('relpages of the first relation', form_at + 96, True),
                                           ('excluded RelationData byte', 4 + 8 + 40, False)):
            planted = bytearray(data)
            planted[offset] ^= 0x01
            result = compare({path: a[path]}, {path: bytes(planted)}, inv_a, inv_b, states, **options)
            differences = [list(d) for d in result['differences']]
            # ASTRA-07: the verdict as well as the diagnostic.
            ok = (differences == ([[path, 'init_catalog_fields']] if want_refused else [])
                  and result['comparison_accepted'] is (not want_refused))
            cases.append({'path': path, 'case': name, 'differences': differences,
                          'accepted': result['comparison_accepted'], 'ok': ok})
    return cases


def cmd_capture(m):
    """C7b: one stopped, crashed twin's retained pg_wal and pg_control -> image metadata (crashcap.capture)."""
    try:
        record = crashcap.capture(m)
    except (crashcap.CrashRefused, subprocess.SubprocessError, OSError, KeyError, ValueError) as e:
        write(m['out'], {'twin': m['twin'], 'complete': False, 'reason': type(e).__name__ + ': ' + str(e)})
        raise SystemExit('capture refused: ' + m['twin'])
    write(m['out'], record)


def cmd_recovery(m):
    """C7b ASTRA-01: after the restart, bind a capture's end to the twin's own recovery (crashcap.recovery)."""
    try:
        record = crashcap.recovery(m)
    except (crashcap.CrashRefused, subprocess.SubprocessError, OSError, KeyError, ValueError) as e:
        write(m['out'], {'recovered': False, 'reason': type(e).__name__ + ': ' + str(e)})
        raise SystemExit('recovery binding refused')
    write(m['out'], record)


def cmd_post(m):
    """C7b post-block snapshot (design 5.2 item 3): pg_class of both twins right after a chosen block, before the
    next block runs (taken under the next block's exclusive hold). Raw L on each against the bootstrap facts, and the
    pg_class comparison with the live masks. Any failure raises unless `expect` states it."""
    reference = json.loads(pathlib.Path(m['facts']).read_text())
    states = {int(slot): state for slot, state in m['states'].items()}
    snap = {}
    for twin in ('a', 'b'):
        root = pathlib.Path(m[twin])
        snap[twin] = {str(p.relative_to(root)): p.read_bytes() for p in sorted(root.rglob('*')) if p.is_file()}
    raw_a, raw_b = raw_l(snap['a'], m, reference), raw_l(snap['b'], m, reference)
    comparison = compare(snap['a'], snap['b'], inventory(m, 'a'), inventory(m, 'b'), states,
                         pg_class_paths=(m['pg_class'],), live_heap_oids=frozenset(m['live_heap_oids']))
    checks = {'comparison': comparison['comparison_accepted'], 'raw_l_a': raw_a['ok'], 'raw_l_b': raw_b['ok']}
    result = {'label': m['label'], 'block': m.get('block'), 'checks': checks, 'pass': all(checks.values()),
              'differences': [list(d) for d in comparison['differences'][:40]],
              'raw_l_a': {'ok': raw_a['ok'], 'violations': raw_a['violations']},
              'raw_l_b': {'ok': raw_b['ok'], 'violations': raw_b['violations']},
              'pages': len(snap['b'].get(m['pg_class'], b'')) // BLOCK}
    expect = m.get('expect')
    if expect is not None:
        names = m.get('names', {})
        rendered = [[names.get(crashcap.relation_key(d[0])[0], d[0]) if d[0] != 'file_set_or_inventory' else d[0],
                     *d] for d in comparison['differences']]
        unmet = expectation(expect, checks, rendered, True)
        result['expectation'] = {'stated': expect, 'unmet': unmet, 'met': not unmet}
    write(m['out'], result)
    if (expect is not None and unmet) or (expect is None and not result['pass']):
        raise SystemExit('post-block snapshot refused: ' + m['label'])


def cmd_finish(run):
    """Replay the deadline lifecycle: each event's deadline must have been sampled exactly then, by a passing
    sample, and nothing may stay pending at the end."""
    deadlines = Deadlines()
    for e in run['events']:
        deadlines.add(Event(e['name'], e['kind'], e['at'], e['residual']))
    passed = {s['at'] for s in run['samples'] if s['pass']}

    def check(event, deadline):
        if deadline not in passed:
            raise ValueError('deadline without a passing sample: ' + event.name)

    for at in sorted({s['at'] for s in run['samples']}):
        deadlines.sample_due(at, check)
    deadlines.finish()
    write(run['out'], {'events': len(run['events']), 'samples': len(run['samples']), 'finished': True})


def main(argv):
    modes = {'facts': cmd_facts, 'sample': cmd_sample, 'finish': cmd_finish, 'capture': cmd_capture,
             'post': cmd_post, 'recovery': cmd_recovery}
    if len(argv) != 3 or argv[1] not in modes:
        raise SystemExit('usage: binding.py facts|sample|finish|capture|post|recovery MANIFEST')
    manifest = json.loads(pathlib.Path(argv[2]).read_text())
    modes[argv[1]](manifest)


if __name__ == '__main__':
    main(sys.argv)
