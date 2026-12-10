"""G-8 / R-8 / R-6: Long evidence is validated against the candidate's obligation set,
including the recorded command and cwd, typed outcome fields, per-test results that
reconcile with the counts, and raw logs in the evidence bundle that reproduce them."""

import copy
import json
from pathlib import Path
import posixpath
import re
import unittest
from unittest import mock

import helpers  # noqa: F401
from lib import checkrun, common, devmerge, evbundle, gatepolicy, gateproof, gateresults, longev, mergeflow, repairproof, testcheck, testsrun

ITEM = {"id": "proofs", "tier": "long", "kind": "cargo", "workspace": "core", "args": ["-p", "proofs"],
        "timeout": 3600, "paths": ["spec/models/"]}
INFO = {"id": "frozen", "tier": "long", "kind": "cargo", "workspace": "old", "timeout": 3600, "obligation": False}
FREEZE = {"candidate": "c" * 40, "tree": "e" * 40}
DIGESTS = {"gates/tiers.toml": "1" * 96, "gates/known-failures.toml": "2" * 96, "gates/lifecycle.toml": "3" * 96}
RAW = ("     Running unittests src/lib.rs (target/debug/deps/proofs-0123456789abcdef)\n\nrunning 12 tests\n" +
       "".join("test m::t%02d ... ok\n" % i for i in range(12)) +
       "\ntest result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\n")


def passing_run(item, text):
    results, counts, _ = testsrun.parse(item, text)
    argv, cwd = testsrun.command(item, True)
    return {"id": item["id"], "config": testsrun.item_config(item), "command": argv, "cwd": cwd,
            "exit_code": 0, "seconds": 12.5, "timed_out": False, "counts": counts, "results": results,
            "harness_problems": [], "quarantined": [],
            "raw_log": {"file": "raw/" + testsrun.item_log_name(item), "sha384": common.sha384_bytes(text.encode())}}


def good_record(runs=None):
    source = {"head": FREEZE["candidate"], "head_tree": FREEZE["tree"], "dirty": False, "index_sha384": "i"}
    runs = [passing_run(ITEM, RAW)] if runs is None else runs
    results = {name: status for run in runs for name, status in run["results"].items()}
    _, summary = testcheck.outcome_summary([], results)
    details = dict(summary, items=runs, path_skipped=[], path_skip_reason=None, problems=[])
    return {"tier": "long", "result": "pass", "argv": ["--long"], "source": source, "source_final": dict(source),
            "source_validation": {"unchanged": True, "phases": 3, "changed_during": []},
            "config_sha384": dict(DIGESTS),
            "environment": {"cargo_network": "offline"}, "report_dir": "long.d",
            "checks": [{"step": "toolchain", "name": "rust:toolchain", "status": "pass",
                        "details": {"pinned": "1.90.0", "rustc": "1.90.0"}},
                       {"step": "known-failures", "name": "known-failures", "status": "pass",
                        "details": {"problems": []}},
                       {"step": "tests", "name": "tests:long", "status": "pass", "details": details}]}


class FakeBundle(object):
    def __init__(self, files=None):
        self.files = {"raw/tests-proofs.log": RAW.encode()} if files is None else files


# GATE-COVERAGE (audit4 E4-opus-02, E1-opus-01): the inputs of the twin binaries, derived from the sources: the binary's
# module tree, the harness files it runs (CARGO_MANIFEST_DIR paths) and what those import or read by a fixed name, the
# crate's non-test module tree, the files either Rust tree include_str!s or include_bytes!s (r2, independent reviewer GC-02), and the
# manifests and lock file Cargo resolves it from. The Python side is a bounded check: sibling `import NAME` /
# `from NAME import`, and reads `X / 'NAME'` where X is `Path(__file__).parent` or a name bound to it (HERE), or
# `.parents[1] / 'PATH'`; a path built any other way is not seen.
PG = "relay/postgres/"
TWIN = ("postgres-twin-crash-blocks", "postgres-twin-crash-records", "postgres-twin-crash-head",
        "postgres-twin-crash-mutable")
BINARY = dict({item: "twin_crash" for item in TWIN}, **{"postgres-oracle-defects": "oracle_defects"})
MANIFESTS = (PG + "Cargo.toml", "relay/Cargo.toml", "relay/Cargo.lock")
# Cross-crate entry points used by the retained reader, including the wire
# grammars for A.2, A.4 and its page. Include their out-of-line submodules.
READER_ROOTS = ("relay/interface/src/storage.rs", "relay/interface/src/page.rs",
                "core/wire/src/codec/bootstrap.rs", "core/wire/src/codec/operations.rs", "core/wire/src/codec/relay.rs")
# Inputs that trigger none of these items, for the reasons in gates/tiers.toml: host device control and the test-time
# SQL lint (no case runs them). r2: the defect switches (independent reviewer GC-03: their inactive predicate runs in every case) and
# the admission path (independent reviewer answer 1: every pair's canaries and background load) trigger all five items.
NOT_RUN = (PG + "src/control.rs", PG + "src/sql/lexer.rs")
ADMISSION = (PG + "src/messages.rs", PG + "src/output.rs", PG + "src/custody/hooks.rs", PG + "tests/support/scanner.rs")
EXCLUDED = {item: NOT_RUN for item in BINARY}
_MOD = re.compile(r'(?m)^[ \t]*((?:#\[(?:[^\[\]"]|"[^"]*")*\]\s*|//[^\n]*\n\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
_INCLUDE = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)')
_MANIFEST_DIR = re.compile(r'env!\("CARGO_MANIFEST_DIR"\),\s*"/([^"]+)"')
_PY_IMPORT = re.compile(r"(?m)^[ \t]*(?:import (\w+)|from (\w+) import)")
_PY_READS = (re.compile(r"Path\(__file__\)\.parent\s*/\s*'([^']+)'"), re.compile(r"\.parents\[1\]\s*/\s*'([^']+)'"))
_PY_HERE = re.compile(r"(?m)^(\w+)\s*=\s*(?:pathlib\.)?Path\(__file__\)(?:\.resolve\(\))?\.parent\s*$")


def _source(rel):
    return (Path(common.ROOT) / rel).read_text(encoding="utf-8")


def rust_modules(rel, mod_rs=True):
    """The out-of-line, non-cfg(test) module files below `rel` (the Reference's module path rules)."""
    out, folder = [], posixpath.dirname(rel)
    for attrs, name in _MOD.findall(_source(rel)):
        if "#[cfg(test)]" in attrs:
            continue
        path = re.search(r'#\[path\s*=\s*"([^"]+)"\]', attrs)
        if path:
            child = posixpath.normpath(posixpath.join(folder, path.group(1)))
        else:
            parent = folder if mod_rs else rel[:-len(".rs")]
            child = posixpath.join(parent, name + ".rs")
            if not (Path(common.ROOT) / child).is_file():
                child = posixpath.join(parent, name, "mod.rs")
        out += [child] + rust_modules(child, path is not None or child.endswith("/mod.rs"))
    return out


def python_inputs(rel, seen):
    """Sibling modules `rel` imports and files it reads by a fixed sibling or repository path, recursively."""
    folder, text = posixpath.dirname(rel), _source(rel)
    found = {posixpath.join(folder, (a or b) + ".py") for a, b in _PY_IMPORT.findall(text)}
    found |= {posixpath.join(folder, name) for name in _PY_READS[0].findall(text)} | set(_PY_READS[1].findall(text))
    for here in _PY_HERE.findall(text):  # r2 (independent reviewer GC-02): e.g. the oracle's HERE / 'abi.c'
        found |= {posixpath.join(folder, n) for n in re.findall(r"\b%s\s*/\s*'([^']+)'" % re.escape(here), text)}
    found = {p for p in found if (Path(common.ROOT) / p).is_file()} - seen
    seen |= found
    for path in sorted(p for p in found if p.endswith(".py")):
        python_inputs(path, seen)
    return seen


def twin_inputs(binary):
    rust = [PG + "tests/%s.rs" % binary] + rust_modules(PG + "tests/%s.rs" % binary)
    runtime = [PG + p for f in rust for p in _MANIFEST_DIR.findall(_source(f))]
    crate = [PG + "src/lib.rs"] + rust_modules(PG + "src/lib.rs")
    files = set(rust + crate + runtime + list(MANIFESTS))
    if any("sigrelay_wire::" in _source(f) for f in rust + crate):
        # The twin builds wire envelopes. Follow the direct local workspace
        # dependency; the other sibling-crate exceptions remain as reviewed.
        match = re.search(r'^sigrelay-wire\s*=\s*\{\s*path\s*=\s*"([^"]+)"',
                          _source("relay/Cargo.toml"), re.M)
        if match:
            wire = posixpath.normpath(posixpath.join("relay", match[1]))
            workspace = Path(common.ROOT) / wire
            files.add(wire + "/Cargo.toml")
            files.update(p.relative_to(common.ROOT).as_posix() for p in (workspace / "src").rglob("*.rs"))
    for root in READER_ROOTS:
        if (Path(common.ROOT) / root).is_file():
            files.update([root] + rust_modules(root, mod_rs=False))
    for f in rust + crate:  # r2 (independent reviewer GC-02): the binary's own fixtures as well as the crate's
        files.update(posixpath.normpath(posixpath.join(posixpath.dirname(f), p)) for p in _INCLUDE.findall(_source(f)))
    seen = set()
    for f in runtime:
        if f.endswith(".py"):
            python_inputs(f, seen)
    return files | seen


class FullRosterTests(unittest.TestCase):
    def test_removing_native_proto_client_workspace_refuses_otherwise_valid_catalog(self):
        accepted = testsrun.load_items()
        native = "native-proto-client-workspace"
        self.assertIn(native, {item["id"] for item in testsrun.items_for("full", accepted)})
        candidate = testsrun.validate_items([item for item in accepted if item["id"] != native])
        with self.assertRaisesRegex(ValueError, "required Full item " + native):
            longev.full_roster(accepted, candidate)

    def test_preserves_accepted_definitions_and_verifies_actual_full_report(self):
        accepted = dict(ITEM, tier="full")
        scheduled = dict(accepted, timeout=100)
        self.assertEqual(longev.full_roster([accepted], [scheduled]), [scheduled])
        with self.assertRaisesRegex(ValueError, "changed what it runs"):
            longev.full_roster([accepted], [dict(accepted, args=["-p", "different"])])
        longev.require_catalog_transition([accepted], [scheduled], gatepolicy.legacy(), "before", "after")


class FullProofTests(unittest.TestCase):
    @staticmethod
    def full_checks(details, bundle, policy, tier="full"):
        source = mock.Mock()
        source.paths.return_value = ["rust-toolchain.toml"]
        pins = {"rust-toolchain.toml": b'[toolchain]\nchannel = "1.90.0"\n'}
        source.read.side_effect = pins.get
        source.read_many.side_effect = lambda paths: ((p, pins[p]) for p in paths)
        scope = {
            "toolchain": ("toolchain pin matches", {"pinned": "1.90.0", "rustc": "1.90.0", "exit_code": 0}),
            "go-toolchain": ("no Go modules in scope", {}),
            "flutter-toolchain": ("no Dart/Flutter projects in scope", {}),
            "flutter-app-isolation": ("reviewed release-disabled structure and Android pins match",
                                      {"problems": [], "in_scope": False}),
            "android-abi-owner": ("no native/core project in scope", {}),
            "pure-dependencies": ("no core workspace in scope", {}),
            "cargo-deny": ("no Rust workspaces in scope", {"exceptions": 0}),
            "osv": ("no active lockfiles (deps:coverage refuses unclassified ones)", {}),
            "clippy": ("no crates in scope", {}),
            "publication-scrub": ("no findings", {"findings": []}),
            "sizes": ("within limits", {"notes": [], "failures": [], "soft_findings": [], "hard_findings": 0,
                                        "baseline_entries": 0, "unmeasured_functions": {"count": 0}}),
            "fmt": ("no files in scope", {"files": [], "concurrency": 1, "memory_ceiling_kib": 1000,
                                          "timeout_seconds": 30}),
            "drift": ("no locks in scope", {"problems": [], "operations": []}),
            "tests": ("12 tests, 0 quarantined known failures", details),
        }
        for step in ("path-policy", "path-policy:staged"):
            scope[step] = ("no path debt", {"debt_entries": 0, "problems": [], "problem_count": 0})
        for mode, count in (("tree", 1), ("staged", 0)):
            report = "gitleaks-%s.json" % mode
            raw = "raw/gitleaks-%s.log" % mode
            bundle.files[report] = b"[]"
            bundle.files[raw] = b"\n"
            scope["secrets:" + mode] = ("no findings", {"files_scanned": count, "finding_count": 0,
                "findings": [], "pinned_fixtures_cleared": 0, "exit_code": 0, "report": report,
                "report_sha384": common.sha384_bytes(bundle.files[report]),
                "raw_log": {"file": raw, "sha384": common.sha384_bytes(bundle.files[raw])}})
        for step in ("known-failures", "deps-coverage", "deps-preflight", "ci-pins"):
            scope[step] = ("no problems", {"problems": []})
        bundle.record["checks"] = [
            dict(common.Result(name, "pass", *scope[step]).as_dict(), step=step)
            for step, name in policy.steps[tier]
        ]
        bundle.record["source_validation"]["phases"] = len(bundle.record["checks"])
        return source

    def test_passing_frozen_full_roster_binds_the_named_outcomes_to_raw_bytes(self):
        baseline = dict(ITEM, tier="full")
        scheduled = dict(baseline, timeout=100)
        roster = [scheduled]
        longev.require_catalog_transition([baseline], roster, gatepolicy.legacy(), "before", "after")
        bundle = FakeBundle()
        policy = gatepolicy.parse(Path(common.ROOT, gatepolicy.PATH).read_bytes())
        bundle.record = good_record()
        bundle.record.update(tier="full", argv=["--full"], report_dir="full.d", evidence_policy=policy.receipt)
        details = bundle.record["checks"][-1]["details"]
        run = passing_run(scheduled, RAW)
        rel = run["raw_log"]["file"]
        bundle.files[rel] = (testsrun.launch_header(scheduled, run["command"], run["cwd"]) + "\n" + RAW).encode()
        run["raw_log"]["sha384"] = common.sha384_bytes(bundle.files[rel])
        details["items"] = [run]
        details.update(quarantined=[], known_failures_not_run_in_tier=0, problems=[],
                       totals={"tests": 12, "failed": 0, "ignored": 0, "quarantined": 0})
        source = self.full_checks(details, bundle, policy)
        with mock.patch.object(testcheck, "frozen_quarantine", return_value=[]), \
                mock.patch.object(gateresults.sources, "Source", return_value=source):
            self.assertEqual(gateproof.problems(bundle, "full", FREEZE["candidate"], roster, [], policy), [])

    def test_fast_skips_an_item_only_for_the_frozen_unrelated_delta(self):
        roster = [dict(ITEM, tier="fast", paths=["tests/"])]
        paths = ["docs/gates.md"]
        details = {"path_skipped": ["proofs"], "path_skip_reason": {
            "reason": "no matching changed paths", "changed_paths": paths}}
        self.assertEqual(gateproof.selected_items(details, "fast", roster, paths), [])


def stored_tier(tier, item, raw, *, code=0, entries=(), siblings=()):
    """(bundle, source, policy) of a complete stored Fast or Full run of one item and any (item, raw) siblings, totals
    and raw logs included."""
    policy = gatepolicy.parse(Path(common.ROOT, gatepolicy.PATH).read_bytes())
    listed = {entry["test"] for entry in entries}
    runs, files, results = [], {}, {}
    for current, text in ((item, raw),) + tuple(siblings):
        run = passing_run(current, text)
        if current["kind"] == "python-unittest":
            run["command"][0] = "/usr/bin/python3"
        run.update(exit_code=code if current is item else 0, quarantined=sorted(
            test for test, status in run["results"].items() if status == "failed" and test in listed))
        rel = run["raw_log"]["file"]
        files[rel] = (testsrun.launch_header(current, run["command"], run["cwd"]) + "\n" + text).encode()
        run["raw_log"]["sha384"] = common.sha384_bytes(files[rel])
        runs.append(run)
        results.update(run["results"])
    record = good_record(runs)
    record.update(tier=tier, argv=["--" + tier], report_dir=tier + ".d", evidence_policy=policy.receipt)
    details = record["checks"][-1]["details"]
    details.update(testcheck.outcome_summary(list(entries), results)[1])
    bundle = evbundle.Bundle(tier + ".json", json.dumps(record).encode(), tier + ".d", files)
    source = FullProofTests.full_checks(details, bundle, policy, tier)
    return reserialized(bundle), source, policy


def reserialized(bundle):
    """The same evidence with its bytes written from the final record."""
    return evbundle.Bundle(bundle.record_name, json.dumps(bundle.record).encode(), bundle.dir_name, bundle.files)


class StoredPassRequiredTests(unittest.TestCase):
    """review-opus-rules M3: stored Fast and Full evidence needs at least one real pass in every item."""

    PYTHON = {"id": "checks", "kind": "python-unittest", "start": "checks", "timeout": 60}
    KNOWN = {"test": "proofs::m::known"}
    SUITE = "     Running unittests src/lib.rs (target/debug/deps/proofs-0123456789abcdef)\n\n"

    def problems(self, tier, item, raw, **fields):
        item = dict(item, tier=tier)
        bundle, source, policy = stored_tier(tier, item, raw, **fields)
        roster = [item] + [sibling for sibling, _ in fields.get("siblings", ())]
        with mock.patch.object(testcheck, "frozen_quarantine", return_value=list(fields.get("entries", ()))), \
                mock.patch.object(gateresults.sources, "Source", return_value=source):
            return gateproof.problems(bundle, tier, FREEZE["candidate"], roster, [], policy)

    def unittest_raw(self, passing):
        methods = "test_a (m.T.test_a) ... skipped 'tool not found'\n" + \
                  ("test_b (m.T.test_b) ... ok\n" if passing else "")
        return methods + "\n" + "-" * 70 + "\nRan %d test%s in 0.001s\n\nOK (skipped=1)\n" % (
            methods.count(" ... "), "s" if passing else "")

    def ignored_raw(self, passing):
        return self.SUITE + "running 2 tests\ntest m::a ... ignored\ntest m::b ... %s\n\n" \
            "test result: ok. %d passed; 0 failed; %d ignored; 0 measured; 0 filtered out\n\n" % (
                ("ok", 1, 1) if passing else ("ignored", 0, 2))

    def known_raw(self, passing):
        return self.SUITE + "running %d test%s\n%stest m::known ... FAILED\n\nfailures:\n\n---- m::known stdout ----\n" \
            "public fixture\n\nfailures:\n    m::known\n\n" \
            "test result: FAILED. %d passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\n" \
            "error: test failed, to rerun pass `-p proofs --lib`\n" % (
                (2, "s", "test m::a ... ok\n", 1) if passing else (1, "", "", 0))

    def test_a_stored_run_without_a_real_pass_is_refused_and_one_pass_accepts_it(self):
        for label, item, raw, fields in (
                ("only skips", self.PYTHON, self.unittest_raw, {}),
                ("only ignored tests", ITEM, self.ignored_raw, {}),
                ("only a known failure", ITEM, self.known_raw, {"code": 101, "entries": [self.KNOWN]})):
            for tier in ("fast", "full"):
                with self.subTest(run=label, tier=tier):
                    self.assertEqual(self.problems(tier, item, raw(False), **fields),
                                     ["%s: %s: no tests passed" % (item["id"], item["id"])])
                    self.assertEqual(self.problems(tier, item, raw(True), **fields), [])


    def test_a_passing_sibling_cannot_cover_a_stored_item_without_a_real_pass(self):
        """review-sol M3: the same stored verdict holds a passing sibling, and the rule still applies to each item."""
        sibling = {"id": "sibling", "tier": "fast", "kind": "python-unittest", "start": "sibling", "timeout": 60}
        passing = "test_s (m.S.test_s) ... ok\n\n" + "-" * 70 + "\nRan 1 test in 0.001s\n\nOK\n"
        for label, item, raw, fields in (
                ("only skips", self.PYTHON, self.unittest_raw, {}),
                ("only ignored tests", ITEM, self.ignored_raw, {}),
                ("only a known failure", ITEM, self.known_raw, {"code": 101, "entries": [self.KNOWN]})):
            for tier in ("fast", "full"):
                fields = dict(fields, siblings=[(dict(sibling, tier=tier), passing)])
                with self.subTest(run=label, tier=tier):
                    self.assertEqual(self.problems(tier, item, raw(False), **fields),
                                     ["%s: %s: no tests passed" % (item["id"], item["id"])])
                    self.assertEqual(self.problems(tier, item, raw(True), **fields), [])


class IgnoredRepairTests(unittest.TestCase):
    """review-opus-rules M7: a targeted repair of an `--ignored` Long item is proven against the verified Full roster."""

    ITEM = dict(ITEM, filters=["--ignored"])
    FULL = {"id": "proofs-full", "tier": "full", "kind": "cargo", "workspace": "core", "args": ["-p", "proofs"],
            "timeout": 3600}
    BASE, FAILED = "a" * 40, "b" * 40

    @staticmethod
    def full_raw(ignored):
        return ("     Running unittests src/lib.rs (target/debug/deps/proofs-0123456789abcdef)\n\nrunning %d tests\n"
                "test m::quick ... ok\n" % (ignored + 1) +
                "".join("test m::t%02d ... ignored\n" % i for i in range(ignored)) +
                "\ntest result: ok. 1 passed; 0 failed; %d ignored; 0 measured; 0 filtered out\n\n" % ignored)

    def full(self, ignored=12, **changes):
        bundle, source, policy = stored_tier("full", self.FULL, self.full_raw(ignored))
        bundle.record.update(dict({"check_base": self.BASE, "capacity_scale": 1, "capacity_scale_decimal": "1",
                                   "wall_seconds": 1.0}, **changes))
        return reserialized(bundle), source, policy

    def long(self, policy):
        run = passing_run(self.ITEM, RAW)
        data = (testsrun.launch_header(self.ITEM, run["command"], run["cwd"]) + "\n" + RAW).encode()
        run["raw_log"]["sha384"] = common.sha384_bytes(data)
        record = good_record([run])
        record["checks"][0].update(summary="toolchain pin matches", seconds=0)
        record["checks"][0]["details"]["exit_code"] = 0
        record["checks"][1].update(summary="no problems", seconds=0)
        record.update(argv=["--long", "--only", self.ITEM["id"]], capacity_scale=1, capacity_scale_decimal="1",
                      wall_seconds=1.0, evidence_policy=policy.receipt)
        return evbundle.Bundle("long.json", json.dumps(record).encode(), "long.d", {run["raw_log"]["file"]: data})

    def verify(self, full, supplied=True, ancestors=()):
        full_bundle, source, policy = full
        bundle = self.long(policy)
        with mock.patch.object(mergeflow, "_ancestor", side_effect=lambda old, new: old not in ancestors), \
                mock.patch.object(mergeflow, "changed_paths", return_value=[]), \
                mock.patch.object(longev, "candidate_items", return_value=[self.FULL, self.ITEM]), \
                mock.patch.object(longev, "candidate_digests", return_value=DIGESTS), \
                mock.patch.object(testcheck, "frozen_quarantine", return_value=[]), \
                mock.patch.object(gatepolicy, "read", return_value=policy), \
                mock.patch.object(gateresults.sources, "Source", return_value=source), \
                mock.patch.object(common, "git", return_value=FREEZE["tree"]):
            repairproof.verify(bundle, FREEZE["candidate"], self.FAILED, self.ITEM["id"],
                               common.sha384_bytes(bundle.record_bytes), full_bundle=full_bundle if supplied else None)

    def test_an_ignored_repair_with_its_verified_full_roster_is_accepted(self):
        self.verify(self.full())

    def test_admission_checks_discovery_for_new_and_carried_ignored_items(self):
        main = "d" * 40
        frozen = dict(FREEZE, main=self.BASE, mode="integrate-dev", target_ref=devmerge.DEV,
                      verify_refs={devmerge.MAIN: main})
        full_item = dict(self.FULL, tier="fast", identity_namespace="proofs-layer")
        current = dict(self.ITEM, filters=["--ignored", "m::t00"], identity_namespace="proofs-layer")
        carried = dict(current, id="proofs-carried", paths=["earlier/"], filters=["--ignored", "m::t01"])
        bundles = {}
        for tier in ("fast", "full"):
            bundle, source, policy = stored_tier(tier, full_item, self.full_raw(12))
            bundle.record.update(check_base=self.BASE, capacity_scale=1, capacity_scale_decimal="1",
                                 wall_seconds=1.0)
            bundles[tier] = reserialized(bundle)
        with mock.patch.object(mergeflow, "catalog_transition",
                               return_value=([full_item, current, carried], [full_item, current, carried],
                                             DIGESTS, policy)), \
                mock.patch.object(mergeflow, "changed_paths", return_value=["spec/models/new"]), \
                mock.patch.object(mergeflow, "_touched_paths", return_value={"earlier/reverted", "spec/models/new"}), \
                mock.patch.object(mergeflow, "require_safe_history") as safe_history, \
                mock.patch.object(mergeflow, "lifecycle_step") as lifecycle_step, \
                mock.patch.object(common, "git"), mock.patch.object(mergeflow, "worktree_clean"), \
                mock.patch.object(mergeflow, "scan_merge_history", return_value=mock.sentinel.outgoing) as scan, \
                mock.patch.object(mergeflow, "run_tier", side_effect=lambda _, tier, **kw: (0, bundles[tier])), \
                mock.patch.object(testcheck, "frozen_quarantine", return_value=[]), \
                mock.patch.object(gateresults.sources, "Source", return_value=source), \
                mock.patch.object(testsrun, "required_item_problems",
                                  wraps=testsrun.required_item_problems) as membership, \
                mock.patch.object(longev, "deferred_discovery_problems",
                                  wraps=longev.deferred_discovery_problems) as verify_discovery:
            order = mock.Mock()
            order.attach_mock(membership, "membership")
            order.attach_mock(scan, "scan")
            checked, ids, _ = mergeflow.check_step(frozen, [], "/unused", None, {})
        self.assertEqual(ids, [current["id"]])
        self.assertEqual(checked, dict(bundles, outgoing=mock.sentinel.outgoing))
        verify_discovery.assert_called_once_with([current, carried], bundles["full"].record)
        safe_history.assert_called_once_with(main, FREEZE["candidate"])
        lifecycle_step.assert_called_once_with({"main": main, "candidate": FREEZE["candidate"]})
        self.assertEqual([call[0] for call in order.mock_calls[:3]], ["membership", "membership", "scan"])
        self.assertEqual([call.args[1] for call in order.mock_calls[:2]], ["fast", "full"])

    def test_an_ignored_repair_without_that_full_roster_is_refused(self):
        other = {"head": "d" * 40, "head_tree": FREEZE["tree"], "dirty": False, "index_sha384": "i"}
        for label, words, full, options in (
                ("no Full bundle", "requires a passing Full evidence bundle", self.full(), {"supplied": False}),
                ("a Full ignored test that Long did not run", "does not prove the frozen targeted Long result",
                 self.full(13), {}),
                ("a Long test that Full did not ignore", "does not prove the frozen targeted Long result",
                 self.full(11), {}),
                ("a failing Full", "did not pass on the candidate", self.full(result="fail"), {}),
                ("another candidate's Full", "does not describe an unchanged clean candidate",
                 self.full(source=other, source_final=other), {}),
                ("a selective Full", "did not cover the frozen base", self.full(argv=["--full", "--only", "proofs-full"]), {}),
                ("an unrelated comparison base", "comparison base ancestral", self.full(), {"ancestors": (self.BASE,)})):
            with self.subTest(full=label), self.assertRaisesRegex(mergeflow.Refused, words):
                self.verify(full, **options)


class ObligationTests(unittest.TestCase):
    def test_digest_bound_transition_preserves_a_split_in_full(self):
        original = dict(ITEM, tier="full", filters=["first::", "second::"])
        first = dict(original, id="first", filters=["first::"])
        second = dict(original, id="second", filters=["second::"])
        before, after = "1" * 96, "2" * 96
        policy = gatepolicy.legacy()
        policy.registry_transition = {"base_sha384": before, "candidate_sha384": after,
                                      "items": {"proofs": ["first", "second"]}}
        longev.require_catalog_transition([original], [first, second], policy, before, after)

    def test_selected_cargo_target_and_named_filter_match_its_result(self):
        item = {"kind": "cargo", "args": ["--test", "selected-tests"],
                "identity_namespace": "profile", "filters": ["module::case", "--exact", "--show-output"]}
        self.assertEqual(longev.selection_problems(item, {"profile::selected_tests::module::case": "ok"}), [])

    def test_targeted_repair_verifies_the_passing_exact_item_bundle(self):
        record = good_record()
        record["checks"][0].update(summary="toolchain pin matches", seconds=0)
        record["checks"][1].update(summary="no problems", seconds=0)
        record.update(argv=["--long", "--only", ITEM["id"]], capacity_scale=1, capacity_scale_decimal="1",
                      wall_seconds=1.0)
        data = json.dumps(record).encode()
        bundle = evbundle.Bundle("long.json", data, "long.d", FakeBundle().files)
        source = mock.Mock()
        source.paths.return_value = ["rust-toolchain.toml"]
        pins = {"rust-toolchain.toml": b'[toolchain]\nchannel = "1.90.0"\n'}
        source.read.side_effect = pins.get
        with mock.patch.object(mergeflow, "_ancestor", return_value=True), \
                mock.patch.object(longev, "candidate_items", return_value=[ITEM]), \
                mock.patch.object(longev, "candidate_digests", return_value=DIGESTS), \
                mock.patch.object(testcheck, "frozen_quarantine", return_value=[]), \
                mock.patch.object(gatepolicy, "read", return_value=gatepolicy.legacy()), \
                mock.patch.object(gateresults.sources, "Source", return_value=source), \
                mock.patch.object(common, "git", return_value=FREEZE["tree"]):
            repairproof.verify(bundle, FREEZE["candidate"], "b" * 40, ITEM["id"], common.sha384_bytes(data))

    def test_libtest_options_keep_separate_values_out_of_positive_filters(self):
        item = dict(ITEM, filters=["--test-threads", "4", "--skip=case::skip", "--skip", "case::other"])
        self.assertEqual(longev.selection_problems(item, {"proofs::case::run": "ok"}), [])
        self.assertEqual(testsrun.libtest_selection(item), ([], ["case::skip", "case::other"],
                                                           {"--skip", "--test-threads"}))
        self.assertEqual(testsrun.command(item, True)[0][-5:], item["filters"])

    def test_selected_library_and_unittest_shard_match_qualified_identities(self):
        lib = dict(ITEM, args=["-p", "sigrelay-store", "--lib"], filters=["--ignored"],
                   identity_namespace="PROTO_NETWORK")
        self.assertEqual(longev.selection_problems(lib, {"PROTO_NETWORK::sigrelay_store::check": "ok"}), [])
        shard = {"id": "aux", "kind": "python-unittest", "identity_prefix": "machinery",
                 "include": ["test_aux."], "exclude": ["test_aux.Cases.test_other"]}
        self.assertEqual(longev.selection_problems(shard, {"machinery::test_aux.Cases.test_check (n=1)": "ok"}), [])

    def test_bound_raw_transcript_reproduces_the_recorded_launch(self):
        run = good_record()["checks"][-1]["details"]["items"][0]
        text = testsrun.launch_header(ITEM, run["command"], run["cwd"]) + "\n" + RAW
        data = text.encode("utf-8")
        rel = run["raw_log"]["file"]
        run["raw_log"]["sha384"] = common.sha384_bytes(data)
        self.assertEqual(longev.raw_problems(ITEM, run, FakeBundle({rel: data}), bound=True), [])

    def test_required_by_paths_workspace_and_machinery_not_informational(self):
        items = [ITEM, INFO]
        self.assertEqual(longev.required(items, ["docs/x.md"]), [])
        for path in ("spec/models/a.tla", "core/src/lib.rs", "gates/tiers.toml", "scripts/lib/testsrun.py",
                     "rust-toolchain.toml"):
            self.assertEqual([i["id"] for i in longev.required(items, [path])], ["proofs"], path)
        self.assertEqual(longev.required(items, ["old/src/lib.rs"]), [])

    def test_fast_splits_keep_machinery_edits_as_long_triggers(self):
        items = testsrun.load_items()
        obligations = [item for item in testsrun.items_for("long", items) if item.get("obligation", True)]
        self.assertTrue(obligations)
        for path in ("gates/tiers.toml", "scripts/lib/itemparallel.py", "scripts/tests/test_fast_selection.py",
                     ".cargo/config", ".cargo/config.toml"):
            self.assertEqual(longev.required(items, [path]), obligations, path)

    def test_union_retains_an_accepted_trigger_and_selects_new_items(self):
        changed = dict(ITEM, paths=["replacement/"])
        new = dict(ITEM, id="added", paths=["spec/models/"])
        self.assertEqual(longev.required_union([ITEM], [changed, new], ["spec/models/removed.tla"]),
                         [changed, new])
        for replacement in ([], [dict(changed, tier="full")], [dict(changed, obligation=False)],
                            [dict(changed, filters=["narrower"])]):
            with self.assertRaisesRegex(ValueError, "required Long item"):
                longev.required_union([ITEM], replacement, ["gates/tiers.toml"])

    def test_promotion_refuses_an_intermediate_definition_change_even_if_the_final_definition_matches(self):
        plan = devmerge.LongPlan()
        catalogs = {"base": [ITEM], "middle": [dict(ITEM, args=["-p", "different"])], "tip": [ITEM]}
        steps = [("base", "middle"), ("middle", "tip")]
        with mock.patch.object(longev, "candidate_items", side_effect=catalogs.__getitem__), \
                mock.patch.object(mergeflow, "changed_paths", return_value=["spec/models/a.tla"]), \
                mock.patch.object(devmerge, "linear_commits", return_value=steps):
            with self.assertRaisesRegex(mergeflow.Refused, "review a registry transition"):
                plan.member("base", "tip", "tip")

    def test_wire_only_paths_select_all_postgres_obligations(self):
        items = testsrun.load_items()
        expected = {i["id"] for i in items if i["tier"] == "long" and i["id"].startswith("postgres-")}
        self.assertTrue(expected)
        for path in ("core/wire/Cargo.toml", "core/wire/src/removed_codec.rs"):
            selected = {i["id"] for i in longev.required(items, [path])}
            self.assertEqual(selected & expected, expected, path)

    def test_trigger_workspace_false_selects_by_paths_and_machinery_only(self):
        """META042 C7b SOL-07: the workspace keeps naming the Cargo directory but no longer triggers the item."""
        narrowed = dict(ITEM, trigger_workspace=False)
        self.assertEqual(longev.required([narrowed], ["core/src/lib.rs"]), [])
        for path in ("spec/models/a.tla", "gates/tiers.toml", "scripts/lib/testsrun.py"):
            self.assertEqual([i["id"] for i in longev.required([narrowed], [path])], ["proofs"], path)
        self.assertEqual(testsrun.command(narrowed, True), testsrun.command(ITEM, True))
        with self.assertRaises(ValueError):
            testsrun.validate_items([dict(ITEM, trigger_workspace="no")])

    def test_postgres_obligations_follow_engine_pin_without_other_toolchain_pins(self):
        items = testsrun.load_items()
        ids = lambda path: {item["id"] for item in longev.required(items, [path])}
        self.assertEqual(ids("gates/toolchains.toml"), set())
        postgres = {"postgres-residual", "postgres-oracle-defects", "postgres-maint-load",
                    "postgres-twin-crash-blocks", "postgres-twin-crash-records",
                    "postgres-twin-crash-head", "postgres-twin-crash-mutable"}
        for path in ("gates/postgres-pin.toml", "relay/postgres/build.py", "relay/postgres/cluster.py"):
            self.assertEqual(ids(path), postgres, path)

    def test_the_real_tiers_select_the_oracle_defects_only_for_their_paths(self):
        """META042 C7b SOL-07 on the repository's own tiers.toml: an unrelated relay crate does not require
        postgres-oracle-defects (postgres-residual still triggers on its workspace); an oracle, defect-switch,
        round or maintenance path, or the defining machinery, requires it."""
        items = testsrun.load_items()
        ids = lambda path: [i["id"] for i in longev.required(items, [path])]
        for unrelated in ("relay/edge/src/lib.rs", "relay/interface/src/lib.rs",
                          "relay/postgres/src/control.rs", "relay/postgres/README.md",
                          "relay/postgres/tests/support/bootstrap.rs"):
            self.assertNotIn("postgres-oracle-defects", ids(unrelated), unrelated)
        self.assertIn("postgres-residual", ids("relay/edge/src/lib.rs"))
        for relevant in ("relay/postgres/src/defect.rs", "relay/postgres/src/crash.rs",
                         "relay/postgres/src/custody/guarded.rs", "relay/postgres/src/custody/canon.rs",
                         "relay/postgres/tests/oracle/crashcap.py",
                         "relay/postgres/src/round/canon.rs", "relay/postgres/src/maintenance/attempt.rs",
                         "relay/postgres/tests/support/twin_pair.rs", "gates/tiers.toml",
                         # GATE-COVERAGE (audit4 E4-opus-02): what every case's pair and its restart run.
                         "relay/postgres/cluster.py", "relay/postgres/postgresql.conf", "relay/postgres/recovery.py",
                         "relay/postgres/tests/support/mod.rs", "relay/postgres/tests/support/listener.rs",
                         "relay/postgres/src/lib.rs", "relay/postgres/src/capacity.rs", "relay/postgres/src/gate.rs",
                         "relay/postgres/src/inventory.rs", "relay/postgres/src/pool/startup.rs",
                         "relay/postgres/src/sql/registry.rs", "relay/postgres/schema.sql", "relay/Cargo.lock",
                         # r2 (independent reviewer answer 1): every pair's canaries and background load are admitted through these.
                         "relay/postgres/src/messages.rs", "relay/postgres/src/output.rs",
                         "relay/postgres/src/custody/hooks.rs", "relay/postgres/tests/support/scanner.rs"):
            self.assertIn("postgres-oracle-defects", ids(relevant), relevant)

    def test_the_real_tiers_select_the_twin_crash_matrix_only_for_its_paths(self):
        """META042 C8 part 2: all four postgres-twin-crash items trigger on their binary, the twin harness and
        oracle, the supervisor restart, the crash points and the recovery code, and the defining machinery; not on an
        unrelated relay crate. C8D2-ASTRA-13 added the admission path (messages.rs, the custody admission hooks, the
        physical scanner) to -records; GATE-COVERAGE r2 widens it, with the response encoding output.rs, to all four
        items (review answer 1: every pair's canaries and background load go through it), and adds the defect switches
        (review GC-03: their inactive predicate runs in every case)."""
        items = testsrun.load_items()
        ids = lambda path: [i["id"] for i in longev.required(items, [path])]
        for unrelated in ("relay/edge/src/lib.rs", "relay/interface/src/lib.rs", "relay/postgres/tests/oracle_defects.rs",
                          "relay/postgres/src/control.rs", "relay/postgres/src/sql/lexer.rs", "relay/postgres/README.md",
                          "relay/postgres/tests/support/bootstrap.rs"):
            for item in ("postgres-twin-crash-blocks", "postgres-twin-crash-records", "postgres-twin-crash-head",
                         "postgres-twin-crash-mutable"):
                self.assertNotIn(item, ids(unrelated), unrelated)
        for relevant in ("relay/postgres/tests/twin_crash.rs", "relay/postgres/tests/support/twin_pair.rs",
                         "relay/postgres/tests/oracle/crashcap.py", "relay/postgres/cluster.py",
                         "relay/postgres/src/custody.rs",
                         "relay/postgres/src/crash.rs", "relay/postgres/src/gate.rs",
                         "relay/postgres/src/custody/map.rs", "relay/postgres/src/maintenance/attempt.rs",
                         "relay/postgres/src/round/canon.rs", "gates/tiers.toml",
                         # GATE-COVERAGE (audit4 E4-opus-02, E1-opus-01): files every case runs.
                         "relay/postgres/postgresql.conf", "relay/postgres/recovery.py",
                         "relay/postgres/tests/support/mod.rs", "relay/postgres/tests/support/listener.rs",
                         "relay/postgres/src/lib.rs", "relay/postgres/src/capacity.rs",
                         "relay/postgres/src/inventory.rs", "relay/postgres/src/pool/startup.rs",
                         "relay/postgres/src/sql/registry.rs", "relay/postgres/schema.sql", "relay/postgres/roles.sql",
                         "relay/postgres/pool-inventory.sql", "relay/Cargo.lock", "relay/postgres/src/defect.rs"):
            for item in ("postgres-twin-crash-blocks", "postgres-twin-crash-records", "postgres-twin-crash-head",
                         "postgres-twin-crash-mutable"):
                self.assertIn(item, ids(relevant), relevant)
        for admission in ("relay/postgres/src/messages.rs", "relay/postgres/src/custody/hooks.rs",
                          "relay/postgres/tests/support/scanner.rs", "relay/postgres/src/output.rs"):
            for item in ("postgres-twin-crash-blocks", "postgres-twin-crash-records", "postgres-twin-crash-head",
                         "postgres-twin-crash-mutable"):
                self.assertIn(item, ids(admission), admission)

    def test_every_derived_input_of_the_twin_binaries_triggers_its_items(self):
        """GATE-COVERAGE (audit4 E4-opus-02, E1-opus-01): the trigger paths of the four twin-crash items and
        postgres-oracle-defects cover every input derived from the sources (twin_inputs), except the listed
        exclusions, which must not trigger that item. Every exclusion is a real input and every configured path
        names at least one input, so neither list can go stale."""
        items = testsrun.load_items()
        ids = lambda path: [i["id"] for i in longev.required(items, [path])]
        for item, binary in sorted(BINARY.items()):
            inputs = twin_inputs(binary)
            for known in (PG + "recovery.py", PG + "postgresql.conf", PG + "build.py", "gates/postgres-pin.toml",
                          PG + "schema.sql", PG + "tests/support/listener.rs", PG + "src/pool/startup.rs",
                          PG + "tests/oracle/abi.c", PG + "tests/oracle/wal_capture.c", PG + "src/releases.rs",
                          PG + "fetch-bootstraps.sql", PG + "scan-bootstraps.sql",
                          "relay/interface/src/page/bootstrap.rs") + READER_ROOTS:
                self.assertIn(known, inputs, "derivation lost %s" % known)  # the parsers still find the harness
            for path in sorted(inputs):
                with self.subTest(item=item, path=path):
                    if path in EXCLUDED[item]:
                        self.assertNotIn(item, ids(path))
                    else:
                        self.assertIn(item, ids(path))
            self.assertEqual(sorted(set(EXCLUDED[item]) - inputs), [], item)
            configured = next(i for i in items if i["id"] == item)["paths"]
            self.assertEqual([p for p in configured if not any(f.startswith(p) for f in inputs)], [], item)

    def test_the_five_items_share_one_trigger_list_apart_from_their_binary(self):
        """GATE-COVERAGE r2 (E1-opus-01's shared list): with the defect switches and the admission path in every item,
        the five lists differ only in the binary's root file, so they cannot drift apart."""
        paths = {i["id"]: i["paths"] for i in testsrun.load_items() if i["id"] in BINARY}
        root = lambda item: PG + "tests/%s.rs" % BINARY[item]
        shared = {item: sorted(set(p) - {root(item)}) for item, p in paths.items()}
        self.assertEqual(len(set(map(tuple, shared.values()))), 1, shared)
        for item, configured in paths.items():
            self.assertIn(root(item), configured, item)

    def test_the_derivation_finds_the_binary_fixtures_and_named_python_reads(self):
        """review GC-02: on a synthetic tree, an include_str!/include_bytes! fixture of the test binary's own modules and a
        file read through the oracle's HERE name are inputs, like the crate's include_str! and a sibling import."""
        root = Path(helpers.tmpdir(self))
        for rel, text in (
                ("tests/twin_crash.rs", '#[path = "support/twin.rs"]\nmod twin;\n'
                                        'const F: &str = include_str!("fixtures/twin_input.txt");\n'),
                ("tests/support/twin.rs", 'const B: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle/binding.py");'
                                          '\nconst S: &[u8] = include_bytes!("seed.bin");\n'),
                ("tests/oracle/binding.py", "import pathlib\nHERE = pathlib.Path(__file__).resolve().parent\n"
                                            "import crashcap\nABI = str(HERE / 'abi.c')\n"),
                ("tests/oracle/crashcap.py", "X = 1\n"), ("tests/oracle/abi.c", "int x;\n"),
                ("tests/fixtures/twin_input.txt", "x\n"), ("tests/support/seed.bin", "x"),
                ("src/lib.rs", "mod a;\n"), ("src/a.rs", 'const S: &str = include_str!("../schema.sql");\n'),
                ("schema.sql", "SELECT 1;\n")):
            helpers.write(str(root), PG + rel, text)
        with mock.patch.object(common, "ROOT", str(root)):
            inputs = twin_inputs("twin_crash")
        for rel in ("tests/fixtures/twin_input.txt", "tests/support/seed.bin", "tests/oracle/abi.c",
                    "tests/oracle/crashcap.py", "schema.sql", "src/a.rs", "tests/support/twin.rs"):
            self.assertIn(PG + rel, inputs, rel)


class EvidenceTests(unittest.TestCase):
    def problems(self, record, bundle=None):
        return longev.validate(record, [ITEM], FREEZE, DIGESTS, FakeBundle() if bundle is None else bundle)

    def mutate(self, change):
        record = good_record()
        change(record)
        return self.problems(record)

    def runs(self, record):
        return record["checks"][-1]["details"]["items"]

    def test_complete_record_passes(self):
        self.assertEqual(self.problems(good_record()), [])

    def test_passing_configured_superset_is_accepted(self):
        extra = {"id": "python-proofs", "kind": "python-unittest", "tier": "long", "start": "checks", "timeout": 60}
        raw = ("test_check (test_extra.Cases.test_check) ... ok\n\n" + "-" * 70 +
               "\nRan 1 test in 0.001s\n\nOK\n")
        extra_run = passing_run(extra, raw)
        extra_run["command"][0] = "/usr/bin/python3"
        record = good_record([passing_run(ITEM, RAW), extra_run])
        files = {"raw/tests-proofs.log": RAW.encode(), "raw/tests-python-proofs.log": raw.encode()}
        self.assertEqual(longev.validate(record, [ITEM], FREEZE, DIGESTS, FakeBundle(files),
                                         catalog=[ITEM, extra]), [])

    def test_empty_checks_fail(self):
        self.assertTrue(self.mutate(lambda r: r.update(checks=[])))

    def test_omitted_and_duplicate_items_fail(self):
        self.assertTrue(self.mutate(lambda r: self.runs(r).clear()))
        self.assertTrue(self.mutate(lambda r: self.runs(r).append(copy.deepcopy(self.runs(r)[0]))))

    def test_timeout_inconclusive_and_empty_coverage_fail(self):
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0].update(timed_out=True, exit_code=124)))
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0].update(counts={"passed": 0, "failed": 0})))
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0].update(harness_problems=["x"])))
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0].update(quarantined=["t"])))

    def test_other_configuration_tree_or_digest_fails(self):
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0]["config"].update(args=["-p", "other"])))
        self.assertTrue(self.mutate(lambda r: r["source"].update(head_tree="f" * 40)))
        self.assertTrue(self.mutate(lambda r: r["config_sha384"].update({"gates/tiers.toml": "9" * 96})))
        self.assertTrue(self.mutate(lambda r: r["source_validation"].update(unchanged=False)))

    def test_recorded_command_and_cwd_must_match_the_configuration(self):
        """R-8: the right config with a different actual command or cwd is refused."""
        found = self.mutate(lambda r: self.runs(r)[0].update(command=["true"]))
        self.assertTrue(any("recorded command differs" in p for p in found), found)
        found = self.mutate(lambda r: self.runs(r)[0].update(cwd="elsewhere"))
        self.assertTrue(any("recorded cwd" in p for p in found), found)
        online = testsrun.command(ITEM, False)[0]
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0].update(command=online)))  # mode is offline
        record = good_record()
        record["environment"]["cargo_network"] = "online"
        self.runs(record)[0]["command"] = online
        self.assertEqual(self.problems(record), [])
        self.assertTrue(self.mutate(lambda r: r.pop("environment")))

    def test_empty_or_contradictory_results_are_refused(self):
        """R-8: counts are reconciled with per-test results; empty results never pass."""
        found = self.mutate(lambda r: self.runs(r)[0].update(command=["true"], results={}))
        self.assertTrue(found)
        found = self.mutate(lambda r: self.runs(r)[0].update(results={}))
        self.assertTrue(any("contradict" in p for p in found), found)
        failed = dict(self.runs(good_record())[0]["results"], **{"m::t00": "failed"})
        found = self.mutate(lambda r: self.runs(r)[0].update(results=failed))
        self.assertTrue(any("contradict" in p for p in found), found)
        found = self.mutate(lambda r: self.runs(r)[0].update(results=failed, counts={"passed": 11, "failed": 1,
                                                                                    "ignored": 0}))
        self.assertTrue(any("no failure" in p for p in found), found)

    def test_missing_or_mistyped_outcome_fields_are_refused(self):
        for field in ("command", "cwd", "results", "counts", "raw_log", "exit_code", "timed_out"):
            with self.subTest(field=field):
                found = self.mutate(lambda r: self.runs(r)[0].pop(field))
                self.assertTrue(any("missing or mistyped" in p for p in found), found)
        for change in ({"counts": {"passed": "12", "failed": 0, "ignored": 0}}, {"exit_code": False},
                       {"counts": {"passed": 12, "failed": -1, "ignored": 0}}, {"results": {"m::t00": "skipped"}},
                       {"timed_out": 0}, {"command": "cargo test"}):
            with self.subTest(change=change):
                self.assertTrue(self.mutate(lambda r: self.runs(r)[0].update(change)))

    def test_raw_log_must_be_in_the_bundle_and_reproduce_the_results(self):
        """R-6 / R-8: the validated outcomes are bound to the raw evidence."""
        self.assertTrue(any("no evidence bundle" in p for p in longev.validate(good_record(), [ITEM], FREEZE,
                                                                                DIGESTS, None)))
        found = self.problems(good_record(), FakeBundle({}))
        self.assertTrue(any("missing from the evidence bundle" in p for p in found), found)
        found = self.problems(good_record(), FakeBundle({"raw/tests-proofs.log": RAW.encode() + b"x"}))
        self.assertTrue(any("does not match its recorded SHA-384" in p for p in found), found)
        other = RAW.replace("m::t11 ... ok", "m::t11 ... FAILED").replace("12 passed; 0 failed", "11 passed; 1 failed")
        record = good_record()
        self.runs(record)[0]["raw_log"]["sha384"] = common.sha384_bytes(other.encode())
        found = self.problems(record, FakeBundle({"raw/tests-proofs.log": other.encode()}))
        self.assertTrue(any("does not reproduce" in p for p in found), found)
        self.assertTrue(self.mutate(lambda r: self.runs(r)[0]["raw_log"].update(file="../outside.log")))

    def stored(self, raw, *, recompute=True, **fields):
        """Problems of an otherwise complete record whose bound raw log is `raw` (its digest matches) and whose totals
        describe the replaced run (recompute=False keeps the totals of the original 12 passing tests)."""
        record = good_record()
        self.runs(record)[0].update(fields, raw_log={"file": "raw/tests-proofs.log",
                                                     "sha384": common.sha384_bytes(raw.encode())})
        if recompute:
            record["checks"][-1]["details"].update(testcheck.outcome_summary([], self.runs(record)[0]["results"])[1])
        return self.problems(record, FakeBundle({"raw/tests-proofs.log": raw.encode()}))

    NOT_REPRODUCED = ["proofs: raw log raw/tests-proofs.log does not reproduce the recorded per-test results"]

    def test_stored_verdict_that_contradicts_its_counters_is_refused(self):
        """GATES-FIX-1 DR-14 (catalog G01): the record presents the raw log's own named outcomes as a valid pass."""
        self.assertEqual(self.stored(RAW), [])
        failed_word = RAW.replace("test result: ok.", "test result: FAILED.")
        self.assertEqual(testsrun.parse_libtest(failed_word)[0], self.runs(good_record())[0]["results"])
        self.assertEqual(self.stored(failed_word), self.NOT_REPRODUCED)
        # `ok` with a failure: the record hides the failure, or presents it as named.
        ok_word = RAW.replace("m::t11 ... ok", "m::t11 ... FAILED").replace("12 passed; 0 failed", "11 passed; 1 failed")
        self.assertEqual(self.stored(ok_word), self.NOT_REPRODUCED)
        named = testsrun.parse_libtest(ok_word)[0]
        self.assertEqual(named["proofs::m::t11"], "failed")
        self.assertEqual(self.stored(ok_word, results=named, counts={"passed": 11, "failed": 1, "ignored": 0}),
                         ["proofs: needs passing tests and no failure (passed 11, failed 1)"] + self.NOT_REPRODUCED)

    def test_a_coherent_stored_failure_is_refused_for_the_failure_alone(self):
        raw = RAW.replace("m::t11 ... ok", "m::t11 ... FAILED").replace("ok. 12 passed; 0 failed",
                                                                         "FAILED. 11 passed; 1 failed")
        self.assertEqual(self.stored(raw, results=testsrun.parse_libtest(raw)[0],
                                     counts={"passed": 11, "failed": 1, "ignored": 0}),
                         ["proofs: needs passing tests and no failure (passed 11, failed 1)"])

    def test_stored_suite_boundary_damage_is_refused(self):
        """GATES-FIX-1 DR-14 (catalog G02): the named outcomes still equal the record's."""
        summary = "test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
        announced = "running 12 tests\n"
        for label, raw in (
                ("no announcement", RAW.replace(announced, "")),
                ("identical announcement", RAW.replace(announced, announced * 2)),
                ("conflicting announcement", RAW.replace(announced, announced + "running 13 tests\n")),
                ("identical summary", RAW.replace(summary, summary * 2)),
                ("conflicting summary", RAW.replace(summary, summary + summary.replace("12 passed", "11 passed"))),
                ("orphan summary", summary + RAW),
                ("no summary", RAW.replace(summary, ""))):
            with self.subTest(damage=label):
                results, _, problems = testsrun.parse_libtest(raw)
                self.assertEqual(results, self.runs(good_record())[0]["results"])
                self.assertEqual(len(problems), 1, problems)
                self.assertEqual(self.stored(raw), self.NOT_REPRODUCED)

    def test_stored_interleaved_text_is_refused_only_when_it_is_a_summary(self):
        marker = "test m::t05 ... ok\n"
        summary = "test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
        self.assertEqual(self.stored(RAW.replace(marker, "child: " + summary + marker)), [])
        self.assertEqual(self.stored(RAW.replace(marker, summary + marker)), self.NOT_REPRODUCED)

    def test_a_zero_test_record_is_refused_for_zero_passing_tests(self):
        """Catalog G04: the zero-test output, counts, command and digest are all valid and consistent."""
        raw = ("     Running unittests src/lib.rs (target/debug/deps/proofs-0123456789abcdef)\n\nrunning 0 tests\n\n"
               "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 12 filtered out\n\n")
        self.assertEqual(testsrun.parse_libtest(raw), ({}, {"passed": 0, "failed": 0, "ignored": 0}, []))
        zero = {"results": {}, "counts": {"passed": 0, "failed": 0, "ignored": 0}}
        self.assertEqual(self.stored(raw, **zero), ["proofs: needs passing tests and no failure (passed 0, failed 0)"])
        with mock.patch.object(longev, "outcome_problems", return_value=[]):
            self.assertEqual(self.stored(raw, **zero), [])  # nothing else refuses it

    def test_a_record_of_only_ignored_tests_is_refused(self):
        raw = RAW.replace(" ... ok\n", " ... ignored\n").replace("12 passed; 0 failed; 0 ignored",
                                                                 "0 passed; 0 failed; 12 ignored")
        results = testsrun.parse_libtest(raw)[0]
        counts = {"passed": 0, "failed": 0, "ignored": 12}
        self.assertEqual(self.stored(raw, results=results, counts=counts),
                         ["proofs: needs passing tests and no failure (passed 0, failed 0)"])
        one = raw.replace("m::t00 ... ignored", "m::t00 ... ok").replace("0 passed; 0 failed; 12", "1 passed; 0 failed; 11")
        fields = {"results": testsrun.parse_libtest(one)[0], "counts": {"passed": 1, "failed": 0, "ignored": 11}}
        self.assertEqual(self.stored(one, **fields), [])
        self.assertEqual(self.stored(one, recompute=False, **fields),
                         ["the tests summary contradicts the verified runs"])
        with mock.patch.object(testcheck, "summary_problems", return_value=[]):
            self.assertEqual(self.stored(one, recompute=False, **fields), [])  # nothing else refuses the old totals

    def test_fast_split_evidence_derives_the_partition_command(self):
        items = {item["id"]: item for item in testsrun.load_items()}
        concurrency = {"available_cpus": 3}
        partition = items["relay-proto-fast-rounds"]
        argv, cwd = testsrun.command(partition, True, concurrency=concurrency)
        self.assertIn("rounds::", argv)
        self.assertIn("--test-threads=3", argv)
        self.assertEqual(longev.command_problems(partition, {"command": argv, "cwd": cwd}, True, concurrency), [])
        other, _ = testsrun.command(items["relay-proto-fast-gate"], True, concurrency=concurrency)
        self.assertEqual(longev.command_problems(partition, {"command": other, "cwd": cwd}, True, concurrency),
                         ["recorded command differs from the one the candidate configuration derives"])

    def test_bundle_references_are_checked(self):
        bundle = evbundle.Bundle("long.json", b"{}", "long.d", {})
        bundle.record = good_record()
        self.assertEqual(evbundle.problems(bundle), ["referenced evidence file is missing from the bundle: "
                                                     "raw/tests-proofs.log"])
        bundle.files = {"raw/tests-proofs.log": RAW.encode()}
        self.assertEqual(evbundle.problems(bundle), [])

    def test_candidate_items_come_from_the_candidate_commit(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(root, "gates/tiers.toml", '[[test]]\nid = "x"\ntier = "long"\nkind = "cargo"\n'
                                                'workspace = "w"\ntimeout = 5\n')
        helpers.git(root, "add", "-A")
        helpers.git(root, "commit", "-q", "-m", "c")
        helpers.write(root, "gates/tiers.toml", "# edited in the invoking worktree only\n")
        code, out = helpers.run_py(self, root, "from lib import longev\nprint([i['id'] for i in "
                                               "longev.candidate_items('HEAD')])\n")
        self.assertEqual(code, 0, out)
        self.assertIn("['x']", out)

    def test_a_candidate_with_an_empty_renamed_or_missing_registry_is_refused(self):
        """GATE-COVERAGE r4 (F6-gpt-01): merge reads the candidate's registry to choose Long obligations; an empty,
        renamed or missing one is refused instead of yielding none. Red on 85bd557d."""
        for label, content in (("renamed", '[[tests]]\nid = "x"\ntier = "long"\nkind = "cargo"\nworkspace = "w"\n'
                                           'timeout = 5\n'), ("empty", "test = []\n"), ("missing", None)):
            with self.subTest(registry=label):
                root = helpers.scratch_repo(self, with_machinery=True)
                helpers.write(root, "README.md", "x\n")
                if content is not None:
                    helpers.write(root, "gates/tiers.toml", content)
                helpers.git(root, "add", "-A")
                helpers.git(root, "commit", "-q", "-m", "c")
                code, out = helpers.run_py(self, root, "from lib import longev\nprint(longev.candidate_items('HEAD'))\n")
                self.assertNotEqual(code, 0, out)
                self.assertIn("ValueError", out)


class StoredUnittestTests(unittest.TestCase):
    """GATES-FIX-1 DR-13 (catalog G03, G04): stored Python unittest runs, including a required identity."""

    ITEM = {"id": "network-build-boundaries", "tier": "full", "kind": "python-unittest",
            "start": "scripts/network_checks", "timeout": 1200}
    REQUIRED_ID = "network-build-boundaries::test_network.NetworkBuilds.test_independent_fixture"
    NEIGHBOUR_ID = "network-build-boundaries::test_network.NetworkBuilds.test_other"
    NEIGHBOUR = "test_other (test_network.NetworkBuilds) ... ok\n"
    NAME = "test_independent_fixture (test_network.NetworkBuilds) ... "
    RAW_LOG = "raw/tests-network-build-boundaries.log"
    NOT_REPRODUCED = ("network-build-boundaries: raw log %s does not reproduce the recorded per-test results" % RAW_LOG)

    @staticmethod
    def raw(methods, footer):
        return methods + "\n" + "-" * 70 + "\nRan %d tests in 0.001s\n\n%s\n" % (methods.count(" ... "), footer)

    def problems(self, raw, results, counts):
        run = {"id": self.ITEM["id"], "config": testsrun.item_config(self.ITEM),
               "command": ["/usr/bin/python3"] + testsrun.command(self.ITEM, True, python="python3")[0][1:], "cwd": ".",
               "exit_code": 0, "seconds": 1.5, "timed_out": False, "counts": counts, "results": results,
               "harness_problems": [], "quarantined": [],
               "raw_log": {"file": self.RAW_LOG, "sha384": common.sha384_bytes(raw.encode())}}
        record = {"environment": {"cargo_network": "offline"},
                  "checks": [{"name": "tests:full", "status": "pass", "details": {"items": [run]}}]}
        return longev.tier_runs_problems(record, "full", [self.ITEM], FakeBundle({self.RAW_LOG: raw.encode()}))

    def required(self, words):
        return "network-build-boundaries: network-build-boundaries: required check %s %s" % (self.REQUIRED_ID, words)

    def test_passing_required_identity_is_accepted(self):
        self.assertEqual(self.problems(self.raw(self.NEIGHBOUR + self.NAME + "ok\n", "OK"),
                                       {self.NEIGHBOUR_ID: "ok", self.REQUIRED_ID: "ok"},
                                       {"passed": 2, "failed": 0, "ignored": 0}), [])

    def test_neighbour_expected_failure_is_accepted_when_counted_as_one(self):
        raw = self.raw(self.NAME + "ok\n" + self.NEIGHBOUR.replace("ok\n", "expected failure\n"), "OK (expected failures=1)")
        self.assertEqual(self.problems(raw, {self.NEIGHBOUR_ID: "expected_failure", self.REQUIRED_ID: "ok"},
                                       {"passed": 1, "failed": 0, "ignored": 0, "expected_failures": 1}), [])

    def test_older_record_that_counts_an_expected_failure_as_a_pass_is_refused(self):
        raw = self.raw(self.NAME + "ok\n" + self.NEIGHBOUR.replace("ok\n", "expected failure\n"), "OK (expected failures=1)")
        self.assertEqual(self.problems(raw, {self.NEIGHBOUR_ID: "ok", self.REQUIRED_ID: "ok"},
                                       {"passed": 2, "failed": 0, "ignored": 0}), [self.NOT_REPRODUCED])
        # The new outcome name with the old counts is refused too, with or without a zero for the missing count.
        for old in ({}, {"expected_failures": 0}):
            found = self.problems(raw, {self.NEIGHBOUR_ID: "expected_failure", self.REQUIRED_ID: "ok"},
                                  dict({"passed": 2, "failed": 0, "ignored": 0}, **old))
            self.assertEqual(len(found), 1, found)
            self.assertIn("contradict the per-test results", found[0])

    def test_mistyped_expected_failure_counts_and_outcomes_are_refused(self):
        raw = self.raw(self.NAME + "ok\n", "OK")
        base = {"passed": 1, "failed": 0, "ignored": 0}
        self.assertEqual(self.problems(raw, {self.REQUIRED_ID: "ok"}, dict(base, expected_failures=0)), [])
        for value in (-1, True, "0", None, 0.0):
            with self.subTest(expected_failures=value):
                self.assertEqual(self.problems(raw, {self.REQUIRED_ID: "ok"}, dict(base, expected_failures=value)),
                                 ["network-build-boundaries: missing or mistyped outcome field(s): counts.expected_failures"])
        for status in ("expected failure", "xfail", "skipped", "passed"):
            with self.subTest(status=status):
                self.assertEqual(self.problems(raw, {self.REQUIRED_ID: status}, base),
                                 ["network-build-boundaries: missing or mistyped outcome field(s): results values"])

    def test_required_identity_that_only_expectedly_fails_or_skips_is_refused(self):
        for status, footer, outcome, extra, words in (
                ("expected failure", "OK (expected failures=1)", "expected_failure",
                 {"ignored": 0, "expected_failures": 1}, "had an expected failure"),
                ("skipped 'public fixture'", "OK (skipped=1)", "ignored", {"ignored": 1}, "was skipped")):
            with self.subTest(status=status):
                raw = self.raw(self.NEIGHBOUR + self.NAME + status + "\n", footer)
                self.assertEqual(self.problems(raw, {self.NEIGHBOUR_ID: "ok", self.REQUIRED_ID: outcome},
                                               dict({"passed": 1, "failed": 0}, **extra)), [self.required(words)])
                alone = self.raw(self.NAME + status + "\n", footer)
                self.assertEqual(self.problems(alone, {self.REQUIRED_ID: outcome}, dict({"passed": 0, "failed": 0}, **extra)),
                                 ["network-build-boundaries: needs passing tests and no failure (passed 0, failed 0)",
                                  self.required(words)])

    def test_footer_mismatch_is_refused_although_the_named_outcomes_match(self):
        methods = self.NAME + "ok\n" + self.NEIGHBOUR.replace("ok\n", "skipped 'public fixture'\n")
        results = {self.NEIGHBOUR_ID: "ignored", self.REQUIRED_ID: "ok"}
        counts = {"passed": 1, "failed": 0, "ignored": 1}
        self.assertEqual(self.problems(self.raw(methods, "OK (skipped=1)"), results, counts), [])
        for footer in ("OK", "OK (skipped=2)", "OK (expected failures=1)", "OK (skipped=1, expected failures=1)"):
            with self.subTest(footer=footer):
                self.assertEqual(self.problems(self.raw(methods, footer), results, counts), [self.NOT_REPRODUCED])

    def test_a_passing_neighbour_cannot_satisfy_a_missing_required_identity(self):
        """Catalog G04: everything else in the record is valid."""
        raw, results, counts = (self.raw(self.NEIGHBOUR, "OK"), {self.NEIGHBOUR_ID: "ok"},
                                {"passed": 1, "failed": 0, "ignored": 0})
        self.assertEqual(self.problems(raw, results, counts), [self.required("did not run")])
        with mock.patch.object(testsrun, "required_problems", return_value=[]):
            self.assertEqual(self.problems(raw, results, counts), [])  # nothing else refuses it


if __name__ == "__main__":
    unittest.main()
