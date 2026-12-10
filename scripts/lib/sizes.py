"""Size limits (process 3.2), cfg(test) placement (3.3), record limits (2.3), ratchet.

Function spans: Rust (rustscan), Python (ast), and Dart, TypeScript/JavaScript, Go,
Swift, Kotlin and Java (bracescan). A file in one of these languages that cannot be
measured is a hard `unmeasured:` finding. Other code languages (shell, PowerShell,
C/C++, Objective-C) get file limits and an explicit `unmeasured` note, never a
silent pass.
"""

import ast
import fnmatch
import json
import os

from . import bracescan, cargotargets, common, rustscan, tomlmini

PROD_FILE, TEST_FILE = (800, 1500), (2000, 3000)
PROD_FN, TEST_FN = (80, 150), (150, 300)
TEST_MODULE = 200
CODE_EXT = {
    ".rs": "rust", ".py": "python", ".dart": "dart", ".go": "go", ".ts": "ts", ".tsx": "ts",
    ".js": "js", ".mjs": "js", ".cjs": "js", ".sh": "shell", ".ps1": "powershell", ".kt": "kotlin",
    ".kts": "kotlin", ".swift": "swift", ".java": "java", ".c": "c", ".h": "c", ".cc": "cpp",
    ".cpp": "cpp", ".m": "objc", ".mm": "objc",
}
_TEST_DIRS = {"tests", "test", "integration_test", "__tests__", "testdata"}
BASELINE = os.path.join(common.GATES, "size-baseline.json")
FUNCTION_LANGS = ("rust", "python") + bracescan.LANGS


def language(path, data):
    ext = os.path.splitext(path)[1].lower()
    if ext in CODE_EXT:
        return CODE_EXT[ext]
    if not ext and data.startswith(b"#!"):
        first = data.split(b"\n", 1)[0]
        return "python" if b"python" in first else "shell"
    return None


def is_test_path(path):
    parts = path.split("/")
    name = parts[-1]
    if any(p in _TEST_DIRS for p in parts[:-1]):
        return True
    if name == "tests.rs" or name.endswith(("_tests.rs", "_test.rs", "_test.dart", "_test.go", "_test.py")):
        return True
    return (name.startswith("test_") and name.endswith(".py")) or ".test." in name or ".spec." in name


def _load_size_config(name, source):
    if source is not None and source.mode == "index":
        data = source.read("gates/" + name)
        return tomlmini.loads(data.decode("utf-8")) if data is not None else {}
    path = os.path.join(common.GATES, name)
    return tomlmini.load(path) if os.path.exists(path) else {}


def load_exemptions(source=None):
    data = _load_size_config("size-exempt.toml", source)
    rules = []
    for kind in ("exempt", "generated"):
        for row in data.get(kind, []):
            need = "reason" if kind == "exempt" else "generator"
            if not row.get("path") or not row.get(need):
                raise ValueError("size-exempt.toml: every [[%s]] needs path and %s" % (kind, need))
            rules.append(row["path"])
    return rules


def _exempt(path, rules):
    return any(path.startswith(r) if r.endswith("/") else (path == r or fnmatch.fnmatch(path, r)) for r in rules)


def _finding(kind, path, key, value, limits, test):
    soft, hard = limits
    if hard is not None and value > hard:
        level = "hard"
    elif soft is not None and value > soft:
        level = "soft"
    else:
        return None
    return {"key": key, "kind": kind, "path": path, "value": value, "level": level,
            "limit": hard if level == "hard" else soft, "test": test}


def _python_functions(text):
    try:
        tree = ast.parse(text)
    except (SyntaxError, ValueError) as err:
        raise bracescan.Unparseable("python: %s" % type(err).__name__)
    out = []

    def walk(node, prefix):
        for child in ast.iter_child_nodes(node):
            if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                qual = prefix + [child.name]
                if not isinstance(child, ast.ClassDef):
                    out.append({"qualname": ".".join(qual), "name": child.name,
                                "lines": child.end_lineno - child.lineno + 1, "test": False})
                walk(child, qual)
            else:
                walk(child, prefix)

    walk(tree, [])
    return out


def scan_file(path, data, *, rust_test=False):
    """Return all findings (soft and hard) for one file."""
    lang = language(path, data)
    if lang is None:
        return []
    text = data.decode("utf-8", errors="replace").replace("\r\n", "\n").replace("\r", "\n")
    lines = text.count("\n") + (0 if text.endswith("\n") or not text else 1)
    test_file = rust_test if lang == "rust" else is_test_path(path)
    out = [_finding("file", path, "file:" + path, lines, TEST_FILE if test_file else PROD_FILE, test_file)]
    try:
        functions = _functions(lang, path, text, test_file, out)
    except bracescan.Unparseable:
        out.append({"key": "unmeasured:" + path, "kind": "unmeasured", "path": path, "level": "hard",
                    "value": 1, "limit": 0, "test": test_file})
        functions = []
    if lang not in FUNCTION_LANGS:
        out.append({"key": "unmeasured:" + path, "kind": "unmeasured", "path": path, "level": "unmeasured",
                    "value": 1, "limit": 0, "test": test_file, "language": lang})
    seen = {}
    for fn in functions:
        qual = fn["qualname"]
        seen[qual] = seen.get(qual, 0) + 1
        key = "fn:%s::%s" % (path, qual) + ("#%d" % seen[qual] if seen[qual] > 1 else "")
        out.append(_finding("function", path, key, fn["lines"], TEST_FN if fn["test"] else PROD_FN, fn["test"]))
    return [f for f in out if f]


def _functions(lang, path, text, test_file, out):
    """Function spans for lang; appends Rust test-module and cfg findings to out."""
    functions = []
    if lang == "rust":
        scan = rustscan.scan(text, test_file=test_file)
        functions = scan.functions
        for mod in scan.test_modules:
            out.append(_finding("test_module", path, "testmod:%s::%s@%d" % (path, mod["name"], _nth(
                scan.test_modules, mod)), mod["lines"], (None, TEST_MODULE), True))
        if scan.cfg_violations:
            out.append({"key": "cfg:" + path, "kind": "cfg_test", "path": path, "level": "hard",
                        "value": len(scan.cfg_violations), "limit": 0, "test": False,
                        "lines": [v["line"] for v in scan.cfg_violations]})
    elif lang == "python":
        functions = _python_functions(text)
    elif lang in bracescan.LANGS:
        functions = bracescan.scan(text, lang)
    for fn in functions:
        fn["test"] = fn.get("test") or test_file
    return functions


def _nth(mods, mod):
    same = [m for m in mods if m["name"] == mod["name"]]
    return same.index(mod) + 1


def scan_source(source, only_paths=None):
    rules = load_exemptions(source)
    all_paths = source.paths()
    paths = [p for p in all_paths if not _exempt(p, rules)]
    if only_paths is not None:
        wanted = set(only_paths)
        paths = [p for p in paths if p in wanted]
    candidates = [p for p in paths if os.path.splitext(p)[1].lower() in CODE_EXT or "." not in os.path.basename(p)]
    rust_tests = cargotargets.test_sources(source, all_paths) if any(p.endswith(".rs") for p in candidates) else set()
    findings = []
    for path, data in source.read_many(candidates):
        findings.extend(scan_file(path, data, rust_test=path in rust_tests))
    findings.extend(scan_records(source, paths))
    return findings


def scan_records(source, paths):
    cfg = _load_size_config("records.toml", source)
    if not cfg:
        return []
    sizes = {}
    wanted = set()
    for row in cfg.get("record", []):
        wanted.update(p for p in paths if path_glob(p, row["path"]))
    for row in cfg.get("budget", []):
        wanted.update(p for p in row["paths"] if p in paths)
    for path, data in source.read_many(sorted(wanted)):
        sizes[path] = len(data)
    out = []
    for row in cfg.get("record", []):
        for path in sorted(p for p in sizes if path_glob(p, row["path"])):
            out.append(_finding("record", path, "record:" + path, sizes[path], (None, row["limit"]), False))
    for row in cfg.get("budget", []):
        total = sum(sizes.get(p, 0) for p in row["paths"])
        out.append(_finding("record_budget", row["name"], "budget:" + row["name"], total, (None, row["limit"]), False))
    return [f for f in out if f]


def path_glob(path, pattern):
    """Glob where `*`, `?` and `[...]` never cross `/` (project/tasks/*.md excludes archive/)."""
    parts, pats = path.split("/"), pattern.split("/")
    return len(parts) == len(pats) and all(fnmatch.fnmatchcase(a, b) for a, b in zip(parts, pats))


def load_baseline(path=BASELINE):
    if not os.path.exists(path):
        return {}
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
    return data.get("entries", {})


def ratchet(findings, baseline):
    """Compare hard findings to the baseline. Returns (failures, notes)."""
    hard = {f["key"]: f for f in findings if f["level"] == "hard"}
    failures, notes = [], []
    for key, f in sorted(hard.items()):
        if key not in baseline:
            failures.append("new violation: %s = %d (limit %d)" % (key, f["value"], f["limit"]))
        elif f["value"] > baseline[key]:
            failures.append("baseline entry grew: %s %d -> %d" % (key, baseline[key], f["value"]))
        elif f["value"] < baseline[key]:
            notes.append("shrunk, tighten with --update-baseline: %s %d -> %d" % (key, baseline[key], f["value"]))
    for key in sorted(set(baseline) - set(hard)):
        failures.append("fixed or missing entry not removed from baseline: %s" % key)
    return failures, notes


def write_baseline(entries, path=BASELINE):
    common.write_json(path, {
        "version": 1,
        "rule": "process 3.2 ratchet: entries may shrink or be removed, never grow or be added",
        "entries": dict(sorted(entries.items())),
    })


def tightened(baseline, findings):
    """Baseline after removing fixed entries and lowering shrunk ones; never adds or raises."""
    hard = {f["key"]: f["value"] for f in findings if f["level"] == "hard"}
    return {k: min(v, hard[k]) for k, v in baseline.items() if k in hard}
