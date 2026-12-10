"""Synthetic public fixtures only; never starts PostgreSQL or the adapter."""
import pathlib
import struct
import tempfile
import unittest

from pages import BLOCK, Page, mask_live, masked, check_l, FIELDS, lsn_diagnostic
from crash import Image, decode_image, classify, CrashState
from files import classify_file, file_sets, control, compare_control, relmapper, parse_init
from harness import Deadlines, Event, TwinHarness, read_snapshot, probe
from oracle import compare, verdict


def page(oid=100, *, xmax=0, kind=b'r', offset=7840):
    data = bytearray(BLOCK)
    struct.pack_into('<IIHHHHHHI', data, 0, 1, 2, 0, 0, 28, offset, BLOCK, BLOCK | 4, 0)
    struct.pack_into('<I', data, 24, offset | (1 << 15) | (352 << 17))
    struct.pack_into('<IIIHHHHHB', data, offset, 2, xmax, 0, 0, 0, 1, 33, 0, 24)
    struct.pack_into('<I', data, offset + 24, oid)
    data[offset + 24 + 119:offset + 24 + 120] = kind
    return data


def init_file(oid=1259, kind=b'r', natts=1, pointer=b'P' * 16, tuple_pointer=b'D' * 8):
    form = bytearray(144)
    struct.pack_into('<I', form, 0, oid)
    form[119:120] = kind
    struct.pack_into('<h', form, 120, natts)
    parts = [pointer, form] + [b'A' * 8] * natts + [b'']
    if kind == b'i':
        # rd_indextuple: HeapTupleData (t_len, t_self, pad, t_tableOid; t_data pointer at 16-23) + the tuple.
        parts += [b'H' * 16 + tuple_pointer + b'index', b'O' * (natts * 4), b'T' * (natts * 4),
                  b'support', b'C' * (natts * 4), b'I' * (natts * 2)] + [b''] * natts
    return struct.pack('<I', 0x573266) + b''.join(struct.pack('<Q', len(p)) + p for p in parts)


class Pages(unittest.TestCase):
    def test_headers_and_tuple(self):
        p = Page(page())
        self.assertEqual(p.lsn, (1 << 32) | 2)
        self.assertTrue(p.tuple(p.items[0])['live'])
        self.assertEqual(p.tuple(p.items[0])['ctid'], (0, 1))
        self.assertFalse(Page(page(xmax=9)).tuple(p.items[0])['live'])

    def test_lsn_is_diagnostic(self):
        self.assertEqual(lsn_diagnostic([page()], 1 << 33)[0]['block'], 0)
        self.assertFalse(lsn_diagnostic([page()], 0))

    def test_index_page_crash_shape(self):
        a, b = page(), page()
        # An index tuple may be shorter than a heap tuple header.
        struct.pack_into('<I', a, 24, 7840 | (1 << 15) | (16 << 17))
        struct.pack_into('<I', b, 24, 7840 | (1 << 15) | (16 << 17))
        b[1000] = 7
        key = ('global/123', 'main', 0)
        self.assertIsNotNone(classify(a, b, key, CrashState(True, True, (90, 90)), True,
            [Image('a', *key, 100, True, 28, 7000)], [('a', 90, 110, 'freeze')], page_type='btree'))

    def test_malformed(self):
        for offset, fmt, value in ((12, '<H', 27), (14, '<H', 25), (18, '<H', 0),
                                   (24, '<I', 8000 | (1 << 15) | (352 << 17))):
            data = page()
            struct.pack_into(fmt, data, offset, value)
            with self.assertRaises(ValueError):
                Page(data)
        with self.assertRaises(ValueError):
            Page(bytes(8191))

    def test_live_masks_are_narrow(self):
        a, b = page(), page()
        for off, length in FIELDS.values():
            b[7864 + off:7864 + off + length] = b'X' * length
        self.assertTrue(mask_live(a, {100}) == mask_live(b, {100}))
        self.assertFalse(mask_live(a, set()) == mask_live(b, set()))
        b[1000] = 1  # stale free bytes stay visible
        self.assertFalse(mask_live(a, {100}) == mask_live(b, {100}))
        a, b = page(xmax=7), page(xmax=7)
        b[7960] = 8
        self.assertFalse(mask_live(a, {100}) == mask_live(b, {100}))
        with self.assertRaises(ValueError):
            mask_live(page(kind=b'i'), {100})

    def test_l_invariants_and_facts(self):
        a = page()
        good = check_l([a], {100}, set(), 8192)
        self.assertTrue(good['ok'])
        self.assertFalse(check_l([a], {100}, set(), 352)['ok'])
        self.assertFalse(check_l([page(xmax=7)], {100}, set(), 8192)['ok'])
        struct.pack_into('<I', a, 20, 8)
        self.assertFalse(check_l([a], {100}, set(), 8192)['ok'])
        a = page()
        struct.pack_into('<H', a, 12, 32)
        self.assertFalse(check_l([a], {100}, set(), 8192, good['facts'])['ok'])
        self.assertFalse(check_l([page(oid=101)], {101}, set(), 8192, good['facts'])['ok'])

    def test_l_foreign_and_hot(self):
        a = page(offset=7488)
        struct.pack_into('<H', a, 12, 32)
        struct.pack_into('<I', a, 28, 7840 | (1 << 15) | (352 << 17))
        a[7840:8192] = page(oid=999)[7840:8192]
        struct.pack_into('<H', a, 7840 + 16, 2)
        self.assertFalse(check_l([a], {100}, set(), 8192)['ok'])
        self.assertTrue(check_l([a], {100}, {999}, 8192)['ok'])
        struct.pack_into('<H', a, 7488 + 18, 0x4000 | 33)
        self.assertFalse(check_l([a], {100}, {999}, 8192)['ok'])


class Crash(unittest.TestCase):
    def setUp(self):
        self.a, self.b = page(), page()
        self.b[1000] = 7
        self.key = ('base/5/123', 'main', 0)
        self.image = Image('a', *self.key, 100, True, 28, 7000)
        self.ranges = [('a', 90, 110, 'completed_freeze')]

    def classify(self, **kwargs):
        params = dict(crash=CrashState(True, True, (90, 90)), catalog=True, images=[self.image],
                      ranges=self.ranges, page_type='heap')
        params.update(kwargs)
        return classify(self.a, self.b, self.key, **params)

    def test_provenance(self):
        result = self.classify()
        self.assertEqual(result['images'][0][1], 'completed_freeze')
        for params in ({'crash': CrashState()}, {'crash': CrashState(False, True, (90, 90))},
                       {'crash': CrashState(True, True, (None, 90))},
                       {'crash': CrashState(True, True, (90, None))},
                       {'catalog': False}, {'crash': CrashState(True, False, (90, 90))},
                       {'images': []}, {'ranges': []}):
            self.assertIsNone(self.classify(**params))

    def test_s1_nonapplicable_zero_hole_and_wrong_side(self):
        for twin, apply, length in (('a', False, 7000), ('a', True, 0), ('b', True, 7000)):
            image = Image(twin, *self.key, 100, apply, 28, length)
            self.assertIsNone(self.classify(images=[image]))

    def test_defect13_and_nonfree(self):
        self.a[1000] = 9
        self.assertIsNone(self.classify())
        self.a[1000] = 0
        self.b[8000] = 8
        self.assertIsNone(self.classify())

    def test_image_header_decoder(self):
        image = decode_image('a', *self.key, 100, struct.pack('<HHB', 1192, 28, 3))
        self.assertEqual(image, self.image)
        compressed = decode_image('a', *self.key, 100, struct.pack('<HHBH', 100, 28, 7, 7000))
        self.assertTrue(compressed.apply)
        self.assertEqual(compressed.hole_length, 7000)
        self.assertFalse(decode_image('a', *self.key, 100, struct.pack('<HHB', 1192, 28, 1)).apply)
        self.assertEqual(decode_image('a', *self.key, 100, struct.pack('<HHB', BLOCK, 0, 2)).hole_length, 0)
        for header in (b'', struct.pack('<HHB', 100, 28, 7), struct.pack('<HHB', 8193, 0, 3)):
            with self.assertRaises(ValueError):
                decode_image('a', *self.key, 100, header)


if __name__ == '__main__':
    unittest.main()
