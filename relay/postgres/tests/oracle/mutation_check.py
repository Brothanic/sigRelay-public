"""Reproduce C7a regression mutants in isolated disposable copies.

Round 3 retains the original thirteen variants, adds the both-crashed M1
mutant, and adds eight variants for the requested should-test pins. This is
our own 22-variant list, not an exact replay of the 25 edits from the prior review.
Never edits source under test. Synthetic Python tests only; no engine/device.
"""
import argparse
import ast
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

# Exact one-match patches make a changed target an error, never a killed mutant.
MUTATIONS = (
    ('whole-live-tuple', 'pages.py',
     '        for offset, length in fields.values():',
     "        for offset, length in ((0, item.length - head['hoff']),):"),
    ('retire-all-live-mask', 'oracle.py',
     "if path in pg_class_paths and fork == 'main' and not retire_all:",
     "if path in pg_class_paths and fork == 'main':"),
    ('missing-live-positive-control', 'harness.py',
     "and all(('live', label) in hits for label in live)", 'and True'),
    ('drop-chunk-tail', 'harness.py',
     "tail = data[-overlap:] if overlap else b''", "tail = b''"),
    ('neither-side-zero', 'crash.py', '        if ma[i] and mb[i]:', '        if False:'),
    ('ignore-pd-lower', 'crash.py',
     'if (pa.lower, pa.special) != (pb.lower, pb.special):', 'if pa.special != pb.special:'),
    ('ignore-pd-special', 'crash.py',
     'if (pa.lower, pa.special) != (pb.lower, pb.special):', 'if pa.lower != pb.lower:'),
    ('ambiguous-attribution', 'crash.py', '            if len(names) == 1:', '            if names:'),
    ('duplicate-slot-row', 'lcheck.py',
     "                if oid in ctids:\n                    violations.append((block, 'duplicate slot row'))",
     '                if oid in ctids:\n                    pass'),
    ('backward-next-xid', 'files.py',
     "0 <= right['nextXid'] - left['nextXid'] <= gap", "abs(right['nextXid'] - left['nextXid']) <= gap"),
    ('duplicate-wal-id', 'wal.py', 'block_id > 32 or block_id <= last_id', 'block_id > 32 or block_id < last_id'),
    ('descending-wal-id', 'wal.py', 'block_id > 32 or block_id <= last_id', 'block_id > 32 or block_id == last_id'),
    ('relmapper-crc', 'files.py',
     "if crc32c(data[:520]) != struct.unpack_from('<I', data, 520)[0]:", 'if False:'),
    ('both-crashed-gate', 'crash.py',
     'self.both_crashed and self.wal_complete', 'self.wal_complete'),
    ('skip-nonlive-slot-pages', 'lcheck.py',
     'if not any(oid in slot_oids for _, _, oid in rows):',
     "if not any(oid in slot_oids and head['live'] for _, head, oid in rows):"),
    ('drop-sticky-sample-failure', 'harness.py',
     '            except BaseException:\n                self.failed = True\n                raise',
     '            except BaseException:\n                pass\n                raise'),
    ('allow-bootstrap-dead-lp', 'lcheck.py', 'if item.flags == DEAD:', 'if False:'),
    ('allow-bare-heap-only-system', 'lcheck.py',
     'allowed_hot = oid in system_oids and item.number in redirect_targets',
     'allowed_hot = oid in system_oids'),
    ('verdict-wal-without-ready', 'oracle.py',
     "or comparison['crash'].ready", "or comparison['crash'].wal_complete"),
    ('allow-short-null-prefix', 'pages.py',
     "if natts < 31 or head['hoff'] <", "if head['hoff'] <"),
    ('mask-width-eight', 'pages.py',
     "return bytearray(b'\\0' * 10 + data[10:])", "return bytearray(b'\\0' * 8 + data[8:])"),
    ('mask-width-twelve', 'pages.py',
     "return bytearray(b'\\0' * 10 + data[10:])", "return bytearray(b'\\0' * 12 + data[12:])"),
)


def run_tests(source, log):
    result = subprocess.run([sys.executable, '-B', '-m', 'unittest', 'discover', '-s', str(source)],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30)
    log.write_bytes(result.stdout)
    return result.returncode, result.stdout.decode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--scratch', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    args.scratch.mkdir(parents=True, exist_ok=True)
    source = Path(__file__).resolve().parent
    code, _ = run_tests(source, args.output / 'baseline.log')
    if code:
        raise RuntimeError('mutation baseline must pass')
    rows = []
    for name, filename, before, after in MUTATIONS:
        with tempfile.TemporaryDirectory(prefix=name + '-', dir=args.scratch) as temp:
            isolated = Path(temp) / 'oracle'
            shutil.copytree(source, isolated, ignore=shutil.ignore_patterns('__pycache__'))
            target = isolated / filename
            text = target.read_text()
            if text.count(before) != 1:
                raise RuntimeError('mutation target not unique: ' + name)
            changed = text.replace(before, after)
            ast.parse(changed)  # A syntax error is not a killed mutant.
            target.write_text(changed)
            code, output = run_tests(isolated, args.output / (name + '.log'))
            killed = code != 0 and 'FAILED (failures=' in output
            rows.append({'mutation': name, 'file': filename, 'killed': killed, 'exit': code})
    result = {'baseline_pass': True, 'mutations': rows,
              'killed': sum(row['killed'] for row in rows),
              'survived_or_invalid': sum(not row['killed'] for row in rows)}
    (args.output / 'results.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result))
    return int(result['survived_or_invalid'] != 0)


if __name__ == '__main__':
    raise SystemExit(main())
