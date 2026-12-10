"""No adb server: all subprocesses are a task-owned fake executable."""
import hashlib
import importlib.util
import json
import os
import signal
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2] / 'u10-session'
spec = importlib.util.spec_from_file_location('session', ROOT / 'session.py')
session = importlib.util.module_from_spec(spec)
spec.loader.exec_module(session)
from device import ACTIVITY_QUERY

FAKE = '''#!/usr/bin/env python3
import json, os, shlex, sys
from pathlib import Path
p = Path(os.environ['U10_FAKE_STATE'])
s = json.loads(p.read_text())
a = sys.argv[1:]
s['calls'].append(a)
def finish(text='', rc=0):
    p.write_text(json.dumps(s))
    print(text)
    sys.exit(rc)
if a[0] == 'manifest': finish(s.get('package', 'dev.sigrelay.sigrelay_memory'))
if a == ['devices', '-l']:
    finish('List of devices attached\\n' + s.get('devices', 'fixture-serial\\tdevice usb:1-1 product:fixture'))
assert a[:2] == ['-s', 'fixture-serial']
a = a[2:]
if a[0] in ('shell', 'exec-out'): a = [a[0], *shlex.split(' '.join(a[1:]))]
if a[:3] == ['shell', 'settings', 'get']: finish('0')
if a[:4] == ['shell', 'dumpsys', 'activity', 'activities'] and a[4:6] == ['|', 'grep']: finish('topResumedActivity=ActivityRecord{abc u0 dev.sigrelay.sigrelay_memory/.MainActivity t1}')
if a[:2] == ['shell', 'getprop']: finish('S23 Ultra' if a[-1] == 'ro.product.model' else '14')
if a == ['shell', 'pm', 'list', 'packages', '--user', 'all']:
    finish('package:android\\npackage:dev.sigrelay.sigrelay_memory' if (s.get('installed') or s.get('other_user_installed')) else (' ' if s.get('empty_packages') else 'package:android'))
if a == ['shell', 'pidof', 'dev.sigrelay.sigrelay_memory']: finish('123' if s.get('running') else '', 0 if s.get('running') else 1)
if (a[:3] == ['install', '--user', '0'] and
        (len(a) == 4 or (len(a) == 5 and a[3] == '-r')) and a[-1].endswith('/test.apk')):
    if '-r' in a and s.get('running'): finish('must stop before replacement', 1)
    s['installed'] = True
    if s.get('fail_install'): finish('failed after side effect', 1)
    finish('Success')
if a == ['shell', 'am', 'start', '--user', '0', '-W', '-n', 'dev.sigrelay.sigrelay_memory/.MainActivity']:
    s['running'] = True
    finish('Starting')
if a == ['shell', 'am', 'force-stop', '--user', '0', 'dev.sigrelay.sigrelay_memory']:
    s['running'] = False
    finish()
if a == ['uninstall', '--user', '0', 'dev.sigrelay.sigrelay_memory']:
    if s.get('fail_cleanup'): finish('failed', 1)
    s['installed'] = False
    s['running'] = False
    finish('Success')
raise AssertionError(a)
'''


class SessionTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.fake = self.root / 'fake-adb'
        self.fake.write_text(FAKE)
        self.fake.chmod(0o700)
        self.state = self.root / 'state.json'
        self.apk = self.root / 'app.apk'
        self.apk.write_bytes(b'synthetic APK fixture')
        self.hash = hashlib.sha384(self.apk.read_bytes()).hexdigest()

    def launch(self, state=None, answers='done\n' * 6, digest=None, transport=None, *, serial_from_env=False):
        self.state.write_text(json.dumps(dict(calls=[], **(state or {}))))
        env = dict(os.environ, U10_FAKE_STATE=str(self.state))
        serial_arg = ['--serial', 'fixture-serial']
        if serial_from_env:
            env['SIGRELAY_DEVICE_SERIAL'] = 'fixture-serial'
            serial_arg = []
        proc = subprocess.run([sys.executable, str(ROOT / 'session.py'), *serial_arg,
                               '--apk', str(self.apk), '--sha384', digest or self.hash,
                               '--adb', str(self.fake), '--apkanalyzer', str(self.fake),
                               '--output', str(self.root / 'output'),
                               *(['--transport', transport] if transport else [])], input=answers,
                              text=True, capture_output=True, env=env, timeout=30)
        receipt = json.loads((self.root / 'output/receipt.json').read_text())
        state = json.loads(self.state.read_text())
        self.assertNotIn('fixture-serial', json.dumps(receipt))
        self.assertNotIn('reverse', [a[2] for a in state['calls'] if len(a) > 2 and a[0] == '-s'])
        return proc.returncode, receipt, state

    def test_complete_lifecycle_and_teardown(self):
        code, receipt, state = self.launch(serial_from_env=True)
        self.assertEqual(code, 0)
        self.assertTrue(receipt['activity_pid_preserved'])
        self.assertTrue(receipt['package_absent'])
        self.assertTrue(receipt['process_absent'])
        staged = state['calls'][0][-1]
        package = 'dev.sigrelay.sigrelay_memory'
        query = ['shell', 'pm', 'list', 'packages', '--user', 'all']
        pid = ['shell', 'pidof', package]
        start = ['shell', 'am', 'start', '--user', '0', '-W', '-n', package + '/.MainActivity']
        stop = ['shell', 'am', 'force-stop', '--user', '0', package]
        foreground = ['shell', ACTIVITY_QUERY]
        commands = [
            ['shell', 'getprop', 'ro.product.model'],
            ['shell', 'getprop', 'ro.build.version.release'], query,
            ['shell', 'settings', 'get', 'global', 'verifier_verify_adb_installs'],
            ['install', '--user', '0', staged], start, pid, foreground, pid, pid, stop, pid,
            start, pid, foreground, stop, pid, ['install', '--user', '0', '-r', staged], start, pid, foreground,
            stop, ['uninstall', '--user', '0', package], query, pid,
        ]
        expected = [['manifest', 'application-id', staged], ['devices', '-l']]
        for command in commands:
            expected.extend([['devices', '-l'], ['-s', 'fixture-serial', *command]])
        self.assertEqual(state['calls'], expected)

    def test_explicit_usb_transport(self):
        code, receipt, _ = self.launch(transport='usb')
        self.assertEqual(code, 0)
        self.assertEqual(receipt['transport'], 'usb')
        with self.assertRaises(session.Refused):
            session.Session(str(self.fake), 'fixture-serial', 'wifi')

    def test_mismatch_hash_never_contacts_adb(self):
        code, _, state = self.launch(digest='0' * 96)
        self.assertEqual(code, 1)
        self.assertEqual(state['calls'], [])

    def test_wrong_package_never_contacts_device(self):
        code, _, state = self.launch({'package': 'other.application'})
        self.assertEqual(code, 1)
        self.assertEqual(len(state['calls']), 1)

    def test_multiple_devices_refuse(self):
        code, _, state = self.launch({'devices': 'fixture-serial\tdevice\nother\tdevice'})
        self.assertEqual(code, 1)
        self.assertFalse(any(a[0] == '-s' for a in state['calls']))

    def test_missing_offline_unauthorized_wrong_serial_refuse(self):
        for value in ('', 'fixture-serial\toffline', 'fixture-serial\tunauthorized', 'other\tdevice'):
            self.state.write_text(json.dumps({'calls': [], 'devices': value}))
            with mock.patch.dict(os.environ, U10_FAKE_STATE=str(self.state)):
                with self.assertRaises(session.Refused):
                    session.Session(str(self.fake), 'fixture-serial').guard()

    def test_empty_successful_all_users_query_refuses_before_install(self):
        code, _, state = self.launch({'empty_packages': True})
        self.assertEqual(code, 1)
        self.assertFalse(any('install' in a for a in state['calls']))

    def test_existing_package_is_preserved(self):
        code, _, state = self.launch({'installed': True})
        self.assertEqual(code, 1)
        self.assertTrue(state['installed'])
        self.assertFalse(any('uninstall' in a or 'install' in a for a in state['calls']))

    def test_existing_package_in_other_user_is_preserved(self):
        code, _, state = self.launch({'other_user_installed': True})
        self.assertEqual(code, 1)
        self.assertTrue(state['other_user_installed'])
        self.assertFalse(any('uninstall' in a or 'install' in a for a in state['calls']))

    def test_non_usb_transports_refuse(self):
        for serial, row in (
                ('192.0.2.1:5555', '192.0.2.1:5555 device usb:1-1'),
                ('adb-fixture._adb-tls-connect._tcp', 'adb-fixture._adb-tls-connect._tcp device usb:1-1'),
                ('fixture-serial', 'fixture-serial device product:fixture'),
                ('fixture-serial', 'fixture-serial device usb:')):
            with self.subTest(serial=serial, row=row):
                self.state.write_text(json.dumps({'calls': [], 'devices': row}))
                with mock.patch.dict(os.environ, U10_FAKE_STATE=str(self.state)):
                    with self.assertRaises(session.Refused):
                        session.Session(str(self.fake), serial).guard()
                self.assertFalse(any(a[0] == '-s' for a in json.loads(self.state.read_text())['calls']))

    def test_cancellation_is_blocked_before_dispositions_change(self):
        with mock.patch.object(session.signal, 'pthread_sigmask', return_value=set()) as mask, \
                mock.patch.object(session.signal, 'signal') as disposition:
            calls = mock.Mock()
            calls.attach_mock(mask, 'mask')
            calls.attach_mock(disposition, 'disposition')
            session.ignore_cancellation()
            self.assertEqual(calls.mock_calls, [
                mock.call.mask(signal.SIG_BLOCK, session.CANCEL_SIGNALS),
                *[mock.call.disposition(sig, signal.SIG_IGN) for sig in session.CANCEL_SIGNALS],
                mock.call.mask(signal.SIG_SETMASK, set()),
            ])

    def test_partial_install_still_uninstalls(self):
        code, receipt, state = self.launch({'fail_install': True})
        self.assertEqual(code, 1)
        self.assertTrue(receipt['package_absent'])
        self.assertFalse(state['installed'])

    def test_eof_and_abort_teardown(self):
        code, receipt, state = self.launch(answers='')
        self.assertEqual(code, 1)
        self.assertTrue(receipt['package_absent'])
        self.assertFalse(state['running'])

    def test_failed_cleanup_is_not_a_pass(self):
        code, receipt, _ = self.launch({'fail_cleanup': True}, answers='abort\n')
        self.assertEqual(code, 1)
        self.assertEqual(receipt['cleanup'], 'incomplete')
        self.assertFalse(receipt['package_absent'])

    def test_timeout_is_sanitized(self):
        with mock.patch.object(session.subprocess, 'run',
                side_effect=subprocess.TimeoutExpired(['private-diagnostic'], 30)):
            with self.assertRaisesRegex(session.Refused, '^command unavailable or timed out$'):
                session.run(['not-executed'])

    def test_sigterm_while_waiting_tears_down(self):
        self.check_signal_teardown(signal.SIGTERM)

    def test_sighup_while_waiting_tears_down(self):
        self.check_signal_teardown(signal.SIGHUP)

    def test_sigint_while_waiting_tears_down(self):
        self.check_signal_teardown(signal.SIGINT)

    def test_sigquit_while_waiting_tears_down(self):
        self.check_signal_teardown(signal.SIGQUIT)

    def check_signal_teardown(self, cancellation):
        self.state.write_text(json.dumps({'calls': []}))
        env = dict(os.environ, U10_FAKE_STATE=str(self.state))
        proc = subprocess.Popen([sys.executable, str(ROOT / 'session.py'), '--serial', 'fixture-serial',
            '--apk', str(self.apk), '--sha384', self.hash, '--adb', str(self.fake),
            '--apkanalyzer', str(self.fake), '--output', str(self.root / 'output')],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
        try:
            # input() flushes the label and prompt before blocking; this is fake adb only.
            self.assertIn('1–2:', proc.stdout.readline())
            proc.stdin.write('do')  # A readable partial line must not block cancellation.
            proc.stdin.flush()
            proc.send_signal(cancellation)
            proc.wait(timeout=15)
            proc.communicate(timeout=5)
            self.assertEqual(proc.returncode, 1)
            receipt = json.loads((self.root / 'output/receipt.json').read_text())
            self.assertTrue(receipt['package_absent'])
            self.assertTrue(receipt['process_absent'])
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.communicate(timeout=5)

    def test_replaced_device_blocks_all_mutations(self):
        self.state.write_text(json.dumps({'calls': [], 'devices': 'other\tdevice'}))
        with mock.patch.dict(os.environ, U10_FAKE_STATE=str(self.state)):
            s = session.Session(str(self.fake), 'fixture-serial')
            s.install_attempted = True
            s.cleanup()
        state = json.loads(self.state.read_text())
        self.assertTrue(all(a == ['devices', '-l'] for a in state['calls']))
        self.assertEqual(s.receipt['cleanup'], 'incomplete')


if __name__ == '__main__':
    unittest.main()
