"""The tests check (process 4): run tier items, reconcile results, apply known failures.

A non-zero exit is accepted only when it is the runner's documented test-failure status
(cargo test 101, Python unittest 1), every failure in that item is a valid, listed known
failure and the parser found no build or harness problem. Signals, launch failures (127),
kills (137) and every other status are refused, quarantine or not. In the long tier a
quarantined failure is `debt`, never a pass (process 4: a long-tier failure is a
blocking finding); `debt` cannot satisfy a Long obligation or a clean/milestone claim.
"""

import datetime
import time

from . import common, itemparallel, knownfail, lifecycle, pathtriggers, sources, testsrun, tomlmini

FAILURE_EXIT = {"cargo": 101, "python-unittest": 1}  # the only statuses a failing test explains
BASE_UNSET = object()

# GATE-COVERAGE r3/r4 (independent reviewer GC-01): the required checks live in testsrun, shared with evidence validation.
REQUIRED, required_problems = testsrun.REQUIRED, testsrun.required_problems


def valid_quarantine(entries, unknown_allowed):
    """Ids of known-failure entries that individually pass static validation."""
    return set(e.get("test") for e in entries if not knownfail.validate([e], unknown_allowed=unknown_allowed))


def frozen_quarantine(candidate, record):
    source = sources.Source(candidate)
    data = source.read(lifecycle.KNOWN)
    entries = tomlmini.loads(data.decode("utf-8")).get("failure", []) if data is not None else []
    if not entries:
        return entries
    started = datetime.datetime.strptime(record["started"], "%Y-%m-%dT%H:%M:%SZ")
    day = started.replace(tzinfo=datetime.timezone.utc).astimezone().date()
    if knownfail.validate(entries, today=day, unknown_allowed=lifecycle.unknown_allowed(lifecycle.load(source))):
        raise ValueError("the frozen known-failure policy was invalid on the recorded run date")
    return entries


def outcome_summary(entries, results):
    failures, quarantined, not_run = knownfail.evaluate(entries, results)
    totals = {"tests": len(results), "quarantined": len(quarantined)}
    for status in ("failed", "ignored"):
        totals[status] = sum(value == status for value in results.values())
    expected_failures = sum(value == "expected_failure" for value in results.values())
    if expected_failures:
        totals["expected_failures"] = expected_failures
    return failures, {"totals": totals, "quarantined": quarantined, "known_failures_not_run_in_tier": len(not_run)}


def summary_problems(details, entries):
    results = {name: status for run in details["items"] for name, status in run["results"].items()}
    failures, expected = outcome_summary(entries, results)
    actual = details.get("totals")
    if isinstance(actual, dict) and "expected_failures" in actual:
        expected["totals"].setdefault("expected_failures", 0)
    if (any(details.get(key) != value for key, value in expected.items())
            or type(actual) is not dict or any(type(value) is not int for value in actual.values())
            or type(details.get("known_failures_not_run_in_tier")) is not int
            or details.get("problems") != [] or details.get("unstarted", []) != []
            or details.get("failed_item") is not None):
        failures.append("the tests summary contradicts the verified runs")
    return failures


def item_problems(item, run, quarantine, *, required=REQUIRED):
    problems = ["%s: %s" % (item["id"], p) for p in run["harness_problems"]]
    failed = sorted(t for t, s in run["results"].items() if s == "failed")
    if run["timed_out"]:
        problems.append("%s: timed out after %ss (never a pass)" % (item["id"], run.get("timeout_seconds", item["timeout"])))
    elif not run["results"]:
        problems.append("%s: no tests ran (exit %d)" % (item["id"], run["exit_code"]))
    elif run["exit_code"] != 0 and not failed:
        problems.append("%s: command failed (exit %d) without a failing test" % (item["id"], run["exit_code"]))
    elif run["exit_code"] != 0 and run["exit_code"] != FAILURE_EXIT.get(item.get("kind")):
        problems.append("%s: exit %d is not the %s test-failure status (signal, launch failure or abort; never "
                        "explained by known failures)" % (item["id"], run["exit_code"], item.get("kind")))
    elif run["exit_code"] != 0 and (run["harness_problems"] or any(t not in quarantine for t in failed)):
        problems.append("%s: exit %d not fully explained by valid known failures" % (item["id"], run["exit_code"]))
    if run["exit_code"] == 0 and failed:
        problems.append("%s: exit 0 but %d failed test(s) parsed" % (item["id"], len(failed)))
    if run["results"] and "ok" not in run["results"].values():
        problems.append("%s: no tests passed" % item["id"])
    return problems + required_problems(item, run, required)


def tests_check(tier, offline, raw=None, only=None, fail_fast=False, *, policy=None, check_base=BASE_UNSET):
    items = testsrun.items_for(tier, testsrun.load_items())
    if only:
        missing = sorted(set(only) - set(i["id"] for i in items))
        if missing:
            return common.Result("tests:" + tier, "fail", "unknown %s item(s): %s" % (tier, ", ".join(missing)))
        items = [i for i in items if i["id"] in only]
    elif tier in ("fast", "full"):
        # GATE-COVERAGE r4 (F6-gpt-01): an unrestricted tier without its required items would pass without them.
        missing = testsrun.required_item_problems(items, tier, policy=policy)
        if missing:
            return common.Result("tests:" + tier, "fail", "; ".join(missing), {"problems": missing})
    skipped, paths = [], None
    if tier == "fast" and not only:
        paths = (pathtriggers.changed_paths() if check_base is BASE_UNSET else
                 pathtriggers.paths_from_base(check_base))
        if paths is not None:
            skipped = [i["id"] for i in items if i.get("paths") and not pathtriggers.matches(i, paths)]
            items = [i for i in items if i["id"] not in skipped]
    entries = knownfail.load()
    quarantine = valid_quarantine(entries, lifecycle.unknown_allowed(lifecycle.load(sources.Source("tree"))))
    runs, all_results, problems = [], {}, []
    began = time.monotonic()
    # Long is serial and lazy so each item's verdict precedes the next launch.
    outcomes = ((testsrun.run_item(item, offline, raw) for item in items) if tier == "long" else
                itemparallel.run_items(items, offline, raw, overlap=True))
    failed_item = None
    for item, run in zip(items, outcomes):
        clash = sorted(set(run["results"]) & set(all_results))
        item_issues = item_problems(item, run, quarantine,
                                    required=policy.required if policy is not None else REQUIRED)
        problems += ["duplicate test identity across items: %s" % t for t in clash[:10]] + item_issues
        all_results.update(run["results"])
        runs.append(run)
        if tier == "long" and fail_fast and (clash or item_issues or "failed" in run["results"].values()
                or knownfail.evaluate(entries, run["results"])[0]):
            failed_item = item["id"]
            break
    failures, outcome = outcome_summary(entries, all_results)
    quarantined = outcome["quarantined"]
    problems += failures
    for run in runs:
        run["quarantined"] = sorted(t for t in quarantined if t in run["results"])
    details = {"items": runs, "failed_item": failed_item, "unstarted": [i["id"] for i in items[len(runs):]],
               "path_skipped": skipped,
               "path_skip_reason": {"reason": "no matching changed paths", "changed_paths": paths} if skipped else None,
               "problems": problems, **outcome}
    if problems:
        status, summary = "fail", "; ".join(problems[:4])
    elif tier == "long" and quarantined:
        status, summary = "debt", "%d quarantined long-tier failure(s): debt, never a pass" % len(quarantined)
    else:
        status, summary = "pass", "%d tests, %d quarantined known failures" % (len(all_results), len(quarantined))
    return common.Result("tests:" + tier, status, summary, details, time.monotonic() - began)
