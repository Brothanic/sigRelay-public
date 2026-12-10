"""Dev admissions, their local checkpoints, their stores and their promotion, on real Git refs and stored receipts.

The numbers are the cases of the machinery r9 report. The gate processes are replaced (see devfixture).
"""

import json
import os
from pathlib import Path
import unittest
from unittest import mock

import helpers
import devfixture
from lib import common, devmerge, mergeflow, mergetrain


class CheckpointTests(devfixture.DevRepo, unittest.TestCase):
    def ledger(self, receipts, tip=None):
        frozen = {"main": self.base, "candidate": tip or self.git("rev-parse", "dev")}
        return devmerge.verify_admissions(frozen, [str(path) for path in receipts], str(self.store))

    def edit(self, receipt, **fields):
        """Rewrite the record and bind the outcome to its new bytes."""
        record = dict(json.loads(receipt.read_bytes()), **fields)
        receipt.write_text(json.dumps(record))
        outcome = receipt.parent / "outcome.json"
        outcome.write_text(json.dumps(dict(json.loads(outcome.read_bytes()),
                                           record_sha384=devmerge.record_digest(str(receipt)))))

    def test_18_an_admission_is_published_replayed_and_promoted_with_its_long_obligation(self):
        self.lane("lane/one", {"scope/a.txt": "a\n"})
        receipt = self.admit("lane/one")
        self.assertEqual(json.loads(receipt.read_bytes())["long_obligations"], ["proofs-long"])
        with mock.patch.object(mergeflow, "verify_tier", wraps=mergeflow.verify_tier) as verified:
            self.promote([receipt])
        self.assertEqual([call.args[2] for call in verified.call_args_list], ["fast", "full", "full"])
        self.assertEqual(self.git("rev-parse", "main"), self.git("rev-parse", "dev"))
        self.assertEqual([call.args[1] for call in self.gates.call_args_list], ["fast", "full", "full", "long"])

    def test_01_replaced_and_rehashed_review_notes_do_not_match_the_checkpoint(self):
        self.lane("lane/one", {"scope/a.txt": "a\n"})
        receipt = self.admit("lane/one")
        self.assertEqual(self.ledger([receipt])[3], {"gpt"})
        record = json.loads(receipt.read_bytes())
        ref, = record["review_notes"]
        path = receipt.parent / ref["file"]
        data = path.read_text().replace("author_family: gpt", "author_family: claude").replace(
            "reviewer_family: claude", "reviewer_family: gpt").encode()
        path.write_bytes(data)
        ref["sha384"] = common.sha384_bytes(data)
        files = dict(record["files"], **{ref["file"]: {"sha384": ref["sha384"], "bytes": len(data)}})
        self.edit(receipt, review_notes=[ref], files=files)
        with self.assertRaisesRegex(mergeflow.Refused, "does not match its local checkpoint"):
            self.ledger([receipt])
        self.gates.reset_mock()
        self.promote([receipt], status=2)
        self.gates.assert_not_called()
        self.assertEqual(self.git("rev-parse", "main"), self.base)

    def test_02_a_copied_receipt_and_a_moved_checkpoint_tip_are_refused(self):
        tip = self.lane("lane/one", {"scope/a.txt": "a\n"})
        receipt = self.admit("lane/one")
        copy = receipt.parent.parent / ("2026-01-01T000000Z-" + tip[:12])
        helpers.shutil.copytree(receipt.parent, copy)
        with self.assertRaisesRegex(mergeflow.Refused, "does not match its local checkpoint"):
            self.ledger([copy / "merge-record.json"])
        self.ledger([receipt])
        ref, = self.git("for-each-ref", "--format=%(refname)", devmerge.ADMISSION_REFS).splitlines()
        self.git("update-ref", ref, self.base)
        with self.assertRaisesRegex(mergeflow.Refused, "does not match its local checkpoint"):
            self.ledger([receipt])
        self.git("update-ref", ref, tip)
        self.ledger([receipt])

    def test_08_a_prepared_attempt_that_lost_its_ref_update_is_no_admission(self):
        tip = self.lane("lane/one", {"scope/a.txt": "a\n"})
        advance = mergeflow.fast_forward

        def moved(*args):
            self.git("update-ref", "refs/heads/lane/one", self.base)
            return advance(*args)
        with mock.patch.object(mergeflow, "fast_forward", side_effect=moved):
            self.assertIn("compare-and-swap refused", self.admit("lane/one", status=2))
        receipt = self.receipt(tip)
        self.assertEqual(json.loads((receipt.parent / "outcome.json").read_bytes())["state"], "prepared")
        self.assertEqual(self.git("rev-parse", "dev"), self.base)
        self.assertEqual(devmerge.ordinary_main_pin(self.base, [tip]), {devmerge.DEV: self.base})
        with self.assertRaisesRegex(mergeflow.Refused, "missing the exact prepared ref-transaction witness"):
            devmerge.reconcile(receipt.parent.name)

    def test_09_an_interrupted_admission_under_a_later_one_is_protected_and_finalized_once(self):
        first = self.lane("lane/one", {"scope/a.txt": "a\n"})
        with mock.patch.object(devmerge, "finish", side_effect=OSError):
            self.admit("lane/one", status=3)
        one = self.receipt(first)
        outcome = one.parent / "outcome.json"
        self.assertEqual(json.loads(outcome.read_bytes())["state"], "prepared")
        self.assertEqual(list(devmerge.recorded_dev_tips(str(self.store))), [first])
        second = self.lane("lane/two", {"docs/b.md": "b\n"})
        two = self.admit("lane/two")
        self.assertEqual(set(devmerge.recorded_dev_tips(str(self.store))), {first, second})
        with self.assertRaisesRegex(mergeflow.Refused, "does not prove the frozen dev transition"):
            self.ledger([one, two])
        devmerge.reconcile(one.parent.name)
        finalized = outcome.read_bytes()
        devmerge.reconcile(one.parent.name)
        self.assertEqual(outcome.read_bytes(), finalized)
        result = json.loads(finalized)
        self.assertEqual((result["state"], result["exit"], result["reconciled"]), ("fast-forwarded", 0, True))
        self.promote([one, two])
        self.assertEqual(self.git("rev-parse", "main"), second)

    def test_10_ordinary_main_refuses_while_an_anchored_record_is_gone_or_replaced(self):
        tip = self.lane("lane/one", {"scope/a.txt": "a\n"})
        receipt = self.admit("lane/one")
        other = self.lane("lane/other", {"docs/b.md": "b\n"}, start="main")
        self.git("update-ref", "-d", devmerge.DEV)
        self.assertEqual(devmerge.ordinary_main_pin(self.base, [other]), {devmerge.DEV: "0" * 40})
        with self.assertRaisesRegex(mergeflow.Refused, "unpromoted dev history"):
            devmerge.ordinary_main_pin(self.base, [tip])
        original, kept = receipt.read_bytes(), receipt.parent.with_name("kept")
        self.edit(receipt, branch="lane/elsewhere")
        with self.assertRaisesRegex(mergeflow.Refused, "not the record pinned by its local checkpoint"):
            devmerge.ordinary_main_pin(self.base, [other])
        receipt.write_bytes(original)
        devmerge.ordinary_main_pin(self.base, [other])
        receipt.parent.rename(kept)
        with self.assertRaisesRegex(mergeflow.Refused, "pinned by the local checkpoint is missing"):
            devmerge.ordinary_main_pin(self.base, [other])


class LinkedCheckouts(devfixture.DevRepo):
    """The tracking checkout is a linked worktree under another parent than the primary checkout.

    Both parents hold a folder that the same relative pin could name; only the primary's sibling is the store."""

    def make_store(self):
        self.store = self.root.with_name(self.root.name + "-evidence")
        self.store.mkdir()
        self.addCleanup(helpers.shutil.rmtree, self.store, True)
        return "../" + self.store.name

    def setUp(self):
        super().setUp()
        self.git("switch", "-q", "--detach", "main")
        linked = Path(helpers.tmpdir(self)).resolve() / "tracking"
        self.decoy = linked.parent / self.store.name
        self.decoy.mkdir()
        self.git("worktree", "add", "-q", str(linked), "manager/tracking-dev")
        self.primary, self.root = self.root, linked
        self.patched(common, "ROOT", new=str(linked))
        read, config = mergeflow.evidence_store, str(linked / "gates/evidence-store.txt")
        self.patched(mergeflow, "evidence_store", side_effect=lambda **fields: read(config, **fields))
        environment = mock.patch.dict(os.environ, SIGRELAY_EVIDENCE_STORE="")
        environment.start()
        self.addCleanup(environment.stop)

    def repin(self, name, pin, start="dev"):
        return self.lane(name, {"gates/evidence-store.txt": pin + "\n"}, start=start)

    def workspace(self, candidate, base=None, store=None):
        base = base or self.git("rev-parse", "dev")
        return devmerge.require_workspace("integrate-dev", base, candidate, str(store or self.store))

    PINS = "requires the evidence store pinned by main, the base and candidate"
    DIRECT = "must be direct paths"


class LinkedStoreTests(LinkedCheckouts, unittest.TestCase):
    def test_03_both_single_lane_routes_use_the_primary_checkouts_store(self):
        self.lane("lane/one", {"docs/a.md": "a\n"})
        receipt = self.admit("lane/one")
        self.promote([receipt])
        self.assertEqual(self.git("rev-parse", "main"), self.git("rev-parse", "dev"))
        self.assertEqual(len(list((self.store / "merges").glob("*/merge-record.json"))), 2)
        self.assertEqual(list(self.decoy.iterdir()), [])

    def test_03_the_tracking_checkouts_own_sibling_is_not_the_store(self):
        candidate = self.lane("lane/one", {"docs/a.md": "a\n"})
        self.assertEqual(self.workspace(candidate), self.base)
        with self.assertRaisesRegex(mergeflow.Refused, self.PINS):
            self.workspace(candidate, store=self.decoy)

    def other(self):
        path = helpers.tmpdir(self)
        return os.path.realpath(path), (self.primary / "gates/evidence-store.txt").read_text().strip()

    def test_03_a_candidate_that_pins_another_store_is_refused(self):
        other, _ = self.other()
        with self.assertRaisesRegex(mergeflow.Refused, self.PINS):
            self.workspace(self.repin("lane/candidate", other))

    def test_03_a_base_that_pins_another_store_is_refused(self):
        other, pin = self.other()
        self.git("update-ref", devmerge.DEV, self.repin("lane/base", other))
        candidate = self.repin("lane/restores", pin)
        self.track("dev")
        with self.assertRaisesRegex(mergeflow.Refused, self.PINS):
            self.workspace(candidate)

    def test_03_a_main_that_pins_another_store_is_refused(self):
        other, pin = self.other()
        self.git("update-ref", devmerge.MAIN, self.repin("lane/main", other))
        self.git("update-ref", devmerge.DEV, self.repin("lane/base", pin, start="main"))
        self.track("dev")
        candidate = self.lane("lane/candidate", {"docs/a.md": "a\n"})
        with self.assertRaisesRegex(mergeflow.Refused, self.PINS):
            self.workspace(candidate)

    def test_03_a_symlinked_merges_folder_is_refused(self):
        candidate = self.lane("lane/one", {"docs/a.md": "a\n"})
        os.symlink(helpers.tmpdir(self), self.store / "merges")
        with self.assertRaisesRegex(mergeflow.Refused, self.DIRECT):
            self.workspace(candidate)

    def test_04_a_dev_train_checks_the_pins_before_stacking_and_again_on_its_tip(self):
        other, _ = self.other()
        first = self.lane("lane/first", {"docs/a.md": "a\n"})
        second = self.lane("lane/second", {"docs/b.md": "b\n"})
        base = self.git("rev-parse", "dev")
        argv = ["--integrate-dev", "--expect-dev", base]
        for branch, head in (("lane/first", first), ("lane/second", second)):
            argv += ["--train", branch, "--head", head, "--review", self.approval(head, base)]
        self.assertEqual(self.workspace(None), self.base)
        real = mergeflow.pinned_evidence_store
        stacked = []

        def pinned(commit, **options):
            if commit not in (base, self.base):
                stacked.append(commit)
                return other
            return real(commit, **options)
        with mock.patch.object(mergetrain, "WORKSPACE_DEV_TRAIN_DISABLED", False):
            with mock.patch.object(mergeflow, "pinned_evidence_store", side_effect=pinned):
                self.assertIn(self.PINS, self.invoke(argv, status=2))
            self.assert_no_gate_ran()
            self.assertEqual(len(set(stacked)), 1)
            self.assertEqual(self.git("rev-parse", "dev"), base)
            self.invoke(argv)
        self.assertNotEqual(self.git("rev-parse", "dev"), base)


class IndirectStoreTests(LinkedCheckouts, unittest.TestCase):
    """Case 3: the same pin everywhere, but it reaches the store through a link."""

    def make_store(self):
        super().make_store()
        link = self.root.with_name(self.root.name + "-link")
        os.symlink(self.store, link)
        self.addCleanup(link.unlink)
        return "../" + link.name

    def test_03_an_indirect_store_is_refused(self):
        candidate = self.lane("lane/one", {"docs/a.md": "a\n"})
        with self.assertRaisesRegex(mergeflow.Refused, self.DIRECT):
            self.workspace(candidate)


if __name__ == "__main__":
    unittest.main()
