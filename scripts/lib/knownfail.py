"""known-failures.toml (process 4): validation and evaluation against test results."""

import datetime
import os

from . import common, tomlmini

PATH = os.path.join(common.GATES, "known-failures.toml")
MAX_DAYS = 30
FIELDS = ("test", "reason", "impact", "expires")
IMPACT_CLASSES = ("guarantee-weakened", "no-guarantee-impact", "unknown")


def load(path=PATH):
    if not os.path.exists(path):
        return []
    return tomlmini.load(path).get("failure", [])


def validate(entries, today=None, unknown_allowed=frozenset()):
    """Static problems: missing fields, bad impact, expired, too far ahead, duplicates.

    Impact `unknown` is accepted only for ids in unknown_allowed (the pinned transition
    debt in gates/lifecycle.toml); every other entry needs a real impact class.
    """
    today = today or common.today()
    problems, seen = [], set()
    for entry in entries:
        name = entry.get("test", "<missing test id>")
        missing = [f for f in FIELDS if not entry.get(f)]
        if missing:
            problems.append("%s: missing %s" % (name, ", ".join(missing)))
            continue
        if entry["impact"] not in IMPACT_CLASSES:
            problems.append("%s: impact must be one of %s" % (name, ", ".join(IMPACT_CLASSES)))
        if entry["impact"] == "unknown" and name not in unknown_allowed:
            problems.append("%s: impact unknown is allowed only for the pinned transition debt" % name)
        if entry["impact"] == "guarantee-weakened" and not entry.get("owner_risk_acceptance"):
            problems.append("%s: weakens a guarantee but names no owner_risk_acceptance" % name)
        try:
            expires = datetime.date.fromisoformat(entry["expires"])
        except ValueError:
            problems.append("%s: expires is not YYYY-MM-DD" % name)
            continue
        if expires < today:
            problems.append("%s: expired on %s" % (name, expires))
        elif (expires - today).days > MAX_DAYS:
            problems.append("%s: expiry %s is more than %d days ahead" % (name, expires, MAX_DAYS))
        if name in seen:
            problems.append("%s: listed twice" % name)
        seen.add(name)
    return problems


def evaluate(entries, results):
    """results: {test_id: 'ok'|'failed'|'ignored'|'expected_failure'} from the tests that ran.

    Returns (failures, quarantined, not_run): an unlisted failure or a listed test
    that now passes is a failure; listed tests that failed are quarantined.
    """
    listed = {e.get("test"): e for e in entries}
    failures, quarantined = [], []
    for test_id, status in sorted(results.items()):
        if status == "failed" and test_id not in listed:
            failures.append("unlisted failure: %s" % test_id)
        elif status == "failed":
            quarantined.append(test_id)
        elif status == "ok" and test_id in listed:
            failures.append("listed known failure now passes (remove the entry): %s" % test_id)
        elif status == "expected_failure" and test_id in listed:
            failures.append("listed known failure reported as a unittest expected failure: %s" % test_id)
    not_run = sorted(t for t in listed if t not in results)
    return failures, quarantined, not_run
