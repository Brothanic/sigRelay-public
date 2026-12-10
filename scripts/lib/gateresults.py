"""Reconcile successful non-test gate results with their frozen scope and artifacts."""

import datetime
import json
import math
import posixpath
import re

from . import common, deps, drift, osv, pathpolicy, rust, secrets, sources, tomlmini


def _nat(value):
    return type(value) is int and value >= 0


def _zero(value):
    return type(value) is int and value == 0


def _seconds(value):
    return type(value) in (int, float) and math.isfinite(value) and value >= 0


class Evidence:
    def __init__(self, bundle, candidate, policy):
        self.bundle = bundle
        self.source = sources.Source(candidate)
        self.paths = set(self.source.paths())
        self.modern = bool(policy.receipt)
        self.offline = bundle.record.get("environment", {}).get("cargo_network") == "offline"
        self.lockfiles = self.toml("gates/dependencies.toml").get("lockfile", [])
        self.workspaces = [posixpath.dirname(row["path"]) for row in self.lockfiles if row["drift"] == "cargo"]

    def toml(self, path):
        return tomlmini.loads((self.source.read(path) or b"").decode("utf-8"))

    def artifact(self, name, digest=None, *, bound=False):
        data = self.bundle.files[name]
        if (bound or digest is not None) and common.sha384_bytes(data) != digest:
            raise ValueError("artifact hash differs")
        return data

    def report(self, details, name, *, always_bound=False):
        if details["report"] != name:
            raise ValueError("report filename differs")
        return json.loads(self.artifact(name, details.get("report_sha384"), bound=always_bound or self.modern))

    def raw(self, details, name, *, recorded=False):
        path = "raw/" + name + ".log"
        ref = details.get("raw_log")
        if ref is None and not (self.modern and recorded):
            return self.artifact(path)
        if not isinstance(ref, dict) or ref.get("file") != path:
            raise ValueError("raw log filename differs")
        return self.artifact(path, ref.get("sha384"), bound=True)


def _gitleaks(evidence, check, details):
    mode = check["step"].split(":")[1]
    scoped_count = details["files_scanned"]
    if not (_nat(scoped_count) and (mode != "staged" or scoped_count == 0)
            and (mode != "tree" or not evidence.paths or scoped_count > 0) and _zero(details["finding_count"])
            and details["findings"] == [] and _nat(details["pinned_fixtures_cleared"])
            and (not evidence.modern or "exit_code" in details)):
        return False
    if mode == "tree" and evidence.modern and scoped_count != len(evidence.paths):
        return False
    evidence.raw(details, "gitleaks-" + mode, recorded=True)
    findings = evidence.report(details, "gitleaks-" + mode + ".json")
    if findings is None:  # gitleaks can emit JSON null for zero hits
        findings = []
    if not isinstance(findings, list) or len(findings) != details["pinned_fixtures_cleared"]:
        return False
    if not findings:
        return True
    if mode == "staged":
        return False
    text = evidence.source.read("gates/secret-fixtures.toml") or b""
    pins = secrets.load_fixtures(text=text.decode("utf-8"))
    paths = {finding["File"] for finding in findings}
    if any((finding["File"], finding["RuleID"]) not in pins or finding["Secret"] != "REDACTED"
           or "REDACTED" not in finding.get("Match", "") for finding in findings):
        return False
    blobs = dict(evidence.source.read_many(sorted(paths)))
    return all(secrets.cleared_fixture(finding, mode, evidence.source.root, pins, blobs.get) for finding in findings)


def _rust(evidence, check, details):
    pin = evidence.toml("rust-toolchain.toml")["toolchain"]["channel"]
    return (isinstance(pin, str) and bool(pin) and details["pinned"] == details["rustc"] == pin
            and (not evidence.modern or "exit_code" in details))


def _go(evidence, check, details):
    if not any(posixpath.basename(path) == "go.mod" for path in evidence.paths):
        return not details and check["summary"] == "no Go modules in scope"
    pin = evidence.toml("gates/toolchains.toml")["go"]["version"]
    return details["pinned"] == details["go"] == pin and (not evidence.modern or "exit_code" in details)


def _flutter(evidence, check, details):
    if not any(posixpath.basename(path) == "pubspec.yaml" for path in evidence.paths):
        return not details and check["summary"] == "no Dart/Flutter projects in scope"
    pin = evidence.toml("gates/toolchains.toml")["flutter"]
    versions = (details["pinned"] == details["flutter"] == pin["version"] and details["stable"] is True
                and details["dart_pinned"] == details["dart"] == details["bundled_dart"] == pin["dart_version"])
    return versions and (not evidence.modern or (
        details["local_revision"] == details["framework_revision"] == pin["framework_revision"]
        and details["engine_revision"] == pin["engine_revision"]
        and all(_zero(details[name + "_exit_code"]) for name in ("flutter", "revision", "dart"))))


def _flutter_isolation(evidence, check, details):
    if not evidence.modern:
        return details == {} and check["summary"] == "reviewed release-disabled structure and Android pins match"
    return details["problems"] == [] and details["in_scope"] is any(
        p.startswith("app/flutter/") for p in evidence.paths)


def _android(evidence, check, details):
    if evidence.paths.isdisjoint(("core/Cargo.toml", "core/ffi/Cargo.toml", "client/native/Cargo.toml")):
        return not details and check["summary"] == "no native/core project in scope"
    return details["problems"] == []


def _purity(evidence, check, details):
    if "core" not in evidence.workspaces:
        return not details and check["summary"] == "no core workspace in scope"
    evidence.raw(details, "pure-dependencies", recorded=True)
    return (details["problems"] == [] and details["command"] ==
            ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"]
            and (not evidence.modern or "exit_code" in details))


def _formatter(evidence, check, details):
    prefix = tuple(ws + "/" for ws in evidence.workspaces)
    expected = {p for p in evidence.paths if p.endswith(".rs") and p.startswith(prefix)}
    files = details["files"]
    if (not isinstance(files, list) or len(files) != len(expected) or {row["path"] for row in files} != expected
            or type(details["concurrency"]) is not int or details["concurrency"] != 1
            or not _nat(details["memory_ceiling_kib"]) or not details["memory_ceiling_kib"]
            or not _seconds(details["timeout_seconds"]) or not details["timeout_seconds"]):
        return False
    config_paths = {path for path in evidence.paths if posixpath.basename(path) in ("rustfmt.toml", ".rustfmt.toml")}
    digests = {path: common.sha384_bytes(data) for path, data in evidence.source.read_many(sorted(config_paths))}
    digests[None] = common.sha384_bytes(b"")
    for row in files:
        path = row["path"]
        candidates = [p for p in config_paths if not posixpath.dirname(p)
                      or path.startswith(posixpath.dirname(p) + "/")]
        config = max(candidates, key=lambda p: (len(posixpath.dirname(p)), posixpath.basename(p).startswith(".")),
                     default=None)
        log_name = "rustfmt-" + common.sha384_bytes(path.encode())[:16]
        if (row["outcome"] != "pass" or not _zero(row["exit_code"]) or row["config_path"] != config
                or row["config_sha384"] != digests[config] or row["edition"] not in ("2015", "2018", "2021", "2024")
                or not _nat(row["peak_rss_kib"]) or not _seconds(row["seconds"]) or evidence.raw(row, log_name)):
            return False
    return True


def _drift_commands(evidence, kind, path, operation):
    if kind == "cargo":
        argv = operation["commands"][0]["argv"]
        base = ["cargo", "metadata", "--locked", "--format-version", "1"]
        if not evidence.offline:
            return [base]
        if len(argv) != len(base) + 3 or not re.fullmatch(r"[a-zA-Z0-9_.-]+", argv[-1]):
            raise ValueError("invalid cargo metadata host")
        return [base + ["--offline", "--filter-platform", argv[-1]]]
    if kind == "pub":
        manifest = posixpath.join(posixpath.dirname(path), "pubspec.yaml")
        kind = "pub-flutter" if b"sdk: flutter" in evidence.source.read(manifest) else "pub-dart"
    if operation["operation"] != kind:
        raise ValueError("resolver differs")
    return drift.FROZEN[kind]


def _drift(evidence, check, details):
    operations = details["operations"]
    if not isinstance(operations, list) or len(operations) != len(evidence.lockfiles) or details["problems"] != []:
        return False
    for row, operation in zip(evidence.lockfiles, operations):
        path, kind = row["path"], row["drift"]
        commands = operation["commands"]
        if (operation["lockfile"] != path or not isinstance(commands, list)
                or [c["argv"] for c in commands] != _drift_commands(evidence, kind, path, operation)
                or any(not _zero(c["exit_code"]) or c.get("inputs_changed", []) != [] for c in commands)):
            return False
        if kind == "cargo":
            if operation["operation"] != kind:
                return False
        elif (not operation["tool"] or operation["inputs_sha384"][path] !=
              common.sha384_bytes(evidence.source.read(path))):
            return False
        evidence.raw(operation, "drift-" + path.replace("/", "_"))
    return True


def _clippy(evidence, check, details):
    config = evidence.toml("gates/strict-crates.toml")
    strict = config.get("crate", [])
    # The merge verifier comes from the base. Use the job contract of the
    # frozen candidate, including the original roster for archived receipts.
    strict_proto = config.get("strict_proto", False)
    if type(strict_proto) is not bool or (strict_proto and rust.strict_inventory_problems(evidence.workspaces, strict)):
        return False
    jobs = list(rust.clippy_jobs(evidence.workspaces, strict, strict_proto=strict_proto))
    if set(details) != {label for _, label, _ in jobs}:
        return False
    for _, label, args in jobs:
        row = details[label]
        argv = ["cargo", "clippy", "--locked"] + (["--offline"] if evidence.offline else []) + args
        if (row["command"] != argv or not _zero(row["exit_code"]) or row["errors"] != []
                or not label.startswith("strict:") and not _nat(row["warnings"])):
            return False
        evidence.raw(row, "clippy-" + label.replace(":", "-").replace("/", "_"))
    return True


def _deny_command(row, before, after):
    argv = row.get("command")
    return (isinstance(argv, list) and len(argv) == len(before) + len(after) + 1 and argv[:len(before)] == before
            and posixpath.basename(argv[len(before)]) == "deny.toml" and argv[len(before) + 1:] == after)


def _cargo_deny(evidence, check, details):
    if not _nat(details["exceptions"]):
        return False
    if not evidence.workspaces:
        return set(details) == {"exceptions"} and check["summary"] == "no Rust workspaces in scope"
    if details["problems"] != []:
        return False
    stamp = details["advisory_db_last_commit"]
    when = datetime.datetime.fromisoformat(stamp)
    if evidence.modern:
        # A run can cross the age boundary after the producer checked the database.
        started = datetime.datetime.strptime(evidence.bundle.record["started"], "%Y-%m-%dT%H:%M:%SZ")
        started = started.replace(tzinfo=datetime.timezone.utc)
        if when.tzinfo is None or deps.advisory_age_days(stamp, started) > deps.MAX_DB_AGE_DAYS:
            return False
    fetch = details.get("fetch", {})
    evidence.raw(fetch, "cargo-deny-fetch", recorded=True)
    if evidence.modern and (not _zero(fetch["exit_code"]) or
                            not _deny_command(fetch, ["cargo", "deny", "--config"], ["fetch", "db"])):
        return False
    tail = (["--offline"] if evidence.offline else []) + ["check"]
    for ws in evidence.workspaces:
        row = details[ws]
        data = evidence.raw(row, "cargo-deny-" + ws.replace("/", "_"), recorded=True)
        summary, diagnostics = deps._deny_summary(data)
        if (not _zero(row["exit_code"]) or row["summary"] != summary or row["diagnostics"] != diagnostics
                or diagnostics or not summary or evidence.modern and not _deny_command(
                    row, ["cargo", "deny", "--locked", "--format", "json", "--config"], tail)):
            return False
    return True


def _osv_report(report, lockfiles):
    coverage, roots = {}, set()
    for row in report["results"]:
        path = row["source"]["path"]
        matches = [p for p in lockfiles if path == p or path.endswith("/" + p)]
        if len(matches) != 1 or ".." in path.split("/"):
            return {}
        locked = matches[0]
        packages = row["packages"]
        if not isinstance(packages, list) or any(not p.get("package") or p.get("vulnerabilities") for p in packages):
            return {}
        coverage[locked] = coverage.get(locked, 0) + len(packages)
        roots.add(path[:-len(locked)])
    return coverage if len(roots) == 1 else {}


def _osv(evidence, check, details):
    locks = [row["path"] for row in evidence.lockfiles]
    if not locks:
        return not details and check["summary"] == "no active lockfiles (deps:coverage refuses unclassified ones)"
    if (details["lockfiles"] != locks or not _zero(details["exit_code"]) or details["problems"] != []
            or details["vulnerabilities"] != [] or not _zero(details["unexpected_diagnostic_lines"])
            or evidence.modern and details["command"] != osv.command(locks, "osv.json")):
        return False
    evidence.raw(details, "osv", recorded=True)
    report = evidence.report(details, "osv.json", always_bound=True)
    coverage = _osv_report(report, locks)
    extracted = details["extracted_packages"]
    return (set(coverage) == set(locks) and all(coverage.values()) and details["reported_packages"] == coverage
            and all(_nat(extracted[p]) and extracted[p] > 0 for p in locks)
            and details["advisory_data"]["packages_queried"] == sum(coverage.values()))


def _path(evidence, check, details):
    raw = (evidence.source.read("gates/path-debt.txt") or b"").decode("utf-8")
    return (details["problems"] == [] and _zero(details["problem_count"]) and _nat(details["debt_entries"])
            and details["debt_entries"] == len(pathpolicy.load_debt(raw)))


def _sizes(evidence, check, details):
    return (details["failures"] == [] and isinstance(details["notes"], list) and isinstance(details["soft_findings"], list)
            and _nat(details["baseline_entries"]) and _nat(details["hard_findings"])
            and _nat(details["unmeasured_functions"]["count"]))


def _static_problems(evidence, check, details):
    return details["problems"] == []


def _publication(evidence, check, details):
    return details["findings"] == []


VALIDATORS = {"secrets:tree": _gitleaks, "secrets:staged": _gitleaks, "path-policy": _path, "path-policy:staged": _path,
              "publication-scrub": _publication, "sizes": _sizes, "known-failures": _static_problems,
              "deps-coverage": _static_problems, "deps-preflight": _static_problems, "pure-dependencies": _purity,
              "toolchain": _rust, "flutter-toolchain": _flutter, "flutter-app-isolation": _flutter_isolation,
              "go-toolchain": _go, "ci-pins": _static_problems, "android-abi-owner": _android, "fmt": _formatter,
              "drift": _drift, "clippy": _clippy, "cargo-deny": _cargo_deny, "osv": _osv}


def _contradicts(value):
    """Some producers record outcomes inside per-file, dependency or tool rows."""
    if isinstance(value, dict):
        return any((key == "exit_code" and not _zero(child)) or
                   (key in ("problems", "findings", "failures", "inputs_changed") and child != []) or
                   _contradicts(child) for key, child in value.items())
    return isinstance(value, list) and any(map(_contradicts, value))


def problems(bundle, candidate, policy):
    """Check all declared non-test results after the plan and pass statuses are verified."""
    try:
        evidence = Evidence(bundle, candidate, policy)
    except (ValueError, KeyError, TypeError, AttributeError):
        return ["could not read frozen non-test gate scope"]
    out = []
    for check in bundle.record["checks"]:
        step = check["step"]
        if step == "tests":
            continue
        try:
            details = check["details"]
            if (isinstance(check["summary"], str) and check["summary"] and _seconds(check["seconds"])
                    and isinstance(details, dict) and not _contradicts(details)
                    and VALIDATORS[step](evidence, check, details)):
                continue
        except (ValueError, KeyError, TypeError, AttributeError, IndexError, OverflowError):
            pass
        out.append("%s: incomplete or contradictory non-test evidence" % step)
    return out
