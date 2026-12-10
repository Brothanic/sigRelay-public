"""Rust gates: toolchain pin, rustfmt, clippy (process 3.4, 7)."""

import os
import re

from . import common, deps, purity, tomlmini

STRICT_PATH = os.path.join(common.GATES, "strict-crates.toml")
# Process 3.4 panic lints for production core code.
STRICT_LINTS = ["unwrap_used", "expect_used", "indexing_slicing", "panic", "unreachable", "todo",
                "unimplemented", "string_slice", "arithmetic_side_effects"]
PURE_LINTS = ["disallowed_methods", "disallowed_types"]
STRICT_PROTO_CRATES = frozenset(("sigrelay-wire", "sigrelay-protocol"))


def toolchain():
    path = os.path.join(common.ROOT, "rust-toolchain.toml")
    if not os.path.exists(path):
        return common.Result("rust:toolchain", "fail", "rust-toolchain.toml missing")
    pinned = tomlmini.load(path).get("toolchain", {}).get("channel")
    code, out, _, _ = common.run(["rustc", "--version"], timeout=common.VERSION_TIMEOUT)
    actual = out.decode().split()[1] if code == 0 and out.split() else None
    details = {"pinned": pinned, "rustc": actual, "exit_code": code}
    if not pinned or actual != pinned:
        return common.Result("rust:toolchain", "fail", "rustc %s does not match pin %s" % (actual, pinned), details)
    return common.Result("rust:toolchain", "pass", "rustc %s matches the pin" % actual, details)


def fmt(raw=None):
    from . import rustfmt
    return rustfmt.check(raw)


def load_strict():
    if not os.path.exists(STRICT_PATH):
        return []
    return tomlmini.load(STRICT_PATH).get("crate", [])


def strict_inventory_problems(workspaces, strict):
    if "core" not in workspaces:
        return []
    problems = []
    for crate in purity.PURE:
        rows = [row for row in strict if row.get("name") == crate]
        if len(rows) != 1 or rows[0].get("workspace") != "core" or rows[0].get("pure") is not True:
            problems.append("gates/strict-crates.toml: expected one pure core row for " + crate)
    return problems


def _clippy(ws, args, offline, raw=None, label=None):
    """Counts and lint/error codes only; rustc messages can quote source and stay in the raw log."""
    cmd = ["cargo", "clippy", "--locked"] + (["--offline"] if offline else []) + args
    code, out, err, secs = common.run(cmd, cwd=os.path.join(common.ROOT, ws), timeout=1800,
                                      env={"CARGO_TERM_COLOR": "never"})
    if raw:
        raw.save("clippy-%s.log" % (label or ws).replace("/", "_"), err)
    text = err.decode(errors="replace")
    warnings = len(re.findall(r"^warning: ", text, re.M))
    error_count = len(re.findall(r"^error(?:\[[^\]]+\])?: ", text, re.M))
    codes = sorted(set(re.findall(r"^error\[(E\d{4})\]", text, re.M) + re.findall(r"\b(clippy::[a-z_]+)\b", text)))
    errors = ["%d error(s)" % error_count] + codes[:30] if error_count else []
    return code, warnings, errors, secs, cmd


def clippy_jobs(workspaces, strict, *, strict_proto=False):
    """Workspace, record label and arguments for each Clippy invocation."""
    allow_pure = []
    for lint in PURE_LINTS:
        allow_pure += ["-A", "clippy::" + lint]
    configurations = [(ws, ws, []) for ws in workspaces if ws != "core"]
    if "relay" in workspaces:
        configurations += [("relay", "relay-proto", ["--no-default-features", "--features", "v2-dev-2-proto"])]
    crypto = "sigrelay-crypto/client,sigrelay-crypto/relay-login"
    if "core" in workspaces:
        configurations += [("core", "core", ["--features", crypto]),
                           ("core", "core-proto", ["--no-default-features", "--features", "v2-dev-2-proto," + crypto])]
    for ws, label, features in configurations:
        yield ws, label, ["--workspace", "--all-targets"] + features + ["--"] + allow_pure
    for crate in strict:
        lints = ["-D", "warnings"]
        for lint in STRICT_LINTS + (PURE_LINTS if crate.get("pure") else []):
            lints += ["-D", "clippy::" + lint]
        label = "strict:" + crate["name"]
        args = ["-p", crate["name"], "--lib", "--no-deps"]
        yield crate["workspace"], label, args + ["--"] + lints
        if (strict_proto and crate["workspace"] == "core" and crate["name"] in STRICT_PROTO_CRATES
                and crate.get("pure") is True):
            proto = ["--no-default-features", "--features", "v2-dev-2-proto"]
            yield crate["workspace"], label + ":proto", args + proto + ["--"] + lints


def clippy(offline, raw=None):
    """Default clippy (deny-level lints) on every active workspace; strict lints on listed crates."""
    problems, details, seconds = [], {}, 0.0
    workspaces = deps.cargo_workspaces()
    strict = load_strict()
    inventory = strict_inventory_problems(workspaces, strict)
    if inventory:
        return common.Result("rust:clippy", "fail", "; ".join(inventory), {"problems": inventory})
    for ws, label, args in clippy_jobs(workspaces, strict):
        code, warnings, errors, secs, cmd = _clippy(ws, args, offline, raw, label=label.replace(":", "-"))
        seconds += secs
        details[label] = {"exit_code": code, "errors": errors[:20], "command": cmd}
        if not label.startswith("strict:"):
            details[label]["warnings"] = warnings
        if code != 0:
            problems.append("%s: clippy failed (exit %d): %s" % (label, code, "; ".join(errors[:5])))
    status = "fail" if problems else "pass"
    return common.Result("rust:clippy", status, "; ".join(problems) if problems else
                         "no deny-level findings; %d strict crate(s) clean" % len(strict), details, seconds)
