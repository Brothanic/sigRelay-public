"""Static Rust source roles for the size gate, without invoking Cargo.

Unresolved files keep production limits. The walk recognizes Cargo's standard
entry points, explicit target paths and the repository's literal module forms.
A Rust file reachable from both kinds of target gets production limits.
"""

import posixpath as path
import re

from . import rustscan, tomlmini

_TABLE = re.compile(r"^\s*\[\[?\s*(package|lib|bin|example|bench|test)\s*\]\]?\s*(?:#.*)?$")
_SETTING = re.compile(r"""^\s*(?:"(path|build|autotests)"|'(path|build|autotests)'|(path|build|autotests))\s*=\s*(.+)$""")
_MOD = re.compile(r"(?P<attrs>(?:#\s*\[[^\[\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?(?P<name>\w+)\s*;")
_PATH = re.compile(r'\bpath\s*=\s*("(?:[^"\\]|\\.)*")')
_INCLUDE = re.compile(r"\binclude!\s*\(")
_TEST_CFG = re.compile(r"#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]")


def _literal(raw):
    if raw.startswith("'"):
        end = raw.find("'", 1)
        if end < 0:
            raise ValueError("invalid Cargo target path")
        return raw[1:end]
    return tomlmini.loads("value = " + raw)["value"]


def _targets(text):
    """Read the gate-relevant fields, leaving inline dependency tables to Cargo."""
    section = None
    targets = []
    for line in text.splitlines():
        if line.lstrip().startswith("["):
            match = _TABLE.fullmatch(line)
            section = {} if match else None
            if match:
                targets.append((match[1], section))
        elif section is not None and (setting := _SETTING.match(line)):
            key = next(k for k in setting.groups()[:3] if k is not None)
            section[key] = _literal(setting[4])
    return targets


def _automatic(root, group, files):
    folder = path.join(root, group, "")
    for rel in files:
        if not rel.startswith(folder):
            continue
        parts = rel[len(folder):].split("/")
        if len(parts) == 1 or (len(parts) == 2 and parts[1] == "main.rs"):
            yield rel


def _roots(manifests, files):
    production, test = set(), set()
    for manifest, data in manifests:
        targets = _targets(data.decode("utf-8"))
        package = next((fields for name, fields in targets if name == "package"), None)
        if package is None:
            continue
        root = path.dirname(manifest)
        production.update(path.join(root, rel) for rel in ("src/lib.rs", "src/main.rs"))
        build = package.get("build", "build.rs")
        if isinstance(build, str):
            production.add(path.normpath(path.join(root, build)))
        for group in ("src/bin", "examples", "benches"):
            production.update(_automatic(root, group, files))
        if package.get("autotests", True):
            test.update(_automatic(root, "tests", files))
        for name, fields in targets:
            rel = fields.get("path")
            if rel is not None:
                (test if name == "test" else production).add(path.normpath(path.join(root, rel)))
    return production & files, test & files


def _edges(rel, text, files):
    folder = path.dirname(rel)
    module_folder = path.splitext(rel)[0] if path.basename(rel) not in ("lib.rs", "main.rs", "mod.rs") else folder
    code = rustscan.strip(text)
    for declaration in _MOD.finditer(code):
        attrs = text[declaration.start("attrs"):declaration.end("attrs")]
        redirects = _PATH.findall(attrs)
        if redirects:
            inputs = {path.normpath(path.join(base, _literal(value)))
                      for base in (folder, module_folder) for value in redirects}
        else:
            name = declaration["name"]
            inputs = {path.join(base, child) for base in (folder, module_folder)
                      for child in (name + ".rs", name + "/mod.rs")}
        for child in inputs & files:
            yield child, bool(_TEST_CFG.search(declaration["attrs"]))
    for invocation in _INCLUDE.finditer(code):
        raw = text[invocation.end():]
        literal = re.match(r'\s*("(?:[^"\\]|\\.)*")\s*\)', raw)
        if literal is None:
            yield None, False  # an opaque include can reach any source
            continue
        child = path.normpath(path.join(folder, _literal(literal[1])))
        if child in files:
            yield child, False


def _walk(roots, edges, extra_tests=None):
    seen, pending = set(), list(roots)
    while pending:
        rel = pending.pop()
        if rel in seen:
            continue
        seen.add(rel)
        for child, test_only in edges.get(rel, ()):
            if extra_tests is not None and test_only:
                extra_tests.add(child)
            else:
                pending.append(child)
    return seen


def test_sources(source, paths):
    rust = {p for p in paths if p.endswith(".rs")}
    manifests = [p for p in paths if path.basename(p) == "Cargo.toml" and "/third_party/" not in p]
    try:
        production, tests = _roots(source.read_many(manifests), rust)
        if not production and not tests:
            return set()
        edges = {p: tuple(_edges(p, data.decode("utf-8", errors="replace"), rust))
                 for p, data in source.read_many(sorted(rust))}
        shipped = _walk(production, edges, tests)
    except (ValueError, TypeError):
        return set()  # unsupported manifest or source syntax never grants test limits
    return set() if None in shipped else (_walk(tests, edges) - shipped - {None})
