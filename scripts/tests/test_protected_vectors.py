"""Reproduce the frozen protected-store bytes with the independent generator."""
import hashlib
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]


class ProtectedVectors(unittest.TestCase):
    def test_frozen_envelopes_and_manifest(self):
        spec = importlib.util.spec_from_file_location('protected_vectors', ROOT / 'spec/vectors/protected_store.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        value = module.vectors()
        self.assertTrue(value == (ROOT / 'test-vectors/protected-v1.tsv').read_bytes())
        sums = (hashlib.sha384(value).hexdigest() + '  protected-v1.tsv\n').encode()
        self.assertTrue(sums == (ROOT / 'test-vectors/protected-v1.sha384').read_bytes())
