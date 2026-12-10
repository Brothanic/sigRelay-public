"""META042 C6: the pure R3/R4 checks of `cluster.py restart` (accepted design 1.4), and the unchanged remover."""
import hashlib
import importlib.util
import json
import sys
from pathlib import Path
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).parents[2]
sys.path.insert(0, str(ROOT))  # cluster.py imports recovery.py from its own directory
import recovery  # noqa: E402
spec = importlib.util.spec_from_file_location('cluster_recovery', ROOT / 'cluster.py')
cluster = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cluster)

# The recovery predicate stays byte-for-byte unchanged (charter C6; accepted 1.5). The digest is of the file as merged
# before C6 (da247e12); any edit to recovery.py must fail here first.
RECOVERY_SHA256 = '45f6b67c359ddf999e4926373420c0cdc47c694707162d79b2c7ed799803171d'


class R3(unittest.TestCase):
    def base(self):
        return {
            'base/5/1259': (8192, 10, False),
            'base/5/1259_fsm': (24576, 10, False),
            'base/5/16384': (0, 11, True),
            'base/5/16385.1': (8192, 11, False),
            'base/5/16385': (8192, 11, False),
            'global/1262': (8192, 9, False),
        }

    def test_clean_listing_has_no_problem(self):
        self.assertEqual(cluster.r3_problems(self.base(), ['1', '4', '5'], ['5', '4', '1']), [])

    def test_directory_set_must_equal_the_database_set(self):
        self.assertEqual(cluster.r3_problems(self.base(), ['1', '5'], ['1', '5', '7']),
                         ['base directories differ from the database set'])

    def test_init_fork_and_unreadable_file_and_segment_gap_are_refused(self):
        files = self.base()
        files['base/5/16386_init'] = (0, 12, True)
        files['base/5/16387.2'] = (8192, 12, False)
        files['base/5/16387'] = (8192, 12, False)
        files['base/5/16388'] = (-1, -1, True)
        self.assertEqual(cluster.r3_problems(files, ['5'], ['5']),
                         ['segment discontinuity', 'unexpected init fork', 'unreadable relation file'])

    def test_unknown_names_are_refused(self):
        files = {'base/5/16384x': (0, 1, True)}
        self.assertEqual(cluster.r3_problems(files, ['5'], ['5']), ['unexpected relation file name'])


class R4(unittest.TestCase):
    def setUp(self):
        self.online = {'base/5/1259': (8192, 10, False), 'base/5/16384': (0, 11, True)}

    def test_equal_offline_listing_passes_even_if_cataloged_files_were_written(self):
        offline = {'base/5/1259': (8192, 99), 'base/5/16384': (0, 11)}
        self.assertEqual(cluster.r4_offline_problems(self.online, offline), [])

    def test_new_or_missing_files_refuse(self):
        offline = {'base/5/1259': (8192, 10), 'base/5/16384': (0, 11), 'base/5/16399': (0, 12)}
        self.assertEqual(cluster.r4_offline_problems(self.online, offline),
                         ['offline listing differs from the online listing'])
        self.assertEqual(cluster.r4_offline_problems(self.online, {'base/5/1259': (8192, 10)}),
                         ['candidate changed before removal', 'offline listing differs from the online listing'])

    def test_a_changed_candidate_refuses(self):
        offline = {'base/5/1259': (8192, 10), 'base/5/16384': (8192, 11)}
        self.assertEqual(cluster.r4_offline_problems(self.online, offline), ['candidate changed before removal'])

    def test_offline_listing_reads_only_relation_files_of_the_listed_directories(self):
        with tempfile.TemporaryDirectory() as tmp:
            data = Path(tmp)
            (data / 'base/5').mkdir(parents=True)
            (data / 'base/6').mkdir(parents=True)
            (data / 'base/5/16384').write_bytes(b'')
            (data / 'base/5/16384_vm').write_bytes(b'\0' * 8192)
            (data / 'base/5/PG_VERSION').write_text('18')
            (data / 'base/5/pg_internal.init').write_bytes(b'x')
            (data / 'base/6/16390').write_bytes(b'')
            got = cluster.offline_listing(data, {'base/5/16384': (0, 1, True)})
            self.assertEqual(sorted(got), ['base/5/16384', 'base/5/16384_vm'])
            self.assertEqual(got['base/5/16384_vm'][0], 8192)


class ObservationFailure(unittest.TestCase):
    """C6-SOL-03: an online observation error before R4 and after R4's restart stops the cluster with a fixed
    receipt and no payload."""

    def setUp(self):
        # The endpoint answers as this cluster's own server (C8-ASTRA-R3-01 is covered by `Identity`).
        identity = mock.patch.object(cluster, '_identity',
                                     side_effect=lambda info: str(Path(info['folder']) / 'data'))
        identity.start()
        self.addCleanup(identity.stop)

    def run_recover(self, listings, remover=None):
        calls = []
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            info = {'folder': str(folder)}
            removal = {'side_effect': remover} if remover else {'return_value': 1}
            with mock.patch.object(cluster, 'r3_listing', side_effect=listings), \
                    mock.patch.object(cluster, 'stop', side_effect=lambda f, *a: calls.append(('stop', str(f)))), \
                    mock.patch.object(cluster, 'offline_listing', return_value={'base/5/16384': (0, 11)}), \
                    mock.patch.object(cluster, 'run', side_effect=lambda *a, **k: calls.append(('run',)) or ''), \
                    mock.patch.object(recovery, 'remove_empty', **removal):
                with self.assertRaises(cluster.RecoveryRefusal) as caught:
                    cluster.recover_empty(info)
            receipt = json.loads((folder / 'recovery-refusal.json').read_text())
        return calls, receipt, caught.exception

    def test_receipt_write_failure_still_stops_the_cluster(self):
        calls = []
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            with mock.patch.object(cluster, 'r3_listing', side_effect=RuntimeError('observation-canary')), \
                    mock.patch.object(cluster, 'stop', side_effect=lambda *a: calls.append('stop')), \
                    mock.patch.object(Path, 'write_text', side_effect=OSError('receipt-canary')):
                with self.assertRaises(cluster.RecoveryRefusal) as caught:
                    cluster.recover_empty({'folder': str(folder)})
        self.assertEqual(calls, ['stop'], 'receipt I/O failure bypassed shutdown')
        self.assertEqual(str(caught.exception), 'recovery refused: online observation failed; receipt unavailable')
        self.assertIsNone(caught.exception.__cause__)
        self.assertIsNone(caught.exception.__context__)
        self.assertNotIn('canary', str(caught.exception))

    def test_unreadable_cluster_metadata_cannot_preempt_engine_shutdown(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            data = folder / 'data'
            data.mkdir()
            (data / 'postmaster.pid').touch()
            with mock.patch.object(Path, 'read_text', side_effect=OSError('metadata-canary')), \
                    mock.patch.object(cluster, 'run') as run:
                with self.assertRaisesRegex(OSError, 'metadata-canary'):
                    cluster.stop(folder, 'immediate')
            run.assert_called_once_with(
                [cluster.prefix() / 'bin/pg_ctl', '-D', data, '-w', '-t', '20', 'stop', '-m', 'immediate'],
                folder)

    def test_failed_engine_shutdown_has_a_fixed_label(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            with mock.patch.object(cluster, 'r3_listing', side_effect=RuntimeError('observation-canary')), \
                    mock.patch.object(cluster, 'stop', side_effect=OSError('shutdown-canary')) as stop:
                with self.assertRaises(cluster.RecoveryRefusal) as caught:
                    cluster.recover_empty({'folder': str(folder)})
            stop.assert_called_once_with(folder)
            self.assertEqual(str(caught.exception), 'recovery refused: online observation failed; shutdown failed')
            self.assertIsNone(caught.exception.__cause__)
            self.assertIsNone(caught.exception.__context__)

    def test_observation_refusal_before_removal_stops_with_fixed_label(self):
        calls, receipt, error = self.run_recover([cluster.RecoveryRefusal('private-canary')])
        self.assertEqual([c[0] for c in calls], ['stop'])
        self.assertEqual(receipt, {'refused': 'online observation failed'})
        self.assertNotIn('private', str(error))
        self.assertIsNone(error.__cause__)
        self.assertIsNone(error.__context__)

    def test_observation_refusal_after_removal_stops_with_fixed_label(self):
        online = ({'base/5/16384': (0, 11, True)}, ['5'], ['5'])
        calls, receipt, error = self.run_recover([online, cluster.RecoveryRefusal('private-canary')])
        self.assertEqual([c[0] for c in calls], ['stop', 'run', 'stop'])
        self.assertEqual(receipt, {'refused': 'online observation failed after removal'})
        self.assertNotIn('private', str(error))
        self.assertIsNone(error.__context__)

    def test_failed_listing_before_removal_stops_the_cluster(self):
        calls, receipt, error = self.run_recover([RuntimeError('psql private-canary')])
        self.assertEqual(calls, [('stop', calls[0][1])])
        self.assertEqual(receipt, {'refused': 'online observation failed'})
        self.assertNotIn('private', str(error))
        self.assertIsNone(error.__cause__)
        self.assertTrue(error.__suppress_context__ or error.__context__ is None)

    def test_failed_listing_after_the_removal_restart_stops_the_cluster(self):
        online = ({'base/5/16384': (0, 11, True)}, ['5'], ['5'])
        calls, receipt, error = self.run_recover([online, RuntimeError('psql private-canary')])
        self.assertEqual([c[0] for c in calls], ['stop', 'run', 'stop'])
        self.assertEqual(receipt, {'refused': 'online observation failed after removal'})
        self.assertNotIn('private', str(error))

    def test_a_rejecting_remover_refuses_with_a_fixed_label(self):
        # C8-ASTRA-02: an uncataloged file matching both listings may still hold data; the remover refuses it.
        online = ({'base/5/16384': (0, 11, True)}, ['5'], ['5'])
        calls, receipt, error = self.run_recover(
            [online], remover=RuntimeError('data-bearing or unknown orphan requires investigation private-canary'))
        self.assertEqual([c[0] for c in calls], ['stop', 'stop'], 'R4 stop, then the common refusal shutdown')
        self.assertEqual(receipt, {'refused': 'offline removal failed'})
        self.assertEqual(str(error), 'recovery refused: offline removal failed')
        self.assertIsNone(error.__cause__)
        self.assertIsNone(error.__context__)

    def test_the_receipt_is_replaced_atomically(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'recovery-refusal.json').write_text('{"refused": "earlier label"}')
            with mock.patch.object(cluster, 'r3_listing', side_effect=RuntimeError('observation-canary')), \
                    mock.patch.object(cluster, 'stop'), \
                    mock.patch.object(cluster.os, 'replace', side_effect=OSError('rename-canary')):
                with self.assertRaises(cluster.RecoveryRefusal) as caught:
                    cluster.recover_empty({'folder': str(folder)})
            # Neither a partial nor the stale receipt of an earlier refusal remains.
            self.assertEqual(sorted(p.name for p in folder.iterdir()), [])
        self.assertEqual(str(caught.exception), 'recovery refused: online observation failed; receipt unavailable')
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'recovery-refusal.json').write_text('{"refused": "earlier label"}')
            with mock.patch.object(cluster, 'r3_listing', side_effect=RuntimeError('observation-canary')), \
                    mock.patch.object(cluster, 'stop'):
                with self.assertRaises(cluster.RecoveryRefusal):
                    cluster.recover_empty({'folder': str(folder)})
            self.assertEqual(sorted(p.name for p in folder.iterdir()), ['recovery-refusal.json'])
            self.assertEqual(json.loads((folder / 'recovery-refusal.json').read_text()),
                             {'refused': 'online observation failed'})

    def test_failed_offline_listing_refuses_with_the_cluster_stopped(self):
        online = ({'base/5/16384': (0, 11, True)}, ['5'], ['5'])
        calls = []
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            with mock.patch.object(cluster, 'r3_listing', return_value=online), \
                    mock.patch.object(cluster, 'stop', side_effect=lambda f, *a: calls.append('stop')), \
                    mock.patch.object(cluster, 'offline_listing', side_effect=OSError('private-canary')):
                with self.assertRaises(cluster.RecoveryRefusal) as caught:
                    cluster.recover_empty({'folder': str(folder)})
            receipt = json.loads((folder / 'recovery-refusal.json').read_text())
        self.assertEqual(calls, ['stop', 'stop'])
        self.assertEqual(receipt, {'refused': 'offline observation failed'})
        self.assertNotIn('private', str(caught.exception))


class Identity(unittest.TestCase):
    """C8-ASTRA-R3-01: every supervisor connection is bound to the started cluster's own server, or the recovery
    refuses with a fixed label, the receipt and the common shutdown, before that connection runs any check."""

    def recover(self, session, remover=None, offline=None):
        calls = []
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'data').mkdir()
            info = {'folder': str(folder), 'socket': '/tmp', 'port': 5432, 'role': 'r'}

            def fake(info, db, sql, served):
                calls.append((sql.split()[0], served))
                return session(folder, sql, served, len([c for c in calls if c[0] == 'SHOW']))
            with mock.patch.object(cluster, '_session', side_effect=fake), \
                    mock.patch.object(cluster, 'stop', side_effect=lambda f, *a: calls.append(('stop', None))), \
                    mock.patch.object(cluster, 'offline_listing', return_value=offline or {}), \
                    mock.patch.object(cluster, 'run', side_effect=lambda *a, **k: calls.append(('run', None)) or ''), \
                    mock.patch.object(recovery, 'remove_empty', return_value=1):
                try:
                    cluster.recover_empty(info)
                    error = None
                except cluster.RecoveryRefusal as caught:
                    error = caught
            files = sorted(p.name for p in folder.iterdir())
            receipt = (json.loads((folder / 'recovery-refusal.json').read_text())
                       if (folder / 'recovery-refusal.json').exists() else None)
        return calls, files, receipt, error

    @staticmethod
    def clean(folder, sql, served, probes, foreign_after=None):
        """A cluster with no candidates; from probe `foreign_after` on the endpoint is another live cluster."""
        if sql == cluster.IDENTITY_QUERY:
            return '/private-canary/other/data' if foreign_after and probes >= foreign_after else str(folder / 'data')
        if served is not None and foreign_after and probes >= foreign_after:
            raise cluster.IdentityMismatch()  # the server-side guard aborts this session before its statement
        if sql.startswith('SELECT datname'):
            return 'postgres'
        if sql == cluster.R3_DATABASES:
            return 'oid|5\ndir|5'
        return ''

    def assert_refused(self, calls, files, receipt, error):
        self.assertEqual(receipt, {'refused': 'cluster identity mismatch'})
        self.assertNotIn('recovery-r3-r4.json', files, 'no success receipt')
        self.assertEqual(str(error), 'recovery refused: cluster identity mismatch')
        self.assertNotIn('canary', str(error))
        self.assertIsNone(error.__cause__)
        self.assertIsNone(error.__context__)
        self.assertEqual(calls[-1], ('stop', None), 'the common shutdown')

    def test_another_clusters_server_refuses_before_any_check(self):
        calls, files, receipt, error = self.recover(lambda f, sql, served, n: self.clean(f, sql, served, n, 1))
        self.assertEqual([c[0] for c in calls], ['SHOW', 'stop'], 'no R3 statement ran')
        self.assert_refused(calls, files, receipt, error)

    def test_every_r3_connection_is_guarded_by_the_verified_identity(self):
        calls, files, receipt, error = self.recover(lambda f, sql, served, n: self.clean(f, sql, served, n))
        self.assertIsNone(error)
        self.assertIn('recovery-r3-r4.json', files)
        probe, *observations = [c for c in calls if c[0] != 'stop']
        self.assertEqual(probe[1], None, 'only the identity probe is unguarded')
        self.assertTrue(observations and all(served is not None and served.endswith('/data') for _, served in observations))

    def test_a_switch_after_the_entry_check_refuses_before_the_next_connection_runs(self):
        # The entry probe answers as A; from the first R3 connection on, the endpoint is another live cluster.
        def session(folder, sql, served, probes):
            if sql == cluster.IDENTITY_QUERY:
                return str(folder / 'data')
            raise cluster.IdentityMismatch()  # B's server-side guard fails before the statement
        calls, files, receipt, error = self.recover(session)
        self.assertEqual([c[0] for c in calls], ['SHOW', 'SELECT', 'stop'])
        self.assert_refused(calls, files, receipt, error)

    def test_a_switch_after_the_r4_restart_refuses_before_the_post_removal_check(self):
        listing = {'base/5/16384': (0, 11)}

        def session(folder, sql, served, probes):
            if sql == cluster.IDENTITY_QUERY:
                return str(folder / 'data') if probes == 1 else '/private-canary/other/data'
            if served is not None and probes >= 2:
                raise cluster.IdentityMismatch()
            if sql.startswith('SELECT datname'):
                return 'postgres'
            if sql == cluster.R3_DATABASES:
                return 'oid|5\ndir|5'
            if sql == cluster.R3_LISTING:
                return 'f|base/5/16384|0|11'
            return ''
        calls, files, receipt, error = self.recover(session, offline=listing)
        kinds = [c[0] for c in calls]
        self.assertEqual(kinds.count('SHOW'), 2, 'the identity is verified again after the restart')
        self.assertEqual(kinds[-2:], ['SHOW', 'stop'], 'no post-removal R3 statement ran')
        self.assertIn('run', kinds, 'R4 restarted the engine')
        self.assert_refused(calls, files, receipt, error)

    def test_a_symlinked_data_directory_that_is_the_same_directory_is_accepted(self):
        with tempfile.TemporaryDirectory() as tmp:
            real = Path(tmp) / 'cluster'
            (real / 'data').mkdir(parents=True)
            alias = Path(tmp) / 'alias'
            alias.symlink_to(real, target_is_directory=True)
            info = {'folder': str(real), 'socket': '/tmp', 'port': 5432, 'role': 'r'}
            with mock.patch.object(cluster, '_session', return_value=str(alias / 'data')):
                self.assertEqual(cluster._identity(info), str(alias / 'data'))
            other = Path(tmp) / 'other'
            (other / 'data').mkdir(parents=True)
            with mock.patch.object(cluster, '_session', return_value=str(other / 'data')):
                with self.assertRaises(cluster.IdentityMismatch):
                    cluster._identity(info)

    def test_identity_resolution_errors_take_the_fixed_refusal(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            calls = []
            with mock.patch.object(cluster, '_session', return_value=str(folder / 'data')), \
                    mock.patch.object(cluster.os.path, 'realpath', side_effect=OSError('private-canary')), \
                    mock.patch.object(cluster, 'stop', side_effect=lambda f, *a: calls.append('stop')):
                with self.assertRaises(cluster.RecoveryRefusal) as caught:
                    cluster.recover_empty({'folder': str(folder)})
            receipt = json.loads((folder / 'recovery-refusal.json').read_text())
        self.assertEqual(calls, ['stop'])
        self.assertEqual(receipt, {'refused': 'online observation failed'})
        self.assertNotIn('canary', str(caught.exception))
        self.assertIsNone(caught.exception.__context__)

    def test_an_unreadable_identity_refuses_with_a_fixed_label(self):
        def session(folder, sql, served, probes):
            raise RuntimeError('psql private-canary')
        calls, files, receipt, error = self.recover(session)
        self.assertEqual([c[0] for c in calls], ['SHOW', 'stop'])
        self.assertEqual(receipt, {'refused': 'online observation failed'})
        self.assertNotIn('canary', str(error))
        self.assertIsNone(error.__context__)


class Session(unittest.TestCase):
    """The one supervisor connection helper: the guard precedes the statement in the same psql session."""

    def invocation(self, sql, served):
        with mock.patch.object(cluster, 'run', return_value='x') as run:
            cluster._session({'folder': '/f', 'socket': '/s', 'port': 7, 'role': 'r'}, 'db1', sql, served)
        (args, folder), kwargs = run.call_args
        return [str(a) for a in args], kwargs

    def test_the_guard_runs_first_on_the_same_connection(self):
        args, kwargs = self.invocation('SELECT 1', "/x/it's/data")
        self.assertEqual(kwargs, {}, 'run keeps its signature (fixtures wrap it)')
        self.assertIn('ON_ERROR_STOP=1', args)
        self.assertIn('-q', args)
        commands = [args[i + 1] for i, a in enumerate(args) if a == '-c']
        self.assertEqual(len(commands), 2, 'one psql session: guard, then the statement')
        self.assertEqual(commands[0], cluster.IDENTITY_GUARD % "'/x/it''s/data'")
        self.assertEqual(commands[1], 'SELECT 1')
        self.assertEqual(args[args.index('-d') + 1], 'db1')

    def test_only_the_identity_probe_is_unguarded(self):
        args, _ = self.invocation(cluster.IDENTITY_QUERY, None)
        self.assertEqual([args[i + 1] for i, a in enumerate(args) if a == '-c'], [cluster.IDENTITY_QUERY])
        with self.assertRaises(ValueError):
            self.invocation('SELECT 1', None)

    def test_a_failed_guard_is_an_identity_mismatch(self):
        failed = mock.Mock(returncode=3, stdout=b'', stderr=b'ERROR:  c8 supervisor identity guard\n')
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(cluster.subprocess, 'run', return_value=failed):
            with self.assertRaises(cluster.IdentityMismatch):
                cluster.run(['psql'], Path(tmp))
        other = mock.Mock(returncode=3, stdout=b'', stderr=b'ERROR:  something else\n')
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(cluster.subprocess, 'run', return_value=other):
            with self.assertRaises(RuntimeError) as caught:
                cluster.run(['psql'], Path(tmp))
            self.assertNotIsInstance(caught.exception, cluster.IdentityMismatch)

    def test_no_other_recovery_code_opens_a_connection(self):
        # Structural (AST): `_psql` is used only by `_session`; besides `_psql` only bootstrap `setup_roles` names
        # psql; the recovery functions call `run` only for pg_ctl.
        import ast
        tree = ast.parse((ROOT / 'cluster.py').read_text())
        functions = {f.name: f for f in ast.walk(tree) if isinstance(f, ast.FunctionDef)}

        def uses(f, test):
            return any(test(n) for n in ast.walk(f))
        psql_users = {n for n, f in functions.items()
                      if uses(f, lambda x: isinstance(x, ast.Name) and x.id == '_psql') and n != '_psql'}
        self.assertEqual(psql_users, {'_session'})
        psql_builders = {n for n, f in functions.items()
                         if uses(f, lambda x: isinstance(x, ast.Constant) and x.value == 'bin/psql')}
        self.assertEqual(psql_builders, {'_psql', 'setup_roles'})
        for name in ('recover_empty', 'r3_listing', '_identity', '_observe', '_refuse', 'offline_listing'):
            for call in ast.walk(functions[name]):
                if isinstance(call, ast.Call) and isinstance(call.func, ast.Name) and call.func.id == 'run':
                    self.assertIn("'bin/pg_ctl'", ast.unparse(call.args[0]), name)


class Restart(unittest.TestCase):
    """C8-ASTRA-01, through the real `cluster.py restart` entry point: unusable metadata never starts the engine."""

    def restart(self, metadata):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'cluster.json').write_text(metadata(folder))
            with mock.patch.object(sys, 'argv', ['cluster.py', 'restart', str(folder)]), \
                    mock.patch.object(cluster, 'run') as run, \
                    mock.patch.object(cluster, 'recover_empty') as recover:
                try:
                    cluster.main()
                    error = None
                except ValueError as caught:
                    error = caught
            return folder, run, recover, error

    def test_truncated_metadata_refuses_before_the_engine_starts(self):
        _, run, recover, error = self.restart(lambda f: '{"folder": "%s", "socket": "/tmp", "po' % f)
        self.assertIsInstance(error, ValueError)
        run.assert_not_called()
        recover.assert_not_called()

    def test_invalid_metadata_refuses_before_the_engine_starts(self):
        good = {'socket': '/tmp', 'port': 5432, 'role': 'r'}
        cases = {
            'folder missing': lambda f: good,
            'folder elsewhere': lambda f: {**good, 'folder': '/elsewhere'},
            'port text': lambda f: {**good, 'folder': str(f), 'port': '5432'},
            'port zero': lambda f: {**good, 'folder': str(f), 'port': 0},
            'socket empty': lambda f: {**good, 'folder': str(f), 'socket': ''},
            'role empty': lambda f: {**good, 'folder': str(f), 'role': ''},
            'not an object': lambda f: [str(f)],
        }
        for name, metadata in cases.items():
            with self.subTest(name):
                _, run, recover, error = self.restart(lambda f, m=metadata: json.dumps(m(f)))
                self.assertIsInstance(error, ValueError)
                run.assert_not_called()
                recover.assert_not_called()

    def test_valid_metadata_starts_then_recovers(self):
        folder, run, recover, error = self.restart(
            lambda f: json.dumps({'folder': str(f), 'socket': '/tmp', 'port': 5432, 'role': 'r'}))
        self.assertIsNone(error)
        self.assertEqual(run.call_args[0][0][-1], 'start')
        recover.assert_called_once()
        self.assertEqual(recover.call_args[0][0]['port'], 5432)


class Predicate(unittest.TestCase):
    def test_recovery_predicate_is_unchanged(self):
        digest = hashlib.sha256((ROOT / 'recovery.py').read_bytes()).hexdigest()
        self.assertEqual(digest, RECOVERY_SHA256)


if __name__ == '__main__':
    unittest.main()
