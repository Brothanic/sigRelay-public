"""Independent, spec-derived wire fixtures are reproduced by the existing gates."""
from pathlib import Path
import subprocess
import sys
import unittest

import helpers  # noqa: F401  (puts scripts/ on sys.path)
from lib import gatepolicy, sources, testsrun
import vector_registry

class CodecVectors(unittest.TestCase):
    def test_codec_vectors_match_the_separate_generator(self):
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','spec/vectors/codecs.py','--check'],
                              cwd=root,timeout=10,capture_output=True)
        self.assertEqual(result.returncode,0)

    def test_context_vectors_match_the_separate_generator(self):
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','spec/vectors/contexts.py','--check'],cwd=root,timeout=10,capture_output=True)
        self.assertEqual(result.returncode,0)

    def test_store_v1_empty_fixture_matches_separate_generator(self):
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','spec/vectors/store.py','--check'],cwd=root,timeout=10,capture_output=True)
        self.assertEqual(result.returncode,0)

    def test_store_pending_vectors_match_the_independent_generator(self):
        """STORE-ACTIVATION L4 (dormant): test-vectors/store-pending-v1.tsv against its independent generator."""
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','-B','spec/vectors/store_pending.py','--check'],cwd=root,timeout=60,
                              capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr[-2000:])

    def test_store_log_vectors_match_the_independent_generator(self):
        """STORE-HISTORY C4 (dormant): test-vectors/store-log-v1.tsv against its independent generator."""
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','-B','spec/vectors/store_log.py','--check'],cwd=root,timeout=180,
                              capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr[-2000:])

    def test_store_trie_vectors_match_the_independent_generator(self):
        """STORE-HISTORY C5 (dormant): test-vectors/store-trie-v1.tsv against its independent reference."""
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','-B','spec/vectors/store_trie.py','--check'],cwd=root,timeout=60,
                              capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr[-2000:])

    def test_store_root_vectors_match_the_independent_generator(self):
        """STORE-ACTIVATION L5 (dormant): test-vectors/store-root-v1.tsv against its independent generator."""
        root=Path(__file__).resolve().parents[2]
        result=subprocess.run([sys.executable,'-I','-B','spec/vectors/store_root.py','--check'],cwd=root,timeout=60,
                              capture_output=True)
        self.assertEqual(result.returncode,0,result.stderr[-2000:])

    def test_every_tracked_check_mode_generator_is_run_by_a_gate_test(self):
        """GATE-COVERAGE (audit4 E4-opus-03, E2-opus-03): every tracked Python generator or ledger check outside the
        gate machinery that has a read-only `--check` mode is run by a gate test, so no corpus is checked in prose only.
        r2 (review GC-01): "run" means a test method that a Full-selected Python item discovers and selects names the
        generator's path (vector_registry: the runner's own discovery and include/exclude rules). Comments, docstrings
        and undiscovered or excluded modules no longer count."""
        root,items=Path(__file__).resolve().parents[2],testsrun.load_items()
        found=vector_registry.runs(root,items)
        self.assertGreaterEqual(len(found),8)  # spec/vectors (5), the network fixture, test-vectors/v2_dev_2 (2)
        self.assertEqual(sorted(g for g,ids in found.items() if not ids),[],found)
        # r3 (independent reviewer GC-01): a skip of a discovered check must fail the gate, so each generator is run by a check the gate
        # requires, and every required check is discovered and selected by its configured item.
        mandates=gatepolicy.read(sources.Source("tree", str(root))).required
        required={t for _,tests in mandates.values() for t in tests}
        self.assertEqual(sorted(g for g,ids in found.items() if not set(ids)&required),[],found)
        self.assertEqual(vector_registry.required_gaps(root,items,mandates),[])
