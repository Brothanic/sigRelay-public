"""Verify exact-candidate Fast and Full evidence for merge and promotion."""

from . import gatepolicy, gateresults, longev, pathtriggers, testcheck


def selected_items(details, tier, roster, paths):
    """Allow the Fast path skips justified by the exact clean base-to-tip delta."""
    skipped = details.get("path_skipped", [])
    reason = details.get("path_skip_reason")
    allowed = [item["id"] for item in roster if item.get("paths") and not pathtriggers.matches(item, paths)]
    if skipped == [] and reason is None:
        return roster
    expected_reason = {"reason": "no matching changed paths", "changed_paths": sorted(set(paths))}
    if tier != "fast" or not allowed or skipped != allowed or reason != expected_reason:
        raise ValueError("the logged path skips do not match the frozen Fast selection")
    return [item for item in roster if item["id"] not in skipped]


def problems(bundle, tier, candidate, roster, paths, policy=None):
    """Check the plan and roster, then the named evidence and aggregate verdict."""
    record = bundle.record
    policy = policy or gatepolicy.legacy()
    issues = gatepolicy.plan_problems(record, tier, policy)
    if issues:
        return issues
    issues = gateresults.problems(bundle, candidate, policy)
    if issues:
        return issues
    check = next(check for check in record["checks"] if check["step"] == "tests")
    details = check.get("details")
    runs = details.get("items") if isinstance(details, dict) else None
    if not isinstance(runs, list) or any(not isinstance(run, dict) for run in runs):
        return ["the tests check has no item run list"]
    try:
        expected = selected_items(details, tier, roster, paths)
        entries = testcheck.frozen_quarantine(candidate, record)
    except (ValueError, KeyError, TypeError):
        return ["could not verify the frozen selection or known-failure policy"]
    if [run.get("id") for run in runs] != [item["id"] for item in expected]:
        return ["the recorded item runs differ from the frozen %s selection" % tier]
    quarantine = {entry["test"] for entry in entries}
    issues = longev.tier_runs_problems(record, tier, expected, bundle, quarantine=quarantine,
                                     bound=bool(policy.receipt), mandates=policy.required)
    return issues or testcheck.summary_problems(details, entries)
