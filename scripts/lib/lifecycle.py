"""Lifecycle record gates/lifecycle.toml (process 3.2, 3.2.1, 4).

It holds the one-time size-baseline initialization checkpoint, the current milestone
(opening checkpoint, clean checkpoint, allowed baseline scope at close) and the
allowed debt (the only tests that may carry impact `unknown`). The functions compare a
base source with a candidate source, so scripts/check (tree or index against HEAD) and
scripts/merge (candidate against main) apply the same rules.
"""

import hashlib
import json

from . import common, sources, tomlmini

PATH = "gates/lifecycle.toml"
BASELINE = "gates/size-baseline.json"
KNOWN = "gates/known-failures.toml"
UNSET = "UNSET"


def load(source):
    data = source.read(PATH)
    return tomlmini.loads(data.decode("utf-8")) if data is not None else {}


def _set(value):
    return value if value and value != UNSET else None


def checkpoint(life):
    return _set(life.get("size_baseline", {}).get("initialized_sha384"))


def clean_checkpoint(life):
    return _set(life.get("milestone", {}).get("clean"))


def unknown_allowed(life):
    return set(life.get("debt", {}).get("unknown_impact", []))


def baseline(source):
    """(entries or None when the file is absent, raw bytes or None)."""
    data = source.read(BASELINE)
    if data is None:
        return None, None
    return json.loads(data.decode("utf-8")).get("entries", {}), data


def known_ids(source):
    data = source.read(KNOWN)
    if data is None:
        return set()
    return set(e.get("test") for e in tomlmini.loads(data.decode("utf-8")).get("failure", []))


def baseline_transition(old, new):
    """No additions and no increases (process 3.2 ratchet, 3.2.1 milestone rule)."""
    problems = []
    for key in sorted(new):
        if key not in old:
            problems.append("baseline entry added: %s" % key)
        elif new[key] > old[key]:
            problems.append("baseline entry raised: %s %d -> %d" % (key, old[key], new[key]))
    return problems


def checkpoint_history(base_commit, cand_commit):
    """[(commit, checkpoint or None, sha384 of the baseline bytes or None)] for base..cand, oldest first."""
    out = common.git("rev-list", "--reverse", "--topo-order", "%s..%s" % (base_commit, cand_commit))
    rows = []
    for rev in out.split():
        source = sources.Source(rev)
        data = source.read(BASELINE)
        rows.append((rev, checkpoint(load(source)), hashlib.sha384(data).hexdigest() if data is not None else None))
    return rows


def anchor_problems(base_cp, rows, descendants):
    """R-2 anchor rule over the merge range, oldest first.

    The authorized initialization is base's checkpoint or, when base has none, the first
    commit of the range that introduces one (its baseline bytes must hash to it). Every
    later commit must keep that value: a change, removal or re-creation is refused.
    descendants(commit) gives the range commits that have commit as an ancestor.
    Returns (anchor value or None, anchor commit or None, problems)."""
    anchor, anchor_commit, problems = base_cp, None, []
    if not anchor:
        first = next((r for r in rows if r[1]), None)
        if first is None:
            return None, None, []
        anchor, anchor_commit = first[1], first[0]
        if first[2] != anchor:
            problems.append("the initialization commit %s does not hold the baseline its checkpoint names"
                            % anchor_commit[:12])
    later = [r for r in rows if r[0] in descendants(anchor_commit)] if anchor_commit else rows
    for rev, value, _ in later:
        if value != anchor:
            problems.append("commit %s %s the size-baseline initialization checkpoint (set once at %s; any change, "
                            "removal or re-creation is refused)" % (rev[:12], "removes" if not value else "changes",
                                                                    (anchor_commit or "the accepted base")[:12]))
    for rev, value, _ in rows:
        if value and value != anchor and (rev, value, _) not in later:
            problems.append("commit %s sets a second, different initialization checkpoint" % rev[:12])
    return anchor, anchor_commit, problems


def _descendants(base_commit, cand_commit):
    def find(commit):
        out = common.git("rev-list", "--ancestry-path", "%s..%s" % (commit, cand_commit))
        return set(out.split())
    return find


def ratchet_problems(base, cand, cand_commit=None, base_commit=None):
    """Baseline transition from base to cand (Sources).

    With both commits (scripts/merge) the range base..cand is walked and the authorized
    initialization is anchored independently of the candidate's final value (R-2).
    Without them (scripts/check: tree or index against HEAD) only base's checkpoint or a
    one-time initialization in cand itself is accepted."""
    base_cp, cand_cp = checkpoint(load(base)), checkpoint(load(cand))
    cand_entries, cand_bytes = baseline(cand)
    if cand_commit and base_commit:
        rows = checkpoint_history(base_commit, cand_commit)
        anchor, anchor_commit, problems = anchor_problems(base_cp, rows, _descendants(base_commit, cand_commit))
        if anchor is None:
            return ["size baseline without an initialization checkpoint in %s" % PATH] if cand_bytes is not None \
                else []
        if cand_cp != anchor:
            problems.append("the candidate's initialization checkpoint differs from the authorized one")
        init = baseline(base)[0] if base_cp else baseline(sources.Source(anchor_commit))[0]
        return sorted(set(problems)) + baseline_transition(init or {}, cand_entries or {})
    if base_cp:
        problems = [] if cand_cp == base_cp else [
            "the size-baseline initialization checkpoint is set once and cannot change or be removed"]
        return problems + baseline_transition(baseline(base)[0] or {}, cand_entries or {})
    if cand_bytes is None:
        return []
    if not cand_cp:
        return ["size baseline without an initialization checkpoint in %s" % PATH]
    if hashlib.sha384(cand_bytes).hexdigest() == cand_cp:
        return []  # this change is the one-time initialization (merge re-checks the whole range)
    return ["initialization checkpoint does not match the baseline (only scripts/merge can verify a range)"]


def key_path(key):
    rest = key.split(":", 1)[1]
    return rest.split("::", 1)[0]


def milestone_problems(base, cand):
    """Clean-state, milestone-close and debt-scope rules between base and cand (Sources)."""
    base_life, cand_life = load(base), load(cand)
    problems = []
    cand_known = known_ids(cand)
    cand_baseline = baseline(cand)[0] or {}
    base_clean, cand_clean = clean_checkpoint(base_life), clean_checkpoint(cand_life)
    if base_clean and cand_clean != base_clean:
        problems.append("the clean checkpoint cannot be changed or removed")
    if base_clean or cand_clean:
        if cand_known:
            problems.append("after the clean checkpoint no known failure is allowed (%d listed)" % len(cand_known))
        if cand_baseline:
            problems.append("after the clean checkpoint the size baseline must be empty (%d entries)"
                            % len(cand_baseline))
    problems += _close_problems(base_life.get("milestone"), cand_life.get("milestone"), cand_known, cand_baseline)
    if base_life:
        grown = unknown_allowed(cand_life) - unknown_allowed(base_life)
        if grown:
            problems.append("allowed unknown-impact debt may only shrink; added: %s" % ", ".join(sorted(grown)[:5]))
    return problems


def closes(base, cand):
    """True when cand replaces base's milestone (a milestone close)."""
    base_ms, cand_ms = load(base).get("milestone"), load(cand).get("milestone") or {}
    key = ("name", "opened")
    return bool(base_ms) and tuple(base_ms.get(k) for k in key) != tuple(cand_ms.get(k) for k in key)


def _close_problems(base_ms, cand_ms, cand_known, cand_baseline):
    """A change that replaces base's milestone closes it (process 3.2.1 milestone rule)."""
    if not base_ms or (base_ms.get("name"), base_ms.get("opened")) == \
            ((cand_ms or {}).get("name"), (cand_ms or {}).get("opened")):
        return []
    problems = []
    opened = _set(base_ms.get("opened"))
    at_open = known_ids(sources.Source(opened)) if opened else set()
    introduced = sorted(cand_known - at_open)
    if introduced:
        problems.append("milestone %s cannot close with %d known failure(s) introduced since its opening "
                        "checkpoint (e.g. %s)" % (base_ms.get("name"), len(introduced), introduced[0]))
    scope = tuple(base_ms.get("close_baseline_scope", []))
    outside = sorted(k for k in cand_baseline if not key_path(k).startswith(scope) or not scope)
    if outside:
        problems.append("milestone %s cannot close with %d baseline entr(ies) outside its allowed scope (e.g. %s)"
                        % (base_ms.get("name"), len(outside), outside[0]))
    return problems
