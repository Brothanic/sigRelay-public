"""Long-tier obligations at merge (process 4, 6.1 step 2).

The obligation set comes from both frozen registries (accepted base and candidate). A long item is an obligation unless it says `obligation = false`
(informational, for example the frozen pre-cleanup suite: its quarantined failures are
debt and can never count as a pass). An obligation is required when the change touches
its `paths`, its workspace, or the machinery that defines or runs it.

Any Long record, supplied or produced by merge, is validated against that set: exact
candidate tree, clean and unchanged source, the candidate's configuration digests, and
for every required item exactly one run with the reviewed configuration, the command and
cwd that configuration derives in the recorded execution mode, every outcome field with
its type, exit 0, no timeout, no harness problem, non-empty per-test results that
reconcile with the counts (no failure, no quarantine), and a raw log in the evidence
bundle that hashes to its reference and parses to the same results (R-6, R-8). The
per-run part (tier_runs_problems) is shared with scripts/health for Fast/Full (F-2).
"""

import hashlib

from . import common, evbundle, gatepolicy, gateresults, pathtriggers, sources, testcheck, testsrun

MACHINERY = ("gates/tiers.toml", "gates/known-failures.toml", "gates/lifecycle.toml", gatepolicy.PATH, "scripts/",
             "rust-toolchain.toml", ".cargo/config", ".cargo/config.toml")
CONFIG_FILES = ("gates/tiers.toml", "gates/known-failures.toml", "gates/lifecycle.toml")


def candidate_items(candidate):
    """GATE-COVERAGE r4 (F6-gpt-01): a candidate without a registry, or with an empty or renamed one, is refused
    rather than read as having no Long obligation."""
    data = sources.Source(candidate).read("gates/tiers.toml")
    if data is None:
        raise ValueError("candidate has no gates/tiers.toml")
    return testsrun.load_items(text=data.decode("utf-8"))


def candidate_digests(candidate):
    out = {}
    for rel in CONFIG_FILES:
        data = sources.Source(candidate).read(rel)
        out[rel] = hashlib.sha384(data).hexdigest() if data is not None else None
    return out


def required(items, paths):
    """Long obligation items the changed paths require."""
    out = []
    for item in testsrun.items_for("long", items):
        if item.get("obligation", True) is False:
            continue
        if pathtriggers.matches(item, paths, MACHINERY, workspace=True):
            out.append(item)
    return out


# Scheduling knobs and selection paths can change without replacing the tests.
_SELECTION_ONLY = {"paths", "trigger_workspace", "timeout", "cleanup_grace", "test_threads"}


def required_union(base_items, candidate_items, paths):
    """Select against both registries and return runnable candidate items in registry order.

    A required accepted item must still run the same test selection. Review of a
    replacement policy needs an explicit transition before this guard can admit it.
    """
    base_required = required(base_items, paths)
    candidate_long = testsrun.items_for("long", candidate_items)
    by_id = {i["id"]: i for i in candidate_long}
    wanted = {i["id"] for i in required(candidate_long, paths)}
    for item in base_required:
        item_id = item["id"]
        current = by_id.get(item_id)
        require_same_definition(item, current)
        wanted.add(item_id)
    return [i for i in candidate_long if i["id"] in wanted]


def require_same_definition(item, current):
    item_id = item["id"]
    if current is None or current.get("obligation", True) is False:
        raise ValueError("required Long item %s was removed or reclassified" % item_id)
    keys = (testsrun.item_config(item).keys() | testsrun.item_config(current).keys()) - _SELECTION_ONLY - {"obligation"}
    if any(item.get(k) != current.get(k) for k in keys):
        raise ValueError("required Long item %s was removed, reclassified or changed what it runs" % item_id)


def binding_items(items):
    return {i["id"]: i for i in testsrun.items_for("long", items) if i.get("obligation", True) is not False}


def triggering_paths(item, paths):
    return {path for path in paths if pathtriggers.matches(item, [path], MACHINERY, workspace=True)}


def full_roster(base_items, candidate_items):
    """Keep every predecessor Full selection and execution definition."""
    roster = testsrun.items_for("full", candidate_items)
    by_id = {item["id"]: testsrun.item_config(item) for item in roster}
    schedule = _SELECTION_ONLY | {"tier", "covered_in_full"}
    for item in testsrun.items_for("full", base_items):
        previous = testsrun.item_config(item)
        current = by_id.get(item["id"])
        if current is None or any(previous.get(k) != current.get(k) for k in (previous.keys() | current.keys()) - schedule):
            raise ValueError("required Full item %s was removed or changed what it runs; review a registry transition"
                             % item["id"])
    return roster


_SCHEDULE = {"paths", "trigger_workspace", "timeout", "cleanup_grace", "test_threads", "tier", "covered_in_full"}
_SELECTION = {"id", "filters", "skip", "include", "exclude", "identity_prefix", "workers"}


def _broad_enough(tier, old, new):
    """Every path triggering the predecessor also triggers this successor."""
    if tier == "full":
        return True
    before, after = list(old.get("paths", [])), list(new.get("paths", []))
    if tier == "fast" and not after:
        return True
    if tier == "long":
        if old.get("workspace") and old.get("trigger_workspace", True):
            before.append(old["workspace"].rstrip("/") + "/")
        if new.get("workspace") and new.get("trigger_workspace", True):
            after.append(new["workspace"].rstrip("/") + "/")
    return (tier != "fast" or bool(before)) and all(path.startswith(tuple(after)) for path in before)


def _selection(item):
    if item["kind"] == "cargo":
        includes, skips, options = testsrun.libtest_selection(item)
        return includes, (frozenset(skips), options - {"--skip", "--test-threads"})
    return item.get("include", []), (frozenset(item.get("exclude", [])), item.get("identity_prefix", item["id"]))


def _covers(tier, old, new_items):
    """Prove a rename or a union of selectors without running candidate code.

    The producer, target, profile, exclusions and execution mode are held
    constant. Inclusion lists are disjunctions; an unrestricted predecessor
    needs an unrestricted successor. Each successor keeps the old triggers.
    """
    old_config = {k: v for k, v in old.items() if k not in _SCHEDULE | _SELECTION}
    old_include, old_select = _selection(old)
    successors = []
    for new in new_items:
        if old_config != {k: v for k, v in new.items() if k not in _SCHEDULE | _SELECTION} or \
                not _broad_enough(tier, old, new):
            return False
        include, select = _selection(new)
        if select != old_select:
            return False
        successors.append(include)
    return bool(successors) and (any(not include for include in successors) or
                                 bool(old_include) and set(old_include) <= set().union(*successors))


def require_catalog_transition(base_items, candidate_items, policy, before_digest, after_digest):
    transition = policy.registry_transition
    mapping = {}
    if transition and (transition["base_sha384"], transition["candidate_sha384"]) == (before_digest, after_digest):
        mapping = transition["items"]
    for tier in gatepolicy.TIERS:
        old = testsrun.items_for(tier, base_items)
        new = {item["id"]: item for item in testsrun.items_for(tier, candidate_items)}
        if tier == "long":
            old = [item for item in old if item.get("obligation", True)]
            new = {item_id: item for item_id, item in new.items() if item.get("obligation", True)}
        for item in old:
            same = new.get(item["id"])
            if same is not None and _covers(tier, item, [same]):
                continue
            successors = mapping.get(item["id"], [])
            if not successors or any(key not in new for key in successors) or \
                    not _covers(tier, item, [new[key] for key in successors]):
                raise ValueError("predecessor %s item %s needs a coverage-preserving registry transition" %
                                 (tier, item["id"]))


def long_items(record, catalog):
    """Derive every executed item, including a supplied record's extra items."""
    argv = record.get("argv")
    if not isinstance(argv, list) or not all(isinstance(arg, str) for arg in argv):
        raise ValueError("the Long record has no command-line selection")
    only, long = set(), False
    tokens = iter(argv)
    for token in tokens:
        flag, equal, value = token.partition("=")
        if flag in ("--log", "--only"):
            value = value if equal else next(tokens, "")
            if not value or value.startswith("--"):
                raise ValueError("missing value for %s in the Long record" % flag)
            if flag == "--only":
                only.add(value)
        elif token == "--long" and not long:
            long = True
        elif token != "--online":
            raise ValueError("unexpected option in the Long record")
    available = testsrun.items_for("long", catalog)
    if not long or only - {item["id"] for item in available}:
        raise ValueError("the Long command does not select configured items")
    return [item for item in available if not only or item["id"] in only]


def long_preflight_problems(checks):
    toolchain, known = (next(c for c in checks if c["step"] == step).get("details")
                        for step in ("toolchain", "known-failures"))
    if not isinstance(toolchain, dict) or not isinstance(known, dict):
        return ["Long preflight details are missing"]
    if not all(isinstance(toolchain.get(k), str) and toolchain[k] for k in ("pinned", "rustc")) or \
            toolchain["pinned"] != toolchain["rustc"] or known.get("problems") != []:
        return ["Long preflight details do not describe successful toolchain and known-failure checks"]
    return []


def validate(record, items, freeze, digests, bundle=None, *, full=None, catalog=None, entries=(), policy=None):
    """Problems that stop record from proving the required long obligations for freeze.

    bundle (evbundle.Bundle of this record) supplies the raw logs every run must be bound to."""
    if not items:
        return []
    src = record.get("source") or {}
    validation = record.get("source_validation") or {}
    problems = []
    if record.get("tier") != "long" or record.get("result") != "pass":
        problems.append("not a passing long-tier record (result %s)" % record.get("result"))
    if src.get("head") != freeze["candidate"] or src.get("head_tree") != freeze["tree"] or src.get("dirty") is not False:
        problems.append("does not describe the clean candidate commit and tree")
    if validation.get("unchanged") is not True or record.get("source_final") != src:
        problems.append("source inputs were not verified unchanged during the run")
    if record.get("config_sha384") != digests:
        problems.append("test configuration digests differ from the candidate's")
    checks = record.get("checks")
    check_frozen_scope = policy is not None
    policy = policy or gatepolicy.legacy()
    problems += gatepolicy.plan_problems(record, "long", policy)
    if problems:
        return problems
    problems += long_preflight_problems(checks)
    if check_frozen_scope and bundle is not None:
        problems += gateresults.problems(bundle, freeze["candidate"], policy)
    try:
        executed = long_items(record, items if catalog is None else catalog)
    except ValueError as err:
        return [str(err)]
    if {item["id"] for item in items} - {item["id"] for item in executed}:
        problems.append("the Long record omits required items")
    details = checks[-1].get("details")
    runs = details.get("items") if isinstance(details, dict) else None
    if not isinstance(runs, list) or any(not isinstance(run, dict) for run in runs) or \
            [run.get("id") for run in runs] != [item["id"] for item in executed]:
        return problems + ["the Long runs differ from the configured command selection"]
    if details.get("path_skipped") != [] or details.get("path_skip_reason") is not None:
        problems.append("Long does not support path-skipped items")
    problems += tier_runs_problems(record, "long", executed, bundle, bound=bool(policy.receipt),
                                   mandates=policy.required)
    return problems or (testcheck.summary_problems(details, entries) + ignored_roster_problems(record, executed, full))


def tier_runs_problems(record, tier, items, bundle, *, quarantine=None, bound=False, mandates=testsrun.REQUIRED):
    """Problems that stop the record's single passing tests:<tier> check from proving that
    every item in items ran and passed: the execution mode, the evidence bundle, then
    run_problems for each item. Shared by merge (Long obligations) and scripts/health
    (Fast/Full at the clean milestone, F-2)."""
    problems = []
    network = (record.get("environment") or {}).get("cargo_network")
    if network not in ("offline", "online"):
        problems.append("the record does not state its execution mode (environment.cargo_network)")
    if bundle is None:
        problems.append("no evidence bundle (record, raw logs and reports) was supplied")
    tests = [c for c in record.get("checks") or [] if isinstance(c, dict) and c.get("name") == "tests:" + tier]
    if len(tests) != 1 or tests[0].get("status") != "pass":
        return problems + ["no single passing tests:%s check" % tier]
    runs = (tests[0].get("details") or {}).get("items") or []
    seen, cargo_digests = set(), set()
    for run in runs:
        results = run.get("results") if isinstance(run, dict) else None
        if not isinstance(results, dict):
            continue
        identities = {name for name in results if isinstance(name, str)}
        if seen & identities:
            problems.append("duplicate test identity across items")
        seen.update(identities)
        if tier == "long" and isinstance(run.get("config"), dict) and run["config"].get("kind") == "cargo":
            raw = run.get("raw_log")
            digest = raw.get("sha384") if isinstance(raw, dict) else None
            if isinstance(digest, str):
                if digest in cargo_digests:
                    problems.append("Cargo raw transcript is repeated across Long items")
                cargo_digests.add(digest)
    for item in items:
        mine = [r for r in runs if isinstance(r, dict) and r.get("id") == item["id"]]
        problems += ["%s: %s" % (item["id"], p) for p in run_problems(item, mine, network == "offline", bundle,
                (record.get("environment") or {}).get("concurrency"), quarantine=quarantine, bound=bound,
                mandates=mandates)]
    return problems


FIELDS = (("id", str), ("config", dict), ("command", list), ("cwd", str), ("exit_code", int),
          ("seconds", (int, float)), ("timed_out", bool), ("counts", dict), ("results", dict),
          ("harness_problems", list), ("quarantined", list), ("raw_log", dict))
STATUS_COUNT = testsrun.OUTCOME_COUNT


def _typed(run):
    bad = [k for k, kind in FIELDS if k not in run or not isinstance(run[k], kind) or
           (kind is int and isinstance(run[k], bool))]
    counts = run.get("counts") if isinstance(run.get("counts"), dict) else {}
    if any(not isinstance(counts.get(k), int) or isinstance(counts.get(k), bool) or counts.get(k) < 0
           for k in ("passed", "failed", "ignored")):
        bad.append("counts.passed/failed/ignored")
    expected = counts.get("expected_failures", 0)
    if type(expected) is not int or expected < 0:
        bad.append("counts.expected_failures")
    results = run.get("results") if isinstance(run.get("results"), dict) else {}
    if any(not isinstance(k, str) or not isinstance(v, str) or v not in STATUS_COUNT for k, v in results.items()):
        bad.append("results values")
    return ["missing or mistyped outcome field(s): %s" % ", ".join(bad)] if bad else []


def command_problems(item, run, offline, concurrency=None):
    """The recorded command and cwd must be the ones the candidate configuration derives."""
    try:
        argv, cwd = testsrun.command(item, offline, python="python3", concurrency=concurrency)
    except (ValueError, TypeError):
        return ["invalid recorded concurrency for item command"]
    cmd = run["command"]
    if item["kind"] == "python-unittest":
        same = len(cmd) == len(argv) and cmd[1:] == argv[1:] and isinstance(cmd[0], str) and \
            cmd[0].startswith("/") and cmd[0].rsplit("/", 1)[-1].startswith("python")
    else:
        same = cmd == argv
    out = [] if same else ["recorded command differs from the one the candidate configuration derives"]
    return out + ([] if run["cwd"] == cwd else ["recorded cwd %r is not the item's %r" % (run["cwd"], cwd)])


def outcome_problems(run, *, strict=True):
    """Per-test results must reconcile with the counts."""
    tally = dict.fromkeys(STATUS_COUNT.values(), 0)
    for status in run["results"].values():
        tally[STATUS_COUNT[status]] += 1
    counts = {k: run["counts"].get(k, 0) for k in tally}
    problems = []
    if counts != tally:
        problems.append("counts %s contradict the per-test results %s" % (counts, tally))
    if strict and (not tally["passed"] or tally["failed"] or counts["failed"]):
        problems.append("needs passing tests and no failure (passed %d, failed %d)" % (tally["passed"],
                                                                                    tally["failed"]))
    return problems


def raw_problems(item, run, bundle, *, bound=False):
    """The run's raw log is in the bundle, hashes to its reference and parses to the same results."""
    if bundle is None:
        return []
    rel, digest = run["raw_log"].get("file"), run["raw_log"].get("sha384")
    data = bundle.files.get(rel) if evbundle.safe_rel(rel) else None
    if data is None:
        return ["raw log %r is missing from the evidence bundle" % (rel,)]
    if rel != "raw/" + testsrun.item_log_name(item):
        return ["raw log does not belong to this item"]
    if common.sha384_bytes(data) != digest:
        return ["raw log %s does not match its recorded SHA-384" % rel]
    text = data.decode("utf-8", errors="replace")
    if bound or text.startswith("sigrelay-test-launch-v1 "):
        header, _, text = text.partition("\n")
        if header != testsrun.launch_header(item, run["command"], run["cwd"]):
            return ["raw log does not match the recorded item launch"]
    results, _, problems = testsrun.parse(item, text, require_selection=bound)
    if problems or results != run["results"]:
        return ["raw log %s does not reproduce the recorded per-test results" % rel]
    return []


def cargo_selector(item):
    """Cargo target and libtest name selection, as a predicate on qualified ids."""
    args = item.get("args", [])
    targets, packages = set(), set()
    for index, arg in enumerate(args):
        flag, equal, value = arg.partition("=")
        value = value if equal else (args[index + 1] if index + 1 < len(args) else "")
        if flag in ("--test", "--bin", "--bench", "--example"):
            targets.add(value.replace("-", "_"))
        elif flag in ("-p", "--package"):
            packages.add(value.replace("-", "_"))
    if "--lib" in args:
        targets.update(packages)
    includes, skips, options = testsrun.libtest_selection(item)
    exact = "--exact" in options
    prefix = item["identity_namespace"] + "::" if item.get("identity_namespace") else ""

    def selected(identity):
        suite, sep, name = identity.removeprefix(prefix).partition("::")
        return (identity.startswith(prefix) and bool(sep) and (not targets or suite in targets)
                and (not includes or any(name == word if exact else word in name for word in includes))
                and not any(name == word if exact else word in name for word in skips))

    return selected


def selection_problems(item, results):
    """Check that the outcomes belong to the configured test selection."""
    if item["kind"] == "cargo":
        if not all(map(cargo_selector(item), results)):
            return ["test identity does not satisfy the configured Cargo target or libtest filters"]
    elif item.get("include") or item.get("exclude"):
        prefix = item.get("identity_prefix", item["id"]) + "::"
        for identity in results:
            method, _, _ = identity.removeprefix(prefix).partition(" ")
            if (not identity.startswith(prefix)
                    or (item.get("include") and not testsrun.unittest_matching(method, item["include"]))
                    or testsrun.unittest_matching(method, item.get("exclude", []))):
                return ["test identity does not satisfy the configured unittest selection"]
    return []


def ignored_only(item):
    return item["kind"] == "cargo" and "--ignored" in testsrun.libtest_selection(item)[2]


def discovery_key(item):
    return item.get("workspace"), item.get("identity_namespace")


def missing_full_discovery(items, full_items):
    """IDs with no Full Cargo item that can report their ignored tests."""
    discovery = {discovery_key(item) for item in full_items
                 if item["kind"] == "cargo"
                 and not (testsrun.libtest_selection(item)[2] & {"--ignored", "--include-ignored"})}
    return [item["id"] for item in items if ignored_only(item) and discovery_key(item) not in discovery]


def ignored_discovery(items, full):
    """Select each ignored-only item's expected identities from verified Full."""
    full_runs = [run for check in full["checks"] if check["name"] == "tests:full"
                 for run in check["details"]["items"]] if full is not None else []
    rosters = {}
    for item in items:
        if not ignored_only(item):
            continue
        selected = cargo_selector(item)
        rosters[item["id"]] = {name for run in full_runs
                               if run["config"].get("kind") == "cargo"
                               and discovery_key(run["config"]) == discovery_key(item)
                               for name, status in run["results"].items() if status == "ignored" and selected(name)}
    return rosters


def deferred_discovery_problems(items, full):
    """Report unprovable ignored-only items from the admission's verified Full."""
    seen, overlapping, problems = {}, set(), []
    for item_id, expected in ignored_discovery(items, full).items():
        if not expected:
            problems.append("%s: Full discovered no selected ignored tests" % item_id)
        for identity in expected:
            first = seen.setdefault(identity, item_id)
            if first != item_id:
                overlapping.update((first, item_id))
    if overlapping:
        problems.append("Full ignored discovery overlaps across Long items: " + ", ".join(sorted(overlapping)))
    return problems


def ignored_roster_problems(record, items, full):
    """Each ignored-only selection must match the verified Full discovery roster."""
    runs = {run["id"]: run for check in record["checks"] if check["name"] == "tests:long"
            for run in check["details"]["items"]}
    problems = []
    for item_id, expected in ignored_discovery(items, full).items():
        results = runs[item_id]["results"]
        actual = {name for name, status in results.items() if status == "ok"}
        if not expected or actual != expected or actual != results.keys():
            problems.append("%s: Long results differ from the selected Full ignored roster" % item_id)
    return problems


def run_problems(item, runs, offline, bundle=None, concurrency=None, *, quarantine=None, bound=False,
                 mandates=testsrun.REQUIRED):
    """Typed command, cwd, outcome and raw-evidence validation of one item's run (exactly one)."""
    if len(runs) != 1:
        return ["expected exactly one run, found %d" % len(runs)]
    run = runs[0]
    problems = _typed(run)
    if problems:
        return problems
    if run["config"] != testsrun.item_config(item):
        problems.append("ran a configuration other than the candidate's")
    problems += command_problems(item, run, offline, concurrency)
    execution = raw_problems(item, run, bundle, bound=bound) + selection_problems(item, run["results"])
    if quarantine is not None:
        expected = sorted(test for test, status in run["results"].items() if status == "failed" and test in quarantine)
        if run["quarantined"] != expected:
            problems.append("quarantined identities differ from the frozen policy and results")
        return problems + outcome_problems(run, strict=False) + execution + testcheck.item_problems(
            item, run, quarantine, required=mandates)
    if run["exit_code"] != 0 or run["timed_out"]:
        problems.append("exit %s%s" % (run["exit_code"], " (timeout: incomplete)" if run["timed_out"] else ""))
    if run["harness_problems"] or run["quarantined"]:
        problems.append("harness problems or quarantined failures (debt, never a pass)")
    # GATE-COVERAGE r4 (independent reviewer GC-01): a stored pass with a required check skipped or absent is not evidence.
    return problems + outcome_problems(run) + execution + testsrun.required_problems(item, run, mandates)
