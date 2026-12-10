"""V2-CRATE-002 dependency ban for the two pure crates (process 3.4).

An allowlist is stronger than enumerating crypto/IO packages: every declared
normal/build edge, including optional and target-specific ones, must point to a
pure workspace crate. Cargo metadata reports package names even for aliases.
Dev-dependencies are excluded; they cannot enter a production dependency graph.
"""

import json
import os

from . import common, deps

# Closed graph: wire is dependency-free; protocol may use only that wire crate.
# Changing these boundaries requires review, just like a cargo-deny policy change.
PURE = {"sigrelay-wire": "wire", "sigrelay-protocol": "protocol"}
ALLOWED = {"sigrelay-wire": set(), "sigrelay-protocol": {"sigrelay-wire"}}


def validate(metadata, workspace):
    members = set(metadata["workspace_members"])
    packages = {p["name"]: p for p in metadata["packages"] if p["id"] in members}
    problems = []
    for name, folder in PURE.items():
        package = packages.get(name)
        manifest = os.path.realpath(os.path.join(workspace, folder, "Cargo.toml"))
        if not package or os.path.realpath(package["manifest_path"]) != manifest:
            problems.append("%s: pure workspace crate missing or moved" % name)
            continue
        for dep in package["dependencies"]:
            if dep["kind"] == "dev":
                continue
            target = packages.get(dep["name"])
            if (dep["name"] not in ALLOWED[name] or target is None or dep["source"] is not None
                    or not dep.get("path") or os.path.realpath(dep["path"]) !=
                    os.path.realpath(os.path.dirname(target["manifest_path"]))):
                problems.append("%s: banned %s dependency %s" %
                                (name, dep["kind"] or "normal", dep["name"]))
    return sorted(set(problems))


def check(raw=None):
    """No downloads/resolution/builds; inspect all declared edges, not just the host graph."""
    if "core" not in deps.cargo_workspaces():
        return common.Result("deps:pure-crates", "pass", "no core workspace in scope")
    workspace = os.path.join(common.ROOT, "core")
    cmd = ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"]
    code, out, err, seconds = common.run(cmd, cwd=workspace, timeout=60)
    details = {"command": cmd, "exit_code": code}
    if raw:
        details["raw_log"] = raw.save("pure-dependencies.log", err)
    if code:
        problems = ["cargo metadata failed (exit %d; raw log only)" % code]
    else:
        try:
            problems = validate(json.loads(out), workspace)
        except (KeyError, TypeError, ValueError):
            problems = ["invalid cargo dependency metadata"]
    return common.Result("deps:pure-crates", "fail" if problems else "pass",
                         "%d dependency ban violation(s)" % len(problems) if problems else
                         "wire has no production dependencies; protocol uses only wire",
                         dict(details, problems=problems), seconds)
