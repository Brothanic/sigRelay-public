"""Run the test items of gates/tiers.toml and parse per-test results.

Parsing keeps the full libtest identity (doctests included), refuses duplicate
identities, and reconciles every suite's parsed results with its `running N tests`
line and its `test result:` summary. Anything unexplained is a harness problem.
Raw output goes only to a raw log file, never into the JSON record (process 4, INV-7).
"""

import json
import os
import re
import sys

from . import cacheenv, capacity, common, gatepolicy, pgscope, tomlmini

TIERS_PATH = os.path.join(common.GATES, "tiers.toml")
CONFIG_KEYS = ("id", "tier", "kind", "workspace", "args", "filters", "skip", "test_threads", "start", "timeout", "cleanup_grace",
               "obligation", "paths", "covered_in_full", "identity_namespace", "exclude", "include", "workers", "identity_prefix",
               "trigger_workspace")
_RUNNING = re.compile(r"^\s*Running (?:unittests )?(\S+) \((?:.*[/\\])?([A-Za-z0-9_]+?)(?:-[0-9a-f]{16})?(?:\.exe)?\)")
_DOC = re.compile(r"^\s*Doc-tests (\S+)")
_COUNT = re.compile(r"^running (\d+) tests?$")
_LIBTEST = re.compile(r"^test (.+?) \.\.\. (ok|FAILED|ignored(?:, .*)?)$")
_INTERRUPTED_TEST = re.compile(r"^test (\w+(?:::\w+)*) \.\.\. .+$")
_SUMMARY = re.compile(r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored")
# Stored logs and parser fixtures can omit the timing or the measured and filtered counters.
_SUMMARY_TAIL = re.compile(r"(?:; \d+ measured; \d+ filtered out(?:; finished in \d+(?:\.\d+)?s)?)?")
_DETAIL_HEADINGS = ("successes:", "failures:", "failures (time limit exceeded):")
_CARGO_ERROR = re.compile(r"^error(\[\w+\])?:")
_EXPECTED_ERROR = re.compile(r"^error: ((?:doc)?test failed, to rerun pass |\d+ targets? failed:$)")


# GATE-COVERAGE r3 (independent reviewer GC-01): test identities that must pass whenever their item runs, keyed by the item's id and
# configured start. r4: shared by the live verdict (testcheck.item_problems) and stored-record validation
# (longev.run_problems, used by scripts/health and merge). The independent vector checks are the only enforcement of their corpora (manifests, rule
# citations, regenerated rows), so a skipped, excluded, undiscovered or quarantined check fails its item instead of
# leaving Fast, Full or health green. The registry test (also required) pins that the configured items keep these
# starts, that every identity is discovered and selected, and that every tracked `--check` generator names one.
REQUIRED = gatepolicy.LEGACY_REQUIRED


def required_problems(item, run, required=REQUIRED):
    """A required identity that did not pass in this run: absent, skipped (ignored) or failed (never quarantined)."""
    start, tests = required.get(item["id"], (None, ()))
    if start is None or item.get("start") != start:
        return []
    out = []
    for test in tests:
        status = run["results"].get(test)
        if status != "ok":
            out.append("%s: required check %s %s" % (item["id"], test, {None: "did not run", "ignored": "was skipped",
                                                                          "failed": "failed", "expected_failure": "had an expected failure"}.get(status, status)))
    return out


# GATE-COVERAGE r4 (F6-gpt-01): the tiers each required item must belong to.
REQUIRED_TIERS = gatepolicy.LEGACY_TIERS


# GATE-COVERAGE r5 (independent reviewer r4 F6-gpt-01): the product's own sources, outside the gate machinery. A repository holding any
# of them is the product tree, where every required item is validated even if its start directory is gone (a change
# that drops scripts/tests and the machinery item together must not pass). The machinery tests' synthetic
# repositories hold none of them, so their one-item registries keep working.
PRODUCT_MARKERS = gatepolicy.MARKERS


def is_product_tree(root):
    return any(os.path.isfile(os.path.join(root, marker)) for marker in PRODUCT_MARKERS)


def required_item_problems(items, tier, root=None, *, policy=None, source_paths=None):
    """Before an unrestricted Fast or Full (and for health's stored records): every required item is configured with
    its start and selected by the tier, in the product tree always, elsewhere when its start directory exists (Fast's
    path skips apply afterwards)."""
    root = common.ROOT if root is None else root
    if source_paths is None:
        product = is_product_tree(root)
    else:
        product = any(marker in source_paths for marker in PRODUCT_MARKERS)
    required, tiers = (policy.required, policy.tiers) if policy is not None else (REQUIRED, REQUIRED_TIERS)
    selected = {i["id"]: i for i in items_for(tier, items)}
    out = []
    for item_id, (start, _) in sorted(required.items()):
        if tier not in tiers[item_id]:
            continue
        present = (os.path.isdir(os.path.join(root, start)) if source_paths is None else
                   any(path.startswith(start + "/") for path in source_paths))
        if not (product or present):
            continue
        item = selected.get(item_id)
        if item is None or item.get("start") != start:
            out.append("required item %s (start %s) is missing from the %s tier" % (item_id, start, tier))
    return out


def validate_items(items, where="tiers.toml"):
    for item in items:
        unknown = set(item) - set(CONFIG_KEYS)
        if unknown:
            raise ValueError("%s: test item %r has unknown keys: %s" %
                             (where, item.get("id"), ", ".join(sorted(unknown))))
        for key in ("id", "tier", "kind", "timeout"):
            if key not in item:
                raise ValueError("%s: test item %r lacks %s" % (where, item.get("id"), key))
        if item["tier"] not in ("fast", "full", "long"):
            raise ValueError("%s: %s has unknown tier %s" % (where, item["id"], item["tier"]))
        if "trigger_workspace" in item and type(item["trigger_workspace"]) is not bool:
            raise ValueError("%s: trigger_workspace must be true or false" % where)
        if "workers" in item and (type(item["workers"]) is not int or item["workers"] not in (1, 2, 3)):
            raise ValueError("%s: workers must be 1, 2 or 3" % where)
        for selector in ("exclude", "include"):
            if selector in item and (not isinstance(item[selector], list) or
                                     any(not isinstance(p, str) or not p for p in item[selector])):
                raise ValueError("%s: %s must contain nonempty test identities" % (where, selector))
        if "identity_prefix" in item and (not isinstance(item["identity_prefix"], str) or not item["identity_prefix"]):
            raise ValueError("%s: invalid identity prefix" % where)
        if 'cleanup_grace' in item and (type(item['cleanup_grace']) is not int or not 1 <= item['cleanup_grace'] <= 60):
            raise ValueError('%s: cleanup_grace must be an integer from 1 to 60' % where)
        if "identity_namespace" in item:
            namespace = item["identity_namespace"]
            if item["kind"] != "cargo" or not isinstance(namespace, str) or not re.fullmatch(r"[A-Za-z0-9_-]+", namespace):
                raise ValueError("%s: invalid cargo identity namespace" % where)
        if item["kind"] == "cargo":
            try:
                libtest_selection(item)
            except ValueError as err:
                raise ValueError("%s: %s: %s" % (where, item["id"], err)) from err
    ids = [i["id"] for i in items]
    if len(ids) != len(set(ids)):
        raise ValueError("%s: duplicate test item id" % where)
    return items


def load_items(path=TIERS_PATH, text=None):
    """GATE-COVERAGE r4 (F6-gpt-01): a registry with any top-level key other than `test` (a renamed `[[test]]`
    header) or with no items is refused; it would otherwise pass every tier with zero tests and no Long obligation."""
    data = tomlmini.loads(text) if text is not None else tomlmini.load(path)
    unknown = set(data) - {"test"}
    if unknown:
        raise ValueError("tiers.toml: unknown top-level keys: %s" % ", ".join(sorted(unknown)))
    items = data.get("test")
    if not isinstance(items, list) or not items:
        raise ValueError("tiers.toml: no [[test]] items")
    return validate_items(items)


def items_for(tier, items):
    if tier == "long":
        return [i for i in items if i["tier"] == "long"]
    if tier == "full":
        return [i for i in items if i["tier"] == "full" or (i["tier"] == "fast" and not i.get("covered_in_full"))]
    return [i for i in items if i["tier"] == "fast"]


def item_config(item):
    """The reviewed configuration that defines what an item runs (compared at merge)."""
    return {k: item[k] for k in CONFIG_KEYS if k in item}


def unittest_matching(name, selectors):
    """The unittest runner accepts exact method ids or dotted prefixes."""
    return {p for p in selectors if name == p or (p.endswith(".") and name.startswith(p))}


_UNITTEST_SELECTION = "sigrelay-unittest-selection-v1 "


def unittest_selection_header(methods):
    data = json.dumps(sorted(methods)).encode("ascii")
    return _UNITTEST_SELECTION + common.sha384_bytes(data)


def item_log_name(item):
    name = "tests-%s.log" % item["id"]
    return "".join(c if c.isalnum() or c in "._-" else "_" for c in name)


def launch_header(item, command, cwd):
    """Bind the saved transcript to the launcher's item and execution profile."""
    binding = json.dumps([item_config(item), command, cwd], sort_keys=True).encode("ascii")
    return "sigrelay-test-launch-v1 " + common.sha384_bytes(binding)


def _suite_header(line):
    m = _RUNNING.match(line)
    if m:
        return m.group(2)
    m = _DOC.match(line)
    return m.group(1).replace("-", "_") + "-doc" if m else None


def _new_suite(name):
    return {"name": name, "running": None, "seen": {"passed": 0, "failed": 0, "ignored": 0}, "summary": None,
            "verdict": None, "output_heading": None, "captured_summary": False,
            "trailing_outcome": False, "outcomes": {}}


def parse_libtest(text):
    """Returns (results {id: ok|failed|ignored}, counts, problems)."""
    results, problems, suites, suite = {}, [], [], None
    orphan_outcome = orphan_summary = False
    lines = text.splitlines()
    for index, line in enumerate(lines):
        name = _suite_header(line)
        if name:
            suite = _new_suite(name)
            suites.append(suite)
            continue
        in_details = (suite is not None and suite["output_heading"] is not None
                      and suite["summary"] is None)
        if _CARGO_ERROR.match(line) and not _EXPECTED_ERROR.match(line) and not in_details:
            problems.append("cargo reported a build or harness error")
            continue
        summary = _SUMMARY.match(line)
        if summary and (not _SUMMARY_TAIL.fullmatch(line, summary.end()) or
                        (index + 1 == len(lines) and not text.endswith(("\n", "\r")))):
            problems.append("malformed or unterminated libtest result summary")
            continue
        next_line = lines[index + 1] if index + 1 < len(lines) else ""
        outcome = None if in_details else _libtest_outcome(line, next_line)
        if suite is None:
            orphan_outcome |= outcome is not None or _COUNT.fullmatch(line) is not None
            orphan_summary |= summary is not None
            continue
        if suite["summary"] is not None:
            if summary:
                problems.append("suite %s has a duplicate result summary" % suite["name"])
            suite["trailing_outcome"] |= outcome is not None or _COUNT.fullmatch(line) is not None
            continue
        if summary:
            _suite_summary(suite, summary, lines, index, problems)
        elif line in _DETAIL_HEADINGS:
            suite["output_heading"] = suite["output_heading"] or line
        elif not in_details:
            _suite_line(suite, line, outcome, results, problems)
    if orphan_summary:
        problems.append("libtest result summary without a suite header")
    elif orphan_outcome:
        problems.append("libtest test outcome without a suite header")
    counts = {"passed": 0, "failed": 0, "ignored": 0}
    for suite in suites:
        problems += _reconcile(suite)
        for key in counts:
            counts[key] += suite["seen"][key]
    return results, counts, sorted(set(problems))


def _libtest_outcome(line, next_line):
    match = _LIBTEST.match(line)
    if match:
        return match.groups()
    if next_line == "FAILED" and (interrupted := _INTERRUPTED_TEST.match(line)):
        # With merged streams, a child can write a diagnostic between
        # libtest's test-name prefix and the verdict.
        return interrupted.group(1), "FAILED"
    return None


def _result_list(lines, index, first_heading):
    # The formatter ends captured output with a repeated heading, indented
    # test names, and a blank line. An empty successes list has no names.
    if index < 3 or lines[index - 1]:
        return None
    last_name = index - 2
    current = last_name
    while current > 0 and lines[current].startswith("    "):
        current -= 1
    heading = lines[current]
    if heading not in _DETAIL_HEADINGS or (heading == "successes:" and first_heading != heading):
        return None
    names = [line[4:] for line in lines[current + 1:index - 1]]
    if names or (heading == "successes:" and current >= 2 and lines[current - 2:current] == [heading, ""]):
        return heading, names
    return None


def _suite_summary(suite, summary, lines, index, problems):
    heading = suite["output_heading"]
    if heading:
        closing = _result_list(lines, index, heading)
        if closing is None:
            suite["captured_summary"] = True
            return
        label, names = closing
        status = "ok" if label == "successes:" else "failed"
        expected = sorted(name for name, result in suite["outcomes"].items() if result == status)
        if sorted(names) != expected:
            problems.append("suite %s: %s name list differs from named outcomes" % (suite["name"], label))
    suite["verdict"] = summary.group(1)
    suite["summary"] = {"passed": int(summary.group(2)), "failed": int(summary.group(3)),
                        "ignored": int(summary.group(4))}
    if suite["captured_summary"]:
        problems.append("suite %s has a duplicate result summary" % suite["name"])


def _suite_line(suite, line, outcome, results, problems):
    m = _COUNT.match(line)
    if m:
        if suite["running"] is not None:
            problems.append("suite %s has a duplicate test-count announcement" % suite["name"])
        elif suite["outcomes"]:
            problems.append("suite %s misplaces its announced test count" % suite["name"])
        else:
            suite["running"] = int(m.group(1))
        return
    if outcome is None:
        return
    test, verdict = outcome
    key = "%s::%s" % (suite["name"], test)
    status = "ok" if verdict == "ok" else ("failed" if verdict == "FAILED" else "ignored")
    if key in results:
        problems.append("duplicate test identity: %s" % key)
    results[key] = status
    suite["outcomes"][test] = status
    suite["seen"][{"ok": "passed", "failed": "failed", "ignored": "ignored"}[status]] += 1


def _reconcile(suite):
    seen, summary = suite["seen"], suite["summary"]
    if summary is None:
        return ["suite %s ended without a result summary (crash or abort)" % suite["name"]]
    problems = []
    if seen != summary:
        problems.append("suite %s: parsed results %s do not match its summary %s" % (suite["name"], seen, summary))
    expected = "FAILED" if summary["failed"] else "ok"
    if suite["verdict"] != expected:
        problems.append("suite %s: verdict contradicts the summary counts" % suite["name"])
    if suite["running"] is None:
        problems.append("suite %s has no test-count announcement" % suite["name"])
    elif suite["running"] != sum(summary.values()):
        problems.append("suite %s: announced %d tests, summary accounts for %d" % (
            suite["name"], suite["running"], sum(summary.values())))
    # Keep the existing reconciliation diagnostic when it already refuses the suite.
    if suite["trailing_outcome"] and not problems:
        problems.append("suite %s has test outcomes after its result summary" % suite["name"])
    return problems


OUTCOME_COUNT = {"ok": "passed", "failed": "failed", "ignored": "ignored",
                 "expected_failure": "expected_failures"}
_UNITTEST_STATUS = {"ok": "ok", "FAIL": "failed", "ERROR": "failed", "expected failure": "expected_failure",
                    "unexpected success": "unexpected_success"}
_UNITTEST_SKIP = re.compile(r"""skipped (?:'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*")""")


def _unittest_status(tail):
    tail = tail.strip()
    return "ignored" if _UNITTEST_SKIP.fullmatch(tail) else _UNITTEST_STATUS.get(tail)


_UNITTEST_NAME = r"(\w+) \(([\w.]+)\)"
_UNITTEST_START = re.compile(r"(?:^|(?<= \.\.\. ))" + _UNITTEST_NAME + r"(?: \.\.\. |$)")
_UNITTEST_FAILURE = re.compile(r"^(?:FAIL|ERROR): " + _UNITTEST_NAME + r"(.*)$")
_UNITTEST_SUB_SKIP = re.compile(
    r"^  " + _UNITTEST_NAME + r" (?:\[.*\](?: \(.*\))?|\(.*\)) \.\.\. " + _UNITTEST_SKIP.pattern + r"$")
_UNITTEST_DETAIL, _UNITTEST_SEPARATOR = "=" * 70, "-" * 70


def _unittest_key(prefix, name, owner):
    # Python 3.11+ prints the full method id inside the parentheses.
    owner = owner[:-len(name) - 1] if owner.endswith("." + name) else owner
    return "%s::%s.%s" % (prefix, owner, name)


def _unittest_methods(text, prefix, problems):
    """Read verbose method headers, including Python 3.9's concatenated headers."""
    methods, current, pending = {}, None, None
    skipped, legacy_skip = 0, False
    for line in text.splitlines():
        sub_skip = _UNITTEST_SUB_SKIP.match(line)
        if sub_skip:
            if current == _unittest_key(prefix, *sub_skip.groups()) and methods[current] in (None, "ignored", "failed"):
                skipped += 1
                if pending is not None:
                    methods[pending] = "ignored"
                    pending = None
            else:
                problems.append("unittest skipped subtest outside its active method")
            legacy_skip = False
            continue
        # Python 3.9 prefixes only the first skip with the method header.
        if legacy_skip and _UNITTEST_SKIP.fullmatch(line):
            skipped += 1
            continue
        legacy_skip = False
        starts = list(_UNITTEST_START.finditer(line))
        for m in starts:
            current = pending = _unittest_key(prefix, m.group(1), m.group(2))
            if pending in methods:
                problems.append("duplicate test identity: %s" % pending)
            methods[pending] = None
        if pending is not None:
            tail = line[starts[-1].end():] if starts else line
            status = _unittest_status(tail) or _unittest_status(tail.rsplit(" ... ", 1)[-1])
            if status is not None:
                methods[pending] = status
                pending = None
                if status == "ignored":
                    skipped += 1
                    legacy_skip = True
    return methods, skipped


def _unittest_failures(lines, prefix, methods, problems):
    """Only detail headings after a unittest separator are failure identities.

    Traceback bodies and repeated modern verbose subtest statuses are not results.
    """
    failures = {}
    for previous, line in zip(lines, lines[1:]):
        if previous != "=" * 70:
            continue
        m = _UNITTEST_FAILURE.match(line)
        if not m:
            continue
        parent = _unittest_key(prefix, m.group(1), m.group(2))
        if parent not in methods:
            problems.append("unittest failure without a test header: %s" % parent)
        key = parent + m.group(3)  # retain subTest message and parameters verbatim
        if key in failures:
            problems.append("duplicate test identity: %s" % key)
        failures[key] = parent
    return failures


_UNITTEST_FOOTER_FIELD = re.compile(r"(failures|errors|skipped|expected failures|unexpected successes)=([0-9]+)")


def _unittest_footer(footer, counts, skipped, detail_count, problems):
    verdict, _, suffix = footer.partition(" (")
    fields = {}
    if suffix:
        for field in suffix[:-1].split(", "):
            match = _UNITTEST_FOOTER_FIELD.fullmatch(field)
            if not match or match.group(1) in fields:
                problems.append("unittest footer contains a malformed, unknown or duplicate field")
                return
            fields[match.group(1)] = int(match.group(2))
    # The footer counts individual skipped and failed subtests.
    expected_failed = sum(fields.get(k, 0) for k in ("failures", "errors", "unexpected successes"))
    if counts["failed"] != expected_failed:
        problems.append("unittest footer reports %d failures/errors but %d were parsed" %
                        (expected_failed, counts["failed"]))
    if detail_count != fields.get("failures", 0) + fields.get("errors", 0):
        problems.append("unittest failure detail count differs from the footer")
    for label, actual in (("skipped", skipped), ("expected failures", counts.get("expected_failures", 0))):
        if actual != fields.get(label, 0):
            problems.append("unittest footer %s count does not match parsed outcomes" % label)
    if (verdict == "FAILED") != bool(counts["failed"]):
        problems.append("unittest footer verdict contradicts parsed outcomes")


# Only a separator-delimited result block is authoritative. Tests and traceback bodies
# can print lines that look like summaries or outcomes. Require both lines so
# a killed/truncated runner cannot be accepted on the strength of method statuses.
_UNITTEST_RESULT = re.compile(
    _UNITTEST_SEPARATOR + r"\nRan (\d+) tests? in [^\n]+\n\n?"
    r"(OK(?: \([^\n]+\))?|FAILED \([^\n]+\))(?=\n|\Z)")


def _unittest_footer_start(lines, boundary, problems):
    """The first separator outside a failure heading starts the only footer."""
    for i in range(boundary, len(lines)):
        if lines[i] == _UNITTEST_DETAIL:
            title = lines[i + 1] if i + 1 < len(lines) else ""
            detail = _UNITTEST_FAILURE.fullmatch(title)
            if detail and lines[i + 2:i + 3] != [_UNITTEST_SEPARATOR]:
                problems.append("unittest failure detail is missing its separator")
            elif not detail and not title.startswith("UNEXPECTED SUCCESS: "):
                problems.append("unittest printed an unmatched failure detail header")
        elif lines[i] == _UNITTEST_SEPARATOR:
            if i >= boundary + 2 and lines[i - 2] == _UNITTEST_DETAIL and _UNITTEST_FAILURE.fullmatch(lines[i - 1]):
                continue  # start of a traceback body
            return i
    return len(lines)


def parse_unittest(text, prefix, *, require_selection=False):
    """Returns (named outcomes, counts, problems) for `python -m unittest -v`.

    `Ran N tests` counts methods, not subtests. Reconcile it with method headers;
    failed subtests replace their method's outcome with parameter-qualified failures.
    Thus counts describe named outcomes (and can exceed N for multiple subfailures).
    Passing subtests produce one normal method outcome. Detail headings are needed
    on Python 3.9, which emits neither a method status nor verbose subtest statuses
    for subtest failures, and can concatenate the following method header.
    """
    problems = []
    lines = text.splitlines()
    # Nothing in traceback bodies may be mistaken for a method header/status.
    boundary = next((i for i, line in enumerate(lines) if line in (_UNITTEST_DETAIL, _UNITTEST_SEPARATOR)), len(lines))
    footer = _unittest_footer_start(lines, boundary, problems)
    methods, skipped = _unittest_methods("\n".join(lines[:boundary]), prefix, problems)
    declarations = [line for line in lines if line.startswith(_UNITTEST_SELECTION)]
    if require_selection or declarations:
        expected = unittest_selection_header(key.removeprefix(prefix + "::") for key in methods)
        if declarations != [expected] or declarations[0] not in lines[:boundary]:
            problems.append("unittest methods differ from the runner's selected discovery roster")
    failures = _unittest_failures(lines[boundary:footer], prefix, methods, problems)
    failed_methods = set(failures.values())
    results = {key: "failed" for key in failures}
    for key, status in methods.items():
        if key in failed_methods:
            continue
        if status is None:
            problems.append("unittest status missing for %s" % key)
        else:
            results[key] = "failed" if status == "unexpected_success" else status
    tail = "\n".join(lines[footer:])
    final = _UNITTEST_RESULT.match(tail)
    if final and any(_UNITTEST_START.match(line) or line in (_UNITTEST_SEPARATOR, _UNITTEST_DETAIL)
                     for line in tail[final.end():].splitlines()):
        problems.append("unittest printed another invocation or detail after its result block")
    counts = {"passed": 0, "failed": 0, "ignored": 0}
    for status in results.values():
        key = OUTCOME_COUNT[status]
        counts[key] = counts.get(key, 0) + 1
    if final is None:
        problems.append("unittest printed no 'Ran N tests' summary")
    else:
        if int(final.group(1)) != len(methods):
            problems.append("unittest ran %d tests but %d method headers were parsed" % (int(final.group(1)), len(methods)))
        _unittest_footer(final.group(2), counts, skipped, len(failures), problems)
    return results, counts, problems


def libtest_selection(item):
    """Validate the supported pretty-formatter arguments and extract selection."""
    includes, skips, options = [], list(item.get("skip", [])), set()
    tokens = iter(item.get("filters", []))
    for token in tokens:
        flag, equal, value = token.partition("=")
        if token in ("--exact", "--ignored", "--include-ignored", "--show-output"):
            options.add(token)
        elif flag in ("--skip", "--test-threads"):
            value = value if equal else next(tokens, "")
            if not value or value.startswith("-"):
                raise ValueError("%s needs a value" % flag)
            if flag == "--skip":
                skips.append(value)
            elif not re.fullmatch(r"[1-9]\d*", value) or flag in options or item.get("test_threads"):
                raise ValueError("use one positive libtest thread count (or item.test_threads)")
            options.add(flag)
        elif token.startswith("-"):
            raise ValueError("unsupported libtest option %s for named evidence" % flag)
        else:
            includes.append(token)
    if {"--ignored", "--include-ignored"} <= options:
        raise ValueError("choose one libtest ignored-test mode")
    return includes, skips, options


def _selected_unittest(item):
    return item.get("exclude") or item.get("include") or item.get("workers")


def command(item, offline, python=None, concurrency=None):
    """(argv, cwd relative to the repository) that the item runs in this execution mode.

    The single derivation used to run an item and to validate a recorded run (longev)."""
    if item["kind"] == "cargo":
        libtest_selection(item)
        cmd = ["cargo", "test", "--locked", "--no-fail-fast"] + (["--offline"] if offline else []) + item.get("args", [])
        tail = list(item.get("filters", []))
        for skip in item.get("skip", []):
            tail += ["--skip", skip]
        if item.get("test_threads"):
            tail.append("--test-threads=%d" % capacity.test_threads(item["test_threads"], concurrency))
        return cmd + ["--"] + tail, os.path.normpath(item["workspace"])
    if item["kind"] == "python-unittest" and _selected_unittest(item):
        cmd = [python or sys.executable, "scripts/unittest-runner", "--start", item["start"],
               "--workers", str(item.get("workers", 1))]
        for pattern in item.get("exclude", []):
            cmd += ["--exclude", pattern]
        for pattern in item.get("include", []):
            cmd += ["--include", pattern]
        return cmd, "."
    if item["kind"] == "python-unittest":
        return [python or sys.executable, "-m", "unittest", "discover", "-v", "-s", item["start"]], "."
    raise ValueError("unknown test kind %s" % item["kind"])


def parse(item, text, *, require_selection=False):
    """(results, counts, problems) of an item's raw output."""
    if item["kind"] == "cargo":
        results, counts, problems = parse_libtest(text)
        namespace = item.get("identity_namespace")
        if namespace:
            results = {namespace + "::" + key: value for key, value in results.items()}
        return results, counts, problems
    return parse_unittest(text, item.get("identity_prefix", item["id"]),
                          require_selection=bool(require_selection and _selected_unittest(item)))


def run_item(item, offline, raw=None):
    """Run one item. Raw output goes to raw (common.RawLogs) only; the record is structured."""
    cmd, rel = command(item, offline)
    limit = capacity.timeout(item["timeout"])
    cleanup = {'cleanup_grace': item['cleanup_grace']} if 'cleanup_grace' in item else {}
    with pgscope.item_scope() as (scope_env, postgres_cleanup):
        code, out, err, seconds = common.run(
            cmd, cwd=os.path.join(common.ROOT, rel), timeout=limit, **cleanup, merge_stderr=True,
            env={**scope_env, "CARGO_TERM_COLOR": "never", "PYTHONDONTWRITEBYTECODE": "1",
                 "SIGRELAY_CHECK_ONLINE": "0" if offline else "1",
                 # The allowance belongs to this item watchdog, not nested tests/checks.
                 capacity.ENV: "1"})
    # The streams are merged by common.run. Keep EOF so a partial last line stays partial.
    text = (out + (err or b"")).decode(errors="replace")
    results, counts, problems = parse(item, text, require_selection=True)
    if not postgres_cleanup["complete"] or any(row["status"] == "failed" for row in postgres_cleanup["stops"]):
        problems.append("PostgreSQL item cleanup incomplete")
    if code != 0 and offline and item["kind"] == "cargo" and cacheenv.offline_miss(out + (err or b"")):
        problems.append("offline Cargo dependency cache miss; provision from repository root: "
                        "scripts/check --%s --online --only %s" % (item["tier"], item["id"]))
    return {
        "id": item["id"], "config": item_config(item), "command": cmd, "cwd": rel,
        "timeout_seconds": limit, "exit_code": code, "seconds": round(seconds, 2), "timed_out": code == 124, "counts": counts,
        "results": results, "harness_problems": problems, "postgres_cleanup": postgres_cleanup,
        "raw_log": raw.save(item_log_name(item), launch_header(item, cmd, rel) + "\n" + text,
                            exclusive=True) if raw else None,
    }
