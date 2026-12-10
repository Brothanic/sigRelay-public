"""G-10 / R-6: the evidence store gets the whole, scanned, exact evidence set, durably, before
main moves. Supplied Long evidence is a complete bundle, read once, stored as validated."""

import json
import os
import unittest
from unittest import mock

import helpers
from lib import devmerge, evstore, mergeflow
from test_longev import DIGESTS, FREEZE as LONG_FREEZE, ITEM, RAW, good_record

FREEZE = {"candidate": "c" * 40}


def token():
    # Public synthetic fixture: 13 equally frequent symbols give >3.5 bits of
    # entropy, with no English substrings matching gitleaks' default stopwords.
    # Random alphanumerics can accidentally contain a stopword (e.g. "dead")
    # and be correctly ignored by the scanner, making this refusal test flaky.
    return ("".join(map(str, range(10))) + "QXZ") * 3


class StoreUnitTests(unittest.TestCase):
    def setUp(self):
        self.store = helpers.tmpdir(self)
        self.staging, self.final = evstore.stage(self.store, FREEZE)

    def test_duplicate_note_names_are_kept_apart_with_the_verified_bytes(self):
        a, b = helpers.tmpdir(self), helpers.tmpdir(self)
        notes = [(os.path.join(a, "note.md"), b"candidate: one\n"), (os.path.join(b, "note.md"), b"candidate: two\n")]
        helpers.write(a, "note.md", "changed after verification\n")  # the stored bytes are the verified ones
        refs = evstore.add_notes(self.staging, notes)
        self.assertEqual(len(set(r["file"] for r in refs)), 2)
        stored = []
        for ref in refs:
            with open(os.path.join(self.staging, ref["file"]), "rb") as handle:
                stored.append(handle.read())
        stored.sort()
        self.assertEqual(stored, [b"candidate: one\n", b"candidate: two\n"])

    def test_finalize_hashes_every_file_and_renames_atomically(self):
        report = helpers.tmpdir(self)
        helpers.write(report, "raw/tests-core.log", "test a ... ok\n")
        helpers.write(report, "osv.json", "{}\n")
        evstore.add_tree(self.staging, "full/check-full.d", report)
        path = evstore.finalize(self.staging, self.final, {"candidate": FREEZE["candidate"]})
        self.assertFalse(os.path.exists(self.staging))
        with open(path, encoding="utf-8") as handle:
            files = json.load(handle)["files"]
        self.assertIn("checks/full/check-full.d/raw/tests-core.log", files)
        self.assertIn("checks/full/check-full.d/osv.json", files)
        self.assertEqual(len(files["checks/full/check-full.d/osv.json"]["sha384"]), 96)

    def test_existing_final_folder_is_refused(self):
        os.makedirs(self.final)
        with self.assertRaises(evstore.StoreError):
            evstore.finalize(self.staging, self.final, {})

    @unittest.skipUnless(helpers.have("gitleaks"), "gitleaks not installed")
    def test_suspected_disclosure_in_raw_logs_refuses_and_deletes_staging(self):
        secret = token()
        evstore.add_bytes(self.staging, "checks/full/raw/tests.log", ('api_key = "%s"\n' % secret).encode())
        config = os.path.join(helpers.REPO, ".gitleaks.toml")
        with self.assertRaises(evstore.StoreError) as ctx:
            evstore.disclosure_scan(self.staging, config, os.path.join(helpers.tmpdir(self), "scan.json"))
        self.assertFalse(secret in str(ctx.exception))
        self.assertFalse(os.path.exists(self.staging))


class SuppliedLongBundleTests(unittest.TestCase):
    def bundle(self, raw=RAW.encode(), with_folder=True, with_raw=True):
        folder = helpers.tmpdir(self)
        path = helpers.write(folder, "external-long.json", "")
        record = good_record()
        record["report_dir"] = "external-long.d"
        with open(path, "w", encoding="utf-8") as handle:
            json.dump(record, handle)
        if with_folder:
            os.makedirs(os.path.join(folder, "external-long.d", "raw"))
        if with_raw:
            with open(os.path.join(folder, "external-long.d", "raw", "tests-proofs.log"), "wb") as handle:
                handle.write(raw)
        return path

    def long(self, path):
        return mergeflow._long(LONG_FREEZE, None, [ITEM], DIGESTS, path, [])

    def refused(self, path, text):
        with self.assertRaises(mergeflow.Refused) as ctx:
            self.long(path)
        self.assertIn(text, str(ctx.exception))

    def test_complete_bundle_is_accepted(self):
        bundle = self.long(self.bundle())
        self.assertEqual(sorted(bundle.files), ["raw/tests-proofs.log"])

    def test_merge_launched_long_requires_zero_exit_even_with_a_passing_bundle(self):
        bundle = mergeflow.load_bundle(self.bundle())
        with mock.patch.object(mergeflow, "worktree_clean"), \
                mock.patch.object(mergeflow, "run_tier", return_value=(0, bundle)) as run:
            self.assertIs(mergeflow._long(LONG_FREEZE, "work", [ITEM], DIGESTS, None, []), bundle)
            for code in (1, 124):
                with self.subTest(code=code):
                    run.return_value = (code, bundle)
                    commands = []
                    with self.assertRaisesRegex(mergeflow.Refused, "--long exited %d" % code):
                        mergeflow._long(LONG_FREEZE, "work", [ITEM], DIGESTS, None, commands)
                    self.assertEqual(commands[0]["exit_code"], code)

    def test_record_without_its_report_folder_is_refused(self):
        self.refused(self.bundle(with_folder=False, with_raw=False), "report folder external-long.d is missing")

    def test_missing_referenced_raw_log_is_refused(self):
        self.refused(self.bundle(with_raw=False), "missing from the bundle: raw/tests-proofs.log")

    def test_raw_log_hash_mismatch_is_refused(self):
        self.refused(self.bundle(raw=RAW.encode() + b"\n"), "does not match its recorded SHA-384")

    def test_symlinked_entry_is_refused(self):
        path = self.bundle()
        os.symlink("/dev/null", os.path.join(os.path.dirname(path), "external-long.d", "raw", "extra.log"))
        self.refused(path, "report folder has a link")

    @unittest.skipUnless(helpers.have("gitleaks"), "gitleaks not installed")
    def test_store_keeps_the_validated_bytes_when_files_are_replaced_later(self):
        path = self.bundle()
        with open(path, "rb") as handle:
            validated = handle.read()
        bundle = self.long(path)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write('{"replaced": true}\n')
        with open(os.path.join(os.path.dirname(path), "external-long.d", "raw", "tests-proofs.log"), "wb") as handle:
            handle.write(b"replaced\n")
        store = helpers.tmpdir(self)
        freeze = {**LONG_FREEZE, "main": "a" * 40, "branch": "work/x", "action": "reuse",
                  "mode": "merge-main", "target_ref": mergeflow.MAIN_REF}
        long_id = ITEM["id"]
        provenance = {long_id: [{"admission": None, "parent": freeze["main"], "commit": freeze["candidate"],
                                 "paths": ["spec/models/proofs.md"]}]}
        record_path, final = devmerge.store(store, freeze, {}, [], {"long": bundle}, [long_id], [],
                                            os.path.join(helpers.REPO, ".gitleaks.toml"), long_provenance=provenance)
        with open(os.path.join(final, "checks", "long", "external-long.json"), "rb") as handle:
            self.assertEqual(handle.read(), validated)
        with open(os.path.join(final, "checks", "long", "external-long.d", "raw", "tests-proofs.log"), "rb") as handle:
            self.assertEqual(handle.read(), RAW.encode())
        with open(record_path, encoding="utf-8") as handle:
            files = json.load(handle)["files"]
        self.assertIn("checks/long/external-long.d/raw/tests-proofs.log", files)


class DevCheckpointTests(unittest.TestCase):
    def test_admission_ref_transaction_keeps_the_exact_published_record_reachable(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        store = os.path.realpath(helpers.tmpdir(self))
        helpers.git(root, "add", "-A")
        helpers.git(root, "commit", "-qm", "base")
        base = helpers.git(root, "rev-parse", "HEAD")
        helpers.git(root, "branch", "dev")
        helpers.git(root, "switch", "-c", "lane/example")
        helpers.write(root, "example.txt", "accepted change\n")
        helpers.git(root, "add", "example.txt")
        helpers.git(root, "commit", "-qm", "lane change")
        candidate = helpers.git(root, "rev-parse", "HEAD")
        code, out = helpers.run_py(self, root, """
from lib import devmerge, evstore, mergeflow
freeze = dict(main=%r, candidate=%r, branch_ref="refs/heads/lane/example",
              target_ref=mergeflow.DEV_REF, mode="integrate-dev",
              verify_refs={mergeflow.MAIN_REF: %r})
store = %r
staging, final = evstore.stage(store, freeze)
path = evstore.finalize(staging, final, dict(mode=freeze["mode"], target_ref=freeze["target_ref"],
                                           candidate=freeze["candidate"], reviewed_base=freeze["main"]))
digest = devmerge.record_digest(path)
name = final.rsplit("/", 1)[1]
freeze["admission_ref"] = devmerge.admission_ref(name, digest)
devmerge.prepare_outcome(final, freeze, digest)
mergeflow.fast_forward(freeze, "dev")
devmerge.finish(final, freeze, True, record_sha384=digest)
assert devmerge.admission_anchors() == {name: (freeze["candidate"], digest)}
assert list(devmerge.recorded_dev_tips(store)) == [freeze["candidate"]]
""" % (base, candidate, base, store))
        self.assertEqual(code, 0, out)
        self.assertEqual(helpers.git(root, "rev-parse", "dev"), candidate)
        self.assertEqual(helpers.git(root, "rev-parse", "main"), base)


if __name__ == "__main__":
    unittest.main()
