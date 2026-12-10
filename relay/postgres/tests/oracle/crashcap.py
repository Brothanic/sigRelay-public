"""META042 C7b: pre-restart WAL capture, crash evidence and the planted crash self-tests (design 5.2, R4-S1).

This module is the C7b crash API that C8's twin-crash matrix reuses (README "C7b API"):

- `build_capture(work)`: compiles `wal_capture.c` against the pinned server headers, the pinned source tree's
  `xlogreader.c` and its frontend libraries (the reader pg_waldump and recovery use); cached per work directory.
- `capture(manifest)`: on a retained copy of a **stopped, crashed** twin (`global/pg_control` and `pg_wal`): the
  copy equals the stopped source's `pg_wal` byte for byte; the source has no `postmaster.pid`; `pg_controldata`
  reports no CRC warning and the state `in production` (a crash); the reader starts at the checkpoint REDO record,
  reads like recovery to the end of valid WAL (PostgreSQL's own page- and record-header validation decides that end),
  refuses a missing interior segment or any I/O error, and reaches the flushed position observed before the stop; the
  pinned `pg_waldump` must decode the same records and stop after the same last record. The record is bound to the
  pair, the endpoint, the crash point, the generation and the cut, with the attribution marks and the block the crash
  hook found active.
- `recovery(manifest)`: after the restart, the restarted twin's first new record must start at the decoded end with
  `xl_prev` = the last decoded record (PostgreSQL's recovery replayed exactly what the capture decoded); writes the
  `recovery.json` that `evidence` requires beside each capture.
- `evidence(claim, binding)`: from every crash generation's two captures and attribution marks, the `CrashState`, the
  `Image` list and the maintenance ranges for `oracle.compare`. The claim must belong to this pair, these endpoints
  and exactly this many generations; any missing, incomplete, foreign or non-crash capture refuses here
  (`CrashRefused`): nothing is classified and the run fails (design 5.2 provenance and gating).
- `ranges(capture, marks, twin)`: REDO..end partitioned by the attribution marks maintenance emitted (each block's
  start and end, keyed by attempt and position, and the data freezes): every image belongs to exactly one named
  range, an interrupted block's own range included.
- `planted(...)`: the planted crash self-tests on a real crash sample (defects 13 and 15, R4-S1), each judged on its
  exact block, with an unplanted control.

Nothing here prints page or marker bytes; results carry paths, block numbers, LSNs and counts.
"""
import json
import os
import pathlib
import re
import subprocess
import sys

from crash import CrashState, Image
from pages import BLOCK, Page, masked
from wal import relation_path

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import build

FORKS = ('main', 'fsm', 'vm', 'init')
# The kept length of a helper refusal label. TWIN-BINDING-RECYCLE: room for its metadata (phase, segment names, page
# LSN, errno), which never includes WAL data.
LABEL = 320


class CrashRefused(ValueError):
    """Crash evidence is missing, incomplete or not a crash: no page may be classified."""


def pg_bin(name):
    return build.prefix() / 'bin' / name


def build_capture(work):
    """The capture binary for the pinned engine, built once per work directory."""
    work = pathlib.Path(work).resolve()
    binary = work / 'wal_capture'
    if binary.is_file():
        return binary
    config = str(pg_bin('pg_config'))
    run = lambda *args: subprocess.run([config, *args], stdout=subprocess.PIPE, check=True,
                                       timeout=30).stdout.decode().strip()
    version = run('--version')
    match = re.fullmatch(r'PostgreSQL (18\.[0-9]+)', version)
    if not match:
        raise CrashRefused('unqualified engine version')
    source = build.engine_dir() / 'xlogreader.c'
    if not source.is_file():
        raise CrashRefused('pinned xlogreader source missing')
    cc = os.environ.get('CC', 'cc')
    building = work / 'wal_capture.partial'
    subprocess.run([cc, '-O1', '-DFRONTEND', '-I', run('--includedir-server'), '-I', run('--includedir'),
                    '-o', str(building), str(HERE / 'wal_capture.c'), str(source), '-L', run('--libdir'),
                    '-lpgcommon', '-lpgport'], check=True, timeout=300,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    building.rename(binary)
    return binary


def controldata(datadir):
    """pg_controldata fields; refuses a control file whose stored CRC does not match (pg_controldata only warns)."""
    run = subprocess.run([str(pg_bin('pg_controldata')), str(datadir)], stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, timeout=30,
                         env={'LC_ALL': 'C', 'PATH': os.environ.get('PATH', '/usr/bin:/bin')})
    if run.returncode or run.stderr.strip():
        raise CrashRefused('pg_controldata refused or warned (control file CRC)')
    fields = {}
    for line in run.stdout.decode().splitlines():
        key, _, value = line.partition(':')
        fields[key.strip()] = value.strip()
    return fields


def lsn(text):
    hi, lo = text.split('/')
    return (int(hi, 16) << 32) | int(lo, 16)


BINDING = ('pair', 'twin', 'endpoint', 'point', 'generation', 'cut')


def capture(m):
    """One stopped twin's retained copy -> capture record (raises CrashRefused on anything short of complete)."""
    copy = pathlib.Path(m['copy'])
    source = pathlib.Path(m['endpoint']) / 'data'
    if (source / 'postmaster.pid').exists() or (copy / 'postmaster.pid').exists():
        raise CrashRefused('capture of a running cluster')
    fields = controldata(copy)
    state = fields.get('Database cluster state')
    if state != 'in production':
        # A clean stop says "shut down": not a crash, so there is nothing a crash exception could cover.
        raise CrashRefused('cluster state is not a crash: ' + str(state))
    redo = lsn(fields["Latest checkpoint's REDO location"])
    timeline = int(fields["Latest checkpoint's TimeLineID"])
    segment = int(fields['Bytes per WAL segment'])
    # ASTRA-01: the copy is the stopped source's WAL, file for file and byte for byte (the source is still stopped).
    if same_wal(copy / 'pg_wal', source / 'pg_wal') is not True:
        raise CrashRefused('retained WAL differs from the stopped source')
    marks = checked_marks(m.get('marks'))
    binary = build_capture(m['work'])
    run = subprocess.run([str(binary), str(copy / 'pg_wal'), str(timeline), str(segment), str(redo),
                          str(int(m['min_end']))], stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=600)
    if run.returncode:
        # The helper's fatal messages are fixed labels (no WAL data); keep the last one as the reason.
        lines = [l for l in run.stderr.decode(errors='replace').splitlines() if 'error:' in l]
        raise CrashRefused('WAL capture refused: ' + (lines[-1].split('error:', 1)[1].strip()[:LABEL] if lines else
                                                       'exit %d' % run.returncode))
    images, runs, complete = [], 0, None
    for line in run.stdout.decode().splitlines():
        record = json.loads(line)
        if 'image' in record:
            images.append(record)
        elif 'xid' in record:
            runs += 1
        elif record.get('complete'):
            complete = record
        else:
            raise CrashRefused('unexpected capture line')
    if complete is None or complete['redo'] != redo or complete['images'] != len(images):
        raise CrashRefused('incomplete capture')
    # ASTRA-01: the pinned pg_waldump (the same tree's reader, its own page reading) must decode the same records from
    # REDO and stop after the same last record. Where the WAL ends is PostgreSQL's decision; `recovery()` later binds it
    # to the restarted twin's own recovery.
    count, last = waldump(copy / 'pg_wal', redo, timeline)
    if count != complete['records'] or last != complete['last_record']:
        raise CrashRefused('pg_waldump decodes a different WAL extent')
    interrupted, covered = interrupted_block(m.get('interrupted'), marks, complete['end'])
    record = {key: m[key] for key in BINDING}
    record.update({'marks': marks, 'interrupted': interrupted, 'interrupted_covered': covered,
                   'last_record': complete['last_record'], 'waldump_records': count,
                   # A last record aborted for a piece never flushed (PostgreSQL's reader decided; 0 otherwise).
                   'missing_contrecord': complete.get('missing_contrecord', 0)})
    record.update({'crashed': True, 'complete': True, 'redo': redo, 'end': complete['end'], 'timeline': timeline,
                   'records': complete['records'], 'end_reason': complete['end_reason'], 'segment': segment,
                   'state': state, 'images': images, 'xid_runs': runs})
    return record


def waldump(wal, redo, timeline):
    """(records, last record LSN) decoded by the pinned pg_waldump from `redo` to the end of valid WAL."""
    run = subprocess.run([str(pg_bin('pg_waldump')), '-p', str(wal), '-t', str(timeline), '-s',
                          '%X/%X' % (redo >> 32, redo & 0xffffffff)], stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, timeout=900, env={'LC_ALL': 'C', 'PATH': os.environ.get('PATH', '')})
    count, last = 0, None
    for line in run.stdout.decode(errors='replace').splitlines():
        found = re.search(r' lsn: ([0-9A-F]+/[0-9A-F]+), prev ', line)
        if found:
            count += 1
            last = lsn(found[1])
    if not count:
        raise CrashRefused('pg_waldump decoded nothing')
    return count, last


def interrupted_block(requested, marks, end):
    """ASTRA-03: the block that was active when the named crash point fired (bound by the crash hook itself). Its start
    mark must exist and be the last mark inside the decoded WAL; it covers decoded WAL when that start lies before the
    decoded end (a mark is a record boundary). Returns (block, covered)."""
    if requested is None:
        return None, None
    starts = [i for i, mk in enumerate(marks) if mk[0] == 'block.start' and list(mk[1:3]) == list(requested)]
    if not starts:
        raise CrashRefused('the interrupted block has no start mark')
    i = starts[-1]
    if any(mk[3] <= end for mk in marks[i + 1:]):
        raise CrashRefused('attribution marks after the interrupted block inside the decoded WAL')
    return list(requested), marks[i][3] < end


def recovery(m):
    """ASTRA-01: bind a capture's end to PostgreSQL's recovery. On the restarted twin's own pg_wal, the first record
    after crash recovery must start at the capture's decoded end with xl_prev = its last record (xlog.c:6059-6060) and
    be recovery's own end-of-recovery checkpoint; for a capture whose last record was aborted for a piece never
    flushed (`missing_contrecord`), recovery's XLOG_OVERWRITE_CONTRECORD of exactly that record comes first (wal_capture
    --continuation). When that missing piece is in a later segment, the helper binds directly to the overwrite record at
    the missing page (the aborted record's own segment may already be recycled). Returns the recovery record that
    `evidence` requires beside the capture."""
    path = pathlib.Path(m['capture'])
    record = json.loads(path.read_text())
    if record.get('complete') is not True or record.get('endpoint') != m['endpoint']:
        raise CrashRefused('recovery binding for a foreign or incomplete capture')
    binary = build_capture(m['work'])
    run = subprocess.run([str(binary), '--continuation', str(pathlib.Path(m['endpoint']) / 'data' / 'pg_wal'),
                          str(record['timeline']), str(record.get('segment', 0)), str(record['end']),
                          str(record['last_record']), str(record.get('missing_contrecord', 0))],
                         stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
    if run.returncode:
        lines = [l for l in run.stderr.decode(errors='replace').splitlines() if 'error:' in l]
        raise CrashRefused('recovery binding refused: ' + (lines[-1].split('error:', 1)[1].strip()[:LABEL]
                                                           if lines else 'exit %d' % run.returncode))
    out = json.loads(run.stdout.decode().strip().splitlines()[-1])
    result = {key: record[key] for key in BINDING}
    result.update({'recovered': True, 'end': record['end'], 'last_record': record['last_record'],
                   'first_after_recovery': out['at'], 'overwrite_contrecord': out.get('overwrite', 0),
                   # TWIN-BINDING-RECYCLE: where the reader started (the decoded end, or the missing page directly).
                   'read_from': out.get('read_from', 0)})
    return result


def same_wal(copy, source):
    """Whether two pg_wal directories hold the same regular files with the same bytes."""
    def files(d):
        return {p.name: p for p in sorted(pathlib.Path(d).iterdir()) if p.is_file()}
    left, right = files(copy), files(source)
    if set(left) != set(right):
        return False
    return all(left[n].read_bytes() == right[n].read_bytes() for n in left)


def checked_marks(marks):
    """Attribution marks as recorded, in order: known kinds, integer attempts, non-decreasing LSNs (never sorted)."""
    out = []
    for mark in marks or []:
        if (len(mark) != 4 or mark[0] not in MARK_NAMES or not isinstance(mark[1], int)
                or not (mark[2] is None or isinstance(mark[2], int)) or not isinstance(mark[3], int)):
            raise CrashRefused('attribution mark')
        if out and mark[3] < out[-1][3]:
            raise CrashRefused('attribution marks out of order')
        out.append(list(mark))
    return out


def load(path, expected):
    """A capture record, which must be complete and carry exactly the expected binding."""
    try:
        record = json.loads(pathlib.Path(path).read_text())
    except (OSError, ValueError) as e:
        raise CrashRefused('capture unreadable') from e
    if (record.get('crashed') is not True or record.get('complete') is not True
            or not isinstance(record.get('redo'), int) or not isinstance(record.get('end'), int)):
        raise CrashRefused('capture incomplete')
    if any(record.get(key) != expected[key] for key in BINDING):
        raise CrashRefused('capture bound to another pair, endpoint, point, generation or cut')
    return record


MARK_NAMES = {'block.start': 'attempt %(attempt)d block at %(target)s',
              'block.end': 'after attempt %(attempt)d block at %(target)s (serving, burns)',
              'data_freeze.start': 'attempt %(attempt)d data freezes',
              'data_freeze.end': 'after attempt %(attempt)d data freezes (serving, burns)'}


def ranges(record, marks, twin):
    """(twin, start, end, name) partitioning [REDO, end] by the attribution marks (kind, attempt, target, lsn), in
    their recorded order (ASTRA-03: out-of-order input refuses; it is never sorted)."""
    # A mark is the WAL insert position when it was passed: after an immediate stop, records inserted but never
    # written are lost, so marks beyond the decoded end (necessarily a tail: the order is checked) partition nothing.
    named = [(at, MARK_NAMES[kind] % {'attempt': attempt, 'target': target})
             for kind, attempt, target, at in checked_marks(marks) if at <= record['end']]
    if not named:
        raise CrashRefused('no attribution mark inside the capture')
    before = [n for n in named if n[0] <= record['redo']]
    start = record['redo']
    name = before[-1][1] if before else 'before the first attribution mark'
    out = []
    for at, label in (n for n in named if n[0] > record['redo']):
        if at > start:
            out.append((twin, start, at, name))
        start, name = at, label
    out.append((twin, start, record['end'] + 1, name))
    return out


def evidence(claim, binding):
    """CrashState, images and ranges of every crash generation of this pair; refuses (CrashRefused) unless each
    generation has both complete captures bound to this pair, these endpoints, its point, generation and cut."""
    generations = binding.get('generation', 0)
    if not isinstance(claim, dict):
        raise CrashRefused('crashed pair sampled without its crash claim')
    if claim.get('pair') != binding['pair'] or not generations:
        raise CrashRefused('crash claim for another pair or a pair that never crashed')
    entries = claim.get('generations') or []
    if [e.get('generation') for e in entries] != list(range(1, generations + 1)):
        raise CrashRefused('crash claim does not cover every crash generation')
    images, spans, records, redo = [], [], [], [None, None]
    for entry in entries:
        if len(entry.get('captures', ())) != 2 or entry.get('endpoints') != binding['endpoints']:
            raise CrashRefused('crash claim for other endpoints')
        for i, (path, twin) in enumerate(zip(entry['captures'], 'ab')):
            expected = {'pair': binding['pair'], 'twin': twin, 'endpoint': binding['endpoints'][i],
                        'point': entry['point'], 'generation': entry['generation'], 'cut': entry['cut']}
            record = load(path, expected)
            # ASTRA-01: the capture's end is bound to the twin's own recovery (written after its restart).
            try:
                bound = json.loads((pathlib.Path(path).parent / 'recovery.json').read_text())
            except (OSError, ValueError) as e:
                raise CrashRefused('crash capture without its recovery binding') from e
            if (bound.get('recovered') is not True or any(bound.get(k) != expected[k] for k in BINDING)
                    or (bound.get('end'), bound.get('last_record')) != (record['end'], record['last_record'])):
                raise CrashRefused('recovery binding does not match the capture')
            records.append(record)
            redo[i] = record['redo'] if redo[i] is None else min(redo[i], record['redo'])
            for im in record['images']:
                if im['fork'] not in range(4):
                    raise CrashRefused('capture fork')
                images.append(Image(twin, relation_path((im['tablespace'], im['database'], im['node'])),
                                    FORKS[im['fork']], im['block'], im['lsn'], bool(im['apply']),
                                    im['hole_offset'], im['hole_length']))
            # ASTRA-03: the marks are the capture's own (bound with it); a claim's copy must agree.
            if entry.get('marks_' + twin) not in (None, record.get('marks')):
                raise CrashRefused('claim marks differ from the capture')
            spans.extend((t, s, e, 'generation %d: %s' % (entry['generation'], n))
                         for t, s, e, n in ranges(record, record.get('marks'), twin))
    state = CrashState(both_crashed=True, wal_complete=True, redo_lsn=tuple(redo))
    return state, images, spans, records


def relation_key(path):
    """(relation path, fork, segment) of a relation file; other files (pg_control, relmapper, init) map to themselves."""
    match = re.fullmatch(r'(.+?/\d+)(?:_(fsm|vm|init))?(?:\.(\d+))?', path)
    if match is None:
        return path, None, 0
    return match[1], match[2] or 'main', int(match[3] or 0)


def free_offsets(page):
    return [i for i in range(page.lower, page.special) if page.free(i)]


def catalog_pages(a, b, catalog_paths, page_types):
    """Main-fork catalog pages of known type present in both snapshots: (path, block, offset, kind, page_a, page_b).
    pg_class is listed last: its live slot rows carry masked fields."""
    order = sorted(catalog_paths, key=lambda p: (p.endswith('/1259') or '/1259.' in p, p))
    for path in order:
        relation, fork, segment = relation_key(path)
        kind = page_types.get(relation)
        if fork != 'main' or kind not in ('heap', 'btree') or path not in a or path not in b:
            continue
        left, right = a[path], b[path]
        for offset in range(0, min(len(left), len(right)), BLOCK):
            try:
                pa = Page(left[offset:offset + BLOCK], heap=kind == 'heap')
                pb = Page(right[offset:offset + BLOCK], heap=kind == 'heap')
            except ValueError:
                continue
            yield path, segment * 131072 + offset // BLOCK, offset, kind, pa, pb


def has_image(images, twin, relation, block):
    return any((i.twin, i.relation, i.fork, i.block) == (twin, relation, 'main', block) for i in images)


def applicable(images, twin, relation, block, redo, spans):
    """Images that qualify the zero side: applicable, omitted hole, at or above REDO, in exactly one range."""
    return [i for i in images if (i.twin, i.relation, i.fork, i.block) == (twin, relation, 'main', block)
            and i.apply and i.hole_length > 0 and i.lsn >= redo
            and sum(1 for t, s, e, _ in spans if t == twin and s <= i.lsn < e) == 1]


def with_page(files, path, offset, page):
    data = bytearray(files[path])
    data[offset:offset + BLOCK] = page
    return bytes(data)


def plan_plants(a, b, catalog_paths, page_types, state, images, spans):
    """Deterministic pages for each planted case on this real crash sample (equal pages, same lower/special):

    - defect 13: the zero side Z has a qualifying image; an occupied byte that is zero in Z is set nonzero on the
      other side. Every classification condition holds except "in free space", so only that check can refuse it;
    - defect 15: a page with no image in either capture; a free byte zero on one side is set nonzero on the other
      (the zero-fill shape without provenance);
    - R4-S1 control: Z has a qualifying image; a free byte zero in Z is set nonzero on the other side (classified);
      negatives: that image non-applicable, or with a zero hole length (refused).
    """
    d13 = d15 = s1 = None
    for path, block, offset, kind, pa, pb in catalog_pages(a, b, catalog_paths, page_types):
        if not (masked(pa.data) == masked(pb.data) and (pa.lower, pa.special) == (pb.lower, pb.special)):
            continue
        relation = relation_key(path)[0]
        free = [i for i in free_offsets(pa) if pb.free(i)]
        for zero, page in (('a', pa), ('b', pb)):
            found = applicable(images, zero, relation, block, state.redo(zero), spans)
            if not found:
                continue
            if d13 is None:
                occupied = sorted(i for i in page.occupied if page.data[i] == 0)
                if occupied:
                    d13 = (path, block, offset, zero, occupied[len(occupied) // 2])
            if s1 is None:
                at = [i for i in free if page.data[i] == 0]
                if at:
                    s1 = (path, block, offset, zero, at[0], found)
        if d15 is None and free and not has_image(images, 'a', relation, block) \
                and not has_image(images, 'b', relation, block):
            at = [i for i in free if pa.data[i] == 0]
            if at:
                d15 = (path, block, offset, 'a', at[0])
        if d13 and d15 and s1:
            break
    return d13, d15, s1


def plant(a, b, path, offset, zero, at):
    """The page pair with a nonzero byte at `at` on the side opposite `zero` (single-file maps)."""
    other = b if zero == 'a' else a
    page = bytearray(other[path][offset:offset + BLOCK])
    page[at] = 0x5a
    planted = {path: with_page(other, path, offset, page)}
    return ({path: a[path]}, planted) if zero == 'a' else (planted, {path: b[path]})


def planted(a, b, catalog_paths, page_types, state, images, spans, run_compare):
    """Run each planted case on its own page; returns per-case results and whether all behaved.

    Each case first runs its unplanted control (the same file pair, which must compare accepted with no difference
    and nothing classified), then the plant, which must change exactly the planted relation/fork/block: refused there
    and nowhere else, or classified there and nowhere else. `run_compare(fa, fb, images)` compares two single-file
    maps under the sample's crash state."""
    d13, d15, s1 = plan_plants(a, b, catalog_paths, page_types, state, images, spans)
    cases = []

    def case(name, page, control, planted_pair, image_set, want_classified):
        path, block = page
        before = run_compare(*control, image_set)
        result = run_compare(*planted_pair, image_set)
        clean = before['comparison_accepted'] and not before['differences'] and not before['crash_zero_fill']
        refused = [list(d) for d in result['differences']]
        classified = [list(e['page']) for e in result['crash_zero_fill']]
        relation = relation_key(path)[0]
        exact = [path, block]
        # ASTRA-07: the binding's verdict as well as the exact diagnostic.
        accepted = result['comparison_accepted']
        if want_classified:
            ok = clean and accepted is True and not refused and classified == [[relation, 'main', block]]
        else:
            ok = clean and accepted is False and refused == [exact] and not classified
        cases.append({'case': name, 'path': path, 'block': block, 'control_clean': clean, 'accepted': accepted,
                      'refused': refused,
                      'classified': classified, 'expected': 'classified' if want_classified else 'refused',
                      'ok': ok})

    missing = [n for n, v in (('defect13', d13), ('defect15', d15), ('r4_s1', s1)) if v is None]
    if missing:
        return [{'case': n, 'ok': False, 'note': 'no suitable page in this sample'} for n in missing], False
    path, block, offset, zero, at = d13
    case('defect13 occupied byte, zero side with provenance', (path, block), ({path: a[path]}, {path: b[path]}),
         plant(a, b, path, offset, zero, at), images, False)
    path, block, offset, zero, at = d15
    case('defect15 free-space zero fill without an image', (path, block), ({path: a[path]}, {path: b[path]}),
         plant(a, b, path, offset, zero, at), images, False)
    path, block, offset, zero, at, found = s1
    pair = plant(a, b, path, offset, zero, at)
    control = ({path: a[path]}, {path: b[path]})
    case('r4_s1 control: applicable image with an omitted hole', (path, block), control, pair, images, True)
    keep = [i for i in images if i not in found]
    for label, change in (('non-applicable image', {'apply': False}),
                          ('zero-hole image', {'hole_length': 0, 'hole_offset': 0})):
        altered = keep + [Image(**{**i.__dict__, **change}) for i in found]
        case('r4_s1 ' + label, (path, block), control, pair, altered, False)
    return cases, all(c['ok'] for c in cases)
