"""Closed operator-transcribed Login evidence; no SDK/device invocation."""
import sys
from pathlib import Path
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'u10-session'))
import evidence
from control import Failure


class LoginDiagnostics(unittest.TestCase):
    def test_closed_codes_and_cap(self):
        row = evidence.new()
        for code in sorted(evidence.LOGIN_CODES):
            self.assertEqual(evidence.record_login(row, ('login ' + code).encode()), 'recorded')
        evidence.validate(row)
        self.assertFalse(evidence.record_login(row, b'done'))
        for answer in (b'login raw exception', b'login 1790000000', b'login connect_tls extra',
                       b'login challenge_validation/relay_ahead_le_1s',
                       b'login submit_expired', b'login submit_clock'):
            self.assertEqual(evidence.record_login(row, answer), 'invalid')
        row['login_diagnostics'] = ['success'] * 32
        self.assertEqual(evidence.record_login(row, b'login success'), 'full')
        self.assertEqual(len(row['login_diagnostics']), 32)

    def test_unknown_fields_and_values_fail_closed(self):
        for values in (['raw exception'], [7], [True], ['success'] * 33, None):
            row = evidence.new()
            row['login_diagnostics'] = values
            with self.assertRaises(Failure):
                evidence.validate(row)
        row = evidence.new()
        row['exact_clock'] = 1
        with self.assertRaises(Failure):
            evidence.validate(row)
