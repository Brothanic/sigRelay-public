"""Regression: a second registry-owning cdylib must fail the normal gate."""

from pathlib import Path
import unittest
from unittest import mock

import helpers
from lib import android, common


class AndroidTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(helpers.tmpdir(self))
        for name in ('gates/toolchains.toml', 'rust-toolchain.toml', '.cargo/config.toml',
                     'core/ffi/Cargo.toml', 'client/native/Cargo.toml'):
            helpers.write(str(self.root), name, (Path(common.ROOT) / name).read_text())

    def test_standalone_cdylib_and_linker_drift_fail(self):
        self.assertEqual(android.problems(self.root), [])
        path = self.root / 'core/ffi/Cargo.toml'
        path.write_text(path.read_text().replace('crate-type = ["rlib"]', 'crate-type = ["rlib", "cdylib"]'))
        self.assertTrue(android.problems(self.root))
        with mock.patch.object(common, 'ROOT', str(self.root)):
            self.assertEqual(android.check().status, 'fail')
        path = self.root / '.cargo/config.toml'
        path.write_text(path.read_text().replace('android28-clang', 'android29-clang'))
        self.assertGreater(len(android.problems(self.root)), 1)

    def test_no_native_project_is_not_applicable_but_partial_project_fails(self):
        empty = Path(helpers.tmpdir(self))
        with mock.patch.object(common, 'ROOT', str(empty)):
            self.assertEqual(android.check().status, 'pass')
            helpers.write(str(empty), 'core/Cargo.toml', '[workspace]\n')
            self.assertEqual(android.check().status, 'fail')

    def test_elf_missing_or_extra_export_fails(self):
        header = self.root / 'header.h'
        header.write_text('SR_OPERATION(status);\nuint32_t sigrelay_v2dev_abi_v1_close(uint64_t handle);\n')
        correct = b'sigrelay_v2dev_abi_v1_close T 100 10\nsigrelay_v2dev_abi_v1_status T 200 10\n'
        elf = (0, b'ELF64 AArch64 DYN (Shared object file)', b'', 0)
        for symbols in (correct.splitlines()[0] + b'\n', correct + b'extra T 300 10\n'):
            with mock.patch.object(common, 'run', side_effect=[elf, (0, symbols, b'', 0)]):
                with self.assertRaises(ValueError):
                    android.verify_elf('library.so', '/unused', header)


    def test_android_lock_proof_rejects_missing_flock_and_std_fallback(self):
        executable = self.root / 'lock-test'
        executable.write_bytes(b'ELF test code')
        good = (0, b'flock@LIBC U 0 0\n', b'', 0)
        with mock.patch.object(common, 'run', return_value=good):
            self.assertTrue(android.verify_lock_test(executable, '/unused')['flock_import'])
            executable.write_bytes(b'try_lock() not supported')
            with self.assertRaises(ValueError):
                android.verify_lock_test(executable, '/unused')
        with mock.patch.object(common, 'run', return_value=(0, b'', b'', 0)):
            with self.assertRaises(ValueError):
                android.verify_lock_test(executable, '/unused')

    def test_release_dso_rejects_proto_storage_markers(self):
        library = self.root / 'release.so'
        library.write_bytes(b'ordinary release code')
        self.assertTrue(android.verify_release_isolation(library)['proto_storage_absent'])
        for marker in (b'sigrelay-proto-v1', b'SRDEVKEY', b'SRNETKEY', b'SRNETCFG', b'session-public.bin', b'sigrelay-proto-network-v1'):
            library.write_bytes(b'ELF' + marker)
            with self.assertRaises(ValueError):
                android.verify_release_isolation(library)
