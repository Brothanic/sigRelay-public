"""Validate the exact Long proof required to admit a classified dev repair."""

from . import capacity, common, devmerge, gatepolicy, longev, mergeflow, sources, testcheck, testsrun


def verify(bundle, candidate, failed_tip, item_id, digest, *, full_bundle=None):
    if common.sha384_bytes(bundle.record_bytes) != digest:
        raise mergeflow.Refused("targeted Long record digest differs")
    record = bundle.record
    argv = record.get("argv")
    if (not isinstance(argv, list) or not all(isinstance(arg, str) for arg in argv)
            or "--long" not in argv or "--online" in argv):
        raise mergeflow.Refused("repair evidence requires a targeted offline Long invocation")
    selected = [argv[index + 1] if arg == "--only" and index + 1 < len(argv) else arg.removeprefix("--only=")
                for index, arg in enumerate(argv) if arg == "--only" or arg.startswith("--only=")]
    if selected != [item_id] or (record.get("environment") or {}).get("cargo_network") != "offline":
        raise mergeflow.Refused("repair evidence must select exactly the failed Long item")
    if not capacity.unscaled_record(record, explicit=True):
        raise mergeflow.Refused("repair evidence requires explicit capacity scale 1")
    mergeflow.require_duration(record, "long", explicit=True)
    policy = gatepolicy.read(sources.Source(candidate))
    if gatepolicy.plan_problems(record, "long", policy):
        raise mergeflow.Refused("repair evidence lacks the passing Long preflight")
    details = next(check["details"] for check in record["checks"] if check["step"] == "tests")
    if [run.get("id") for run in details["items"]] != [item_id]:
        raise mergeflow.Refused("repair evidence does not contain exactly the selected item run")
    if not mergeflow._ancestor(failed_tip, candidate):
        raise mergeflow.Refused("repair does not continue the failed dev boundary")
    catalog = longev.candidate_items(candidate)
    item = longev.binding_items(catalog)[item_id]
    previous = longev.binding_items(longev.candidate_items(failed_tip))[item_id]
    longev.require_same_definition(previous, item)
    tree = common.git("rev-parse", candidate + "^{tree}").strip()
    digests = longev.candidate_digests(candidate)
    full = None
    if item["kind"] == "cargo" and "--ignored" in testsrun.libtest_selection(item)[2]:
        full = _verified_full(full_bundle, candidate, failed_tip, tree)
    try:
        entries = testcheck.frozen_quarantine(candidate, record)
    except (ValueError, KeyError, TypeError) as err:
        raise mergeflow.Refused("could not verify the frozen Long known-failure policy") from err
    if longev.validate(record, [item], {"candidate": candidate, "tree": tree},
                       digests, bundle, full=full, entries=entries, policy=policy):
        raise mergeflow.Refused("repair evidence does not prove the frozen targeted Long result")


def _verified_full(bundle, candidate, failed_tip, tree):
    """Verify the exact repair candidate's Full discovery before using its roster."""
    if bundle is None:
        raise mergeflow.Refused("ignored-only repair requires a passing Full evidence bundle")
    base = bundle.record.get("check_base")
    if not isinstance(base, str) or not devmerge.SHA.fullmatch(base) or not mergeflow._ancestor(base, failed_tip):
        raise mergeflow.Refused("repair Full evidence requires a comparison base ancestral to the failed tip")
    frozen = {"main": base, "candidate": candidate, "tree": tree, "mode": "integrate-dev"}
    _, catalog, digests, policy = mergeflow.catalog_transition(base, candidate)
    roster = testsrun.items_for("full", catalog)
    mergeflow.verify_tier(bundle, frozen, "full", 0, digests, roster, mergeflow.changed_paths(base, candidate), policy)
    return bundle.record
