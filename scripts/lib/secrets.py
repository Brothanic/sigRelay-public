"""gitleaks wrapper (process 2.2). Output is always redacted; values are never printed.

Tree and staged scans use a private parentless Git commit to scan selected files as
text. Tree selects tracked and untracked-not-ignored regular files. Staged selects
changed Git blobs. Outgoing scans Git history. Dir scans raw logs before storage.
Files pinned in gates/secret-fixtures.toml (upstream test fixtures, and project files with
too many reviewed values to list in .gitleaks.toml) are cleared only for their pinned rule
and only while their exact bytes match the pinned SHA-384.
"""

import hashlib
import json
import os
import re
import tempfile

from . import common, pathpolicy, sources, tomlmini

CONFIG = os.path.join(common.ROOT, ".gitleaks.toml")
RULES_START = b"# BEGIN PINNED GITLEAKS RULES\n"
RULES_END = b"# END PINNED GITLEAKS RULES\n"
RULES_SHA384 = "a96ec442e10ad6a4b026966193d055068eb2c1bb05ff83b88d967394e2b0843d17c706ddef13d05c58a765a1d617fc6b"
# Only the project's conventional allowlist blocks may follow the pinned policy.
# Strings are single TOML literals, so extra keys, quoted table names and nesting cannot
# be interpreted by gitleaks outside the accepted block grammar.
_PATTERN_LIST = rb"\[\s*(?:'''(?:[^'\r\n]|'(?!''))+'''\s*,?\s*)+\]"
_PATH_LITERAL = rb"'''\^(?:[^'\\\r\n.^$*+?()[\]{}|]|\\[^A-Za-z0-9'\r\n]|'(?!''))+\$'''"
_PATH_LIST = rb"\[\s*" + _PATH_LITERAL + rb"(?:\s*,\s*" + _PATH_LITERAL + rb")*\s*,?\s*\]"
_PROJECT_ALLOWLIST = re.compile(
    rb'\[\[allowlists\]\]\n'
    rb'description = "[^"\\\r\n]+"\n'
    rb'targetRules = \["[A-Za-z0-9_-]+"\]\n'
    rb'condition = "AND"\nregexTarget = "(?:secret|line)"\n'
    rb'regexes = ' + _PATTERN_LIST + rb'\npaths = ' + _PATH_LIST
)

FIXTURES = os.path.join(common.GATES, "secret-fixtures.toml")
_REV = r"[A-Za-z0-9_./@^~{}:][A-Za-z0-9_./@^~{}:-]*"
_RANGE = re.compile(r"^%s(\.\.\.?%s| --not --remotes=[A-Za-z0-9_.-]+)?$" % (_REV, _REV))


def _materialize_staged(root, dest):
    """Materialize changed index blobs without checkout filters or working-tree bytes."""
    raw = common.git("diff", "--cached", "--raw", "-z", "--no-renames", "--no-abbrev",
                     "--diff-filter=ACMT", cwd=root)
    fields = raw.split("\0")[:-1]
    if len(fields) % 2:
        raise common.GitError("invalid staged path list")
    paths = []
    for header, path in zip(fields[::2], fields[1::2]):
        _, mode, _, oid, _ = header.split()
        if mode not in sources.REGULAR:  # Mode policy was checked before materialization.
            continue
        code, data, _, _ = common.run(["git", "cat-file", "blob", oid], cwd=root)
        if code != 0:
            raise common.GitError("could not read a staged blob (exit %d)" % code)
        target = os.path.join(dest, path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "xb") as output:
            output.write(data)
        paths.append(path)
    return paths


def _snapshot_environment():
    """Keep the temporary scanner repo independent of the caller's Git configuration and index."""
    env = {key: None for key in os.environ if key.startswith("GIT_")}
    env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull, GIT_ATTR_NOSYSTEM="1",
               GIT_AUTHOR_NAME="sigRelay scanner", GIT_COMMITTER_NAME="sigRelay scanner",
               GIT_AUTHOR_EMAIL="scanner@example.invalid", GIT_COMMITTER_EMAIL="scanner@example.invalid",
               GIT_AUTHOR_DATE="2000-01-01T00:00:00Z", GIT_COMMITTER_DATE="2000-01-01T00:00:00Z")
    return env


def _snapshot_git(cwd, env, *args, data=None):
    code, out, err, _ = common.run(["git", *args], cwd=cwd, env=env, input_bytes=data)
    if code != 0 or err.strip():
        raise common.GitError("Git could not %s while building or reading the scan snapshot" % args[0])
    return out


def _snapshot(source, paths, cwd, env):
    """Write every selected file as an ordinary blob with its original relative path."""
    _snapshot_git(cwd, env, "init", "-q", "--template=", "--object-format=sha1")
    entries = bytearray()
    expected = set()
    for offset in range(0, len(paths), 64):
        batch = paths[offset:offset + 64]
        objects = _snapshot_git(cwd, env, "hash-object", "-w", "--no-filters", "--",
                                *(os.path.join(source, path) for path in batch)).splitlines()
        if len(objects) != len(batch) or any(not re.fullmatch(rb"[0-9a-f]{40}", oid) for oid in objects):
            raise common.GitError("scan snapshot did not hash every selected path")
        for path, oid in zip(batch, objects):
            entry = oid + b"\t" + os.fsencode(path)
            entries.extend(b"100644 " + entry + b"\0")
            expected.add(b"100644 blob " + entry)
    _snapshot_git(cwd, env, "update-index", "-z", "--index-info", data=bytes(entries))
    tree = _snapshot_git(cwd, env, "write-tree").strip().decode("ascii")
    actual = _snapshot_git(cwd, env, "ls-tree", "-r", "-z", tree).split(b"\0")[:-1]
    if len(actual) != len(paths) or set(actual) != expected:
        raise common.GitError("scan snapshot tree differs from the selected paths and blobs")
    return _snapshot_git(cwd, env, "commit-tree", tree, "-m", "Secret scan snapshot").strip().decode("ascii")


def load_fixtures(path=FIXTURES, *, text=None):
    data = tomlmini.loads(text) if text is not None else tomlmini.load(path) if os.path.exists(path) else {}
    rows = data.get("fixture", [])
    for row in rows:
        if not (row.get("path") and row.get("rule") and re.match(r"^[0-9a-f]{96}$", row.get("sha384", ""))
                and row.get("reason")):
            raise ValueError("secret-fixtures.toml: every [[fixture]] needs path, rule, sha384 and reason")
    pins = {}
    for r in rows:  # a path may pin several exact versions (a historical one for outgoing scans)
        pins.setdefault((r["path"], r["rule"]), set()).add(r["sha384"])
    return pins


def _fixture_bytes(finding, mode, root):
    if mode == "tree":
        return sources.Source("tree", root).read(finding["File"])
    rev = "index" if mode == "staged" else finding.get("Commit")
    return sources.Source(rev, root).read(finding["File"]) if rev else None


def cleared_fixture(finding, mode, root, pins, snapshot_read=None):
    digests = pins.get((finding["File"], finding["RuleID"]))
    if not digests:
        return False
    data = snapshot_read(finding["File"]) if snapshot_read else _fixture_bytes(finding, mode, root)
    return data is not None and hashlib.sha384(data).hexdigest() in digests


def _scanner_config(config, temp):
    """Snapshot the self-contained policy after verifying its upstream rules."""
    with open(config, "rb") as handle:
        policy = handle.read()
    pinned, end, suffix = policy.partition(RULES_END)
    if not end or hashlib.sha384(pinned + end).hexdigest() != RULES_SHA384:
        raise ValueError("gitleaks header and upstream rules differ from the pin")
    significant = b"\n".join(line for line in suffix.split(b"\n")
                             if line.strip() and not line.lstrip().startswith(b"#"))
    if significant:
        blocks = significant.split(b"\n[[allowlists]]")
        if not _PROJECT_ALLOWLIST.fullmatch(blocks[0]) or any(
            not _PROJECT_ALLOWLIST.fullmatch(b"[[allowlists]]" + block) for block in blocks[1:]
        ):
            raise ValueError("only project allowlists may follow the pinned gitleaks rules")
    checked = os.path.join(temp, "scanner.toml")
    with open(checked, "xb") as output:
        output.write(policy)
    return checked


def _command(mode, target, log_range, config, report_path, empty_ignore):
    if mode == "dir":
        base = ["gitleaks", "dir", target]
    else:
        opts = "--root --diff-merges=separate --no-renames" if mode == "outgoing" else "--root --no-renames -1"
        log_options = opts + " --text --no-textconv --no-ext-diff " + log_range + " --"
        base = ["gitleaks", "git", "--log-opts=" + log_options, target]
    return base + ["--config", config, "--ignore-gitleaks-allow", "--gitleaks-ignore-path", empty_ignore,
                   "--redact=100", "--no-banner", "--log-level", "error",
                   "--report-format", "json", "--report-path", report_path, "--exit-code", "0"]


def _has_source_ignore(root):
    # Gitleaks 8.30.1 also loads <source>/.gitleaksignore, regardless of the CLI path.
    # Refuse its presence without opening it, including ignored and untracked files.
    try:
        os.lstat(os.path.join(root, ".gitleaksignore"))
    except FileNotFoundError:
        return False
    return True


def _snapshot_inputs(mode, root, temp):
    if mode == "tree":
        return root, sources.Source("tree", root).paths()
    staged = os.path.join(temp, "index-blobs")
    os.mkdir(staged)
    return staged, _materialize_staged(root, staged)


def outgoing_names(log_range, root, policy_source=None):
    """Check all newly reachable commit-to-parent deltas by mode and name only."""
    revisions = common.git("rev-list", *log_range.split(), "--", cwd=root).splitlines()
    policy, debt = pathpolicy.name_rules(policy_source or sources.Source("tree", root), optional=True)
    if revisions:
        code, raw, err, _ = common.run(
            ["git", "diff-tree", "--stdin", "--root", "-m", "-r", "--raw", "-z", "--no-renames",
             "--no-commit-id", "--no-abbrev", "--ignore-submodules=none"], cwd=root,
            input_bytes=("\n".join(revisions) + "\n").encode())
        if code != 0 or err.strip():
            raise common.GitError("could not enumerate outgoing Git deltas")
        fields = raw.split(b"\0")[:-1]
        if len(fields) % 2:
            raise common.GitError("invalid outgoing Git delta inventory")
        found = set()
        for header, encoded in zip(fields[::2], fields[1::2]):
            _, mode, _, oid, _ = header.decode("ascii").split()
            path = os.fsdecode(encoded)
            # Even a deletion's old bytes are visible to the history scanner.
            if pathpolicy.protected_name(path):
                found.add((path, ".env file or directory"))
            elif mode != "000000":
                reason = pathpolicy.entry_reason(mode, path, policy, debt)
                if reason:
                    found.add((path, reason))
                elif mode == "120000":
                    target = common.git("cat-file", "blob", oid, cwd=root)
                    if target != pathpolicy.SYMLINKS[path]:
                        found.add((path, "historical symbolic link differs from its pinned target"))
        if found:
            return len(revisions), ["%s: %s" % row for row in sorted(found)]
    return len(revisions), []


def scan(mode, report_path, log_range=None, root=None, config=None, raw=None, folder=None, fixtures=FIXTURES):
    """mode: 'tree', 'staged', 'outgoing' or 'dir' (folder). Returns a common.Result."""
    root = os.path.abspath(root or common.ROOT)
    name = "secrets:" + mode
    if mode == "outgoing" and (not log_range or log_range.startswith("-") or not _RANGE.fullmatch(log_range)):
        return common.Result(name, "fail", "refused: invalid outgoing range")
    if mode not in ("tree", "staged", "outgoing", "dir"):
        raise ValueError(mode)
    if os.path.exists(report_path):
        os.remove(report_path)
    source_root = folder if mode == "dir" else root
    refusal = "source-root .gitleaksignore is forbidden; use the reviewed gate allowlists"
    if _has_source_ignore(source_root):
        return common.Result(name, "fail", refusal)
    details = {}
    try:
        problems = []
        if mode == "outgoing":
            details["commits_scanned"], problems = outgoing_names(log_range, root)
        elif mode in ("tree", "staged"):
            source = sources.Source("index" if mode == "staged" else "tree", root)
            problems = pathpolicy.preflight(source, optional=True).details["problems"]
        if problems:
            return common.Result(name, "fail", "path and mode preflight refused scan inputs",
                                 dict(details, problems=problems[:200]))
    except (common.GitError, OSError, ValueError):
        return common.Result(name, "fail", "could not resolve outgoing Git history and path metadata" if
                             mode == "outgoing" else "could not resolve scan input path metadata")
    with tempfile.TemporaryDirectory(prefix="sigrelay-gitleaks-") as temp:
        empty_ignore = os.path.join(temp, "empty-ignore")
        with open(empty_ignore, "xb"):
            pass
        try:
            combined = _scanner_config(os.path.abspath(config or CONFIG), temp)
        except (OSError, ValueError):
            return common.Result(name, "fail", "could not load the reviewed gitleaks configuration and pinned rules")
        cwd, env, snapshot_read = source_root, None, None
        try:
            if mode in ("tree", "staged"):
                source, paths = _snapshot_inputs(mode, root, temp)
                if _has_source_ignore(source):
                    return common.Result(name, "fail", refusal)
                cwd = os.path.join(temp, "snapshot")
                os.mkdir(cwd)
                env = _snapshot_environment()
                log_range = _snapshot(source, paths, cwd, env)
                details["files_scanned"] = len(paths)
                snapshot_read = lambda path: _snapshot_git(cwd, env, "cat-file", "blob", log_range + ":" + path)
            cmd = _command(mode, ".", log_range, combined, os.path.abspath(report_path), empty_ignore)
            code, out, err, seconds = common.run(cmd, cwd=cwd, env=env, timeout=1800)
            if _has_source_ignore(source_root):
                if os.path.exists(report_path):
                    os.remove(report_path)
                return common.Result(name, "fail", refusal)
            return _finish_scan(name, mode, root, report_path, raw, details, code, out, err, seconds, snapshot_read, fixtures)
        except (common.GitError, OSError):
            return common.Result(name, "fail", "could not read Git scan inputs or results", details)


def _finish_scan(name, mode, root, report_path, raw, details, code, out, err, seconds, snapshot_read, fixtures):
    if mode != "dir" and err.strip():
        if os.path.exists(report_path):
            os.remove(report_path)
        # The scanner's Git diagnostic can contain patch text. Do not retain it.
        if raw:
            raw.save("gitleaks-%s.log" % mode, b"gitleaks reported an error while reading Git history\n")
        return common.Result(name, "fail", "gitleaks reported an error while reading Git history", details, seconds)
    if raw:
        details["raw_log"] = raw.save("gitleaks-%s.log" % mode, out + b"\n" + err)
    return _evaluate(name, mode, code, report_path, root, details, seconds, snapshot_read, fixtures)


def _evaluate(name, mode, code, report_path, root, details, seconds, snapshot_read, fixtures=FIXTURES):
    if code != 0 or not os.path.exists(report_path):
        return common.Result(name, "fail", "gitleaks did not complete (exit %d; raw log only)" % code, details,
                             seconds)
    with open(report_path, encoding="utf-8") as handle:
        findings = json.load(handle) or []
    # --redact=100 replaces the value: Secret is exactly REDACTED and Match keeps only the
    # surrounding key text with REDACTED in place of the value (generic-api-key).
    if any(f.get("Secret") != "REDACTED" or "REDACTED" not in str(f.get("Match")) for f in findings):
        os.remove(report_path)
        return common.Result(name, "fail", "redaction check failed; report deleted", details, seconds)
    pins = load_fixtures(fixtures) if mode != "dir" else {}
    real = [f for f in findings if not cleared_fixture(f, mode, root, pins, snapshot_read)]
    rows = [{"rule": f["RuleID"], "file": f["File"], "line": f["StartLine"],
             "commit": (f.get("Commit") or "")[:12] if mode == "outgoing" else ""} for f in real]
    details.update({"findings": rows[:200], "finding_count": len(rows), "exit_code": code,
                    "pinned_fixtures_cleared": len(findings) - len(real), "report": os.path.basename(report_path),
                    "report_sha384": common.sha384_file(report_path)})
    if rows:
        return common.Result(name, "fail", "%d possible secret(s); values redacted" % len(rows), details, seconds)
    return common.Result(name, "pass", "no findings", details, seconds)
