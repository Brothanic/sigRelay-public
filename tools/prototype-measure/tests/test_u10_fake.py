"""Shared fake bytes/status/state agree across in-process and real transports."""
import json
import os
import unittest
from unittest import mock

import test_u10_network as fixture


class FakeTransports(unittest.TestCase):
    setUp = fixture.NetworkTests.setUp

    def test_state_and_remote_exit_status_match_the_subprocess(self):
        for fault in ('', 'export-test', 'export-remove', 'uninstall-ambiguous'):
            transcripts = []
            for real in (False, True):
                (self.root/'adb-state').write_text(json.dumps(dict(calls=[])))
                observations = []
                commands = [(['devices', '-l'], (0,)),
                            (['-s', 'fixture', 'install', '--user', '0', 'synthetic.apk'], (0,)),
                            (['-s', 'fixture', 'exec-out', 'run-as', fixture.device.PACKAGE,
                              'stat', '-c', "'%a %s %h %F'", fixture.device.EXPORT], (0,)),
                            (['-s', 'fixture', 'exec-out', 'false'], (0,)),
                            (['-s', 'fixture', 'shell', 'false'], (0,)),
                            (['-s', 'fixture', 'shell', 'run-as', fixture.device.PACKAGE,
                              'rm', '-f', fixture.device.EXPORT], (0,)),
                            (['-s', 'fixture', 'shell', 'run-as', fixture.device.PACKAGE,
                              'test', '!', '-e', fixture.device.EXPORT], (0,)),
                            (['-s', 'fixture', 'uninstall', '--user', '0', fixture.device.PACKAGE], (0,)),
                            (['-s', 'fixture', 'shell', 'pm', 'list', 'packages', '--user', 'all'], (0,))]
                with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT=fault), \
                        mock.patch.object(self.fake_command, 'real', real):
                    for args, allowed in commands:
                        try:
                            value = self.fake_command([str(self.bin/'adb'), *args],
                                                      self.cancel, 'device', allowed=allowed)
                            observations.append(('ok', value))
                        except fixture.control.Failure as error:
                            observations.append(('failure', error.outcome))
                transcripts.append((observations, json.loads((self.root/'adb-state').read_text())))
            self.assertEqual(transcripts[0], transcripts[1])

    def test_oversized_output_is_rejected_by_both_transports(self):
        for real in (False, True):
            with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT='export-oversized'), \
                    mock.patch.object(self.fake_command, 'real', real):
                with self.assertRaises(fixture.control.Failure):
                    self.fake_command([str(self.bin/'adb'), '-s', 'fixture', 'exec-out',
                                       'run-as', fixture.device.PACKAGE, 'cat', fixture.device.EXPORT],
                                      self.cancel, 'export', maximum=16384)

    def test_export_accepts_real_shell_stat_and_binary_exec_out(self):
        for real in (False, True):
            with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT=''), \
                    mock.patch.object(self.fake_command, 'real', real):
                phone = fixture.device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
                self.assertEqual(phone.export(), b'SRNETPUB\0\1'+b'x'*40)

    def test_literal_exec_out_quotes_and_shell_status(self):
        for real in (False, True):
            with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT=''), \
                    mock.patch.object(self.fake_command, 'real', real):
                phone = fixture.device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
                args = ('run-as', fixture.device.PACKAGE, 'stat', '-c', "'%a %s %h %F'", fixture.device.EXPORT)
                self.assertEqual(phone.call('exec-out', *args), b"'600 50 1 regular file'\n")
                self.assertEqual(phone.call('shell', *args), b'600 50 1 regular file\n')
                self.assertEqual(phone.call('exec-out', 'false'), b'')
                with self.assertRaises(fixture.control.Failure):
                    phone.call('shell', 'false')

    def test_denied_link_query_keeps_address_evidence(self):
        for real in (False, True):
            for fault, kind in [('', None), ('wlan', 'wlan'), ('vpn', 'vpn'), ('cellular', 'mobile')]:
                with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT=fault), \
                        mock.patch.object(self.fake_command, 'real', real):
                    phone = fixture.device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
                    result = phone.network_state()
                    self.assertEqual(result['link_data'], 'unknown')
                    self.assertEqual(result['interface_classes'], [kind] if kind else [])
                    self.assertEqual(result['non_loopback_network'], 'present' if kind else 'absent')

    def test_empty_reverse_list_matches_phone_and_parses_on_both_transports(self):
        (self.root/'reserved-port').write_text('12345')
        for real in (False, True):
            with mock.patch.dict(os.environ, U10_FAKE_ROOT=str(self.root), U10_FAULT=''), \
                    mock.patch.object(self.fake_command, 'real', real):
                phone = fixture.device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
                self.assertEqual(phone.call('reverse', '--list'), b'\n')
                self.assertEqual(phone.reverses(), {})

    def test_reverse_blank_rows_preserve_mapping_validation(self):
        phone = fixture.device.Device(str(self.bin/'adb'), 'fixture', 'usb', self.cancel)
        for raw, expected in [(b'', {}), (b'\n \t\r\n', {}),
                              (b'\nUsbFfs tcp:12345 tcp:12345\n \t\n',
                               {'tcp:12345': 'tcp:12345'})]:
            with mock.patch.object(phone, 'call', return_value=raw):
                self.assertEqual(phone.reverses(), expected)
        for raw in (b'UsbFfs tcp:12345\n', b'UsbFfs tcp:0 tcp:1\n',
                    b'UsbFfs tcp:no tcp:1\n', b'UsbFfs tcp:12345 tcp:1 extra\n',
                    b'UsbFfs tcp:1 tcp:1\n\nUsbFfs tcp:1 tcp:2\n'):
            with mock.patch.object(phone, 'call', return_value=raw):
                with self.assertRaises(fixture.control.Failure):
                    phone.reverses()

    def test_unknown_and_timer_faults_refuse_before_fake_or_real_execution(self):
        before = (self.root/'adb-state').read_bytes()
        with mock.patch.object(self.fake_command, 'command') as real:
            for fault in ('unreviewed-new-fault', 'slow-reinstall', 'reinstall-timeout',
                          'verification-prompt', 'verification-prompt-idle', 'never-pid',
                          'not-resumed', 'oem-update-stuck'):
                with self.subTest(fault=fault), mock.patch.dict(os.environ, U10_FAULT=fault):
                    with self.assertRaisesRegex(AssertionError, 'requires real transport'):
                        self.fake_command([str(self.bin/'adb'), 'devices', '-l'], self.cancel, 'device')
        real.assert_not_called()
        self.assertEqual((self.root/'adb-state').read_bytes(), before)
