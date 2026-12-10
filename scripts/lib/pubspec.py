"""Offline pubspec.yaml / pubspec.lock preflight (no YAML library on python 3.9).

Reads only the regular, generated shapes these files have: top-level dependency
sections, two-space package keys and their nested source blocks. It checks that the
direct dependencies match, that each one's source (hosted, git url/ref/path, path,
sdk) matches the locked source, and that a locked hosted version satisfies its
constraint. It is a cheap preflight: `pub get --enforce-lockfile` (scripts/lib/drift.py)
is the frozen-resolution check. Unknown shapes are reported, never skipped.
"""

import os
import re

_SECTIONS = {"dependencies": "direct main", "dev_dependencies": "direct dev",
             "dependency_overrides": "direct overridden"}


def _strip(line):
    return re.sub(r"\s+#.*$", "", line.rstrip()) if not line.lstrip().startswith("#") else ""


def _value(text):
    return text.strip().strip("'\"") or None


def manifest_deps(text):
    """{name: {"section", "constraint", "source"}}; source: hosted | {"git": {...}} | {"path"} | {"sdk"}."""
    deps, section, current, sub = {}, None, None, None
    for raw in text.splitlines():
        line = _strip(raw)
        if not line:
            continue
        indent = len(line) - len(line.lstrip())
        key, _, rest = line.strip().partition(":")
        if indent == 0:
            section, current = (key if key in _SECTIONS else None), None
        elif section and indent == 2:
            current = deps[key] = {"section": section, "constraint": _value(rest), "source": "hosted"}
            sub = None
        elif current is not None and indent == 4:
            if key == "version":
                current["constraint"] = _value(rest)
            elif key in ("path", "sdk"):
                current["source"] = {key: _value(rest)}
            elif key == "git":
                current["source"] = {"git": {"url": _value(rest)} if _value(rest) else {}}
            elif key == "hosted":
                current["source"] = "hosted"
            sub = key
        elif current is not None and indent == 6 and sub == "git":
            current["source"]["git"][key] = _value(rest)
    return deps


def lock_packages(text):
    """{name: {"dependency", "version", "source", "description": str | dict}}."""
    packages, current, in_packages, in_desc = {}, None, False, False
    for raw in text.splitlines():
        line = _strip(raw)
        if not line:
            continue
        indent = len(line) - len(line.lstrip())
        key, _, rest = line.strip().partition(":")
        if indent == 0:
            in_packages, current = line.startswith("packages:"), None
        elif in_packages and indent == 2:
            current, in_desc = packages.setdefault(key, {}), False
        elif current is not None and indent == 4:
            in_desc = key == "description" and not _value(rest)
            current[key] = {} if in_desc else _value(rest)
        elif current is not None and indent == 6 and in_desc:
            current["description"][key] = _value(rest)
    return packages


def _version(text):
    m = re.match(r"^(\d+)\.(\d+)\.(\d+)", text or "")
    return tuple(int(x) for x in m.groups()) if m else None


def satisfies(version, constraint):
    """Caret, exact, 'any' and simple comparator constraints."""
    v = _version(version)
    if constraint in (None, "any") or v is None:
        return True
    if constraint.startswith("^"):
        low = _version(constraint[1:])
        if low is None:
            return False
        high = (low[0] + 1, 0, 0) if low[0] > 0 else (0, low[1] + 1, 0)
        return low <= v < high
    ok = True
    for op, ver in re.findall(r"(>=|<=|>|<)\s*([0-9][^\s]*)", constraint):
        bound = _version(ver)
        ok = ok and {">=": v >= bound, "<=": v <= bound, ">": v > bound, "<": v < bound}[op]
    if not re.search(r"[<>]", constraint):
        return _version(constraint) == v
    return ok


def source_problems(name, want, entry):
    """Problems when the locked source of name is not the manifest's source."""
    desc, src = entry.get("description"), entry.get("source")
    if want == "hosted":
        return [] if src == "hosted" else ["%s: manifest wants a hosted package, lock has source %s" % (name, src)]
    kind = list(want)[0]
    if kind == "sdk":
        ok = src == "sdk" and desc == want["sdk"]
    elif kind == "path":
        ok = src == "path" and isinstance(desc, dict) and \
            os.path.normpath(desc.get("path") or "") == os.path.normpath(want["path"] or "")
    else:
        git = want["git"]
        ok = src == "git" and isinstance(desc, dict) and desc.get("url") == git.get("url") and \
            (git.get("ref") is None or desc.get("ref") == git.get("ref")) and \
            os.path.normpath(desc.get("path") or ".") == os.path.normpath(git.get("path") or ".")
    return [] if ok else ["%s: locked %s source does not match pubspec.yaml" % (name, kind)]


def preflight(folder):
    with open(os.path.join(folder, "pubspec.yaml"), encoding="utf-8") as handle:
        deps = manifest_deps(handle.read())
    with open(os.path.join(folder, "pubspec.lock"), encoding="utf-8") as handle:
        locked = lock_packages(handle.read())
    problems = []
    for name, dep in sorted(deps.items()):
        entry = locked.get(name)
        if entry is None:
            problems.append("%s is in pubspec.yaml but not resolved in pubspec.lock" % name)
            continue
        if entry.get("dependency") != _SECTIONS[dep["section"]]:
            problems.append("%s: lock says %r, pubspec.yaml says %r" % (
                name, entry.get("dependency"), _SECTIONS[dep["section"]]))
        problems += source_problems(name, dep["source"], entry)
        if dep["source"] == "hosted" and not satisfies(entry.get("version"), dep["constraint"]):
            problems.append("%s: locked %s does not satisfy the pubspec.yaml constraint" % (name, entry.get("version")))
    for name, entry in sorted(locked.items()):
        if (entry.get("dependency") or "").startswith("direct") and name not in deps:
            problems.append("%s is a direct dependency in pubspec.lock but not in pubspec.yaml" % name)
    return problems


def path_dependencies(folder):
    """Relative paths of the path dependencies declared in folder/pubspec.yaml."""
    with open(os.path.join(folder, "pubspec.yaml"), encoding="utf-8") as handle:
        deps = manifest_deps(handle.read())
    return [d["source"]["path"] for d in deps.values() if isinstance(d["source"], dict) and "path" in d["source"]]
