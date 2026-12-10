"""Dependency gates (process 7): manifest coverage, preflight, lockfile drift, cargo deny.
osv-scanner lives in osv.py, the frozen-resolution operations in drift.py."""

import datetime
import glob
import json
import os
import re

from . import common, pubspec, tomlmini
from . import drift as driftops

MANIFEST = os.path.join(common.GATES, "dependencies.toml")
LOCK_NAMES = ("Cargo.lock", "pubspec.lock", "package-lock.json", "pnpm-lock.yaml", "yarn.lock", "go.mod")
ADVISORY_DIR = os.path.join(common.ROOT, "target", "advisory-dbs")
MAX_DB_AGE_DAYS = 7
_EXPIRES = re.compile(r"expires (\d{4}-\d{2}-\d{2})")


def load():
    """(active lockfile rows, inactive prefix rows). A missing manifest means nothing is
    active, so the coverage check reports every tracked lockfile as unclassified."""
    data = tomlmini.load(MANIFEST) if os.path.exists(MANIFEST) else {}
    return data.get("lockfile", []), data.get("inactive", [])


def coverage(tracked_paths):
    """Every tracked lockfile is either active or inactive with a reason."""
    active, inactive = load()
    active_paths = set(row["path"] for row in active)
    problems = []
    for row in inactive:
        if not row.get("reason"):
            problems.append("inactive entry %s has no reason" % row.get("prefix"))
    for path in tracked_paths:
        if os.path.basename(path) not in LOCK_NAMES or path in active_paths:
            continue
        if not any(path.startswith(row["prefix"]) for row in inactive):
            problems.append("unclassified lockfile (add to gates/dependencies.toml): %s" % path)
    for path in sorted(active_paths - set(tracked_paths)):
        problems.append("active lockfile is not tracked: %s" % path)
    status = "fail" if problems else "pass"
    return common.Result("deps:coverage", status, "%d problem(s)" % len(problems) if problems else
                         "%d active lockfiles, all others classified inactive" % len(active_paths),
                         {"problems": problems})


def cargo_workspaces():
    active, _ = load()
    return [os.path.dirname(r["path"]) for r in active if r.get("drift") == "cargo"]


def drift(offline, raw=None):
    """Frozen resolution per active lockfile (scripts/lib/drift.py). Fails closed."""
    active, _ = load()
    problems, records = [], []
    for row in active:
        path, kind = row["path"], row.get("drift")
        if kind == "cargo":
            # Offline, only host-platform packages can be read from the local cache; the
            # lockfile itself is still resolved and checked for drift as a whole.
            cmd = ["cargo", "metadata", "--locked", "--format-version", "1"]
            cmd += ["--offline", "--filter-platform", host_triple()] if offline else []
            code, _, err, _ = common.run(cmd, cwd=os.path.join(common.ROOT, os.path.dirname(path)), timeout=900)
            if raw:
                raw.save("drift-%s.log" % path.replace("/", "_"), err)
            records.append({"lockfile": path, "operation": "cargo", "commands": [{"argv": cmd, "exit_code": code}]})
            if code != 0:
                problems.append("%s: cargo metadata --locked failed (exit %d; raw log only)" % (path, code))
        elif kind in ("npm", "pub", "go"):
            found, record = driftops.frozen(row, raw)
            problems += found
            records.append(record)
        else:
            problems.append("%s: drift kind %r is not a frozen-resolution check" % (path, kind))
    status = "fail" if problems else "pass"
    return common.Result("deps:lockfile-drift", status, "%d problem(s)" % len(problems) if problems else
                         "%d lockfiles resolve frozen" % len(records), {"problems": problems, "operations": records})


def preflight():
    """Cheap offline manifest/lock comparisons (fast tier); drift() is the real check."""
    active, _ = load()
    problems = []
    for row in active:
        folder = os.path.join(common.ROOT, os.path.dirname(row["path"]))
        if row.get("drift") == "npm":
            problems += ["%s: %s" % (row["path"], p) for p in npm_preflight(folder)]
        elif row.get("drift") == "pub":
            problems += ["%s: %s" % (row["path"], p) for p in pubspec.preflight(folder)]
    return common.Result("deps:preflight", "fail" if problems else "pass", "%d problem(s)" % len(problems)
                         if problems else "manifests and lockfiles agree", {"problems": problems})


def host_triple():
    code, out, _, _ = common.run(["rustc", "-vV"])
    for line in out.decode().splitlines() if code == 0 else []:
        if line.startswith("host: "):
            return line.split(" ", 1)[1].strip()
    return "unknown-host"


def npm_preflight(folder):
    with open(os.path.join(folder, "package.json"), encoding="utf-8") as handle:
        manifest = json.load(handle)
    with open(os.path.join(folder, "package-lock.json"), encoding="utf-8") as handle:
        lock = json.load(handle)
    packages = lock.get("packages")
    if lock.get("lockfileVersion", 0) < 2 or not isinstance(packages, dict):
        return ["package-lock.json has no packages map (lockfileVersion 2 or later needed)"]
    root = packages.get("", {})
    problems = []
    for key in ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies"):
        if (manifest.get(key) or {}) != (root.get(key) or {}):
            problems.append("%s differ between package.json and package-lock.json" % key)
        for name in sorted(manifest.get(key) or {}):
            if "node_modules/" + name not in packages and key != "peerDependencies":
                problems.append("%s is declared but not resolved in package-lock.json" % name)
    for key, entry in sorted(packages.items()):
        if key and not entry.get("link") and not entry.get("inBundle") and \
                not (entry.get("version") and entry.get("resolved") and entry.get("integrity")):
            problems.append("%s has no pinned version, resolved URL and integrity" % key)
    return problems


def exception_expiry(deny_path):
    """Every cargo-deny exception must carry 'expires YYYY-MM-DD' in its reason, not past."""
    data = tomlmini.load(deny_path)
    # cargo-deny rejects a reason key on licence exceptions. Keep review/expiry
    # metadata in exact package/version-scoped comments; never waive the expiry.
    with open(deny_path, encoding="utf-8") as handle:
        notes = re.findall(r"^# license-exception ([a-z0-9_-]+)@([^ ]+) (.+)$", handle.read(), re.M)
    reasons = {(name, version): reason for name, version, reason in notes}
    licences = data.get("licenses", {}).get("exceptions", [])
    scopes = {(row.get("name"), row.get("version")) for row in licences}
    metadata_problems = []
    if len(reasons) != len(notes) or set(reasons) - scopes:
        metadata_problems.append("duplicate or unmatched licence-exception comment")
    for row in licences:
        scope = (row.get("name"), row.get("version"))
        if scope in reasons:
            row["reason"] = reasons[scope]
            if not re.search(r"SHA-384 [a-f0-9]{96}(?:$|[ ;])", row["reason"]):
                metadata_problems.append("licence-exception comment missing licence text SHA-384")
    rows = (data.get("advisories", {}).get("ignore", []) + data.get("bans", {}).get("skip", [])
            + data.get("bans", {}).get("skip-tree", []) + data.get("licenses", {}).get("exceptions", []))
    problems = metadata_problems
    for row in rows:
        label = row.get("id") or row.get("crate") or row.get("name") or str(row)
        m = _EXPIRES.search(row.get("reason", "")) if isinstance(row, dict) else None
        if not m:
            problems.append("%s: exception has no 'expires YYYY-MM-DD' in its reason" % label)
        elif datetime.date.fromisoformat(m.group(1)) < common.today():
            problems.append("%s: exception expired on %s" % (label, m.group(1)))
    return problems, len(rows)


def advisory_age_days(stamp, now):
    when = datetime.datetime.fromisoformat(stamp).astimezone(datetime.timezone.utc)
    return (now - when).days


def advisory_db_age():
    heads = glob.glob(os.path.join(ADVISORY_DIR, "*", ".git"))
    if not heads:
        return None, None
    code, out, _, _ = common.run(["git", "-C", os.path.dirname(heads[0]), "log", "-1", "--format=%cI"])
    if code != 0:
        return None, None
    stamp = out.decode().strip()
    return stamp, advisory_age_days(stamp, datetime.datetime.now(datetime.timezone.utc))


def cargo_deny(offline, raw=None):
    deny_path = os.path.join(common.ROOT, "deny.toml")
    env = {"SIGRELAY_ADVISORY_DB_DIR": ADVISORY_DIR}
    problems, total = exception_expiry(deny_path)
    details = {"exceptions": total}
    workspaces = cargo_workspaces()
    if not workspaces:
        return common.Result("deps:cargo-deny", "fail" if problems else "pass",
                             "; ".join(problems) or "no Rust workspaces in scope", details)
    fetch = ["cargo", "deny", "--config", deny_path, "fetch", "db"]
    code, _, err, seconds = common.run(fetch, cwd=os.path.join(common.ROOT, workspaces[0]), env=env, timeout=600)
    details["fetch"] = {"command": fetch, "exit_code": code}
    if raw:
        details["fetch"]["raw_log"] = raw.save("cargo-deny-fetch.log", err)
    if code != 0:
        problems.append("advisory database fetch failed (exit %d; raw log only)" % code)
    stamp, age = advisory_db_age()
    details["advisory_db_last_commit"] = stamp
    if age is None:
        problems.append("advisory database missing")
    elif age > MAX_DB_AGE_DAYS:
        problems.append("advisory database stale: last commit %s (%d days)" % (stamp, age))
    for ws in workspaces:
        cmd = ["cargo", "deny", "--locked", "--format", "json", "--config", deny_path]
        cmd += (["--offline"] if offline else []) + ["check"]
        code, out, err, secs = common.run(cmd, cwd=os.path.join(common.ROOT, ws), env=env, timeout=1200)
        seconds += secs
        summary, errors = _deny_summary(err)
        details[ws] = {"exit_code": code, "summary": summary, "diagnostics": errors[:60], "command": cmd}
        if raw:
            details[ws]["raw_log"] = raw.save("cargo-deny-%s.log" % ws.replace("/", "_"), err)
        if code != 0:
            problems.append("%s: cargo deny failed (exit %d): %s" % (ws, code, "; ".join(errors[:6]) or
                                                                   "no structured diagnostic (raw log only)"))
    status = "fail" if problems else "pass"
    details["problems"] = problems
    return common.Result("deps:cargo-deny", status, "%d problem(s)" % len(problems) if problems else
                         "advisories, bans, licenses, sources clean", details, seconds)


def _deny_summary(stderr):
    """Structured fields only (diagnostic code, advisory id, crate); never free-text messages."""
    summary, errors = {}, []
    for line in stderr.decode(errors="replace").splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            if "[ERROR]" in line:
                errors.append("unstructured cargo-deny error (raw log only)")
            continue
        if not isinstance(row, dict):
            continue
        fields = row.get("fields") or {}
        if row.get("type") == "log" and fields.get("level") == "ERROR":
            errors.append("cargo-deny error log entry (raw log only)")
        elif row.get("type") == "summary":
            summary = fields
        elif fields.get("severity") == "error":
            adv = fields.get("advisory") or {}
            crates = sorted(set("%s@%s" % (g["Krate"].get("name"), g["Krate"].get("version"))
                                for g in fields.get("graphs") or [] if isinstance(g, dict)
                                and isinstance(g.get("Krate"), dict)))[:3]
            errors.append(" ".join(x for x in [str(fields.get("code")), str(adv.get("id") or ""),
                                               ",".join(crates)] if x).strip())
    return summary, sorted(set(errors))
