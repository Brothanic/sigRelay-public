"""Frozen evidence policy, read as data by the invoking merge driver."""

import dataclasses
import hashlib
import json
import re

from . import common

PATH = "gates/evidence-policy.json"
TIERS = ("fast", "full", "long")
FULL_PREFLIGHT = frozenset(("drift", "cargo-deny", "osv"))
MARKERS = ("spec/v2.md", "core/Cargo.toml", "relay/Cargo.toml")

# 2026-12-02 transition. These are exact producer blobs, not claims taken
# from a receipt. Each adapter describes the obligations of that producer.
LEGACY_PLANS = {
    "b67cb43fcf7e072f54eee4b84bd8931001e77d27c22af8c4eb14a8022ba10478": False,
    "988c0c647a32eb5e370ca7e0780ad4ee3bc02edc34b4794801f3ce2092ba114d": True,
    "1822cbacd1e30219fa83ff252616ec8d31365c8a5610c5c06fe3ed5896f46f05": True,
}
LEGACY_MANDATES = {
    "8ce6f6ee452b8be1fcf63e40c15e8a5a8a061867be1d6b5329d97a01464e1516": "before-store-root",
    "dab35aa56be1ebed6d0c58d8e489743c212c473a4c38940e33dc444e86950b59": "store-root",
    "213fb1414c2542f9132838d8f306f7048a3a035b59db8b5df967c14ee5eccadd": "store-root",
    "91c02cffe3f5f8ce23744e6ddbfc1839c53fea3e205e3a2e815fc33e80e92300": "store-root",
    "23f837c77176ed81980fcb3ccca62c8c701ab692cb6cc5dbd4c6df034685d4c6": "store-pending",
}
LEGACY_FAST = [
    ("secrets:tree", "secrets:tree"), ("secrets:staged", "secrets:staged"),
    ("path-policy", "path-policy"), ("path-policy:staged", "path-policy:staged"),
    ("publication-scrub", "publication-scrub"), ("sizes", "sizes"), ("known-failures", "known-failures"),
    ("deps-coverage", "deps:coverage"), ("deps-preflight", "deps:preflight"),
    ("pure-dependencies", "deps:pure-crates"), ("toolchain", "rust:toolchain"),
    ("flutter-toolchain", "flutter:toolchain"), ("flutter-app-isolation", "flutter:release-isolation"),
    ("go-toolchain", "go:toolchain"), ("ci-pins", "ci:toolchain-pins"),
    ("android-abi-owner", "android:abi-owner"), ("fmt", "rust:fmt"), ("tests", "tests:fast"),
]
LEGACY_FULL_EXTRA = [("drift", "deps:lockfile-drift"), ("clippy", "rust:clippy"),
                     ("cargo-deny", "deps:cargo-deny"), ("osv", "deps:osv")]
LEGACY_LONG = [("toolchain", "rust:toolchain"), ("known-failures", "known-failures"), ("tests", "tests:long")]
LEGACY_REQUIRED = {
    "machinery": ("scripts/tests", tuple("machinery::" + test for test in (
        "test_codec_vectors.CodecVectors.test_codec_vectors_match_the_separate_generator",
        "test_codec_vectors.CodecVectors.test_context_vectors_match_the_separate_generator",
        "test_codec_vectors.CodecVectors.test_store_v1_empty_fixture_matches_separate_generator",
        "test_codec_vectors.CodecVectors.test_store_log_vectors_match_the_independent_generator",
        "test_codec_vectors.CodecVectors.test_store_trie_vectors_match_the_independent_generator",
        "test_codec_vectors.CodecVectors.test_store_root_vectors_match_the_independent_generator",
        "test_codec_vectors.CodecVectors.test_every_tracked_check_mode_generator_is_run_by_a_gate_test",
        "test_profile_vectors.ProfileVectors.test_public_tuple_vectors_match_spec_generator",
        "test_protected_vectors.ProtectedVectors.test_frozen_envelopes_and_manifest",
        "test_v2_vectors.V2DevVectors.test_kdf_vectors_match_the_independent_generator",
        "test_v2_vectors.V2DevVectors.test_manifest_rule_citations_and_catalogue_mapping_check",
        "test_v2_vectors.V2DevVectors.test_hpke_aad_vectors_match_the_independent_generator"))),
    "network-build-boundaries": ("scripts/network_checks",
                                 ("network-build-boundaries::test_network.NetworkBuilds.test_independent_fixture",)),
}
LEGACY_TIERS = {"machinery": ("fast", "full"), "network-build-boundaries": ("full",)}


@dataclasses.dataclass
class Policy:
    steps: dict
    required: dict
    tiers: dict
    receipt: dict = None
    registry_transition: dict = None


def _plans(fast, full_extra, long):
    return {"fast": fast, "full": fast[:-1] + full_extra + [("tests", "tests:full")], "long": long}


def legacy(*, publication=True, mandates="store-root"):
    # Kept for the legacy adapter and synthetic gate tests.
    required = dict(LEGACY_REQUIRED)
    start, identities = required["machinery"]
    if mandates == "before-store-root":
        required["machinery"] = (start, tuple(test for test in identities if test !=
            "machinery::test_codec_vectors.CodecVectors.test_store_root_vectors_match_the_independent_generator"))
    elif mandates == "store-pending":
        required["machinery"] = (start, identities + (
            "machinery::test_codec_vectors.CodecVectors.test_store_pending_vectors_match_the_independent_generator",))
    fast = [pair for pair in LEGACY_FAST if publication or pair[0] != "publication-scrub"]
    return Policy(_plans(fast, LEGACY_FULL_EXTRA, LEGACY_LONG), required, LEGACY_TIERS)


def _pairs(value):
    if not isinstance(value, list) or any(not isinstance(row, list) or len(row) != 2 or not all(
            isinstance(s, str) and s for s in row) for row in value):
        raise ValueError("invalid gate plan rows")
    return [tuple(row) for row in value]


def _strings(value):
    return isinstance(value, list) and bool(value) and all(isinstance(s, str) and s for s in value) \
        and len(set(value)) == len(value)


def _transition(row):
    if row is None:
        return None
    if (not isinstance(row, dict) or set(row) != {"base_sha384", "candidate_sha384", "items"}
            or any(not isinstance(row[key], str) or not re.fullmatch(r"[a-f0-9]{96}", row[key])
                   for key in ("base_sha384", "candidate_sha384"))
            or not isinstance(row["items"], dict) or not row["items"]
            or any(not old or not _strings(new) for old, new in row["items"].items())):
        raise ValueError("invalid gate registry transition")
    return row


def _object(pairs):
    value = dict(pairs)
    if len(value) != len(pairs):
        raise ValueError("duplicate key in the evidence policy")
    return value


def parse(data):
    obj = json.loads(data, object_pairs_hook=_object)
    keys = {"version", "fast", "full_extra", "long", "required"}
    if not isinstance(obj, dict) or not keys <= obj.keys() or obj.keys() - keys - {"registry_transition"} or \
            type(obj["version"]) is not int or obj["version"] != 1 or not isinstance(obj["required"], dict):
        raise ValueError("unsupported evidence policy schema")
    steps = _plans(_pairs(obj["fast"]), _pairs(obj["full_extra"]), _pairs(obj["long"]))
    for tier, plan in steps.items():
        if not plan or plan[-1] != ("tests", "tests:" + tier) or len({step for step, _ in plan}) != len(plan):
            raise ValueError("invalid %s gate plan" % tier)
    if not set(LEGACY_LONG) <= set(steps["long"]):
        raise ValueError("Long must keep its toolchain and known-failures preflights")
    required, tiers = {}, {}
    for item, row in obj["required"].items():
        if (not isinstance(row, dict) or row.keys() != {"start", "tiers", "identities"}
                or not isinstance(row["start"], str) or not row["start"]
                or not _strings(row["tiers"]) or set(row["tiers"]) - set(TIERS[:2])
                or not _strings(row["identities"])):
            raise ValueError("invalid required identities for %s" % item)
        required[item] = (row["start"], tuple(row["identities"]))
        tiers[item] = tuple(row["tiers"])
    return Policy(steps, required, tiers, {"version": 1, "sha384": common.sha384_bytes(data)},
                  _transition(obj.get("registry_transition")))


def read(source, *, legacy_ok=True, synthetic_ok=True):
    data = source.read(PATH)
    if data is not None:
        return parse(data)
    if not legacy_ok:
        raise ValueError("evidence policy is missing from the frozen source")
    if synthetic_ok and not any(marker in source.paths() for marker in MARKERS):
        # Isolated fixtures use the same modern plan but have no product markers.
        return legacy()
    plan, mandates = (hashlib.sha256(blob or b"").hexdigest() for _, blob in
                      source.read_many(("scripts/lib/checkrun.py", "scripts/lib/testsrun.py")))
    if plan not in LEGACY_PLANS or mandates not in LEGACY_MANDATES:
        raise ValueError("no frozen policy adapter for this pre-versioned gate producer")
    return legacy(publication=LEGACY_PLANS[plan], mandates=LEGACY_MANDATES[mandates])


def require_predecessor(base, candidate):
    if base.receipt and not candidate.receipt:
        raise ValueError("candidate dropped the frozen evidence policy")
    for tier in TIERS:
        if not set(base.steps[tier]) <= set(candidate.steps[tier]):
            raise ValueError("candidate dropped or renamed a predecessor %s gate step" % tier)
    for item, (start, identities) in base.required.items():
        new_start, new_identities = candidate.required.get(item, (None, ()))
        if (new_start != start or not set(identities) <= set(new_identities)
                or not set(base.tiers[item]) <= set(candidate.tiers[item])):
            raise ValueError("candidate dropped predecessor required identities for %s" % item)


def check_order(plan, tier):
    """Full may run the declared fail-fast dependency steps first."""
    preflight = sorted(plan, key=lambda row: row[0] not in FULL_PREFLIGHT)
    return (plan, preflight) if tier == "full" else (plan,)


def plan_problems(record, tier, policy):
    checks = record.get("checks")
    if not isinstance(checks, list) or any(
            not isinstance(check, dict) or check.get("status") != "pass" for check in checks):
        return ["the record must contain passing gate steps"]
    actual = [(c.get("step"), c.get("name")) for c in checks]
    if actual not in check_order(policy.steps[tier], tier):
        return ["the record does not match the frozen %s gate plan" % tier]
    if (policy.receipt and record.get("evidence_policy") != policy.receipt
            or not policy.receipt and "evidence_policy" in record):
        return ["the record does not name its frozen evidence policy"]
    phase = record.get("source_validation")
    if not isinstance(phase, dict) or type(phase.get("phases")) is not int or phase["phases"] != len(checks) or \
            phase.get("changed_during") != [] or phase.get("unchanged") is not True:
        return ["the record does not account for unchanged sources across all gate phases"]
    return []
