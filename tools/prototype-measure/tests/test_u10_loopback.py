"""Loopback profile service and non-loopback exposure checks; fake adb only."""
import json
import os
import unittest
from unittest import mock
import test_u10_network as fixture
import exposure


class LoopbackChecks(unittest.TestCase):
    def snapshots(self, encoded, uid=10001):
        h=b' sl local_address rem_address st\n'
        u=b'Num RefCount Protocol Flags Type St Inode Path\n'
        name='sr-u10-'+'a'*32
        row=('0: %s:9999 %s:0000 0A 0:0 00:0 0 %d 0 0\n'%(encoded,'0'*len(encoded),uid)).encode()
        tcp,tcp6=(h+row,h) if len(encoded)==8 else (h,h+row)
        before=exposure.socket_snapshot(tcp,tcp6,u)
        listener=('1: 2 0 00010000 0001 01 123 @'+name+'\n').encode()
        after=exposure.socket_snapshot(tcp,tcp6,u+listener)
        empty=exposure.socket_snapshot(h,h,u)
        return name,before,after,empty

    def test_app_loopback_and_other_apps_are_allowed(self):
        for encoded in ('0100007F','0200007F','00000000000000000000000001000000','0000000000000000FFFF00000100007F'):
            name,before,after,empty=self.snapshots(encoded)
            self.assertEqual(exposure.abstract_check(name,12345,before,after,app_uid=10001),'verified')
            # New debug service after a restart is allowed after the first check.
            self.assertEqual(exposure.abstract_check(name,12345,empty,after,first=False,app_uid=10001),'verified')
            # First-check baseline comparison is still mandatory.
            self.assertEqual(exposure.abstract_check(name,12345,empty,after,app_uid=10001),'unknown')
        name,before,after,empty=self.snapshots('00000000',uid=10002)
        self.assertEqual(exposure.abstract_check(name,12345,before,after,app_uid=10001),'verified')
        self.assertEqual(exposure.abstract_check(name,12345,empty,after,first=False,app_uid=10001),'verified')

    def test_non_loopback_app_listener_fails_even_when_in_baseline(self):
        for encoded in ('00000000','010200C0','0'*32,'B80D0120000000000000000001000000','0000000000000000FFFF0000010200C0'):
            name,before,after,empty=self.snapshots(encoded)
            self.assertEqual(exposure.abstract_check(name,12345,before,after,app_uid=10001),'failed')
            self.assertEqual(exposure.abstract_check(name,12345,before,after,first=False,app_uid=10001),'failed')
            self.assertEqual(exposure.abstract_check(name,12345,empty,after,first=False,app_uid=10001),'failed')

    def test_port_p_fails_even_for_loopback_and_other_uid(self):
        name,before,after,empty=self.snapshots('0100007F',uid=10002)
        self.assertEqual(exposure.abstract_check(name,0x9999,before,after,app_uid=10001),'failed')
        self.assertEqual(exposure.abstract_check(name,0x9999,empty,after,first=False,app_uid=10001),'failed')

    def test_full_session_survives_debug_listener_changes_after_restarts(self):
        case=fixture.NetworkTests();case.setUp()
        try:
            launch=fixture.device.Device.launch
            def launch_and_check(phone):
                result=launch(phone)
                # The fixture replaces interactive checkpoints; make their
                # post-restart observation explicitly through the real guard.
                if phone.reverse_owned: phone.keepalive()
                return result
            with mock.patch.object(fixture.device.Device,'launch',new=launch_and_check):
                row,state=case.exercise('profile-debug-listener',abstract=True,real_adb=True)
            self.assertEqual(row['outcome'],'complete')
            self.assertTrue(all(row['cleanup'].values()))
            self.assertGreaterEqual(len(state['debug_ports']),3)
            self.assertEqual(len(state['debug_ports']),len(set(state['debug_ports'])))
            self.assertEqual(row['reverse_endpoint_check'],'verified')
            self.assertNotIn('app_uid',row)
            self.assertNotIn('debug_ports',row)
        finally:case.doCleanups()

    def test_uid_command_failure_reports_unknown_without_creating_reverse(self):
        case=fixture.NetworkTests();case.setUp()
        try:
            (case.root/'reserved-port').write_text('12345')
            phone=fixture.device.Device(str(case.bin/'adb'),'fixture','usb',case.cancel,case.receipt)
            with mock.patch.dict(os.environ,U10_FAKE_ROOT=str(case.root),U10_FAULT='uid-unavailable'):
                with self.assertRaises(fixture.control.Failure) as caught:
                    phone.reverse(12345,'sr-u10-'+'b'*32)
            self.assertEqual(caught.exception.outcome,'network_precondition')
            self.assertEqual(case.receipt['reverse_endpoint_check'],'unknown')
            self.assertFalse(phone.reverse_owned or phone.reverse_uncertain)
            calls=json.loads((case.root/'adb-state').read_text())['calls']
            self.assertFalse(any('--no-rebind' in c for c in calls))
            for raw in (b'',b'0',b'garbage',b'4294967296'):
                with mock.patch.object(phone,'call',return_value=raw):
                    with self.assertRaises(fixture.control.Failure) as bad:phone.package_uid()
                self.assertEqual(bad.exception.outcome,'network_precondition')
                self.assertEqual(case.receipt['reverse_endpoint_check'],'unknown')
        finally:case.doCleanups()
