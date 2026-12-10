"""Real postmasters survive session boundaries, but must not survive their gate item."""

import contextlib
import fcntl
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import unittest
from unittest import mock

import helpers
from lib import common, pgscope, testsrun


_START = """
import os, sys
from pathlib import Path
sys.path.insert(0, 'relay/postgres')
import cluster

def start(folder):
    cluster.run([cluster.prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l', folder / 'server.log',
                 '-w', '-t', '20', 'start'], folder)
    pid = int((folder / 'data/postmaster.pid').read_text().splitlines()[0])
    assert os.getpgid(pid) != os.getpgrp(), 'regression needs a detached postmaster'
    return pid
"""


class PostgresItemCleanup(unittest.TestCase):
    def test_sweeper_lease_blocks_detached_postmaster_start(self):
        folder = Path(helpers.tmpdir(self))
        lease_path = folder / 'postmaster.lease'
        with pgscope.item_scope() as (scope_env, _), \
                mock.patch.dict(os.environ, SIGRELAY_PG_DIRECTORY_LEASE='1'), \
                mock.patch.object(pgscope.subprocess, 'Popen') as launch:
            scope = Path(scope_env[pgscope.ENV])
            with lease_path.open('wb') as lease:
                fcntl.flock(lease, fcntl.LOCK_EX)
                pgscope.supervise(scope, 'postgres', folder / 'data', [], {})
            lease_path.unlink()
            with self.assertRaises(FileNotFoundError):
                pgscope.supervise(scope, 'postgres', folder / 'data', [], {})
            launch.assert_not_called()

    def test_timeout_and_abnormal_exit_stop_only_owned_postmasters(self):
        prefix = Path(subprocess.check_output(
            [sys.executable, '-B', 'relay/postgres/build.py', 'prefix'], cwd=common.ROOT, text=True).strip())
        if not (prefix / 'bin/initdb').is_file():
            self.skipTest('requires the provisioned PostgreSQL gate build')
        env = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
        self.ports = set()
        # This server belongs to the containing machinery item (or a stand-alone
        # scope), so even an interruption of this test leaves no detached server.
        with contextlib.ExitStack() as stack:
            if pgscope.ENV not in os.environ:
                scope_env, _ = stack.enter_context(pgscope.item_scope())
                stack.enter_context(mock.patch.dict(os.environ, scope_env))
            self.check_item_cleanup(prefix, env)

    def check_item_cleanup(self, prefix, env):
        outside, outside_port = self.cluster(prefix, env)
        subprocess.run([sys.executable, '-B', '-c', _START + 'start(Path(sys.argv[1]))', str(outside)],
                       cwd=common.ROOT, check=True, timeout=30)
        outside_pid = self.pid(outside)

        for end, expected in (('time.sleep(60)', 124), ('os.kill(os.getpid(), signal.SIGKILL)', -signal.SIGKILL)):
            with self.subTest(exit_code=expected):
                inside = [self.cluster(prefix, env) for _ in range(2 if expected == 124 else 1)]
                started = inside[0][0] / 'started'
                code = _START + f"""
import json, signal, time
pids = [start(Path(folder)) for folder in sys.argv[1:]]
Path({str(started)!r}).write_text(json.dumps(pids))
{end}
"""
                item = {'id': 'pg-orphan-fixture', 'tier': 'fast', 'kind': 'python-unittest', 'timeout': 6}
                command = [sys.executable, '-c', code, *(str(folder) for folder, _ in inside)]
                with mock.patch.object(testsrun, 'command', return_value=(command, '.')):
                    run = testsrun.run_item(item, offline=True)
                self.assertEqual(run['exit_code'], expected)
                pids = json.loads(started.read_text())
                self.assertEqual(len(pids), len(inside))
                cleanup = run['postgres_cleanup']
                self.assertTrue(cleanup['complete'])
                self.assertCountEqual(cleanup['stops'], [{'pid': pid, 'status': 'stopped'} for pid in pids])
                for pid, (folder, port) in zip(pids, inside):
                    self.assertFalse((folder / 'data/postmaster.pid').exists())
                    with self.assertRaises(ProcessLookupError):
                        os.kill(pid, 0)
                    with socket.socket() as probe:
                        probe.settimeout(2)
                        self.assertNotEqual(probe.connect_ex(('127.0.0.1', port)), 0)
                self.assertEqual(self.pid(outside), outside_pid)
                with socket.create_connection(('127.0.0.1', outside_port), timeout=2):
                    pass

        self.stop_if_running(prefix, env, outside)

    def cluster(self, prefix, env):
        folder = Path(helpers.tmpdir(self))
        subprocess.run([prefix / 'bin/initdb', '-D', folder / 'data', '--no-locale', '--no-sync',
                        '--auth-local=peer', '--auth-host=reject'], env=env, check=True,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=20)
        with contextlib.ExitStack() as probes:
            # Keep repeat allocations bound until the kernel picks a fresh port.
            while True:
                probe = probes.enter_context(socket.socket())
                probe.bind(('127.0.0.1', 0))
                port = probe.getsockname()[1]
                if port not in self.ports:
                    self.ports.add(port)
                    break
        with (folder / 'data/postgresql.conf').open('a') as config:
            config.write(f"\nlisten_addresses='127.0.0.1'\nport={port}\nunix_socket_directories=''\n")
        self.addCleanup(self.stop_if_running, prefix, env, folder)
        return folder, port

    def stop_if_running(self, prefix, env, folder):
        if (folder / 'data/postmaster.pid').exists():
            self.pg_ctl(prefix, env, folder, '-m', 'immediate', 'stop')

    def pg_ctl(self, prefix, env, folder, *args):
        subprocess.run([prefix / 'bin/pg_ctl', '-D', folder / 'data', '-w', '-t', '10', *args],
                       env=env, check=True, capture_output=True, timeout=12)

    def pid(self, folder):
        return int((folder / 'data/postmaster.pid').read_text().splitlines()[0])
