"""Round-3 refusal pins; tests only, with no production binding activation."""
import struct
import unittest
from pages import check_l, mask_live, masked, DEAD
from crash import CrashState, Image
from oracle import compare, verdict
from harness import Deadlines, Event
from test_oracle import page
from test_l_facts import two_rows


class Round3(unittest.TestCase):
    def test_noncrash_state_with_wal_cannot_classify_or_pass(self):
        path = 'base/5/123'
        a, b = page(), page()
        b[1000] = 8
        inventory = {path: ('catalog', None)}
        result = compare({path: a}, {path: b}, inventory, inventory, {},
                         crash=CrashState(False, True, (90, 90)),
                         images=[Image('a', path, 'main', 0, 100, True, 28, 7000)],
                         ranges=[('a', 90, 110, 'freeze')], page_types={path: 'heap'})
        self.assertFalse(result['comparison_accepted'])
        self.assertFalse(result['crash_zero_fill'])
        good = {'ok': True}
        self.assertFalse(verdict(result, good, good, good, good))

    def test_dead_copy_only_page_is_still_checked(self):
        dead, live = page(), page()
        struct.pack_into('<H', dead, 7840 + 20, 0x0200)  # XMIN_INVALID
        struct.pack_into('<HHH', live, 7840 + 12, 0, 1, 1)  # self on page 1
        result = check_l([dead, live], {100}, set(), 8192)
        self.assertFalse(result['ok'])
        self.assertIn((0, 'foreign/dead/HOT tuple'), result['violations'])

    def test_swallowed_sample_exception_remains_sticky(self):
        schedule = Deadlines()
        schedule.add(Event('expiry', 'expiry', 10, 4))
        def rejected_sample(*args):
            raise RuntimeError('synthetic sample refusal')
        with self.assertRaises(RuntimeError):
            schedule.sample_due(14, rejected_sample)
        self.assertFalse(schedule.pending)
        self.assertTrue(schedule.failed)
        with self.assertRaises(ValueError):
            schedule.finish()

    def test_bootstrap_dead_line_pointer(self):
        data = page()
        struct.pack_into('<H', data, 12, 32)
        struct.pack_into('<I', data, 28, DEAD << 15)
        result = check_l([data], {100}, set(), 8192)
        self.assertFalse(result['ok'])
        self.assertIn((0, 'dead line pointer'), result['violations'])

    def test_heap_only_system_row_requires_redirect(self):
        data = two_rows()
        struct.pack_into('<H', data, 7840 + 18, 33 | 0x8000)
        result = check_l([data], {100}, {999}, 8192)
        self.assertFalse(result['ok'])
        self.assertIn((0, 'foreign/dead/HOT tuple'), result['violations'])

    def test_verdict_needs_ready_not_just_complete_wal(self):
        path = 'base/5/123'
        inventory = {path: ('catalog', None)}
        result = compare({path: page()}, {path: page()}, inventory, inventory, {},
                         crash=CrashState(True, True))  # REDO bounds absent
        self.assertTrue(result['comparison_accepted'])
        good = {'ok': True}
        self.assertFalse(verdict(result, good, good, good, good))

    def test_null_bitmap_requires_at_least_31_attributes(self):
        data = page()
        data[7872:8016] = data[7864:8008]
        struct.pack_into('<H', data, 7840 + 18, 30)
        struct.pack_into('<H', data, 7840 + 20, 1)
        data[7840 + 22] = 32
        # All fixed-prefix bits are set deliberately: bitmap scanning alone
        # must not conceal a missing natts minimum check.
        data[7840 + 23:7840 + 28] = b'\xff\xff\xff\x7f\x00'
        with self.assertRaises(ValueError):
            mask_live(data, {100})

    def test_lsn_checksum_mask_is_exactly_ten_bytes(self):
        data = bytearray((index % 255) + 1 for index in range(8192))
        result = masked(data)
        self.assertEqual(len(result), len(data))
        self.assertTrue(result[:10] == bytes(10))
        self.assertTrue(result[10:] == data[10:])
