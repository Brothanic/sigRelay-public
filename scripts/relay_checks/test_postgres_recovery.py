import tempfile
import unittest
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'relay/postgres'))
from recovery import remove_empty, empty_btree_meta
import struct


class OfflineRecovery(unittest.TestCase):
    def test_zero_only_set_removed_but_any_nonzero_preserves_whole_set(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'base/42').mkdir(parents=True)
            a, b = root / 'base/42/100', root / 'base/42/101'
            a.write_bytes(bytes(8192))
            b.write_bytes(b'opaque retained value')
            with self.assertRaises(RuntimeError):
                remove_empty(root, ['base/42/100', 'base/42/101'])
            self.assertTrue(a.exists())
            self.assertTrue(b.exists())
            b.write_bytes(b'')
            self.assertEqual(remove_empty(root, ['base/42/100', 'base/42/101']), 2)
            self.assertFalse(a.exists())
            self.assertFalse(b.exists())

    def test_only_exact_empty_btree_metapage_is_accepted(self):
        page = bytearray(8192)
        struct.pack_into('=HHHHHI', page, 10, 0, 72, 8176, 8176, 8196, 0)
        struct.pack_into('=II', page, 24, 0x053162, 4)
        struct.pack_into('=d', page, 56, -1.0)
        page[64] = 1
        struct.pack_into('=H', page, 8188, 8)
        self.assertTrue(empty_btree_meta(page))
        # Roots, tuple area, padding, metadata, page header and opaque flags.
        for offset in (10, 12, 14, 16, 18, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 65, 72, 300, 8176, 8188):
            changed = bytearray(page)
            changed[offset] ^= 1
            self.assertFalse(empty_btree_meta(changed))
        self.assertFalse(empty_btree_meta(page + bytes(8192)))

    def test_live_cluster_paths_and_symlinks_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'postmaster.pid').write_text('1')
            with self.assertRaises(RuntimeError):
                remove_empty(root, [])
            (root / 'postmaster.pid').unlink()
            for path in ('../outside', '/global/123', 'base/42/../123'):
                with self.assertRaises(RuntimeError):
                    remove_empty(root, [path])
            (root / 'global').mkdir()
            (root / 'global/123').symlink_to(root / 'postmaster.pid')
            with self.assertRaises(RuntimeError):
                remove_empty(root, ['global/123'])


if __name__ == '__main__':
    unittest.main()
