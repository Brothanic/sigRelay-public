"""Lease verification with a local lock file and a reviewed activation ledger."""

import fcntl
import json
import os
from pathlib import Path
import unittest
from unittest import mock

import helpers
from lib import common, devgrant, mergeflow


class DevGrantTests(unittest.TestCase):
    def test_inherited_workflow_lease_accepts_the_frozen_admission(self):
        root = Path(helpers.tmpdir(self)).resolve()
        evidence = root / "evidence"
        evidence.mkdir()
        ledger = root / "legacy-main-endpoints.json"
        base, candidate = "a" * 40, "b" * 40
        activation = json.dumps({"cutover": base, "endpoints": [base]})
        ledger.write_text(activation)
        frozen = dict(mode="integrate-dev", main=base, candidate=candidate, target_ref=mergeflow.DEV_REF,
                      verify_refs={mergeflow.MAIN_REF: base})
        argv = ["--integrate-dev", "lane/example"]
        grant = dict(protocol=3, argv=argv, pid=os.getpid(), slot_owner=os.getppid(),
                     mode=frozen["mode"], target=frozen["target_ref"], base=base, candidate=candidate,
                     main_pin=base, live_dev=None, evidence=str(evidence), repo=str(root),
                     ledger=str(ledger), ledger_sha384=common.sha384_bytes(activation.encode()), hold_sha384=None)
        lock_path = root / "workflow.lock"
        with lock_path.open("a+") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            settings = {"SIGRELAY_MERGE_LOCK": str(lock_path), devgrant.LOCK_FD_ENV: str(lock.fileno()),
                        devgrant.GRANT_ENV: json.dumps(grant)}
            with mock.patch.dict(os.environ, settings), mock.patch.object(common, "ROOT", str(root)), \
                    mock.patch.object(mergeflow, "_ancestor", return_value=True):
                lease = devgrant.read(argv, 3)
                self.assertNotIn(devgrant.GRANT_ENV, os.environ)
                self.assertFalse(os.get_inheritable(lock.fileno()))
                devgrant.require(lease, frozen, str(evidence))
                devgrant.require(lease, frozen, str(evidence))
