"""META042 C5b binding self-tests on synthetic fixtures (no engine)."""
import json
import pathlib
import struct
import tempfile
import unittest
from pages import BLOCK, Page, mask_live
from lcheck import check_l
import binding
from test_oracle import page


def frozen(mask):
    data = page()
    struct.pack_into('<H', data, 7840 + 20, mask)
    return data


class Frozen(unittest.TestCase):
    def test_frozen_xmin_is_live_and_invalid_alone_is_dead(self):
        # HEAP_XMIN_FROZEN = XMIN_COMMITTED | XMIN_INVALID: the bootstrap's frozen slot rows are live.
        self.assertTrue(Page(frozen(0x0300)).tuple(Page(frozen(0x0300)).items[0])['live'])
        self.assertTrue(Page(frozen(0x0100)).tuple(Page(frozen(0x0100)).items[0])['live'])
        self.assertFalse(Page(frozen(0x0200)).tuple(Page(frozen(0x0200)).items[0])['live'])

    def test_frozen_live_and_invalid_inserter_are_classified_differently(self):
        # C5B-SOL-03: the same slot row passes raw L and is masked as live when frozen (0x0300), and is a dead tuple
        # that raw L refuses and the live mask leaves unmasked when only XMIN_INVALID (0x0200) is set.
        frozen_row, aborted_row = frozen(0x0300 | 0x0800), frozen(0x0200 | 0x0800)
        violations = lambda d: [v[1] for v in check_l([d], {100}, set(), 8)['violations']]
        self.assertNotIn('foreign/dead/HOT tuple', violations(frozen_row))
        self.assertIn('foreign/dead/HOT tuple', violations(aborted_row))
        for row, masked_live in ((frozen_row, True), (aborted_row, False)):
            other = bytearray(row)
            other[7840 + 24 + 96] = 7  # relpages, an in-place field of a live row
            self.assertEqual(mask_live(row, {100}) == mask_live(other, {100}), masked_live)

    def test_frozen_slot_row_passes_raw_l_and_is_masked(self):
        data = frozen(0x0300 | 0x0800)
        self.assertNotIn('foreign/dead/HOT tuple', [v[1] for v in check_l([data], {100}, set(), 8)['violations']])
        other = bytearray(data)
        other[7840 + 24 + 96] = 7  # relpages of the live (frozen) row: an in-place field, masked
        self.assertEqual(mask_live(data, {100}), mask_live(other, {100}))


class InitIndexTuple(unittest.TestCase):
    """C5b: the index tuple's HeapTupleData t_data is a process pointer; every other byte stays compared."""

    def test_pointer_excluded_scanned_and_the_rest_compared(self):
        from files import parse_init
        from test_oracle import init_file
        abi = {'relation_size': 16, 'attribute_size': 8}
        parse = lambda data: parse_init(data, abi, {2610}, [b'CANARY'])
        a = init_file(2610, b'i')
        self.assertEqual(parse(a), parse(init_file(2610, b'i', tuple_pointer=b'E' * 8)))
        with self.assertRaises(ValueError):
            parse(init_file(2610, b'i', tuple_pointer=b'CANARY' + b'..'))
        changed = bytearray(a)
        at = bytes(a).index(b'H' * 16 + b'D' * 8 + b'index') + 25  # a tuple byte after the pointer
        changed[at] ^= 1
        self.assertNotEqual(parse(a), parse(bytes(changed)))
        changed = bytearray(a)
        changed[bytes(a).index(b'H' * 16)] ^= 1  # t_len/t_self: compared
        self.assertNotEqual(parse(a), parse(bytes(changed)))

    def test_paired_sensitivity_at_the_pointer_edges(self):
        # C5B-SOL-03: every one of the eight pointer bytes may differ alone; the header byte just before (15, inside
        # t_tableOid) and the payload byte just after (24) may not.
        from files import parse_init
        from test_oracle import init_file
        abi = {'relation_size': 16, 'attribute_size': 8}
        parse = lambda data: parse_init(data, abi, {2610}, [b'CANARY'])
        a = bytes(init_file(2610, b'i'))
        start = a.index(b'H' * 16 + b'D' * 8 + b'index')
        for offset in range(16, 24):
            changed = bytearray(a)
            changed[start + offset] ^= 0xff
            self.assertEqual(parse(a), parse(bytes(changed)), offset)
        for offset in (15, 24):
            changed = bytearray(a)
            changed[start + offset] ^= 1
            self.assertNotEqual(parse(a), parse(bytes(changed)), offset)


class Binding(unittest.TestCase):
    def test_files_and_relation_files(self):
        with tempfile.TemporaryDirectory() as root:
            r = pathlib.Path(root)
            for rel, content in [('global/1262', b'x'), ('global/pg_control', b'c'), ('base/5/1259', b'p'),
                                 ('base/5/1259_fsm', b'f'), ('base/5/PG_VERSION', b'18'),
                                 ('base/5/pg_internal.init', b'i')]:
                (r / rel).parent.mkdir(parents=True, exist_ok=True)
                (r / rel).write_bytes(content)
            files = binding.Files(r)
            self.assertEqual(files['base/5/1259'], b'p')
            self.assertEqual(len(files), 6)
            self.assertEqual(sorted(p.name for p in files.relation_files()), ['1259', '1259_fsm', '1262'])

    def test_snapshot_tree_required(self):
        with tempfile.TemporaryDirectory() as root:
            with self.assertRaises(ValueError):
                binding.Files(root)

    def test_canonical_facts_round_trip(self):
        facts = check_l([frozen(0x0b00)], {100}, set(), 8)['facts']
        self.assertEqual(binding.canonical(facts), json.loads(json.dumps(binding.canonical(facts))))

    def test_absent_scan_reports_labels_only(self):
        with tempfile.TemporaryDirectory() as root:
            path = pathlib.Path(root) / 'f'
            path.write_bytes(b'..MARK..')
            self.assertEqual(binding.absent([path], {'m': b'MARK'}), {'ok': False, 'hits': ['m']})
            self.assertTrue(binding.absent([path], {'n': b'NONE'})['ok'])

    def test_finish_requires_every_deadline_sampled_by_a_passing_sample(self):
        with tempfile.TemporaryDirectory() as root:
            out = str(pathlib.Path(root) / 'r.json')
            events = [{'name': 'e', 'kind': 'abort', 'at': 10, 'residual': 5}]
            binding.cmd_finish({'events': events, 'samples': [{'at': 15, 'pass': True}], 'out': out})
            for samples in ([{'at': 16, 'pass': True}], [{'at': 15, 'pass': False}], []):
                with self.assertRaises(ValueError):
                    binding.cmd_finish({'events': events, 'samples': samples, 'out': out})

    def test_pg_class_images_need_whole_pages(self):
        with self.assertRaises(ValueError):
            binding.pages(b'\0' * (BLOCK + 1))
        self.assertEqual(len(binding.pg_class_images({'p': bytes(2 * BLOCK)}, 'p')), 2)


if __name__ == '__main__':
    unittest.main()
