"""Round-two reverse boundaries; fake adb only, with no ambient SDK fallback."""
import contextlib
import io
import json
import os
from pathlib import Path
import sys
import unittest
from unittest import mock
import test_u10_network as fixture
import exposure


class ReverseRepairs(unittest.TestCase):
    @contextlib.contextmanager
    def phone(self, fault=''):
        case = fixture.NetworkTests(); case.setUp()
        try:
            (case.root/'reserved-port').write_text('12345')
            row = case.receipt
            phone = fixture.device.Device(str(case.bin/'adb'), 'fixture', 'usb', case.cancel, row)
            with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(case.root), U10_FAULT=fault):
                yield case, phone, row
        finally: case.doCleanups()

    def test_large_unix_table_spaces_and_unrelated_mappings_survive_full_session(self):
        case = fixture.NetworkTests(); case.setUp()
        try:
            unrelated = {'localabstract:unrelated-socket': 'tcp:7', 'tcp:8': 'tcp:9'}
            (case.root/'adb-state').write_text(json.dumps(dict(calls=[], mappings=unrelated.copy())))
            row, state = case.exercise('large-unix', abstract=True, real_adb=True)
            self.assertEqual(row['outcome'], 'complete')
            self.assertTrue(all(row['cleanup'].values()))
            self.assertTrue(state['mappings'] == unrelated)
            self.assertTrue('unrelated-socket' not in json.dumps(row))
            self.assertFalse(any('--remove-all' in c for c in state['calls']))
        finally: case.doCleanups()

    def test_baseline_squatter_is_not_created_or_removed(self):
        with self.phone() as (case, phone, row):
            name = 'sr-u10-'+'a'*32
            (case.root/'adb-state').write_text(json.dumps(dict(calls=[], squatter=name)))
            with self.assertRaises(fixture.control.Failure) as caught: phone.reverse(12345, name)
            self.assertEqual(caught.exception.outcome, 'reverse_conflict')
            self.assertEqual(row['reverse_endpoint_check'], 'failed')
            phone.cleanup(row)
            calls = json.loads((case.root/'adb-state').read_text())['calls']
            self.assertFalse(any('--no-rebind' in c or '--remove' in c for c in calls))

    def test_transport_loss_after_reverse_stops_checks_and_cannot_replay_cleanup(self):
        with self.phone() as (case, phone, row):
            phone.reverse(12345, 'sr-u10-'+'b'*32)
            phone.install_attempted = True
            with mock.patch.dict(os.environ, U10_FAULT='abstract-loss'):
                with self.assertRaises(fixture.control.Failure): phone.verify_abstract()
                phone.cleanup(row)
            self.assertFalse(row['cleanup']['reverse_removed'])
            self.assertFalse(row['cleanup']['package_absent'])
            calls = json.loads((case.root/'adb-state').read_text())['calls']
            self.assertEqual(sum('--no-rebind' in c for c in calls), 1)
            self.assertFalse(any('--remove' in c for c in calls))

    def test_stop_confirmation_gates_abstract_removal_only(self):
        for abstract in (False, True):
            with self.phone('uninstall') as (case, phone, row):
                phone.reverse(12345, 'sr-u10-'+'c'*32 if abstract else None)
                phone.install_attempted = True
                row['cleanup'].update({k: False for k in ('app_stopped','package_absent','process_absent','export_removed','reverse_removed')})
                with mock.patch.object(phone, 'stop_app', side_effect=fixture.control.Failure('device')) as stop, mock.patch.object(phone, 'pid', side_effect=fixture.control.Failure('device')), mock.patch.object(phone, 'packages', side_effect=fixture.control.Failure('device')):
                    phone.cleanup_pass(row['cleanup'])
                stop.assert_called_once()
                self.assertFalse(row['cleanup']['app_stopped'])
                self.assertEqual(row['cleanup']['reverse_removed'], not abstract)

    def test_cli_refuses_overrides_before_creating_output_or_calling_adb(self):
        for flag in ('--accept-network-exposure', '--accept-unknown-network-state'):
            with self.phone() as (case, phone, row):
                output = case.root/'not-created'
                argv = ['network.py', '--serial','fixture','--apkanalyzer','unused','--heavy-slot','unused','--output',str(output),flag]
                err = io.StringIO()
                with mock.patch.object(sys,'argv',argv), contextlib.redirect_stderr(err), mock.patch.object(fixture.network,'Network') as runner:
                    with self.assertRaises(SystemExit) as caught: fixture.network.main()
                self.assertEqual(caught.exception.code,2)
                runner.assert_not_called()
                self.assertFalse(output.exists())
                self.assertIn('--accept-* flags apply only with --legacy-tcp-reverse; nothing was started.',err.getvalue())

    def test_receipt_checks_cannot_claim_unreported_results(self):
        for kind in ('tcp','android_abstract'):
            for field in ('reverse_peer_check','reverse_endpoint_check'):
                row = fixture.evidence.new(); row['reverse_endpoint_kind']=kind
                if kind=='android_abstract' and field=='reverse_endpoint_check': continue
                row[field] = 'expected_adbd' if field=='reverse_peer_check' else 'verified'
                with self.assertRaises(fixture.control.Failure): fixture.evidence.validate(row)

    def test_first_baseline_then_new_listener_uid_attribution(self):
        h=b' sl local_address rem_address st\n';u=b'Num RefCount Protocol Flags Type St Inode Path\n'
        name='sr-u10-'+'e'*32
        listener=('1: 2 0 00010000 0001 01 123 @'+name+'\n').encode()
        before=exposure.socket_snapshot(h,h,u)
        def after(uid,port=9999):
            row=('0: 0100007F:%04X 00000000:0000 0A 0:0 00:0 0 %d 0 0\n'%(port,uid)).encode()
            return exposure.socket_snapshot(h+row,h,u+listener)
        unrelated=after(10002)
        self.assertEqual(exposure.abstract_check(name,12345,before,unrelated,app_uid=10001), 'unknown')
        self.assertEqual(exposure.abstract_check(name,12345,before,unrelated,first=False,app_uid=10001),'verified')
        self.assertEqual(exposure.abstract_check(name,12345,before,after(10001),first=False,app_uid=10001),'verified')
        self.assertEqual(exposure.abstract_check(name,12345,before,after(10002,12345),first=False,app_uid=10001),'failed')
        self.assertEqual(exposure.abstract_check(name,12345,before,unrelated,first=False),'unknown')
        self.assertEqual(exposure.abstract_check(name,12345,(unrelated[0],{}),exposure.socket_snapshot(h,h,u+listener),first=False,app_uid=10001),'verified')
        self.assertIsNone(exposure.socket_snapshot(h,h,u+b' '*exposure.UNIX_TABLE_CAP))
        self.assertIsNone(exposure.socket_snapshot(h+b' '*exposure.TCP_TABLE_CAP,h,u))

    def test_device_advances_first_check_only_after_verified(self):
        with self.phone() as (case,phone,row):
            name='sr-u10-'+'f'*32;phone.reverse(12345,name)
            snap=phone.socket_snapshot();ip,unix=snap
            unrelated=ip|{(8,'0100007F:9999',10002)}
            owned=unrelated|{(8,'00000000:9998',10001)}
            with mock.patch.object(phone,'socket_snapshot',return_value=(unrelated,unix)):
                self.assertEqual(phone.verify_abstract(),'unknown')
                self.assertFalse(phone.reverse_checked)
            with mock.patch.object(phone,'socket_snapshot',return_value=snap):self.assertEqual(phone.verify_abstract(),'verified')
            with mock.patch.object(phone,'socket_snapshot',return_value=(unrelated,unix)):self.assertEqual(phone.verify_abstract(),'verified')
            with mock.patch.object(phone,'socket_snapshot',return_value=(owned,unix)):self.assertEqual(phone.verify_abstract(),'failed')

    def test_app_uid_is_bounded_and_not_learned_from_invalid_output(self):
        with self.phone() as (case,phone,row):
            for raw in (b'',b'0',b'2000',b'10001 other',b'4294967296'):
                with mock.patch.object(phone,'call',return_value=raw):
                    with self.assertRaises(fixture.control.Failure): phone.package_uid()
            with mock.patch.object(phone,'call',return_value=b'10001\n'):
                self.assertTrue(phone.package_uid()==10001)
            self.assertTrue('10001' not in json.dumps(row))
