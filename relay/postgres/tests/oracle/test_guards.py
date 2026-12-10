"""C7A-M3/S3-S6 independent refusal and positive-control fixtures."""
import pathlib
import struct
import tempfile
import unittest
from unittest import mock
from crash import Image, CrashState, classify
from pages import mask_live, masked
from oracle import compare, verdict
from harness import probe, Deadlines, Event
from files import compare_control, relmapper
from wal import crc32c, decode_record
from test_wal import record
from test_oracle import page


class Guards(unittest.TestCase):
    def test_nonfield_inside_live_row_is_compared(self):
        a, b = page(), page()
        b[7864 + 80] = 9  # relowner, inside the live tuple, outside five fields
        self.assertFalse(mask_live(a, {100}) == mask_live(b, {100}))

    def test_retire_all_has_no_live_masks(self):
        path = 'base/5/123'
        inv = {path: ('catalog', None)}
        a, b = page(), page()
        b[7864 + 96] = 9
        args = ({path: a}, {path: b}, inv, inv, {})
        kwargs = dict(pg_class_paths=[path], live_heap_oids={100})
        self.assertTrue(compare(*args, **kwargs)['logical_equal'])
        self.assertFalse(compare(*args, **kwargs, retire_all=True)['comparison_accepted'])

    def test_physical_missing_positive_control(self):
        with tempfile.TemporaryDirectory() as root:
            path = pathlib.Path(root) / 'fork'
            path.write_bytes(b'no markers')
            self.assertFalse(probe([path], {}, {}, {'live': b'LIVE'})['ok'])

    def test_boundary_negative_canary_with_independent_live_control(self):
        with tempfile.TemporaryDirectory() as root:
            path = pathlib.Path(root) / 'fork'
            path.write_bytes(b'LIVE' + b'x' * (1024 * 1024 - 6) + b'ABORT')
            result = probe([path], {}, {'aborted': b'ABORT'}, {'live': b'LIVE'})
            self.assertIn(('live', 'live'), result['hits'])
            self.assertIn(('aborted', 'aborted'), result['hits'])
            self.assertFalse(result['ok'])

    def crash(self, a, b, **kwargs):
        key = kwargs.pop('key', ('base/5/123', 'main', 0))
        params = dict(crash=CrashState(True, True, (90, 90)), catalog=True,
                      images=[Image('a', *key, 100, True, 28, 7000)],
                      ranges=[('a', 90, 110, 'freeze')], page_type='heap')
        params.update(kwargs)
        return classify(a, b, key, **params)

    def test_neither_side_zero_even_with_both_images(self):
        a, b = page(), page()
        a[1000], b[1000] = 7, 8
        images = [Image(twin, 'base/5/123', 'main', 0, 100, True, 28, 7000) for twin in ('a', 'b')]
        self.assertIsNone(self.crash(a, b, images=images,
            ranges=[('a', 90, 110, 'freeze'), ('b', 90, 110, 'freeze')]))

    def test_page_boundaries_must_match(self):
        for field, value in ((12, 32), (16, 8184)):
            a, b = page(), page()
            # Shorten tuple so reducing special is a valid page, not a parser
            # error that would conceal a missing boundary predicate.
            for data in (a, b): struct.pack_into('<I', data, 24, 7840 | (1 << 15) | (344 << 17))
            struct.pack_into('<H', b, field, value)
            b[1000] = 7
            self.assertIsNone(self.crash(a, b))
            # On real inputs the nonfree header delta is a second refusal.
            # Normalize it only at the mask seam to independently pin the
            # explicit header-boundary precondition (which uses original Page).
            def normalized(data):
                result = masked(data)
                result[12:18] = bytes(6)
                return result
            with mock.patch('crash.masked', side_effect=normalized):
                self.assertIsNone(self.crash(a, b))

    def test_ambiguous_attribution_and_redo_bounds(self):
        a, b = page(), page()
        b[1000] = 8
        self.assertIsNone(self.crash(a, b, ranges=[('a', 90, 110, 'one'), ('a', 95, 105, 'two')]))
        self.assertIsNone(self.crash(a, b, crash=CrashState(True, True, (101, 0))))
        self.assertIsNotNone(self.crash(a, b, crash=CrashState(True, True, (100, 0))))
        self.assertIsNone(self.crash(a, b, crash=CrashState(True, True)))
        a[1000], b[1000] = 8, 0
        image_b = [Image('b', 'base/5/123', 'main', 0, 100, True, 28, 7000)]
        kwargs = dict(images=image_b, ranges=[('b', 90, 110, 'freeze')])
        self.assertIsNone(self.crash(a, b, crash=CrashState(True, True, (0, 101)), **kwargs))
        self.assertIsNotNone(self.crash(a, b, crash=CrashState(True, True, (0, 100)), **kwargs))

    def test_main_heap_btree_only(self):
        a, b = page(), page()
        b[1000] = 8
        for fork in ('fsm', 'vm', 'init'):
            self.assertIsNone(self.crash(a, b, key=('base/5/123', fork, 0)))
        for page_type in (None, 'hash', 'gin'):
            self.assertIsNone(self.crash(a, b, page_type=page_type))
        self.assertIsNotNone(self.crash(a, b, page_type='heap'))
        self.assertIsNotNone(self.crash(a, b, page_type='btree'))

    def test_b_cannot_fall_behind_within_gap(self):
        a, b = bytearray(8192), bytearray(8192)
        for data in (a, b): struct.pack_into('<I', data, 8, 1800)
        struct.pack_into('<Q', a, 64, 5)
        struct.pack_into('<Q', b, 64, 4)
        self.assertFalse(compare_control(a, b, gap=2))

    def test_relmapper_crc_is_binding(self):
        data = bytearray(524)
        struct.pack_into('<IIII', data, 0, 0x592717, 1, 1259, 123)
        struct.pack_into('<I', data, 520, crc32c(data[:520]))
        data[519] ^= 1
        with self.assertRaises(ValueError): relmapper(data)

    def test_wal_duplicate_and_descending_ids(self):
        for first_id, second_id in ((0, 0), (2, 1)):
            first = struct.pack('<BBHHHB', first_id, 16, 0, 1192, 28, 3) + struct.pack('<IIII', 1663, 5, 123, 7)
            second = struct.pack('<BBHHHB', second_id, 144, 0, 1192, 28, 3) + struct.pack('<I', 8)
            with self.subTest(ids=(first_id, second_id)), self.assertRaises(ValueError):
                decode_record(record(first + second + bytes(2384)), 'a', 100)

    def test_end_of_run_and_sticky_sample_failure(self):
        schedule = Deadlines()
        schedule.add(Event('expiry', 'expiry', 50, 10))
        with self.assertRaises(ValueError): schedule.finish()
        schedule.sample_due(60, lambda *args: None)
        schedule.finish()
        schedule.add(Event('late', 'abort', 70, 10))
        with self.assertRaises(ValueError): schedule.sample_due(81, lambda *args: None)
        with self.assertRaises(ValueError): schedule.finish()

    def test_verdict_uses_comparison_crash_value(self):
        path = 'base/5/123'
        args = ({path: page()}, {path: page()}, {path: ('catalog', None)}, {path: ('catalog', None)}, {})
        good = {'ok': True}
        result = compare(*args, crash=CrashState(True, False, (90, 90)))
        self.assertFalse(verdict(result, good, good, good, good))
        with self.assertRaises(TypeError): verdict(result, good, good, good, good, crashed=False)
        result = compare(*args, crash=CrashState(True, True, (90, 90)))
        self.assertTrue(verdict(result, good, good, good, good))
