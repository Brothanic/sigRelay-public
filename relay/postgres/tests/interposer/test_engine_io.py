"""C8 real PostgreSQL commit unlink/truncate faults, using an isolated preload environment."""
import itertools
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
import cluster
from check import check


class EngineIO(unittest.TestCase):
    def test_empty_relation_commit_io_boundaries(self):
        outputs = ROOT.parents[1] / 'target/c8-io'
        outputs.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=outputs) as temp:
            base = Path(temp)
            shim = base / 'shim'
            check(shim)
            library = next(shim.glob('io_fault.*'))
            # Glob also matches the library only: the source lives in this test directory.
            original = cluster.environment
            original_run = cluster.run
            servers = []

            def direct_start(args, folder, timeout=30):
                if Path(args[0]).name != 'pg_ctl' or str(args[-1]) != 'start':
                    return original_run(args, folder, timeout)
                # pg_ctl uses a shell which strips DYLD_INSERT_LIBRARIES under macOS SIP.
                # Launch the same owned postmaster directly so only this fixture loads the shim.
                folder = Path(folder)
                scope = os.environ.get('SIGRELAY_TEST_PG_SCOPE')
                if scope:
                    result = cluster._scoped_start(folder, scope, timeout, ('-c', 'log_min_messages=log'))
                    if result.returncode:
                        raise cluster.lifecycle_failure(args, folder, result)
                    return result.stdout.decode()
                info = json.loads((folder / 'cluster.json').read_text())
                pending = folder / 'unscoped-start'
                (folder / 'refused.json').unlink(missing_ok=True)
                pending.touch()
                with (folder / 'server.log').open('ab') as log:
                    server = subprocess.Popen([str(cluster.prefix() / 'bin/postgres'), '-D', str(folder / 'data'), '-c', 'log_min_messages=log'],
                                              cwd=folder, env=cluster.environment(folder), stdout=log, stderr=log)
                servers.append(server)
                until = time.monotonic() + 20
                while time.monotonic() < until:
                    if server.poll() is not None:
                        pending.unlink()
                        raise cluster.PostmasterExited('instrumented postmaster exited during startup')
                    probe = subprocess.run([str(cluster.prefix() / 'bin/pg_isready'), '-h', info['socket'],
                                            '-p', str(info['port']), '-t', '1'], cwd=folder,
                                           env=original(folder), capture_output=True, timeout=2)
                    if probe.returncode == 0:
                        pending.unlink()
                        return 'started'
                    time.sleep(0.05)
                raise RuntimeError('instrumented postmaster startup timeout')

            cluster.run = direct_start
            preload = 'DYLD_INSERT_LIBRARIES' if sys.platform == 'darwin' else 'LD_PRELOAD'
            observations = []
            commands = ('TRUNCATE c8_empty', 'REINDEX INDEX c8_empty_pkey')
            cases = [(sql, op, phase, action, False) for sql, op, phase, action in
                     itertools.product(commands, ('unlink', 'truncate'), ('before', 'after'), ('fail', 'stop'))]
            cases += [(sql, op, phase, 'stop', True) for sql, op, phase in
                      itertools.product(commands, ('unlink', 'truncate'), ('before', 'after'))]
            cases += [('VACUUM c8_empty', 'ftruncate', phase, action, False)
                      for phase, action in itertools.product(('before', 'after'), ('fail', 'stop'))]
            cases += [('VACUUM c8_empty', 'ftruncate', phase, 'stop', True) for phase in ('before', 'after')]
            for sql_operation, operation, phase, action, redo in cases:
                arm_root = base / ('case-%d' % len(observations))
                arm_root.mkdir()
                cluster.environment = lambda folder: dict(original(folder), **{
                    preload: str(library), 'SIGRELAY_IO_FAULT': str(arm_root)})
                cluster.run = direct_start
                info = None
                child = None
                try:
                    info = cluster.start()
                    folder = Path(info['folder'])
                    args = cluster._psql(info) + ['-d', 'postgres']
                    cluster.run(args + ['-c', 'CREATE TABLE c8_empty(v bigint PRIMARY KEY)'], folder)
                    vacuum = sql_operation.startswith('VACUUM')
                    if vacuum:
                        cluster.run(args + ['-c', 'INSERT INTO c8_empty SELECT generate_series(1,1000); DELETE FROM c8_empty;'], folder)
                    instance = cluster.run(args + ['-c', 'SELECT pg_postmaster_start_time()::text'], folder)
                    name = 'c8_empty' if not sql_operation.startswith('REINDEX') else 'c8_empty_pkey'
                    relative = cluster.run(args + ['-c', "SELECT pg_relation_filepath('%s')" % name], folder)
                    target = str(folder / 'data' / relative) if operation == 'ftruncate' else relative
                    initial = f'{operation if vacuum else "truncate"} before stop {target}' if redo else f'{operation} {phase} {action} {target}'
                    (arm_root / 'arm').write_text(initial + '\n')
                    with (arm_root / 'sql.log').open('wb') as log:
                        commands = ['-c', sql_operation, '-c', 'CHECKPOINT', '-c', 'CHECKPOINT'] if vacuum else [
                            '-c', 'BEGIN; ' + sql_operation + '; COMMIT; CHECKPOINT; CHECKPOINT;']
                        child = subprocess.Popen([str(a) for a in args] + commands,
                                                 cwd=folder, env=cluster.environment(folder), stdout=log, stderr=log)
                        until = time.monotonic() + 15
                        while not (arm_root / 'fired').exists() and child.poll() is None and time.monotonic() < until:
                            time.sleep(0.01)
                        self.assertTrue((arm_root / 'fired').exists(), f'unreached {sql_operation} {operation} {phase}')
                        if action == 'stop':
                            until = time.monotonic() + 5
                            while not (arm_root / 'paused').exists() and time.monotonic() < until:
                                time.sleep(0.01)
                            pid = int((arm_root / 'paused').read_text())
                            postmaster = int((folder / 'data/postmaster.pid').read_text().splitlines()[0])
                            parent = subprocess.run(['ps', '-p', str(pid), '-o', 'ppid='], capture_output=True,
                                                    text=True, timeout=5)
                            self.assertEqual(int(parent.stdout.strip()), postmaster)
                            os.kill(pid, signal.SIGKILL)
                            cluster.stop(folder, 'immediate')
                            child.wait(timeout=10)
                            if redo:
                                # Re-arm the same boundary for WAL redo, returning EIO without a second stop.
                                # A deleted main segment is recreated only as a zero-only remnant.
                                old = folder / 'data' / relative
                                if not old.exists():
                                    old.touch()
                                (arm_root / 'fired').rename(arm_root / 'commit-fired')
                                (arm_root / 'arm').write_text(f'{operation} {phase} fail {target}\n')
                            try:
                                cluster.run([cluster.prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l',
                                             folder / 'server.log', '-w', '-t', '20', 'start'], folder)
                            except RuntimeError:
                                self.assertTrue(redo and vacuum and (arm_root / 'fired').exists())
                                self.assertIn('could not truncate file', (folder / 'server.log').read_text())
                                cluster.run([cluster.prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l',
                                             folder / 'server.log', '-w', '-t', '20', 'start'], folder)
                            cluster.recover_empty(info)
                            if redo:
                                self.assertTrue((arm_root / 'fired').exists(), 'redo boundary not reached')
                                replay = (folder / 'server.log').read_text()
                                event = replay.rfind(f'C8_IO {operation} {phase}')
                                start = replay.rfind('redo starts at', 0, event)
                                done = replay.find('redo done at', event)
                                self.assertTrue(0 <= start < event < done, 'fault was not inside WAL redo')
                        else:
                            self.assertEqual(child.wait(timeout=15), 2 if vacuum else 0, 'unexpected injected I/O outcome')
                            if vacuum:
                                self.assertIn('PANIC', (folder / 'server.log').read_text())
                            else:
                                self.assertEqual(cluster.run(args + ['-c', 'SELECT pg_postmaster_start_time()::text'], folder), instance)
                                self.assertEqual(cluster.run(args + ['-c', 'SELECT count(*) FROM c8_empty'], folder), '0')
                            cluster.stop(folder, 'immediate')
                            cluster.run([cluster.prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l',
                                         folder / 'server.log', '-w', '-t', '20', 'start'], folder)
                            cluster.recover_empty(info)
                    self.assertEqual(cluster.run(args + ['-c', 'SELECT count(*) FROM c8_empty'], folder), '0')
                    listing, oids, dirs = cluster.r3_listing(info, cluster._identity(info))
                    self.assertEqual(cluster.r3_problems(listing, oids, dirs), [])
                    self.assertFalse(any(v[2] for v in listing.values()), 'orphan remained after recovery')
                    observations.append({'sql': sql_operation.split()[0], 'operation': operation,
                                         'phase': phase, 'action': action, 'redo': redo, 'pass': True})
                finally:
                    try:
                        if child and child.poll() is None:
                            child.kill()
                            child.wait(timeout=10)
                        if info and sys.exc_info()[0] is not None:
                            for name in ('server.log', 'cluster.json', 'recovery-refusal.json'):
                                path = Path(info['folder']) / name
                                if path.exists():
                                    shutil.copyfile(path, outputs / ('failed-%d-%s' % (len(observations), name)))
                    finally:
                        try:
                            if info:
                                cluster.destroy(info['folder'], info['port'])
                            for server in servers:
                                server.wait(timeout=10)
                            servers.clear()
                        finally:
                            cluster.environment = original
                            cluster.run = original_run
            (outputs / 'results.json').write_text(json.dumps(observations, indent=2) + '\n')


if __name__ == '__main__':
    unittest.main()
