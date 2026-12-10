"""Lockfile drift (process 7): each ecosystem's frozen-resolution operation, failing closed.

  cargo  `cargo metadata --locked` in the workspace (Cargo.lock must not change).
  npm    `npm ci --ignore-scripts` in a disposable copy of package.json + package-lock.json.
  pub    `<dart|flutter> pub get --enforce-lockfile` in a disposable copy of the package
         and its path dependencies (pubspec files only); the SDK version is recorded.
  go     `go mod download` (checks every module against go.sum), `go mod verify` and
         `go list -mod=readonly -m all` in a disposable copy with an empty module cache.

Disposable copies use their own package caches under a temporary folder, so neither
the checkout nor the user's caches change, and no user registry configuration (which
can hold tokens) is read. An unavailable tool, a network failure or any non-zero exit
fails the check; nothing falls back to a weaker comparison. Every manifest and lockfile
name in the copied folders is hashed before the first resolver command and after each
one; any addition, removal or change is drift and fails, even when every tool exits 0
(R-5: discarding the copy must not hide a lockfile rewrite). Raw output goes to the raw
log only. The cheap manifest/lock comparisons are separate preflight checks (deps.py).
"""

import hashlib
import os
import shutil
import tempfile

from . import common, pubspec

MANIFESTS = ("package.json", "package-lock.json", "npm-shrinkwrap.json", "go.mod", "go.sum", "go.work",
             "go.work.sum", "pubspec.yaml", "pubspec.lock", "pubspec_overrides.yaml")

FROZEN = {
    "npm": [["npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund"]],
    "pub-dart": [["dart", "pub", "get", "--enforce-lockfile"]],
    "pub-flutter": [["flutter", "pub", "get", "--enforce-lockfile"]],
    "go": [["go", "mod", "download", "-x"], ["go", "mod", "verify"], ["go", "list", "-mod=readonly", "-m", "all"]],
}
VERSION = {"npm": ["npm", "--version"], "pub-dart": ["dart", "--version"], "pub-flutter": ["flutter", "--version"],
           "go": ["go", "version"], "cargo": ["cargo", "--version"]}


def _copy(rel_files, dest):
    for rel in rel_files:
        src = os.path.join(common.ROOT, rel)
        if os.path.isfile(src):
            os.makedirs(os.path.dirname(os.path.join(dest, rel)), exist_ok=True)
            shutil.copyfile(src, os.path.join(dest, rel))


def _pub_files(folder):
    """pubspec files of folder and, recursively, its path dependencies (repo-relative)."""
    out, todo, seen = [], [folder], set()
    while todo:
        rel = os.path.normpath(todo.pop())
        if rel in seen or rel.startswith(".."):
            continue
        seen.add(rel)
        out += [os.path.join(rel, n) for n in ("pubspec.yaml", "pubspec.lock", "pubspec_overrides.yaml")]
        todo += [os.path.join(rel, p) for p in pubspec.path_dependencies(os.path.join(common.ROOT, rel))]
    return out


def _flavour(kind, folder):
    if kind != "pub":
        return kind
    with open(os.path.join(common.ROOT, folder, "pubspec.yaml"), encoding="utf-8") as handle:
        return "pub-flutter" if "sdk: flutter" in handle.read() else "pub-dart"


def snapshot(tmp, folders):
    """{relative path: sha384} of every manifest/lockfile name present in the copied folders."""
    out = {}
    for folder in folders:
        for name in MANIFESTS:
            path = os.path.join(tmp, folder, name)
            if os.path.lexists(path):
                if os.path.islink(path) or not os.path.isfile(path):
                    out[os.path.join(folder, name)] = "not a regular file"
                    continue
                with open(path, "rb") as handle:
                    out[os.path.join(folder, name)] = hashlib.sha384(handle.read()).hexdigest()
    return out


def changes(before, after):
    """Sorted 'added/removed/changed <path>' lines."""
    return sorted(["added %s" % p for p in after if p not in before] +
                  ["removed %s" % p for p in before if p not in after] +
                  ["changed %s" % p for p in before if p in after and before[p] != after[p]])


def _env(tmp):
    cache = os.path.join(tmp, "cache")
    user, glob = os.path.join(tmp, "npmrc-user"), os.path.join(tmp, "npmrc-global")
    for path in (user, glob):
        open(path, "w").close()
    return {"npm_config_cache": os.path.join(cache, "npm"), "npm_config_userconfig": user,
            "npm_config_globalconfig": glob, "npm_config_update_notifier": "false",
            "PUB_CACHE": os.path.join(cache, "pub"), "GOMODCACHE": os.path.join(cache, "gomod"),
            "GOCACHE": os.path.join(cache, "gobuild"), "GOPATH": os.path.join(cache, "gopath"),
            "GOFLAGS": "-mod=readonly", "GOTOOLCHAIN": "local", "CI": "true"}


def frozen(row, raw=None):
    """Run the frozen-resolution operation for one active lockfile row. Returns (problems, record)."""
    path, kind = row["path"], row["drift"]
    folder = os.path.dirname(path)
    flavour = _flavour(kind, folder)
    record = {"lockfile": path, "operation": flavour, "tool": common.tool_version(
        VERSION[flavour], env={"GOTOOLCHAIN": "local"} if kind == "go" else None)}
    with tempfile.TemporaryDirectory(prefix="sigrelay-drift-") as tmp:
        files = _pub_files(folder) if kind == "pub" else [os.path.join(folder, n) for n in (
            "package.json", "package-lock.json", "go.mod", "go.sum")]
        _copy(files, tmp)
        folders = sorted(set(os.path.normpath(os.path.dirname(f)) for f in files))
        before = snapshot(tmp, folders)
        work = os.path.join(tmp, folder)
        record["commands"], record["inputs_sha384"] = [], before
        for cmd in FROZEN[flavour]:
            code, out, err, secs = common.run(cmd, cwd=work, env=_env(tmp), timeout=900)
            if raw:
                raw.save("drift-%s.log" % path.replace("/", "_"), out + b"\n" + err)
            drifted = changes(before, snapshot(tmp, folders))
            record["commands"].append({"argv": cmd, "exit_code": code, "seconds": round(secs, 1),
                                       "inputs_changed": drifted})
            if code != 0:
                reason = "tool unavailable" if code == 127 else ("timed out" if code == 124 else "exit %d" % code)
                return ["%s: %s failed (%s; raw log only)" % (path, " ".join(cmd[:3]), reason)], record
            if drifted:
                return ["%s: %s changed copied manifests or lockfiles (%s): lockfile drift" % (
                    path, " ".join(cmd[:3]), "; ".join(drifted[:5]))], record
        return [], record
