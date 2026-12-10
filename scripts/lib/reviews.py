"""review-paths.txt matching and review notes (process 6.2). Format: docs/gates.md."""

import fnmatch
import os
import re

from . import common, pathtriggers

PATHS_FILE = os.path.join(common.GATES, "review-paths.txt")
FAMILIES = ("claude", "gpt", "human")
VERDICTS = ("approve", "reject")
FINDINGS = ("none", "closed", "open")
_HEX40 = re.compile(r"^[0-9a-f]{40}$")
REQUIRED = ("candidate", "base", "reviewer", "reviewer_family", "author_family", "verdict", "findings")


def load_patterns(path=PATHS_FILE, text=None):
    if text is None:
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
    out = []
    for line in text.splitlines():
        line = line.split("#", 1)[0].strip() if not line.lstrip().startswith("#") else ""
        if line:
            out.append(line)
    return out


def matches(path, pattern):
    path, pattern = pathtriggers.path_key(path), pathtriggers.path_key(pattern)
    if pattern.endswith("/"):
        return path.startswith(pattern)
    if any(ch in pattern for ch in "*?["):
        return fnmatch.fnmatchcase(path, pattern)
    return path == pattern


def sensitive(paths, patterns):
    """Return {path: first matching pattern} for paths that need cross-family review."""
    out = {}
    for path in paths:
        for pattern in patterns:
            if matches(path, pattern):
                out[path] = pattern
                break
    return out


def parse_note(text):
    """Header lines 'key: value' until the first blank line. soft_limit may repeat."""
    note = {"soft_limit": []}
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            break
        key, sep, value = line.partition(":")
        key = key.strip().lower()
        if not sep or not re.match(r"^[a-z_]+$", key):
            raise ValueError("invalid review header at line %d" % number)
        if key not in (*REQUIRED, "soft_limit"):
            raise ValueError("unknown review header field at line %d" % number)
        if key == "soft_limit":
            value = value.strip()
            subject, _, reason = value.partition(": ")
            if len(subject.split(maxsplit=1)) != 2 or not reason.strip():
                raise ValueError("soft-limit header at line %d must name a path and item with a nonempty reason" % number)
            note["soft_limit"].append(value)
        elif key in note:
            raise ValueError("duplicate key %s" % key)
        else:
            note[key] = value.strip()
    return note


def check_note(note, candidate, base):
    """Problems that stop this note from approving candidate against base."""
    problems = [("missing %s" % k) for k in REQUIRED if not note.get(k)]
    if problems:
        return problems
    if not _HEX40.match(note["candidate"]) or not _HEX40.match(note["base"]):
        problems.append("candidate and base must be full 40-hex commit ids")
    if note["candidate"] != candidate:
        problems.append("names candidate %s, not %s (an earlier commit needs a delta review)" % (
            note["candidate"][:12], candidate[:12]))
    if note["base"] != base:
        problems.append("reviewed base %s is not current main %s" % (note["base"][:12], base[:12]))
    for key, allowed in (("reviewer_family", FAMILIES), ("author_family", FAMILIES), ("verdict", VERDICTS),
                         ("findings", FINDINGS)):
        if note[key] not in allowed:
            problems.append("%s must be one of %s" % (key, ", ".join(allowed)))
    if note["verdict"] != "approve":
        problems.append("verdict is %s" % note["verdict"])
    if note["findings"] == "open":
        problems.append("findings are still open (every must-fix closed, every other finding dispositioned)")
    return problems


def verify(notes, candidate, base, changed_paths, patterns, soft_new):
    """notes: list of (path, text). Returns (problems, summary dict)."""
    problems, approving = [], []
    for path, text in notes:
        try:
            note = parse_note(text)
        except ValueError as err:
            problems.append("%s: %s" % (path, err))
            continue
        issues = check_note(note, candidate, base)
        problems += ["%s: %s" % (path, issue) for issue in issues]
        if not issues:
            approving.append((path, note))
    if not approving:
        problems.append("no approving review note for candidate %s on base %s" % (candidate[:12], base[:12]))
    hits = sensitive(changed_paths, patterns)
    cross = [(path, note) for path, note in approving if note["reviewer_family"] != note["author_family"]]
    authors = {note["author_family"] for _, note in approving} if hits else set()
    covered = {note["author_family"] for _, note in cross}
    for author in sorted(authors - covered):
        problems.append("change touches %d review path(s) (e.g. %s) but no approving note is from another "
                        "model family than the %s author" % (len(hits), min(hits), author))
    reasons = [entry for _, note in approving for entry in note["soft_limit"]]
    for key in soft_new:
        path, _, item = key.split(":", 1)[1].partition("::")
        prefix = "%s %s: " % (path, item or "file")
        if not any(entry.startswith(prefix) for entry in reasons):
            problems.append("soft-limit crossing without a reason in the review note: %s" % key)
    return problems, {"approving_notes": [p for p, _ in approving], "cross_family_notes": [p for p, _ in cross],
                      "review_paths_touched": sorted(hits), "protected_author_families": sorted(authors),
                      "protected_authorship_basis": "approving-note declarations" if hits else None}
