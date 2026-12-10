"""Synthetic file and harness tests; no production runs."""
import pathlib
import struct
import tempfile
import unittest
from pages import BLOCK, masked
from crash import Image, CrashState
from files import classify_file, file_sets, control, compare_control, relmapper, parse_init
from harness import Deadlines, Event, TwinHarness, read_snapshot, probe
from oracle import compare, verdict
from test_oracle import page, init_file


class Files(unittest.TestCase):
    def test_file_predicate_and_sets(self):
        inv = {'base/5/123': ('catalog', None), 'base/5/124': ('slot', 1)}
        self.assertEqual(classify_file('base/5/123_fsm.2', inv, {}), 'catalog')
        self.assertEqual(classify_file('base/5/124_vm', inv, {1: 'FREE'}), 'free_slot')
        self.assertEqual(classify_file('base/5/124', inv, {1: 'RETIRING'}), 'outside')
        self.assertFalse(file_sets(['base/5/124'], [], inv, inv, {1: 'FREE'}))
        with self.assertRaises(ValueError):
            classify_file('global/999', inv, {})
        with self.assertRaises(ValueError):
            file_sets(['base/5/pgsql_tmp'], [], inv, inv, {})

    def test_control(self):
        a = bytearray(BLOCK)
        struct.pack_into('<I', a, 8, 1800)
        b = bytearray(a)
        struct.pack_into('<Q', b, 64, 5)
        self.assertFalse(compare_control(a, b))
        self.assertTrue(compare_control(a, b, 5))
        self.assertFalse(compare_control(a, b, 4))
        struct.pack_into('<I', b, 92, 1)
        self.assertFalse(compare_control(a, b, 5))
        with self.assertRaises(ValueError):
            control(bytes(BLOCK))

    def test_relmapper(self):
        a = bytearray(524)
        struct.pack_into('<IIII', a, 0, 0x592717, 1, 1259, 123)
        from wal import crc32c
        struct.pack_into('<I', a, 520, crc32c(a[:520]))
        self.assertEqual(relmapper(a), {1259: 123})
        with self.assertRaises(ValueError):
            relmapper(a[:-1])

    def test_init_forms_order_pointers_index_and_canaries(self):
        abi = {'relation_size': 16, 'attribute_size': 8}
        def parse(data):
            return parse_init(data, abi, {1259, 2610}, [b'CANARY'])
        a, b = init_file(), init_file(pointer=b'Q' * 16)
        self.assertTrue(parse(a) == parse(b))
        both = a + init_file(2610, b'i')[4:]
        swapped = init_file(2610, b'i') + a[4:]
        self.assertTrue(parse(both) == parse(swapped))
        for data in (a[:-1], a + b'x', init_file(999), init_file(pointer=b'CANARY' + b'P' * 10)):
            with self.assertRaises(ValueError):
                parse(data)
        changed = bytearray(a)
        changed[4 + 8 + 16 + 8 + 96] = 9
        self.assertFalse(parse(a) == parse(changed))


class Harness(unittest.TestCase):
    def test_deadline_and_lateness(self):
        scheduler, calls = Deadlines(), []
        scheduler.add(Event('abort', 'abort', 3, 10))
        scheduler.sample_due(12, lambda *args: calls.append(args))
        self.assertFalse(calls)
        scheduler.sample_due(13, lambda *args: calls.append(args))
        self.assertEqual(calls[0][1], 13)
        scheduler.add(Event('expiry', 'expiry', 5, 10))
        with self.assertRaises(ValueError):
            scheduler.sample_due(16, lambda *args: None)

    def test_twin_determinants_and_stub(self):
        calls = []
        harness = TwinHarness(lambda seed, side: side,
                              lambda *args: calls.append(args),
                              lambda twin, clock: calls.append(('traffic', twin)), None)
        harness.bootstrap('seed')
        harness.step(10, 'round', 'failure')
        self.assertEqual(calls, [('traffic', 'b'), ('a', 10, 'round', 'failure'), ('b', 10, 'round', 'failure')])
        with self.assertRaises(NotImplementedError):
            harness.production_bindings()

    def test_snapshot_and_physical_probe(self):
        with tempfile.TemporaryDirectory() as root:
            path = pathlib.Path(root) / 'relation'
            path.write_bytes(page())
            self.assertEqual(len(read_snapshot(path)), 1)
            path.write_bytes(b'LIVE')
            self.assertTrue(probe([path], {'e': b'EXPIRED'}, {'a': b'ABORT'}, {'l': b'LIVE'})['ok'])
            path.write_bytes(b'x' * (1024 * 1024 - 2) + b'LIVEABORT')
            self.assertFalse(probe([path], {}, {'a': b'ABORT'}, {'l': b'LIVE'})['ok'])
            with self.assertRaises(ValueError):
                read_snapshot(path)
            path.unlink()
            with self.assertRaises(OSError):
                probe([path], {}, {}, {'l': b'LIVE'})

    def test_comparison_crash_separate_and_verdict(self):
        path = 'base/5/123'
        inv = {path: ('catalog', None)}
        a, b = page(), page()
        b[1000] = 8
        result = compare({path: a}, {path: b}, inv, inv, {}, crash=CrashState(True, True, (90, 90)),
                         images=[Image('a', path, 'main', 0, 100, True, 28, 7000)],
                         ranges=[('a', 90, 110, 'freeze')], page_types={path: 'heap'})
        self.assertFalse(result['logical_equal'])
        self.assertTrue(result['comparison_accepted'])
        good = {'ok': True}
        self.assertTrue(verdict(result, good, good, good, good))
        self.assertFalse(verdict(result, {'ok': False}, good, good, good))
        result = compare({path: a}, {path: b}, inv, inv, {})
        self.assertFalse(result['comparison_accepted'])
        self.assertEqual(masked(a)[:10], bytes(10))


if __name__ == '__main__':
    unittest.main()
