"""Which selected Full test methods run each tracked `--check` generator (GATE-COVERAGE r2, review GC-01).

Discovery and selection are the gate's own: the default unittest loader discovers each Full-selected Python item from
its `start` directory (`scripts/unittest-runner` and `python -m unittest discover -s START` both do), then the item's
`include`/`exclude` rules apply as the runner applies them (an exact test id, or a prefix ending in "."). A generator
counts as run only when a selected, discovered test method names its exact path as a string constant, in its own body
or through a module-level constant it reads. Comments, docstrings, other methods and undiscovered or excluded modules
do not count.

Bounded: a selected test that skips itself at run time still counts, and a path built from pieces is not recognised
(the check then fails closed).
"""
import ast
import json
import os
from pathlib import Path
import subprocess
import sys

import helpers  # noqa: F401  (puts scripts/ on sys.path)
from lib import common, testsrun

_DISCOVER = r"""
import json, sys, unittest
def cases(suite):
    for test in suite:
        if isinstance(test, unittest.TestSuite):
            yield from cases(test)
        else:
            yield test
rows = []
for test in cases(unittest.defaultTestLoader.discover(sys.argv[1])):
    module = sys.modules.get(type(test).__module__)
    rows.append([test.id(), getattr(module, "__file__", None)])
print(json.dumps(rows))
"""


def generators(root):
    """Tracked Python files outside the gate machinery that have a `--check` option."""
    tracked = common.git("ls-files", "-z", "--", "*.py", cwd=str(root)).split("\0")
    return sorted(p for p in tracked if p and not p.startswith("scripts/") and
                  any(m in (Path(root) / p).read_text(encoding="utf-8") for m in ('"--check"', "'--check'")))


def selected(item, test_id):
    """The runner's include/exclude rule for one discovered test id."""
    match = lambda pattern: test_id == pattern or (pattern.endswith(".") and test_id.startswith(pattern))
    if any(map(match, item.get("exclude", []))):
        return False
    return not item.get("include") or any(map(match, item["include"]))


def discover(root, start):
    """[(test id, module file)] exactly as the runner discovers `start` (a failed import yields no file)."""
    result = subprocess.run([sys.executable, "-B", "-c", _DISCOVER, start], cwd=str(root), capture_output=True,
                            timeout=300, env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
    if result.returncode != 0:
        raise AssertionError("discovery of %s failed: %s" % (start, result.stderr.decode(errors="replace")[-2000:]))
    return [tuple(row) for row in json.loads(result.stdout)]


def _strings(node, constants):
    out = set()
    body = getattr(node, "body", [])
    skip = body[0] if body and isinstance(body[0], ast.Expr) and isinstance(body[0].value, ast.Constant) else None
    for child in ast.walk(node):
        if skip is not None and child is skip.value:
            continue  # the method's docstring
        if isinstance(child, ast.Constant) and isinstance(child.value, str):
            out.add(child.value)
        elif isinstance(child, ast.Name) and isinstance(child.ctx, ast.Load) and child.id in constants:
            out.add(constants[child.id])
    return out


def named(module_file, test_id):
    """String constants the test method `test_id` names (directly or through a module-level constant)."""
    tree = ast.parse(Path(module_file).read_text(encoding="utf-8"))
    constants = {target.id: node.value.value for node in tree.body if isinstance(node, ast.Assign) and
                 isinstance(node.value, ast.Constant) and isinstance(node.value.value, str)
                 for target in node.targets if isinstance(target, ast.Name)}
    class_name, method = test_id.split(".")[-2:]
    for node in tree.body:
        if isinstance(node, ast.ClassDef) and node.name == class_name:
            for function in node.body:
                if isinstance(function, ast.FunctionDef) and function.name == method:
                    return _strings(function, constants)
    return set()


def runs(root, items):
    """{generator: ["ITEM::TEST_ID", ...]} over every Full-selected Python unittest item."""
    found = {g: [] for g in generators(root)}
    for item in testsrun.items_for("full", items):
        if item["kind"] != "python-unittest":
            continue
        sources = "".join(f.read_text(encoding="utf-8") for f in sorted((Path(root) / item["start"]).rglob("*.py")))
        if not any(g in sources for g in found):
            continue  # only a shortcut: an item naming no generator anywhere cannot run one
        for test_id, module_file in discover(root, item["start"]):
            if module_file is None or not selected(item, test_id):
                continue
            names = named(module_file, test_id)
            for generator, ids in found.items():
                if generator in names:
                    ids.append("%s::%s" % (item.get("identity_prefix", item["id"]), test_id))
    return found


def required_gaps(root, items, required):
    """GATE-COVERAGE r3: problems with the gate's required checks (testcheck.REQUIRED): each keyed item must be
    configured with that start and selected in Full, and must discover and select every required identity."""
    full = {i["id"]: i for i in testsrun.items_for("full", items)}
    gaps = []
    for item_id, (start, tests) in sorted(required.items()):
        item = full.get(item_id)
        if item is None or item.get("start") != start:
            gaps.append("%s: not a Full item with start %s" % (item_id, start))
            continue
        prefix = item.get("identity_prefix", item_id)
        present = {"%s::%s" % (prefix, test_id) for test_id, module_file in discover(root, start)
                   if module_file is not None and selected(item, test_id)}
        gaps += ["%s: %s is not discovered and selected" % (item_id, test) for test in tests if test not in present]
    return gaps
