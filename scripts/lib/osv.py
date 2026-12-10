"""osv-scanner on every active lockfile (process 7), failing closed.

A pass needs all of: exit 0, a fresh JSON report (any old one is removed first), only
known informational scanner diagnostics, and positive package coverage for every
active lockfile, both in the scanner's extraction lines and in the all-packages report.
An absent, empty, partial or erroring scan is a failure, whatever the exit code.
"""

import json
import os
import re

from . import common

_SCANNED = re.compile(r"^Scanned (.+) file and found (\d+) packages?$")
_INFO = (re.compile(r"^Starting filesystem walk for root: "), _SCANNED, re.compile(r"^End status: "),
         re.compile(r"^Filtered \d+ "), re.compile(r"^$"))


def command(lockfiles, report_path):
    cmd = ["osv-scanner", "scan", "source", "--format", "json", "--all-packages", "--no-resolve",
           "--no-call-analysis=all", "--output-file", report_path]
    for path in lockfiles:
        cmd += ["-L", path]
    return cmd


def diagnostics(stderr_text, root):
    """(extraction counts {repo path: n}, number of unexpected diagnostic lines)."""
    scanned, unexpected = {}, 0
    prefix = os.path.realpath(root) + os.sep
    for line in stderr_text.splitlines():
        line = line.strip()
        m = _SCANNED.match(line)
        if m:
            path = os.path.realpath(m.group(1))
            scanned[path[len(prefix):] if path.startswith(prefix) else path] = int(m.group(2))
        elif not any(p.match(line) for p in _INFO):
            unexpected += 1
    return scanned, unexpected


def report_coverage(data, root):
    """({repo path: package count}, [vulnerability rows]) from an all-packages report."""
    coverage, vulns = {}, []
    prefix = os.path.realpath(root) + os.sep
    for result in data.get("results") or []:
        path = os.path.realpath(result.get("source", {}).get("path", ""))
        rel = path[len(prefix):] if path.startswith(prefix) else path
        packages = result.get("packages") or []
        coverage[rel] = coverage.get(rel, 0) + len(packages)
        for pkg in packages:
            info = pkg.get("package", {})
            for vuln in pkg.get("vulnerabilities") or []:
                vulns.append({"id": vuln.get("id"), "package": info.get("name"), "version": info.get("version"),
                              "ecosystem": info.get("ecosystem"), "lockfile": rel})
    return coverage, vulns


def evaluate(code, report_path, stderr_text, lockfiles, root):
    """Pure decision over one scanner run. Returns (status, summary, details)."""
    details = {"exit_code": code, "lockfiles": list(lockfiles)}
    scanned, unexpected = diagnostics(stderr_text, root)
    details["unexpected_diagnostic_lines"] = unexpected
    if not os.path.exists(report_path):
        return "fail", "osv-scanner wrote no report (exit %d)" % code, details
    try:
        with open(report_path, encoding="utf-8") as handle:
            data = json.load(handle)
    except ValueError:
        return "fail", "osv-scanner report is not valid JSON", details
    coverage, vulns = report_coverage(data, root)
    details.update({"extracted_packages": scanned, "reported_packages": {p: coverage.get(p, 0) for p in lockfiles},
                    "vulnerabilities": vulns, "report": os.path.basename(report_path),
                    "report_sha384": common.sha384_file(report_path)})
    problems = []
    for path in lockfiles:
        if scanned.get(path, 0) <= 0 or coverage.get(path, 0) <= 0:
            problems.append("no package coverage for %s" % path)
    if unexpected:
        problems.append("scanner printed %d unexpected diagnostic line(s) (raw log only)" % unexpected)
    if code not in (0, 1) or (code == 1 and not vulns) or (code == 0 and vulns):
        problems.append("scanner exit %d does not match its report" % code)
    details["problems"] = problems
    if problems:
        return "fail", "osv scan incomplete: %s" % "; ".join(problems[:3]), details
    if vulns:
        return "fail", "%d known vulnerabilities in %d packages" % (
            len(vulns), len(set((v["package"], v["version"]) for v in vulns))), details
    return "pass", "no known vulnerabilities; %d packages in %d lockfiles queried" % (
        sum(coverage.get(p, 0) for p in lockfiles), len(lockfiles)), details


def osv(lockfiles, report_path, raw=None, root=None):
    root = root or common.ROOT
    if not lockfiles:
        return common.Result("deps:osv", "pass", "no active lockfiles (deps:coverage refuses unclassified ones)")
    if os.path.exists(report_path):
        os.remove(report_path)
    code, out, err, seconds = common.run(command(lockfiles, report_path), cwd=root, timeout=900)
    text = err.decode(errors="replace")
    status, summary, details = evaluate(code, report_path, text, lockfiles, root)
    if raw:
        details["raw_log"] = raw.save("osv.log", out + b"\n" + err)
    details["command"] = command(lockfiles, os.path.basename(report_path))
    details["advisory_data"] = {"source": "live OSV API query (osv.dev)", "queried_at": common.utc_now(),
                                "packages_queried": sum(details.get("reported_packages", {}).values())}
    return common.Result("deps:osv", status, summary, details, seconds)
