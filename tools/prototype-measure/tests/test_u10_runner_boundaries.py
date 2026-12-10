"""Remote shell semantics, cleanup and real operator-loop boundaries, fake tools only."""
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import unittest
from unittest import mock

import test_u10_network as fixture
from test_u10_network import network, evidence, control, device


class RunnerBoundaries(unittest.TestCase):
    setUp = fixture.NetworkTests.setUp
    exercise = fixture.NetworkTests.exercise
    def test_remote_exit_status_and_removal_check_match_adb(self):
        self.fake_command.real = True  # Retain remote shell/exec-out process semantics.
        env = dict(U10_FAKE_ROOT=str(self.root), U10_FAULT='export-test')
        (self.root/'adb-state').write_text(json.dumps(dict(calls=[], export=True)))
        with mock.patch.dict(os.environ, env):
            target = device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
            self.assertEqual(len(target.export()), 50)
            for op in ('test', 'rm'):
                os.environ['U10_FAULT'] = 'export-'+op if op == 'test' else 'export-remove'
                with self.assertRaises(control.Failure):target.remove_export()
            for remote in [('false',), ('run-as', device.PACKAGE, 'test', '!', '-e', device.EXPORT)]:
                self.assertEqual(target.call('exec-out', *remote), b'')
                with self.assertRaises(control.Failure):target.call('shell', *remote)

    def test_failed_uninstall_still_verifies_absence(self):
        row, state = self.exercise('uninstall-ambiguous')
        self.assertTrue(row['cleanup']['package_absent'])
        self.assertTrue(row['cleanup']['process_absent'])
        calls = state['calls']
        uninstall = next(i for i, c in enumerate(calls) if c[2:3] == ['uninstall'])
        self.assertTrue(any(c[2:5] == ['shell', 'pm', 'list'] for c in calls[uninstall+1:]))
        self.assertTrue(any(c[2:4] == ['shell', 'pidof'] for c in calls[uninstall+1:]))

    def test_cleanup_retries_transient_loss_but_never_retargets(self):
        for fault in ('cleanup-loss', 'cleanup-swap'):
            target = device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
            target.install_attempted = True
            row = evidence.new()
            (self.root/'adb-state').write_text(json.dumps(dict(calls=[], installed=True, running=True)))
            with mock.patch.dict(os.environ, dict(U10_FAKE_ROOT=str(self.root), U10_FAULT=fault)), \
                    mock.patch.object(device, 'CLEANUP_RETRY_DELAY', 0):
                target.cleanup(row)
            state = json.loads((self.root/'adb-state').read_text())
            self.assertLessEqual(state['guards'], 15)
            if fault == 'cleanup-loss':
                self.assertTrue(all(row['cleanup'].values()))
                self.assertFalse(state['installed'])
            else:
                self.assertFalse(row['cleanup']['package_absent'])
                self.assertTrue(state['installed'])
                self.assertTrue(all(c == ['devices', '-l'] for c in state['calls']))
            self.assertEqual(target.serial, 'fixture')

    def test_checkpoint_reads_approval_polls_and_preserves_buffer(self):
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        runner.edge = mock.Mock(); runner.edge.proc.poll.return_value = None
        runner.peer_v2 = True
        with mock.patch('sys.stdout', new=io.StringIO()):
            read_fd, write_fd = os.pipe()
            os.write(write_fd, b'approve '+b'a'*96+b'\ndone\n'); os.close(write_fd)
            with os.fdopen(read_fd) as source, mock.patch.object(sys, 'stdin', source), \
                    mock.patch.object(runner, 'network_guard') as guard, \
                    mock.patch.object(runner, 'peer_command') as peer:
                runner.checkpoint('build_approved', 'fixed', 'approve '+'a'*96)
                runner.checkpoint('create', 'fixed')
                self.assertEqual(guard.call_count, 2)
                peer.assert_called_with(3)
        self.assertEqual(self.receipt['steps'], ['build_approved', 'create'])

    def test_login_checkpoint_requires_closed_transcription_and_keeps_retry_order(self):
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        with mock.patch('sys.stdout', new=io.StringIO()):
            read_fd, write_fd = os.pipe()
            os.write(write_fd, b'done\nlogin local_storage\nlogin success\ndone\n')
            os.close(write_fd)
            with os.fdopen(read_fd) as source, mock.patch.object(sys, 'stdin', source):
                runner.checkpoint('login', 'fixed', login_check=True)
        self.assertEqual(self.receipt['login_diagnostics'], ['local_storage', 'success'])
        self.assertEqual(self.receipt['steps'], ['login'])

    def test_login_typo_and_long_line_reprompt_without_retaining_text(self):
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        output = io.StringIO()
        with mock.patch('sys.stdout', new=output):
            read_fd, write_fd = os.pipe()
            os.write(write_fd, b'login challenge_validation/relay_ahead_typo\nlogin '+b'x'*800+b'\nlogin success\ndone\n')
            os.close(write_fd)
            with os.fdopen(read_fd) as source, mock.patch.object(sys, 'stdin', source):
                runner.checkpoint('login', 'fixed', login_check=True)
        self.assertEqual(self.receipt['login_diagnostics'], ['success'])
        self.assertEqual(self.receipt['steps'], ['login'])
        self.assertIn('Line too long', output.getvalue())
        self.assertIn('slots remaining: 31', output.getvalue())
        self.assertNotIn('relay_ahead_typo', output.getvalue())
        self.assertNotIn('x'*50, output.getvalue())

    def test_thirty_third_login_reprompts_and_done_can_advance_at_cap(self):
        self.receipt['login_diagnostics'] = ['success'] * 32
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        output = io.StringIO()
        with mock.patch('sys.stdout', new=output):
            read_fd, write_fd = os.pipe()
            os.write(write_fd, b'login local_storage\ndone\n'); os.close(write_fd)
            with os.fdopen(read_fd) as source, mock.patch.object(sys, 'stdin', source):
                runner.checkpoint('login', 'fixed', login_check=True)
        self.assertEqual(self.receipt['login_diagnostics'], ['success'] * 32)
        self.assertEqual(self.receipt['steps'], ['login'])
        self.assertIn('slots remaining: 0', output.getvalue())
        self.assertIn('nothing recorded', output.getvalue())

    def test_manual_checkpoint_reprompts_until_exact_peer_count(self):
        self.check_manual_counts([0, 0, 1], b'done\ndone\n', 1)
        # Four completed lifecycle measure responses are not manual sends.
        self.receipt['lifecycle'] = {k: {} for k in ('initial', 'reopen', 'force_stop', 'same_apk')}
        self.check_manual_counts([7, 7, 8], b'done\ndone\n', 4)

    def test_manual_checkpoint_overcount_fails_before_or_on_done(self):
        for counts in ([2], [0, 2]):
            with self.subTest(counts=counts):
                self.receipt = evidence.new()
                self.check_manual_counts(counts, b'done\n', 1, fails=True)
                self.assertEqual(self.receipt['steps'], [])

    def check_manual_counts(self, counts, answers, expected, fails=False):
        import struct
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        runner.edge = mock.Mock(); runner.edge.proc.poll.return_value = None
        runner.peer_v2 = True
        runner.peer = mock.Mock()
        frames = []
        for count in counts:
            values = [0] * 57
            values[8] = count
            frames.append(b'U10R\2\3\1' + struct.pack('>57Q', *values))
        runner.peer.read.side_effect = frames
        read_fd, write_fd = os.pipe()
        os.write(write_fd, answers); os.close(write_fd)
        env = dict(U10_FAKE_ROOT=str(self.root), U10_FAULT='')
        with os.fdopen(read_fd) as source, mock.patch.object(sys, 'stdin', source), \
                mock.patch('sys.stdout', new=io.StringIO()) as output, \
                mock.patch.dict(os.environ, env):
            if fails:
                with self.assertRaises(control.Failure) as caught:
                    runner.checkpoint('manual', 'fixed', expected_manual=expected)
                self.assertEqual(caught.exception.outcome, 'manual')
            else:
                runner.checkpoint('manual', 'fixed', expected_manual=expected)
                self.assertIn('Count not reached.', output.getvalue())
                self.assertIn(f'expected: {expected}', output.getvalue())
                self.assertEqual(self.receipt['steps'][-1], 'manual')
        # Real network guard uses only this fixture's fake-adb implementation.
        self.assertTrue(json.loads((self.root/'adb-state').read_text())['calls'])
        self.assertEqual(runner.peer.read.call_count, len(counts))

    def test_manual_progress_prints_changes_and_explicit_rechecks_only(self):
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        with mock.patch('sys.stdout', new=io.StringIO()) as output:
            for count in (0, 0, 1, 1):
                runner.manual_count({'mac': {'receive': {'committed': count}}}, 1)
            self.assertEqual(output.getvalue().count('Phone manual sends'), 2)
            runner.manual_count({'mac': {'receive': {'committed': 1}}}, 1, force=True)
            self.assertEqual(output.getvalue().count('Phone manual sends'), 3)
            with self.assertRaises(control.Failure):
                runner.manual_count({'mac': {'receive': {'committed': 2}}}, 1)
        self.assertEqual(self.receipt['steps'], [])

    def test_checkpoint_refuses_eof_bad_input_edge_and_network_loss(self):
        for value, ended, lost, outcome in [(b'', False, False, 'manual'),
                (b'bad\n', False, False, 'manual'), (b'x'*256, False, False, 'manual'),
                (b'done\n', True, False, 'edge_ended'), (b'done\n', False, True, 'network_precondition')]:
            runner = network.Network(self.args, self.cancel, evidence.new(), self.runtime)
            runner.edge = mock.Mock(); runner.edge.proc.poll.return_value = 1 if ended else None
            runner.peer_v2 = True
            read_fd, write_fd = os.pipe(); os.write(write_fd, value); os.close(write_fd)
            with os.fdopen(read_fd) as source, mock.patch.object(sys, 'stdin', source), \
                    mock.patch('sys.stdout', new=io.StringIO()), \
                    mock.patch.object(runner, 'peer_command'), \
                    mock.patch.object(runner, 'network_guard', side_effect=control.Failure('network_precondition') if lost else None):
                with self.assertRaises(control.Failure) as caught:
                    runner.checkpoint('manual', 'fixed')
                self.assertEqual(caught.exception.outcome, outcome)

    def test_real_signals_at_checkpoint_and_device_cleanup_write_receipt(self):
        # Real checkpoint and Device.cleanup under network.main, in a subprocess.
        # Preparation is bounded to the owned fake package; no SDK or real adb.
        for sig, phase in [(signal.SIGTERM, 'checkpoint'), (signal.SIGQUIT, 'cleanup')]:
            output = self.root/('signal-'+phase)
            driver = self.root/('driver-'+phase+'.py')
            driver.write_text('''import os,sys,signal,threading,time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import network,device
device.CLEANUP_RETRY_DELAY=0
network.ROOT=Path(sys.argv[2]);PHASE=sys.argv[4];SIGNAL=int(sys.argv[3])
original=device.Device.cleanup
def cleanup(self,receipt):
 if PHASE=='cleanup':os.kill(os.getpid(),SIGNAL)
 return original(self,receipt)
device.Device.cleanup=cleanup
def prepare(self):
 self.device.install_attempted=True
 self.device.call('install','--user','0','synthetic.apk')
 def cancel():
  time.sleep(.2);os.kill(os.getpid(),SIGNAL)
 threading.Thread(target=cancel).start()
 self.checkpoint('manual','fixed')
network.Network.prepare=prepare
network.Network.workload=lambda self:None
sys.argv=['network.py','--serial','fixture','--adb',str(network.ROOT/'bin/adb'),'--apkanalyzer','unused','--heavy-slot','unused','--output',sys.argv[5]]
raise SystemExit(network.main())
''')
            env = dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT='')
            proc = subprocess.Popen([sys.executable, '-B', str(driver), str(network.ROOT/'tools/u10-session'), str(self.root), str(int(sig)), phase, str(output)],
                                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
            try:
                rc = proc.wait(timeout=15)
                _, stderr = proc.communicate()
                self.assertEqual(rc, 1, stderr.decode())
                row = json.loads((output/'receipt.json').read_text())
                self.assertEqual(row['outcome'], 'interrupted')
                self.assertTrue(all(row['cleanup'].values()))
            finally:
                if proc.poll() is None:proc.terminate();proc.wait(timeout=5)

    def test_overrides_are_independent_and_only_recorded_when_used(self):
        runner = network.Network(self.args, self.cancel, self.receipt, self.runtime)
        for state, wrong, right in [('present','accept_unknown_network_state','accept_network_exposure'),
                                    ('unknown','accept_network_exposure','accept_unknown_network_state')]:
            self.args.accept_network_exposure = self.args.accept_unknown_network_state = False
            setattr(self.args, wrong, True)
            with mock.patch.object(runner.device, 'network_state', return_value=dict(non_loopback_network=state)):
                with self.assertRaises(control.Failure):runner.network_guard(preflight=True)
                setattr(self.args, right, True)
                runner.network_guard(preflight=True)
                self.assertIn(right, self.receipt['network_overrides'])

    def test_empty_timings_are_null_and_expiry_has_no_session_time(self):
        row = evidence.new(); row['metrics'] = evidence.metrics([0]*57)
        self.assertIsNone(row['metrics']['round_trip']['min_ms'])
        self.assertIsNone(row['metrics']['mac']['open_ms'])
        self.assertTrue(row['diagnostics_expire_at'].endswith('T00:00:00+00:00'))
        evidence.validate(row)
        row['metrics']['mac']['open_ms'] = 'private'
        with self.assertRaises(control.Failure):evidence.validate(row)
