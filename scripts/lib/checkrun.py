"""Orchestration for scripts/check: tiers, source integrity, environment record."""

import errno
import hashlib
import os
import time
from pathlib import Path

from . import android, capacity, cipins, common, deps, flutter, flutterapp, gatepolicy, go, knownfail, lifecycle, osv, pathpolicy, publication, purity, rust, secrets, sizes, sources, testcheck

MERGE_LONG_FAIL_FAST = "SIGRELAY_MERGE_LONG_FAIL_FAST"
MERGE_FULL_PREFLIGHT = "SIGRELAY_MERGE_FULL_PREFLIGHT"
FULL_DEPENDENCY_STEPS = gatepolicy.FULL_PREFLIGHT

TIER_DOC = {
    "fast": "secret scans (tree and staged), path policy, publication scrub, size/cfg/record ratchet and baseline transition, "
            "known-failures file, lockfile classification and preflight, pure-crate dependency bans, Rust pins (Go/Flutter/Dart when used), ci:toolchain-pins, rustfmt, fast tests",
    "full": "fast + frozen lockfile resolution, clippy, cargo deny, osv-scanner, full tests",
    "long": "long test items (quarantined failures are debt, never a pass), toolchain, known-failure file",
}


def size_check(source, update=False, init=False, base=None):
    """Hard limits against the baseline, plus the baseline transition from base (HEAD)."""
    start = time.time()
    findings = sizes.scan_source(source)
    baseline = lifecycle.baseline(source)[0] or {}
    if init:
        life = lifecycle.load(sources.Source("tree"))
        if os.path.exists(sizes.BASELINE) or lifecycle.checkpoint(life):
            return common.Result("sizes", "fail", "refused: the baseline is initialized once (checkpoint in "
                                 "gates/lifecycle.toml); it may only shrink")
        sizes.write_baseline({f["key"]: f["value"] for f in findings if f["level"] == "hard"})
        baseline = sizes.load_baseline()
    elif update:
        sizes.write_baseline(sizes.tightened(baseline, findings))
        baseline = sizes.load_baseline()
    failures, notes = sizes.ratchet(findings, baseline)
    if base is not None:
        failures += lifecycle.ratchet_problems(base, source)
    soft = [f for f in findings if f["level"] == "soft"]
    unmeasured = sorted(f["path"] for f in findings if f["level"] == "unmeasured")
    details = {"failures": failures, "notes": notes[:100], "baseline_entries": len(baseline),
               "hard_findings": sum(1 for f in findings if f["level"] == "hard"),
               "soft_findings": [{k: f[k] for k in ("key", "value", "limit")} for f in soft],
               "unmeasured_functions": {"count": len(unmeasured), "paths": unmeasured[:200],
                                        "note": "no function measurement for this language; file limits only"}}
    if init:
        details["initialized_sha384"] = common.sha384_file(sizes.BASELINE)
    status = "fail" if failures else "pass"
    summary = ("%d ratchet failure(s)" % len(failures)) if failures else (
        "within limits or baseline (%d baselined, %d soft-limit crossings, %d files with unmeasured functions)"
        % (len(baseline), len(soft), len(unmeasured)))
    return common.Result("sizes", status, summary, details, time.time() - start)


def known_failures_static():
    life = lifecycle.load(sources.Source("tree"))
    entries = knownfail.load()
    problems = knownfail.validate(entries, unknown_allowed=lifecycle.unknown_allowed(life))
    return common.Result("known-failures", "fail" if problems else "pass",
                         "; ".join(problems[:5]) if problems else "%d entries valid" % len(entries),
                         {"problems": problems})


def _head_source():
    return sources.Source("HEAD") if source_state()["head"] else None


def _staged_paths():
    out = common.git("diff", "--cached", "--name-only", "-z", "--no-renames", "--diff-filter=ACMRT")
    return [p for p in out.split("\0") if p]


def plan(tier, staged, outgoing, only=None):
    """Ordered list of (name, callable(ctx)) for the requested run."""
    def scan(mode):
        return lambda c: secrets.scan(mode, c["report"]("gitleaks-%s.json" % mode), outgoing, raw=c["raw"])
    if staged and not tier:
        return [("secrets:staged", scan("staged")),
                ("path-policy", lambda c: pathpolicy.check(sources.Source("index"), _staged_paths())),
                ("publication-scrub", lambda c: publication.check(sources.Source("index"))),
                ("sizes", lambda c: size_check(sources.Source("index"), base=_head_source()))]
    if outgoing and not tier:
        return [("secrets:outgoing", scan("outgoing"))]
    if tier == "long":
        return [("toolchain", lambda c: rust.toolchain()), ("known-failures", lambda c: known_failures_static()),
                ("tests", lambda c: testcheck.tests_check("long", c["offline"], c["raw"], only,
                                                    fail_fast=c.get("long_fail_fast", False), policy=c.get("policy")))]
    steps = [
        ("secrets:tree", scan("tree")),
        ("secrets:staged", scan("staged")),
        ("path-policy", lambda c: pathpolicy.check(sources.Source("tree"))),
        ("path-policy:staged", lambda c: pathpolicy.check(sources.Source("index"), _staged_paths(),
                                                         name="path-policy:staged")),
        ("publication-scrub", lambda c: publication.check(sources.Source("tree"))),
        ("sizes", lambda c: size_check(sources.Source("tree"), c["update"], c["init"], _head_source())),
        ("known-failures", lambda c: known_failures_static()),
        ("deps-coverage", lambda c: deps.coverage(sources.Source("tree").paths())),
        ("deps-preflight", lambda c: deps.preflight()),
        ("pure-dependencies", lambda c: purity.check(c["raw"])),
        ("toolchain", lambda c: rust.toolchain()),
        ("flutter-toolchain", lambda c: flutter.toolchain()),
        ("flutter-app-isolation", lambda c: flutterapp.check()),
        ("go-toolchain", lambda c: go.toolchain()),
        ("ci-pins", lambda c: cipins.check()),
        ("android-abi-owner", lambda c: android.check()),
        ("fmt", lambda c: rust.fmt(c["raw"])),
    ]
    if tier == "full":
        steps += [
            ("drift", lambda c: deps.drift(c["offline"], c["raw"])),
            ("clippy", lambda c: rust.clippy(c["offline"], c["raw"])),
            ("cargo-deny", lambda c: deps.cargo_deny(c["offline"], c["raw"])),
            ("osv", lambda c: osv.osv([r["path"] for r in deps.load()[0]], c["report"]("osv.json"), c["raw"])),
        ]
    steps.append(("tests", lambda c: testcheck.tests_check(tier, c["offline"], c["raw"], only,
                                                         policy=c.get("policy"),
                                                         check_base=c.get("check_base", testcheck.BASE_UNSET))))
    return steps


def ancestor_cargo_configs():
    """Record metadata-only locations of Cargo config entries outside the checkout."""
    entries = []
    for distance, parent in enumerate(Path(common.ROOT).resolve().parents, 1):
        for path in (".cargo/config", ".cargo/config.toml"):
            entry = {"parent_levels": distance, "path": path}
            try:
                (parent / path).lstat()
            except FileNotFoundError:
                continue
            except OSError as err:
                entry["error"] = errno.errorcode.get(err.errno, "UNKNOWN")
            entries.append(entry)
    return entries


def sanitize_build_environment():
    """Clear inherited Rust/Cargo overrides before any gate subprocess is started."""
    compiler = {"RUSTFLAGS", "RUSTDOCFLAGS", "RUSTC", "RUSTDOC", "RUSTC_BOOTSTRAP",
                "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_ENCODED_RUSTFLAGS",
                "CARGO_ENCODED_RUSTDOCFLAGS", "CLIPPY_ARGS", "CLIPPY_CONF_DIR"}
    prefixes = ("CARGO_BUILD_", "CARGO_PROFILE_", "CARGO_TARGET_", "CARGO_ALIAS_")
    allowed = {"CARGO_BUILD_JOBS", "CARGO_TARGET_DIR"}  # launcher and controlled test settings
    cleared = sorted(name for name in os.environ if name in compiler or
                     (name.startswith(prefixes) and name not in allowed))
    for name in cleared:
        del os.environ[name]
    incremental = os.environ.get("CARGO_INCREMENTAL")
    return {
        "policy": "clear inherited Rust/Cargo build overrides",
        "cleared_overrides": cleared,
        "ancestor_cargo_configs": ancestor_cargo_configs(),
        "cargo_incremental": incremental if incremental in (None, "0", "1") else "invalid",
        "cargo_target_dir_override": "CARGO_TARGET_DIR" in os.environ,
    }


def environment(tier, offline):
    workspaces = deps.cargo_workspaces()
    warm = {ws: os.path.isdir(os.path.join(common.ROOT, ws, "target", "debug")) for ws in workspaces}
    return {
        "hardware": common.hardware(),
        "build_profile": "dev (debug) for cargo test and clippy",
        "cache_state": {ws: ("warm" if w else "cold") for ws, w in warm.items()},
        "concurrency": {"cpu_count": os.cpu_count(), "available_cpus": capacity.cpus(), "CARGO_BUILD_JOBS": os.environ.get("CARGO_BUILD_JOBS"),
                        "RUST_TEST_THREADS": os.environ.get("RUST_TEST_THREADS"),
                        "note": "libtest default threads unless an item sets test_threads"},
        "cargo_network": "offline" if offline else "online",
        "tools": {name: common.tool_version(cmd, env={"GOTOOLCHAIN": "local"} if name == "go" else None)
                  for name, cmd in (
            ("python", ["python3", "--version"]), ("git", ["git", "--version"]),
            ("rustc", ["rustc", "--version"]), ("cargo", ["cargo", "--version"]), ("go", ["go", "version"]),
            ("gitleaks", ["gitleaks", "version"]), ("cargo-deny", ["cargo", "deny", "--version"]),
            ("osv-scanner", ["osv-scanner", "--version"]))},
    }


def config_digests():
    """SHA-384 of the configuration that defines the tests (bound into the record)."""
    out = {}
    for rel in ("gates/tiers.toml", "gates/known-failures.toml", "gates/lifecycle.toml"):
        data = sources.Source("tree").read(rel)
        out[rel] = hashlib.sha384(data).hexdigest() if data is not None else None
    return out


def source_state():
    """Identity of the source inputs: HEAD, index entries, and every dirty/untracked path's stat."""
    code, out, _, _ = common.run(["git", "rev-parse", "--verify", "-q", "HEAD"])
    head = out.decode().strip() if code == 0 else None
    tree = common.git("rev-parse", "HEAD^{tree}").strip() if head else None
    index = hashlib.sha384(common.git("ls-files", "-s", "-z").encode()).hexdigest()
    status = common.git("status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames")
    dirty = sorted(e[3:] for e in status.split("\0") if e)
    stats = []
    for path in dirty:
        try:
            st = os.lstat(os.path.join(common.ROOT, path))
            stats.append("%s %d %d" % (path, st.st_size, st.st_mtime_ns))
        except OSError:
            stats.append("%s missing" % path)
    return {"head": head, "head_tree": tree, "index_sha384": index, "dirty": bool(dirty), "dirty_paths": len(dirty),
            "dirty_sha384": hashlib.sha384("\n".join(stats).encode()).hexdigest()}
