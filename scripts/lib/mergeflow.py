"""scripts/merge: process 6.1 steps 1 to 5. Any failure before step 5 leaves main unchanged."""

import fcntl
import json
import math
import os
import shutil
import stat
import sys
import tempfile
import time

from . import capacity, cacheenv, checkrun, common, evbundle, gatepolicy, gateproof, lifecycle, longev, pathpolicy, \
    reviews, secrets, sizes, sources, testcheck, testsrun

MAIN_REF = "refs/heads/main"
DEV_REF = "refs/heads/dev"
EVIDENCE_FILE = os.path.join(common.GATES, "evidence-store.txt")


class Refused(Exception):
    pass


class GateFailed(Refused):
    """A tier record that did not pass. It carries the failed checks, items and tests for the report;
    nothing retries on it (a failed merge train merges nothing)."""

    def __init__(self, message, tier, failed, unstarted=(), diagnostic_item=None):
        Refused.__init__(self, message)
        self.tier, self.failed = tier, failed
        self.unstarted = unstarted
        self.diagnostic_item = diagnostic_item


def failed_items(record):
    """Structured names of what a gate record reports as not passing (never raw output)."""
    out = []
    for check in record.get("checks") or []:
        if not isinstance(check, dict) or check.get("status") in ("pass", "skip"):
            continue
        name = str(check.get("name"))
        runs = [r for r in (check.get("details") or {}).get("items") or [] if isinstance(r, dict)]
        bad = [r for r in runs if r.get("exit_code") != 0 or r.get("timed_out") or r.get("harness_problems") or
               r.get("quarantined") or (r.get("counts") or {}).get("failed") or
               (r.get("counts") or {}).get("passed") == 0]
        if not name.startswith("tests:") or not bad:
            out.append({"check": name, "status": check.get("status"), "summary": check.get("summary")})
        for run in bad:
            tests = sorted(k for k, v in (run.get("results") or {}).items() if v == "failed")
            out.append({"check": name, "item": run.get("id"), "exit_code": run.get("exit_code"),
                        "timed_out": bool(run.get("timed_out")), "harness_problems": len(run.get("harness_problems") or []),
                        "failed_tests": tests[:20]})
    return out


def summarize(bundles):
    """Structured per-tier summary for the merge record (full records are stored alongside)."""
    out = {}
    for tier, bundle in bundles.items():
        rec = bundle.record
        env = rec.get("environment") or {}
        out[tier] = {
            "result": rec.get("result"), "wall_seconds": rec.get("wall_seconds"), "tools": env.get("tools"),
            "environment": {k: env.get(k) for k in ("hardware", "cache_state", "concurrency", "build_profile",
                                                     "cargo_network", "build_environment")},
            "source_validation": rec.get("source_validation"), "config_sha384": rec.get("config_sha384"),
            "checks": [{"name": c.get("name"), "status": c.get("status"), "seconds": c.get("seconds")}
                       for c in rec.get("checks", [])],
            "advisory_data": [c["details"].get("advisory_db_last_commit") or c["details"].get("advisory_data")
                              for c in rec.get("checks", []) if c.get("name") in ("deps:cargo-deny", "deps:osv")],
            "tests": [c["details"].get("totals") for c in rec.get("checks", [])
                      if str(c.get("name")).startswith("tests:")],
            "record": "checks/%s/%s" % (tier, bundle.record_name),
            "record_sha384": common.sha384_bytes(bundle.record_bytes),
        }
    return out


def evidence_store(path=EVIDENCE_FILE, *, main=None):
    value = os.environ.get("SIGRELAY_EVIDENCE_STORE")
    if not value:
        lines = []
        if os.path.exists(path):
            with open(path, encoding="utf-8") as config:
                lines = [line.strip() for line in config if line.strip() and not line.lstrip().startswith("#")]
        value = lines[0] if lines else "UNSET"
        if value != "UNSET":
            root = _shared_checkout()[0] if main is not None and not os.path.isabs(value) else common.ROOT
            value = os.path.abspath(os.path.join(root, value))
    return evidence_directory(value)


def evidence_directory(value):
    if value == "UNSET" or not os.path.isabs(value):
        raise Refused("evidence-store path is unset or relative; set SIGRELAY_EVIDENCE_STORE to an absolute path")
    if not os.path.isdir(value):
        raise Refused("evidence store %s does not exist; set SIGRELAY_EVIDENCE_STORE to an existing directory" % value)
    root = os.path.realpath(common.ROOT)
    resolved = os.path.realpath(value)
    if os.path.commonpath([root, resolved]) == root:
        raise Refused("evidence store must be outside the repository")
    return resolved


def _shared_checkout():
    # Git lists the primary checkout (or bare repository) first, regardless of
    # which linked worktree invokes the merge.
    primary = common.git("worktree", "list", "--porcelain", "-z").split("\0\0", 1)[0].split("\0")
    if not primary[0].startswith("worktree ") or not os.path.isabs(primary[0][9:]):
        raise Refused("cannot resolve the primary checkout for the evidence store")
    return os.path.realpath(primary[0][9:]), "bare" in primary


def pinned_evidence_store(commit, *, direct=False):
    lines = [line.strip() for line in common.git("show", commit + ":gates/evidence-store.txt").splitlines()
             if line.strip() and not line.lstrip().startswith("#")]
    if len(lines) != 1 or lines[0] == "UNSET" or "\0" in lines[0]:
        raise Refused("evidence-store path is unset or invalid in the frozen commit")
    checkout, bare = _shared_checkout()
    if bare and not os.path.isabs(lines[0]):
        raise Refused("a bare repository needs an absolute committed evidence store pin")
    path = os.path.abspath(os.path.join(checkout, lines[0]))
    store = evidence_directory(path)
    if direct and path != store:
        raise Refused("dev evidence store and its merges directory must be direct paths")
    if os.path.commonpath([checkout, store]) == checkout:
        raise Refused("main evidence store must be outside the primary checkout")
    return store


def require_pinned_store(store, *commits):
    if any(pinned_evidence_store(commit) != store for commit in dict.fromkeys(commits)):
        raise Refused("main merge must use the evidence store pinned by its base and candidate")


def _rev(ref):
    return common.git("rev-parse", "--verify", "--quiet", ref + "^{commit}").strip()


def _published(commit):
    return bool(common.git("branch", "-r", "--contains", commit).strip())


def _branch_ref(branch):
    code, out, _, _ = common.run(["git", "rev-parse", "--symbolic-full-name", branch])
    ref = out.decode().strip() if code == 0 else ""
    if not ref.startswith("refs/heads/"):
        raise Refused("%s is not a local branch" % branch)
    resolved = resolved_ref(ref)
    if not resolved.startswith("refs/heads/"):
        raise Refused("candidate does not resolve to a local branch")
    return resolved


def resolved_ref(ref):
    code, target, _, _ = common.run(["git", "symbolic-ref", "-q", ref])
    if code not in (0, 1):
        raise Refused("could not resolve local ref")
    return target.decode().strip() if code == 0 else ref


def require_direct_target(branch):
    ref = "refs/heads/" + branch
    if resolved_ref(ref) != ref or (ref.casefold() == MAIN_REF and ref != MAIN_REF):
        raise Refused("merge target must be a direct local branch with its exact name")
    return ref


def prepare(branch, main, guard=None):
    """Step 1: reuse, rebase (unpublished) or replay (published) onto current main; freeze."""
    branch_ref = _branch_ref(branch)
    target_ref = require_direct_target(main)
    if branch_ref.casefold() == DEV_REF:
        raise Refused("local dev can be a candidate only through --promote-dev")
    if branch_ref.casefold() in (MAIN_REF, target_ref.casefold()):
        raise Refused("a protected or target branch cannot be a merge candidate")
    main_commit, branch_head = _rev(target_ref), _rev(branch_ref)
    tip = branch_head
    pins = guard(main_commit, [tip]) if guard else {}
    base = common.git("merge-base", main_commit, tip).strip()
    require_safe_paths(main_commit)
    require_safe_paths(tip)
    require_safe_history(base, tip)
    action = "reuse"
    if base != main_commit:
        if _published(tip):
            action, new_branch = "replay", "%s-replay-%s" % (branch, time.strftime("%Y%m%d%H%M%S"))
            common.git("branch", new_branch, main_commit)
            _in_temp_worktree(new_branch, ["cherry-pick", "%s..%s" % (base, tip)])
            branch = new_branch
            branch_ref = _branch_ref(branch)
            tip = branch_head = _rev(branch_ref)
        else:
            action = "rebase"
            # Gate the detached result and verify the source head in the final transaction.
            tip = _in_temp_worktree(tip, ["rebase", "--no-update-refs", main_commit], detached=True)
        if guard and guard(main_commit, [tip]) != pins:
            raise Refused("local dev moved during ordinary merge preparation")
        require_safe_paths(tip)
    tree = common.git("rev-parse", tip + "^{tree}").strip()
    return {"branch": branch, "branch_ref": branch_ref, "branch_head": branch_head, "action": action,
            "candidate": tip, "tree": tree, "main": main_commit, "verify_refs": pins}


def _in_temp_worktree(branch, git_args, *, detached=False):
    tmp = tempfile.mkdtemp(prefix="sigrelay-merge-")
    created = False
    primary = False
    try:
        options = ["--detach"] if detached else []
        code, _, _, _ = common.run(["git", "worktree", "add", "--quiet", *options, tmp, branch])
        if code != 0:
            raise Refused("cannot prepare %s in a temporary worktree (exit %d)" % (branch, code))
        created = True
        code, _, _, _ = common.run(["git"] + git_args, cwd=tmp)
        if code != 0:
            common.run(["git", "cherry-pick", "--abort"], cwd=tmp)
            common.run(["git", "rebase", "--abort"], cwd=tmp)
            raise Refused("could not %s onto main (exit %d)" % (git_args[0], code))
        if detached:
            return common.git("rev-parse", "--verify", "HEAD^{commit}", cwd=tmp).strip()
    except BaseException:
        primary = True
        raise
    finally:
        try:
            if created:
                remove_worktree(tmp)
            else:
                _cleanup_failed_add(tmp)
        except Exception:
            print("ERROR: temporary worktree cleanup failed: %s" % tmp, file=sys.stderr)
            if not primary:
                raise


def _cleanup_failed_add(path):
    """A failed checkout hook can leave a registered worktree despite add's status."""
    entries = common.git("worktree", "list", "--porcelain", "-z").split("\0")
    if any(entry.startswith("worktree ") and os.path.realpath(entry[9:]) == os.path.realpath(path)
           for entry in entries):
        remove_worktree(path)
        common.git("worktree", "prune")
    else:
        try:
            os.rmdir(path)
        except FileNotFoundError:
            pass  # git's own failed-checkout cleanup already removed it


def remove_worktree(path):
    """Cleanup is part of success: never hide a registration or filesystem leak."""
    code, _, _, _ = common.run(["git", "worktree", "remove", "--force", path])
    if code != 0:
        raise Refused("temporary worktree removal failed (exit %d); inspect task-owned scratch" % code)
    if os.path.exists(path):
        raise Refused("temporary worktree removal left files behind")


def changed_paths(base, candidate):
    out = common.git("diff", "--name-only", "-z", "--no-renames", base, candidate)
    return sorted(p for p in out.split("\0") if p)


def new_soft_findings(base, candidate, paths):
    """Soft-limit crossings in changed files that are new or grew relative to base."""
    def soft(rev):
        return {f["key"]: f["value"] for f in sizes.scan_source(sources.Source(rev), only_paths=paths)
                if f["level"] == "soft"}
    before, after = soft(base), soft(candidate)
    return sorted(k for k, v in after.items() if v > before.get(k, 0))


def require_safe_paths(commit):
    try:
        result = pathpolicy.preflight(sources.Source(commit), optional=True)
    except (common.GitError, OSError, ValueError) as err:
        raise Refused("could not preflight frozen paths at %s" % commit[:12]) from err
    if result.status == "fail":
        raise Refused("unsafe paths at %s: %s" % (commit[:12], "; ".join(result.details["problems"][:10])))


def require_safe_history(base, tip):
    try:
        _, problems = secrets.outgoing_names("%s..%s" % (base, tip), common.ROOT, sources.Source(tip))
    except (common.GitError, OSError, ValueError) as err:
        raise Refused("could not preflight frozen history through %s" % tip[:12]) from err
    if problems:
        raise Refused("unsafe paths in frozen history through %s: %s" % (tip[:12], "; ".join(problems[:10])))


MAX_REVIEW_BYTES = 256 * 1024


def read_notes(note_paths):
    """Read each review note once; these exact bytes are verified and stored."""
    notes = []
    for path in note_paths:
        try:
            fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
            with os.fdopen(fd, "rb") as handle:
                info = os.fstat(handle.fileno())
                if not stat.S_ISREG(info.st_mode) or info.st_size > MAX_REVIEW_BYTES:
                    raise Refused("review note must be a bounded regular file: %s" % path)
                data = handle.read(MAX_REVIEW_BYTES + 1)
        except OSError as err:
            raise Refused("could not open regular review note: %s" % path) from err
        if len(data) > MAX_REVIEW_BYTES:
            raise Refused("review note is too large: %s" % path)
        notes.append((path, data))
    return notes


def _ancestor(older, newer):
    return common.run(["git", "merge-base", "--is-ancestor", older, newer])[0] == 0


def _series_patch_ids(base, tip):
    """Ordered, nonempty linear series; merge/empty commits cannot carry approval."""
    commits = common.git("rev-list", "--reverse", "--topo-order", base + ".." + tip).splitlines()
    ids, raw_diffs, parent = [], [], base
    for commit in commits:
        parents = common.git("rev-list", "--parents", "-n", "1", commit).split()[1:]
        if parents != [parent]:
            raise Refused("approval carry requires a linear series without merge commits; delta review required")
        diff = common.git("diff", "--binary", "--no-ext-diff", "--no-textconv", "--no-renames",
                          "--ignore-submodules=none", parent, commit)
        code, out, _, _ = common.run(["git", "patch-id", "--verbatim"], input_bytes=diff.encode("utf-8"))
        if code or len(out.splitlines()) != 1:
            raise Refused("approval carry requires a patch id for every commit; delta review required")
        ids.append(out.decode().split()[0])
        raw = common.git("-c", "core.quotePath=true", "diff-tree", "-r", "--raw", "--no-abbrev",
                         "--no-renames", "--ignore-submodules=none", parent, commit)
        raw_diffs.append(sorted(raw.splitlines()))
        parent = commit
    if not ids:
        raise Refused("approval carry requires a nonempty series; delta review required")
    return ids, raw_diffs


def _touched_paths(base, tip):
    # Union of commit changes, not endpoint diff: a change followed by its revert
    # still touched the path. Disabling rename detection includes both names.
    out = common.git("log", "--format=", "--name-only", "-z", "--no-renames", "-m",
                     "--ignore-submodules=none", base + ".." + tip)
    return {p for p in out.split("\0") if p}


def _carry_approval(note, freeze):
    approved, base = note["candidate"], note["base"]
    main, candidate = freeze["main"], freeze["candidate"]
    if _rev(approved) != approved or _rev(base) != base or not _ancestor(base, main) or \
            not _ancestor(base, approved) or not _ancestor(main, candidate):
        raise Refused("approval carry has invalid commit ancestry; delta review required")
    if common.git("merge-base", approved, main).strip() != base or \
            common.git("merge-base", approved, candidate).strip() != base:
        raise Refused("approved series shares commits beyond its base with main or candidate; delta review required")
    require_safe_history(base, approved)
    before, raw_before = _series_patch_ids(base, approved)
    after, raw_after = _series_patch_ids(main, candidate)
    if before != after:
        raise Refused("ordered verbatim patch ids differ from approved series; delta review required")
    if raw_before != raw_after:
        raise Refused("raw file deltas differ from approved series; delta review required")
    series_paths = _touched_paths(base, approved) | _touched_paths(main, candidate)
    overlap = sorted(series_paths & _touched_paths(base, main))
    if overlap:
        raise Refused("main moved through series paths %s; delta review required" % ", ".join(overlap))
    return {"approved_commit": approved, "approved_base": base, "candidate": candidate,
            "same_patch_ids": "pass", "same_raw_diffs": "pass", "disjoint_base_movement": "pass", "overlapping_paths": [],
            "approved_patch_ids": before, "candidate_patch_ids": after,
            "approved_raw_diffs": raw_before, "candidate_raw_diffs": raw_after}


def _review_texts(freeze, notes):
    """Normalize only verified carried headers; stored note bytes remain untouched."""
    texts, checks = [], []
    for path, data in notes:
        text = data.decode("utf-8")
        try:
            note = reviews.parse_note(text)
        except ValueError:
            texts.append((path, text))  # the ordinary verifier reports syntax errors
            continue
        if not reviews.check_note(note, note.get("candidate"), note.get("base")) and \
                note["candidate"] != freeze["candidate"]:
            try:
                check = _carry_approval(note, freeze)
            except UnicodeDecodeError as err:
                raise Refused("approval carry requires UTF-8 diff text; delta review required") from err
            except common.GitError as err:
                raise Refused("approval carry cannot resolve commit history; delta review required") from err
            checks.append(dict(check, note=path))
            note.update(candidate=freeze["candidate"], base=freeze["main"])
            text = "\n".join("%s: %s" % (k, v) for k, v in note.items() if k != "soft_limit")
            text += "".join("\nsoft_limit: " + reason for reason in note["soft_limit"])
        texts.append((path, text))
    return texts, checks


def review_step(freeze, notes):
    """Step 3 (also run as a preflight before the checks). notes: [(path, bytes)]."""
    paths = changed_paths(freeze["main"], freeze["candidate"])
    soft = new_soft_findings(freeze["main"], freeze["candidate"], paths)
    texts, carried = _review_texts(freeze, notes)
    patterns = reviews.load_patterns(text=common.git("show", freeze["main"] + ":gates/review-paths.txt"))
    touched = set(paths) | _touched_paths(freeze["main"], freeze["candidate"])
    problems, summary = reviews.verify(texts, freeze["candidate"], freeze["main"], touched, patterns, soft)
    if problems:
        raise Refused("review verification failed:\n  - " + "\n  - ".join(problems))
    summary["carried_approvals"] = carried
    # Old replay-unit notes still use the filed pins. Surface their provenance
    # independently of the mechanically verified carry results above.
    summary["notes_with_manager_rehead_section"] = [
        path for path, data in notes if b"## Manager re-head" in data.splitlines()
    ]
    summary["changed_paths"] = len(paths)
    summary["soft_limit_crossings"] = soft
    return summary, paths


def lifecycle_step(freeze):
    """Process 3.2 / 3.2.1 / 2.2 rules of the candidate against the accepted main."""
    base, cand = sources.Source(freeze["main"]), sources.Source(freeze["candidate"])
    problems = lifecycle.ratchet_problems(base, cand, freeze["candidate"], freeze["main"])
    problems += lifecycle.milestone_problems(base, cand)
    old_debt, new_debt = base.read("gates/path-debt.txt"), cand.read("gates/path-debt.txt")
    new_text = new_debt.decode() if new_debt is not None else ""
    problems += pathpolicy.debt_transition(old_debt.decode() if old_debt is not None else None, new_text)
    if pathpolicy.load_debt(new_text) and (not lifecycle.load(base) or lifecycle.closes(base, cand)):
        problems.append("forbidden tracked files (gates/path-debt.txt) must be cleaned up before the first "
                        "cleaned-tree merge and before a milestone closes")
    if problems:
        raise Refused("lifecycle rules refuse the candidate:\n  - " + "\n  - ".join(problems[:20]))
    return lifecycle.load(cand)


def worktree_clean(workdir, candidate):
    """Recheck the temporary worktree itself after the checks (G-11): HEAD, index and files."""
    head = common.git("rev-parse", "HEAD", cwd=workdir).strip()
    status = common.git("status", "--porcelain=v1", "--untracked-files=all", cwd=workdir).strip()
    index_matches = common.run(["git", "diff", "--cached", "--quiet", candidate], cwd=workdir)[0] == 0
    if head != candidate or status or not index_matches:
        raise Refused("the temporary worktree changed during the checks (tracked or untracked source inputs)")


def load_bundle(log, root=None):
    """Read a record and its report folder once (evbundle); refuse an incomplete bundle."""
    try:
        bundle = evbundle.load(log, root=root)
    except (evbundle.BundleError, OSError) as err:
        raise Refused("evidence bundle refused: %s" % (err if isinstance(err, evbundle.BundleError)
                                                       else type(err).__name__))
    problems = evbundle.problems(bundle)
    if problems:
        raise Refused("evidence bundle %s is incomplete:\n  - %s" % (bundle.record_name, "\n  - ".join(problems[:20])))
    return bundle


def retain_refused_checks(workdir):
    """Keep local diagnostics before removing a refused merge's temporary worktree.

    These are unvalidated raw diagnostics, not accepted merge evidence. Never print
    their contents. Unique directories keep concurrent attempts from overwriting
    each other; symlinks are copied as links, never followed.
    """
    logs = os.path.join(workdir, "target", "gates")
    if not os.path.isdir(logs):
        return None
    names = [name for name in os.listdir(logs) if name.startswith("merge-") and
             (name.endswith(".json") or name.endswith(".d"))]
    if not names:
        return None
    parent = os.path.join(common.ROOT, "target", "gates", "refused")
    # Pruning deletes directories: never follow a symlinked target/, gates/ or refused/.
    for path in (os.path.join(common.ROOT, "target"), os.path.dirname(parent), parent):
        if os.path.islink(path):
            raise OSError("refused-diagnostics path is a symlink: %s" % path)
    os.makedirs(parent, exist_ok=True)
    # Serialize writers so pruning never removes another attempt's active copy.
    # Publish only complete copies; hidden staging directories never count as attempts.
    lock_fd = os.open(os.path.join(parent, ".retention.lock"), os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    with os.fdopen(lock_fd, "a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        entries = []
        for entry in os.scandir(parent):
            if not entry.is_dir(follow_symlinks=False):
                continue
            if entry.name.startswith(".partial-"):
                shutil.rmtree(entry.path)  # abandoned copy; no writer holds the lock
            else:
                entries.append(entry)
        entries.sort(key=lambda entry: (entry.stat().st_mtime_ns, entry.name), reverse=True)
        for entry in entries[9:]:
            pruning = os.path.join(parent, ".partial-prune-" + entry.name)
            os.rename(entry.path, pruning)
            shutil.rmtree(pruning)
        staging = tempfile.mkdtemp(prefix=".partial-", dir=parent)
        retained = os.path.join(parent, time.strftime("%Y%m%dT%H%M%SZ-", time.gmtime()) +
                                os.path.basename(staging).removeprefix(".partial-"))
        try:
            for name in sorted(names):
                src, dst = os.path.join(logs, name), os.path.join(staging, name)
                if os.path.isdir(src) and not os.path.islink(src):
                    shutil.copytree(src, dst, symlinks=True)
                else:
                    shutil.copy2(src, dst, follow_symlinks=False)
            os.rename(staging, retained)
        finally:
            if os.path.exists(staging):
                shutil.rmtree(staging)
        return retained


def run_tier(workdir, tier, only=(), base=None):
    """base: the frozen main commit. Fast path selection compares the candidate with it, never with
    an inherited SIGRELAY_CHECK_BASE or whatever main/origin/main point at now."""
    log = os.path.join(workdir, "target", "gates", "merge-%s.json" % tier)
    cmd = [sys.executable, os.path.join(workdir, "scripts", "check"), "--" + tier, "--log", log]
    for item in only:
        cmd += ["--only", item]
    env = {"SIGRELAY_GATE_CACHE": cacheenv.cache_root(common.ROOT)}
    if tier == "long":
        env[checkrun.MERGE_LONG_FAIL_FAST] = "1"
    if tier == "full":
        # Keep the checks and their raw logs in the Full bundle. Older
        # candidates can still run their unmodified Full plan.
        env[checkrun.MERGE_FULL_PREFLIGHT] = "1"
    if base:
        env["SIGRELAY_CHECK_BASE"] = base
    code, out, _, _ = common.run(cmd, cwd=workdir, timeout=43200, env=env)
    sys.stdout.write(out.decode(errors="replace"))
    if not os.path.exists(log):
        raise GateFailed("scripts/check --%s wrote no log (exit %d)" % (tier, code), tier, [])
    try:
        return code, load_bundle(log)
    except Refused as err:
        raise GateFailed(str(err), tier, []) from err


def _check_record(record, freeze, tier, code, *, explicit=False):
    if not capacity.unscaled_record(record, explicit=explicit):
        raise Refused("merge evidence must have capacity_scale=1")
    src = record.get("source") or {}
    if code != 0 or record.get("result") != "pass":
        raise GateFailed("scripts/check --%s did not pass on the candidate (result %s)" % (tier, record.get("result")),
                         tier, failed_items(record))
    if (record.get("tier") != tier or src.get("head") != freeze["candidate"] or src.get("head_tree") != freeze["tree"]
            or src.get("dirty") is not False or record.get("source_final") != src
            or (record.get("source_validation") or {}).get("unchanged") is not True):
        raise Refused("check log does not describe an unchanged clean candidate tree")


def require_duration(record, tier, *, explicit, life=None):
    life = life or {}
    budget = (life.get("budget") or {}).get("%s_seconds" % tier) if lifecycle.clean_checkpoint(life) else None
    if not explicit and not budget and "wall_seconds" not in record:
        return
    seconds = record.get("wall_seconds")
    if type(seconds) not in (int, float) or (type(seconds) is float and not math.isfinite(seconds)) or seconds < 0:
        raise Refused("--%s evidence must give a finite nonnegative wall duration" % tier)
    if budget and seconds > budget:
        raise Refused("after the clean checkpoint --%s must meet its %ss budget (took %ss)" % (tier, budget, seconds))


def verify_tier(bundle, frozen, tier, code, digests, roster, paths, policy, *, life=None):
    record = bundle.record
    dev = frozen.get("mode") in ("integrate-dev", "promote-dev")
    explicit = bool(dev or policy.receipt)
    _check_record(record, frozen, tier, code, explicit=explicit)
    argv = record.get("argv")
    if ((dev or policy.receipt or "check_base" in record) and record.get("check_base") != frozen["main"]):
        raise Refused("gate comparison base does not match the frozen base")
    if (record.get("config_sha384") != digests
            or not isinstance(argv, list) or not all(isinstance(arg, str) for arg in argv)
            or any(arg == "--only" or arg.startswith("--only=") for arg in argv) or "--" + tier not in argv
            or (record.get("environment") or {}).get("cargo_network") != "offline"):
        raise Refused("gate did not cover the frozen base and candidate")
    require_duration(record, tier, explicit=explicit, life=life)
    problems = testsrun.required_item_problems(roster, tier, policy=policy,
                                              source_paths=sources.Source(frozen["candidate"]).paths())
    problems += gateproof.problems(bundle, tier, frozen["candidate"], roster, paths, policy)
    if problems:
        raise GateFailed("%s evidence refused: %s" % (tier, "; ".join(problems[:15])), tier, [])


def scan_merge_history(freeze, workdir):
    """Scan the frozen range before any tier runs and preserve the redacted result."""
    log = os.path.join(workdir, "target", "gates", "merge-outgoing.json")
    reports = os.path.splitext(log)[0] + ".d"
    os.makedirs(reports, mode=0o700)
    span = "%s..%s" % (freeze["main"], freeze["candidate"])
    report = os.path.join(reports, "gitleaks-outgoing.json")
    result = secrets.scan("outgoing", report, span, root=workdir,
                          config=os.path.join(workdir, ".gitleaks.toml"),
                          fixtures=os.path.join(workdir, "gates", "secret-fixtures.toml"))
    if os.path.isfile(report):
        result.details["report_sha384"] = common.sha384_file(report)
    common.write_json(log, {"tier": "outgoing", "result": result.status, "wall_seconds": result.seconds,
                            "report_dir": os.path.basename(reports), "range": span, "checks": [result.as_dict()]})
    if result.status != "pass":
        raise Refused("outgoing history scan failed before main update: %s" % result.summary)
    return load_bundle(log)


def catalog_transition(base, candidate, *, preserve_coverage=True):
    """Load both frozen registries and enforce the route's predecessor rules."""
    try:
        base_source = sources.Source(base)
        base_policy = gatepolicy.read(base_source)
        can_use_synthetic = not any(marker in base_source.paths() for marker in gatepolicy.MARKERS)
        policy = gatepolicy.read(sources.Source(candidate), legacy_ok=not base_policy.receipt,
                                 synthetic_ok=can_use_synthetic)
        gatepolicy.require_predecessor(base_policy, policy)
        previous, catalog = longev.candidate_items(base), longev.candidate_items(candidate)
        digests = longev.candidate_digests(candidate)
        if preserve_coverage:
            catalog_key = "gates/tiers.toml"
            longev.require_catalog_transition(previous, catalog, policy, longev.candidate_digests(base).get(catalog_key),
                                              digests.get(catalog_key))
    except ValueError as err:
        raise Refused(str(err)) from err
    return previous, catalog, digests, policy


def check_step(freeze, paths, workdir, long_evidence, life, items=None):
    """Step 2: --full (plus --fast and budgets after the clean checkpoint) and required Long obligations.

    items: additional Long obligations from a train or the dev ledger.
    Direct main selects from the candidate registry. Other routes also keep
    the obligations selected by the frozen predecessor registry.
    Returns ({tier: evbundle.Bundle}, long item ids, commands); the bundles are the bytes that are stored."""
    defer = freeze.get("mode") == "integrate-dev"
    if defer and (freeze.get("target_ref") != DEV_REF or long_evidence):
        raise Refused("Long deferral requires the local dev target and live Fast and Full")
    base, candidate = freeze["main"], freeze["candidate"]
    direct_main = freeze.get("mode") == "merge-main"
    previous, catalog, digests, policy = catalog_transition(base, candidate, preserve_coverage=not direct_main)
    if defer or freeze.get("mode") == "promote-dev":
        source_paths = sources.Source(candidate).paths()
        problems = [problem for tier in ("fast", "full")
                    for problem in testsrun.required_item_problems(catalog, tier, policy=policy,
                                                                   source_paths=source_paths)]
        if problems:
            raise Refused("mandatory dev roster refused: " + "; ".join(problems))
    gate_paths = changed_paths(freeze["main"], freeze["candidate"])
    frozen_paths = set(paths) | set(gate_paths)
    minimum = longev.required(catalog, frozen_paths) if direct_main else select_long(previous, catalog, frozen_paths)
    promotion_items = []
    if defer:
        main = freeze["verify_refs"][MAIN_REF]
        if main != base:
            # Promotion checks the whole range against the same candidate
            # rules, including paths and lifecycle rules on earlier lanes.
            require_safe_history(main, candidate)
            lifecycle_step({"main": main, "candidate": candidate})
            main_catalog, _, _, _ = catalog_transition(main, candidate)
            promotion_items = select_long(main_catalog, catalog, changed_paths(main, candidate))
            # A later admission can change discovery for a Long item triggered
            # by an earlier admission, even when the net diff has reverted it.
            promotion_items += longev.required(catalog, _touched_paths(main, candidate))
    wanted = {item["id"] for item in minimum}
    wanted.update(item["id"] for item in items or ())
    binding = longev.binding_items(catalog)
    if wanted - binding.keys():
        raise Refused("Long selection contains an unknown or informational item")
    items = [item for name, item in binding.items() if name in wanted]
    if defer:
        promotion_ids = wanted | {item["id"] for item in promotion_items}
        discovery_items = [item for name, item in binding.items() if name in promotion_ids]
        missing = longev.missing_full_discovery(discovery_items, testsrun.items_for("full", catalog))
        if missing:
            raise Refused("deferred Long items have no compatible Full discovery: " + ", ".join(missing))
    common.git("worktree", "add", "--quiet", "--detach", workdir, candidate)
    clean = lifecycle.clean_checkpoint(life)
    bundles = {"outgoing": scan_merge_history(freeze, workdir)}
    commands = []
    for tier in (["fast"] if clean or defer else []) + ["full"]:
        code, bundle = run_tier(workdir, tier, base=freeze.get("main"))
        commands.append({"argv": ["scripts/check", "--" + tier], "exit_code": code})
        verify_tier(bundle, freeze, tier, code, digests, testsrun.items_for(tier, catalog), gate_paths, policy, life=life)
        bundles[tier] = bundle
        worktree_clean(workdir, freeze["candidate"])
    if defer:
        problems = longev.deferred_discovery_problems(discovery_items, bundles["full"].record)
        if problems:
            raise Refused("deferred Long discovery refused: " + "; ".join(problems))
    if items and not defer:
        bundles["long"] = _long(freeze, workdir, items, digests, long_evidence, commands,
                                full=bundles["full"].record, catalog=catalog, policy=policy)
    return bundles, [i["id"] for i in items], commands


def select_full(base, candidate, candidate_catalog=None):
    try:
        return longev.full_roster(longev.candidate_items(base), longev.candidate_items(candidate)
                                 if candidate_catalog is None else candidate_catalog)
    except ValueError as err:
        raise Refused(str(err)) from err


def select_long(base_items, candidate_items, paths):
    try:
        return longev.required_union(base_items, candidate_items, paths)
    except ValueError as err:
        raise Refused(str(err)) from err


def _long(freeze, workdir, items, digests, evidence, commands, *, full=None, catalog=None, policy=None):
    """Supplied evidence is a complete bundle (record + report folder), read once (R-6)."""
    if evidence:
        bundle = load_bundle(evidence)
    else:
        code, bundle = run_tier(workdir, "long", [i["id"] for i in items], base=freeze.get("main"))
        commands.append({"argv": ["scripts/check", "--long"] + ["--only=" + i["id"] for i in items],
                         "exit_code": code})
        if code != 0:  # same refusal as before; GateFailed only adds the failed items for the train report
            diagnostic, unstarted = long_failure_details(bundle.record, freeze, digests, items)
            raise GateFailed("scripts/check --long exited %d on the candidate" % code, "long",
                             failed_items(bundle.record), unstarted=unstarted, diagnostic_item=diagnostic)
        worktree_clean(workdir, freeze["candidate"])
    explicit = bool((policy and policy.receipt) or freeze.get("mode") == "promote-dev")
    if not capacity.unscaled_record(bundle.record, explicit=explicit):
        raise GateFailed("merge Long evidence must have capacity_scale=1", "long", [])
    require_duration(bundle.record, "long", explicit=explicit)
    try:
        entries = testcheck.frozen_quarantine(freeze["candidate"], bundle.record) if catalog is not None else []
    except (ValueError, KeyError, TypeError) as err:
        raise Refused("could not verify the frozen Long known-failure policy") from err
    problems = longev.validate(bundle.record, items, freeze, digests, bundle, full=full,
                               catalog=catalog, entries=entries, policy=policy)
    if problems:
        message = "long-tier evidence does not prove the required obligations:\n  - " + "\n  - ".join(problems)
        raise GateFailed(message, "long", [] if evidence else failed_items(bundle.record))
    return bundle


def long_failure_details(record, freeze, digests, items):
    """Report where a Long run stopped. The record cannot establish its failure's cause."""
    source = record.get("source") or {}
    bad = [check for check in record.get("checks", []) if check.get("status") not in ("pass", "skip")]
    if (record.get("tier") != "long" or record.get("result") not in ("fail", "debt")
            or not capacity.unscaled_record(record) or source.get("dirty") is not False
            or source.get("head") != freeze["candidate"] or source.get("head_tree") != freeze["tree"]
            or source != record.get("source_final") or record.get("config_sha384") != digests
            or (record.get("source_validation") or {}).get("unchanged") is not True):
        return None, []
    selected = [item["id"] for item in items]
    names = [check.get("name") for check in record["checks"]]
    preflights = (["tools:versions"], ["rust:toolchain"], ["rust:toolchain", "known-failures"])
    if names in preflights:
        if record["result"] == "fail" and bad == record["checks"][-1:] and bad[0].get("status") == "fail":
            return None, selected
    if [check.get("name") for check in bad] != ["tests:long"]:
        return None, []
    details = bad[0].get("details") or {}
    runs = details.get("items") or []
    ids = [run.get("id") for run in runs]
    remaining = details.get("unstarted")
    failed = details.get("failed_item")
    if not ids or failed != ids[-1] or not isinstance(remaining, list) or ids + remaining != selected:
        return None, []
    return failed, remaining


def require_main_unheld(main_ref):
    ref = "refs/heads/" + main_ref
    for block in common.git("worktree", "list", "--porcelain", "-z").split("\0\0"):
        entries = block.split("\0")
        if "branch %s" % ref in entries:
            raise Refused("%s is checked out in worktree %s; scripts/merge needs the target unheld"
                          % (main_ref, entries[0][9:]))


def require_dev_update(ref, mode):
    resolved = resolved_ref(ref)
    if mode != "integrate-dev" and (ref.casefold() == DEV_REF or resolved.casefold() == DEV_REF):
        raise Refused("local dev may advance only through --integrate-dev")
    if resolved != ref or (ref.casefold() == MAIN_REF and ref != MAIN_REF):
        raise Refused("merge target must be a direct local branch with its exact name")


def fast_forward(freeze, main_ref):
    """Step 5: one ref transaction: verify the candidate branch, move main from the recorded commit."""
    require_main_unheld(main_ref)
    ref = "refs/heads/" + main_ref
    if freeze.get("mode") == "integrate-dev" and (ref != DEV_REF or freeze.get("target_ref") != DEV_REF):
        raise Refused("a deferred candidate can advance only the local dev ref")
    if freeze.get("mode") in ("integrate-dev", "promote-dev"):
        require_main_unheld("dev" if ref == MAIN_REF else "main")
    if freeze.get("mode") == "promote-dev" and (ref != MAIN_REF or freeze["branch_ref"] != DEV_REF):
        raise Refused("promotion must advance main from the pinned local dev ref")
    pins = {freeze["branch_ref"]: freeze.get("branch_head", freeze["candidate"]), **freeze.get("verify_refs", {})}
    extra = {"create": (freeze["admission_ref"], freeze["candidate"])} if "admission_ref" in freeze else {}
    update_refs(ref, freeze["main"], freeze["candidate"], pins, mode=freeze.get("mode"),
                message=freeze.get("ref_message"), **extra)


def update_refs(ref, base, candidate, pins, delete=None, mode=None, message=None, *, create=None):
    """Verify every source pin in the same transaction as the target compare-and-swap."""
    require_dev_update(ref, mode)
    lines = ["start"]
    for key, value in pins.items():
        lines += ["option no-deref", "verify %s %s" % (key, value)]
    if delete:
        lines += ["option no-deref", "delete %s %s" % delete]
    if create:
        lines += ["option no-deref", "create %s %s" % create]
    lines += ["option no-deref", "update %s %s %s" % (ref, candidate, base), "prepare", "commit", ""]
    command = ["git", "update-ref"]
    if message:
        command += ["--create-reflog", "-m", message]
    code, _, _, _ = common.run(command + ["--stdin"], input_bytes="\n".join(lines).encode())
    if code != 0:
        raise Refused("compare-and-swap refused: a target or source ref no longer matches the recorded "
                      "commit; repeat the affected gates")
