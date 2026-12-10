"""C7A-M1/M2/S1/S2: raw binding facts and real pg_class null bitmap shape."""
import struct
import unittest
from pages import Page, check_l, mask_live, NORMAL, REDIRECT, UNUSED
from test_oracle import page


def two_rows(oid=999):
    data = page(offset=7488)
    struct.pack_into('<H', data, 12, 32)
    struct.pack_into('<I', data, 28, 7840 | (NORMAL << 15) | (352 << 17))
    data[7840:] = page(oid=oid)[7840:]
    struct.pack_into('<H', data, 7840 + 16, 2)
    return data


class LFacts(unittest.TestCase):
    def test_xmax_refused_despite_invalid_hint(self):
        data = page(xmax=77)
        struct.pack_into('<H', data, 7840 + 20, 0x0800)
        result = check_l([data], {100}, set(), 8192)
        self.assertIn((0, 'xmax set'), result['violations'])
        self.assertFalse(result['ok'])
        data = two_rows()
        struct.pack_into('<I', data, 7840 + 4, 77)
        struct.pack_into('<H', data, 7840 + 20, 0x0800)
        self.assertIn((0, 'xmax set'), check_l([data], {100}, {999}, 8192)['violations'])

    def test_ctid_must_be_self_even_without_xmax(self):
        data = page()
        struct.pack_into('<HHH', data, 7840 + 12, 0, 5, 3)
        self.assertIn((0, 'non-self tuple ctid'), check_l([data], {100}, set(), 8192)['violations'])
        data = two_rows()
        struct.pack_into('<H', data, 7840 + 16, 1)
        self.assertFalse(check_l([data], {100}, {999}, 8192)['ok'])

    def test_full_layout_and_reinsertion(self):
        original = page()
        facts = check_l([original], {100}, set(), 8192)['facts']
        self.assertEqual(facts['layouts'][0], (28, 7840, 8192, 8196, 0,
                                              (7840 | (1 << 15) | (352 << 17),)))
        for variant in ('moved', 'upper', 'lower', 'length', 'xmin'):
            changed = page(offset=7488) if variant == 'moved' else page()
            if variant == 'upper': struct.pack_into('<H', changed, 14, 7832)
            if variant == 'lower': struct.pack_into('<H', changed, 12, 32)
            if variant == 'length': struct.pack_into('<I', changed, 24, 7840 | (1 << 15) | (344 << 17))
            if variant == 'xmin': struct.pack_into('<I', changed, 7840, 99)
            with self.subTest(variant=variant):
                self.assertFalse(check_l([changed], {100}, set(), 8192, facts)['ok'])
        # Statistics, LSN and checksum updates are intentionally not L facts.
        changed = page()
        changed[:10] = bytes(10)
        struct.pack_into('<I', changed, 7864 + 96, 42)
        self.assertTrue(check_l([changed], {100}, set(), 8192, facts)['ok'])

    def test_duplicate_slot_row(self):
        result = check_l([two_rows(100)], {100}, set(), 8192)
        self.assertFalse(result['ok'])
        self.assertIn((0, 'duplicate slot row'), result['violations'])

    def test_bootstrap_unused_and_initdb_redirect(self):
        data = two_rows()
        struct.pack_into('<H', data, 12, 40)
        struct.pack_into('<I', data, 36, 2 | (REDIRECT << 15))
        struct.pack_into('<H', data, 7840 + 18, 33 | 0x8000)
        good = check_l([data], {100}, {999}, 8192)
        self.assertTrue(good['ok'])
        self.assertTrue(check_l([data], {100}, {999}, 8192, good['facts'])['ok'])
        self.assertEqual(Page(data).items[2].flags, UNUSED)
        # Removing a recorded redirect must fail the full digest even though
        # the resulting layout would otherwise be a valid fresh bootstrap.
        changed = bytearray(data)
        struct.pack_into('<I', changed, 36, 0)
        struct.pack_into('<H', changed, 7840 + 18, 33)
        self.assertTrue(check_l([changed], {100}, {999}, 8192)['ok'])
        self.assertFalse(check_l([changed], {100}, {999}, 8192, good['facts'])['ok'])
        struct.pack_into('<I', changed, 36, 1 | (REDIRECT << 15))
        self.assertFalse(check_l([changed], {100}, {999}, 8192)['ok'])
        # Reusable unused LPs mean the four-byte new-LP discount is forbidden.
        boundary = page(offset=384)
        struct.pack_into('<H', boundary, 12, 32)
        self.assertFalse(check_l([boundary], {100}, set(), 352)['ok'])

    def test_null_bitmap_all_fixed_attributes_nonnull(self):
        data = page()
        data[7872:8016] = data[7864:8008]
        data[7840 + 22] = 32
        struct.pack_into('<H', data, 7840 + 20, 1)
        data[7840 + 23:7840 + 28] = b'\xff\xff\xff\x7f\x00'
        other = bytearray(data)
        struct.pack_into('<I', other, 7872 + 96, 9)
        self.assertTrue(mask_live(data, {100}) == mask_live(other, {100}))
        for attr in range(31):
            invalid = bytearray(data)
            invalid[7840 + 23 + attr // 8] &= ~(1 << (attr % 8))
            with self.subTest(attribute=attr + 1), self.assertRaises(ValueError):
                mask_live(invalid, {100})
        data[7840 + 22] = 24
        with self.assertRaises(ValueError): mask_live(data, {100})
