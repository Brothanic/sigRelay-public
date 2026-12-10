"""Abstract reverse failure/privacy matrix, exclusively task-owned fake adb."""
import json
import os
from unittest import mock
import test_u10_network as fixture
import exposure


import unittest

class AbstractTests(unittest.TestCase):
    # Reuse the fixture but do not inherit/re-run legacy tests.
    def test_abstract_success_and_network_independence(self):
        for fault in ('',):
            case = fixture.NetworkTests(); case.setUp()
            try:
                row, state = case.exercise(fault, abstract=True, real_adb=fault == '')
                self.assertEqual(row['outcome'], 'complete')
                self.assertTrue(all(row['cleanup'].values()))
                self.assertEqual(row['schema'], 3)
                self.assertEqual(row['reverse_endpoint_kind'], 'android_abstract')
                self.assertEqual(row['reverse_endpoint_check'], 'verified')
                self.assertEqual(row['reverse_listener_scope'], 'no_ip_listener')
                self.assertEqual(row['reverse_peer_check'], 'not_checked')
                self.assertEqual(row['network_overrides'], [])
                creates = [c for c in state['calls'] if '--no-rebind' in c]
                self.assertEqual(len(creates), 1)
                self.assertTrue(creates[0][-2].startswith('localabstract:sr-u10-'))
                self.assertTrue(creates[0][-1].startswith('tcp:'))
                self.assertFalse(any('--remove-all' in c for c in state['calls']))
                self.assertTrue(state['remote'][14:] not in json.dumps(row))
                stops = [i for i,c in enumerate(state['calls']) if 'force-stop' in c]
                removal = next(i for i,c in enumerate(state['calls']) if '--remove' in c)
                self.assertTrue(any(i < removal for i in stops))
            finally:
                case.doCleanups()

    def test_abstract_inspection_and_create_failures_cannot_be_overridden(self):
        for fault in ('unix-unavailable', 'scope-unavailable', 'abstract-ip', 'abstract-occupied', 'reverse-create', 'reverse-remove', 'reverse-mismatch', 'reverse-duplicate'):
            case = fixture.NetworkTests(); case.setUp()
            try:
                row = case.receipt
                (case.root/'reserved-port').write_text('12345')
                case.args.legacy_tcp_reverse = False
                case.args.accept_network_exposure = case.args.accept_unknown_network_state = False
                runner = fixture.network.Network(case.args, case.cancel, row, case.runtime)
                runner.device.install_attempted = True
                name = 'sr-u10-' + 'e'*32
                with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(case.root), U10_FAULT=fault):
                    try:
                        runner.device.reverse(12345, name)
                        runner.network_guard()
                        row['outcome'] = 'complete'
                    except fixture.control.Failure as error:
                        row['outcome'] = error.outcome
                    runner.device.cleanup(row)
                    fixture.evidence.validate(row)
                state = json.loads((case.root/'adb-state').read_text())
                if fault == 'reverse-remove':
                    self.assertEqual(row['outcome'], 'complete')
                    self.assertFalse(row['cleanup']['reverse_removed'])
                else:
                    self.assertNotEqual(row['outcome'], 'complete')
                self.assertEqual(row['network_overrides'], [])
                self.assertTrue(row['reverse_network_path'] in ('unknown', 'absent'))
                self.assertFalse(any(c[-2:-1] and c[-2].startswith('tcp:') for c in state['calls'] if '--no-rebind' in c))
                if fault in ('abstract-occupied', 'reverse-create'):
                    self.assertFalse(row['cleanup']['reverse_removed'])
                if state.get('remote'):
                    self.assertTrue(state['remote'][14:] not in json.dumps(row))
            finally:
                case.doCleanups()

    def test_verified_abstract_does_not_query_or_override_phone_networks(self):
        case = fixture.NetworkTests(); case.setUp()
        try:
            case.args.legacy_tcp_reverse = False
            runner = fixture.network.Network(case.args, case.cancel, case.receipt, case.runtime)
            with mock.patch.object(runner.device, 'network_state', side_effect=AssertionError('unexpected network query')), mock.patch.object(runner.device, 'verify_abstract', return_value='verified'):
                runner.network_guard(preflight=True)
                runner.network_guard()
            self.assertEqual(case.receipt['reverse_network_path'], 'absent')
            self.assertEqual(case.receipt['network_overrides'], [])
        finally: case.doCleanups()

    def test_snapshot_requires_exact_listener_and_stable_ip_set(self):
        h = b' sl local_address rem_address st\n'
        u = b'Num RefCount Protocol Flags Type St Inode Path\n'
        name = 'sr-u10-' + 'a'*32
        line = ('1: 2 0 00010000 0001 01 123 @' + name + '\n').encode()
        before = exposure.socket_snapshot(h, h, u)
        after = exposure.socket_snapshot(h, h, u + line)
        self.assertEqual(exposure.abstract_check(name, 12345, before, after, app_uid=10001), 'verified')
        connected = line.replace(b'00010000 0001 01', b'00000000 0001 03')
        active = exposure.socket_snapshot(h, h, u + line + connected)
        self.assertEqual(exposure.abstract_check(name, 12345, before, active, app_uid=10001), 'verified')
        self.assertEqual(exposure.abstract_check(name, 12345, before, None, app_uid=10001), 'unknown')
        self.assertEqual(exposure.abstract_check(name, 12345, after, after, app_uid=10001), 'failed')
        wrong = exposure.socket_snapshot(h, h, u + line.replace(b'0001 01', b'0002 01'))
        self.assertEqual(exposure.abstract_check(name, 12345, before, wrong, app_uid=10001), 'failed')
        added = exposure.socket_snapshot(h+b'0: 0100007F:9999 00000000:0000 0A 0:0 00:0 0 10002 0 0\n', h, u+line)
        self.assertEqual(exposure.abstract_check(name, 12345, before, added, app_uid=10001), 'unknown')

    def test_tuple_parser_and_ambiguous_create_never_adopt_or_remove(self):
        import device, control
        phone = device.Device('unused-fake-adb', 'fixture', 'usb', control.Cancellation())
        name = 'sr-u10-' + 'c'*32
        remote = 'localabstract:' + name
        good = ('UsbFfs '+remote+' tcp:12345\nUsbFfs tcp:7 tcp:8\n').encode()
        with mock.patch.object(phone, 'call', return_value=good):
            self.assertTrue(phone.reverses() == {remote: 'tcp:12345', 'tcp:7': 'tcp:8'})
        for raw in (good+good, b'UsbFfs invalid:x tcp:1\n', b'UsbFfs tcp:65536 tcp:1\n'):
            with mock.patch.object(phone, 'call', return_value=raw):
                with self.assertRaises(control.Failure): phone.reverses()
        def call(*args, **kwargs):
            if args[:2] == ('reverse', '--list'): return b'\n'
            raise control.Failure('reverse_create')
        before = (set(), {})
        with mock.patch.object(phone, 'call', side_effect=call), mock.patch.object(phone, 'package_uid', return_value=10001), mock.patch.object(phone, 'socket_snapshot', return_value=before):
            with self.assertRaises(control.Failure): phone.reverse(12345, name)
        self.assertTrue(phone.reverse_uncertain)
        self.assertFalse(phone.reverse_owned)
        phone.install_attempted = True
        row = __import__('evidence').new()
        phone.cleanup_pass = mock.Mock()
        with mock.patch.object(device, 'CLEANUP_RETRY_DELAY', 0): phone.cleanup(row)
        self.assertFalse(row['cleanup']['reverse_removed'])

    def test_receipt_refuses_false_absence_and_legacy_reinterpretation(self):
        import evidence, control
        row = evidence.new()
        row['reverse_network_path'] = 'absent'
        with self.assertRaises(control.Failure): evidence.validate(row)
        row['reverse_listener_scope'] = 'no_ip_listener'
        row['reverse_endpoint_check'] = 'verified'
        self.assertIs(evidence.validate(row), row)
        row['reverse_endpoint_kind'] = 'tcp'
        with self.assertRaises(control.Failure): evidence.validate(row)
        row = evidence.new(); row['schema'] = 2
        with self.assertRaises(control.Failure): evidence.validate(row)

    def test_real_fake_timeout_preserves_uncertain_mapping(self):
        import device, control
        case = fixture.NetworkTests(); case.setUp()
        try:
            case.fake_command.real = True
            (case.root/'reserved-port').write_text('12345')
            phone = device.Device(str(case.bin/'adb'), 'fixture', 'usb', case.cancel)
            call = phone.call
            def bounded(*args, **kwargs):
                if args[:2] == ('reverse', '--no-rebind'): kwargs['timeout'] = .2
                return call(*args, **kwargs)
            with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(case.root), U10_FAULT='reverse-timeout'), mock.patch.object(phone, 'call', side_effect=bounded):
                with self.assertRaises(control.Failure): phone.reverse(12345, 'sr-u10-' + 'd'*32)
            self.assertTrue(phone.reverse_uncertain)
            self.assertFalse(phone.reverse_owned)
            state = json.loads((case.root/'adb-state').read_text())
            self.assertFalse(any('--remove' in c for c in state['calls']))
        finally: case.doCleanups()
