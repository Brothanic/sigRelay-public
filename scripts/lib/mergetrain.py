"""scripts/merge --train: several approved, file-disjoint branches in one gated run.

  scripts/merge --train BRANCH [--head SHA] --review NOTE [--review NOTE ...] --train BRANCH ...
                [--expect-main SHA]

Owner decision 2026-11-24 (ROAST 2 change 4; design retained as private manager evidence). Every
member keeps its own notes, review and approval-carry checks, lifecycle checks and merge
record, exactly as a single merge against its predecessor in the stack; the gates run once,
on the stack tip, which is the only new commit main ever points to.

1 freeze main and every member's head (checked against the --expect-main/--head pins when given);
  refuse unless the members are pairwise disjoint in every path their commits touch (reverts and
  both sides of renames count; case, Unicode normalization and file/directory clashes count as
  overlap) and none touches merge rules, gate machinery, pass/fail policy or Rust build and lint
  configuration (standalone_paths, catalog_problem: such a member merges alone);
2 stack the members in the given order on main in a temporary worktree: a member based on
  the stack is reused, every other one is cherry-picked; any conflict or failed pick refuses.
  Lane branches are never rewritten; a private ref keeps the stack reachable. The step-1 checks
  run again on the commits as stacked (check_landed): each member's landed commits must touch
  exactly the paths its own commits touch. Lifecycle rules run for every member against its
  predecessor and for the whole train against main;
3 review every member against its predecessor (also before step 4 to fail fast);
4 one --full (plus --fast and budgets after the clean checkpoint, path selection against the
  frozen main) and the union of every Long obligation any member requires, from its own and from
  the tip's tiers.toml, on the tip; a tip that removes or redefines any test item an earlier
  boundary defines refuses the train (tier_catalog);
5 stage, scan and finalize one record per member: its own notes and review summary, its
  original-to-landed commit map and the same shared gate evidence bytes in every record;
6 one ref transaction verifies every member branch at its frozen head, deletes the private
  ref and moves main from the frozen commit to the tip.

Any refusal or gate failure merges nothing and reports the failed checks, items and tests; the
members then merge one by one (manager decision 2026-11-24). Retrying smaller trains after a
failure (bisect) is a possible later addition. Exit 0 when the train landed, 2 when it was refused
or failed, 3 on errors, 4 when cleanup failed after landing.
"""

import argparse
import json
import os
import re
import shutil
import sys
import tempfile
import time

from . import capacity, common, devmerge, evstore, longev, mergeflow, pathtriggers, testsrun

Refused, GateFailed = mergeflow.Refused, mergeflow.GateFailed
WORKSPACE_DEV_TRAIN_DISABLED = True
PILOT_TRAIN_REFUSAL = "dev trains are disabled for the pilot until the shared hold and lock interlock exists"

# A member touching any of these merges alone (manager decision 2026-11-24, conservative). scripts/merge
# reads some from the checkout it runs in (scripts/, review paths, size exemptions, records, path policy,
# the evidence store), so a train would judge later members by the pre-train version; the rest are gate
# machinery and pass/fail policy read from the candidate (quarantine, lifecycle and budgets, debt lists,
# the size baseline, dependency, secret and strict-crate classification, toolchain and CI pins) and the
# Rust build and lint configuration (every Cargo manifest and lockfile, toolchain files, .cargo/config*,
# clippy, cargo-deny, rustfmt and gitleaks configuration), in any directory. A later member could otherwise
# change what counts as a pass for an earlier one. The one exception is gates/tiers.toml when the member
# only adds test items (catalog_problem).
STANDALONE_PREFIXES = ("scripts/", "hooks/", ".github/", "gates/")
STANDALONE_NAMES = ("cargo.toml", "cargo.lock", "rust-toolchain", "rust-toolchain.toml", "clippy.toml", ".clippy.toml",
                    "deny.toml", "rustfmt.toml", ".rustfmt.toml", ".gitleaks.toml")
CATALOG = "gates/tiers.toml"
_HEX40 = re.compile(r"^[0-9a-f]{40}$")
TRAIN_REF = "refs/merge-train/"
ZERO = "0" * 40


class _Member(argparse.Action):
    def __call__(self, parser, namespace, value, option_string=None):
        if option_string == "--train":
            namespace.members.append({"branch": value, "review": []})
        elif not namespace.members:
            parser.error("%s must follow the --train BRANCH it belongs to" % option_string)
        elif option_string == "--head":
            if "head" in namespace.members[-1] or not _HEX40.match(value):
                parser.error("--head takes one full commit id per member")
            namespace.members[-1]["head"] = value
        else:
            namespace.members[-1]["review"].append(value)


def parse(argv):
    p = argparse.ArgumentParser(prog="scripts/merge --train", allow_abbrev=False)
    p.add_argument("--train", action=_Member, metavar="BRANCH", required=True,
                   help="next member, in stacking order; its --review notes follow it")
    p.add_argument("--review", action=_Member, metavar="NOTE")
    p.add_argument("--head", action=_Member, metavar="SHA", help="pin: the member branch must be at this commit")
    p.add_argument("--main")
    p.add_argument("--integrate-dev", action="store_true", help="integrate this train on local dev, deferring Long")
    p.add_argument("--expect-dev", metavar="SHA")
    p.add_argument("--expect-main", metavar="SHA", help="pin: main must be at this commit when the train starts")
    args = p.parse_args(argv, namespace=argparse.Namespace(members=[]))
    if WORKSPACE_DEV_TRAIN_DISABLED and (args.integrate_dev or args.main in ("dev", mergeflow.DEV_REF)):
        p.error(PILOT_TRAIN_REFUSAL)
    if len(args.members) < 2:
        p.error("a train needs at least two --train members; merge one branch with scripts/merge BRANCH")
    for member in args.members:
        if not member["review"]:
            p.error("%s: at least one --review note is required" % member["branch"])
    if args.expect_main is not None and not _HEX40.match(args.expect_main):
        p.error("--expect-main takes a full commit id")
    if args.integrate_dev:
        if args.main is not None or args.expect_main is not None or not _HEX40.fullmatch(args.expect_dev or ""):
            p.error("dev train requires --expect-dev and has a fixed target")
        if any("head" not in m for m in args.members):
            p.error("dev train requires --head for every member")
        if any(m["branch"] in ("main", "dev", mergeflow.MAIN_REF, mergeflow.DEV_REF) for m in args.members):
            p.error("main and dev cannot be dev train members")
        args.main = "dev"
    else:
        if args.expect_dev is not None:
            p.error("--expect-dev requires --integrate-dev")
        args.main = args.main or "main"
    return args


def freeze(members, main_ref, expected_main=None):
    """Step 1: main, then each member's ref, head, base on main and every path its commits touch."""
    main = mergeflow._rev(main_ref)
    if expected_main and main != expected_main:
        raise Refused("main moved to %s during the train (expected %s)" % (main[:12], expected_main[:12]))
    refs = set()
    for m in members:
        m["branch_ref"] = mergeflow._branch_ref(m["branch"])
        if m["branch_ref"] in refs:
            raise Refused("%s is listed twice in the train" % m["branch"])
        refs.add(m["branch_ref"])
        head = mergeflow._rev(m["branch"])
        if m.setdefault("head", head) != head:
            raise Refused("%s moved to %s during the train (frozen at %s)" % (m["branch"], head[:12], m["head"][:12]))
        m["base"] = common.git("merge-base", main, head).strip()
        if m["base"] == head:
            raise Refused("%s has no commits that main lacks; nothing to merge" % m["branch"])
        m["touched"] = sorted(mergeflow._touched_paths(m["base"], head))
    return main


def _key(path):
    return pathtriggers.path_key(path)


def _parents(key):
    parts = key.split("/")
    return {"/".join(parts[:i]) for i in range(1, len(parts))}


def collisions(first, second):
    """Paths of second that a checkout could not hold apart from first: the same path ignoring
    case and Unicode normalization, or one path being a directory of the other."""
    keys = {_key(p) for p in first}
    dirs = set()
    for key in keys:
        dirs |= _parents(key)
    return sorted(p for p in second if _key(p) in keys or _key(p) in dirs or _parents(_key(p)) & keys)


def standalone_paths(paths):
    """Touched paths that make a member merge alone. Matching ignores case and Unicode normalization;
    gates/tiers.toml itself is left to catalog_problem."""
    out = []
    for path in paths:
        key = _key(path)
        parts = key.split("/")
        if path == CATALOG:
            continue
        if key.startswith(STANDALONE_PREFIXES) or parts[-1] in STANDALONE_NAMES or \
                (len(parts) > 1 and parts[-2] == ".cargo" and parts[-1].startswith("config")):
            out.append(path)
    return out


def catalog_problem(member):
    """Why the member's gates/tiers.toml change is not a pure addition of test items (None when it is,
    or when the member does not touch it): removing or redefining any existing item merges alone."""
    if CATALOG not in member["touched"]:
        return None
    try:
        before = {i["id"]: testsrun.item_config(i) for i in longev.candidate_items(member["base"])}
        after = {i["id"]: testsrun.item_config(i) for i in longev.candidate_items(member["head"])}
    except (ValueError, KeyError, TypeError):
        return "%s (unreadable test catalog)" % CATALOG
    changed = sorted(i for i, config in before.items() if after.get(i) != config)
    return "%s (removes or redefines %s)" % (CATALOG, _listing(changed)) if changed else None


def check_disjoint(members):
    problems = []
    for index, m in enumerate(members):
        rules = standalone_paths(m["touched"]) + [p for p in [catalog_problem(m)] if p]
        if rules:
            problems.append("%s touches merge rules, gate machinery, pass/fail policy or Rust configuration (%s); "
                            "merge it on its own" %
                            (m["branch"], _listing(rules)))
        for other in members[index + 1:]:
            shared = collisions(m["touched"], other["touched"])
            if shared:
                problems.append("%s and %s both touch %s" % (m["branch"], other["branch"], _listing(shared)))
    if problems:
        raise Refused("the train members are not pairwise file-disjoint; merge them in separate runs:\n  - " +
                      "\n  - ".join(problems))


def check_landed(members):
    """Step 2b (MT-SOL-07): the step-1 rules again on the commits as stacked, before any gate. A clean
    cherry-pick can follow a rename on main into another (possibly protected) path, so each member's landed
    commits (predecessor..boundary) must touch exactly the paths its own commits touch, and the landed
    ranges must pass the same merge-alone, disjointness and catalog-addition checks."""
    problems, landed = [], []
    for m in members:
        paths = sorted(mergeflow._touched_paths(m["pred"], m["boundary"]))
        if paths != m["touched"]:
            gained = sorted(set(paths) - set(m["touched"]))
            lost = sorted(set(m["touched"]) - set(paths))
            problems.append("%s: its replayed commits touch other paths than its own commits (gained %s; lost %s)" %
                            (m["branch"], _listing(gained) or "none", _listing(lost) or "none"))
        landed.append(dict(m, touched=paths, base=m["pred"], head=m["boundary"]))
    try:
        check_disjoint(landed)
    except Refused as err:
        problems.append(str(err))
    if problems:
        raise Refused("the stacked train differs from the members as checked before stacking; merge them on their "
                      "own:\n  - " + "\n  - ".join(problems))


def _listing(paths, limit=10):
    more = len(paths) - limit
    return ", ".join(paths[:limit]) + (" (+%d more)" % more if more > 0 else "")


def stack(main, members, attempt):
    """Step 2: replay the members in order onto main in a temporary worktree; keep the tip reachable."""
    tmp = tempfile.mkdtemp(prefix="sigrelay-merge-train-")
    os.rmdir(tmp)
    common.git("worktree", "add", "--quiet", "--detach", tmp, main)
    try:
        tip = main
        for m in members:
            m["pred"] = tip
            if m["base"] == tip:
                m["action"] = "reuse"
                common.git("checkout", "--quiet", "--detach", m["head"], cwd=tmp)
            else:
                m["action"] = "replay"
                _replay(tmp, m, tip)
            tip = m["boundary"] = common.git("rev-parse", "HEAD", cwd=tmp).strip()
            mergeflow.require_safe_paths(tip)
            m["tree"] = common.git("rev-parse", tip + "^{tree}").strip()
            original = common.git("rev-list", "--reverse", "%s..%s" % (m["base"], m["head"])).split()
            landed = common.git("rev-list", "--reverse", "%s..%s" % (m["pred"], tip)).split()
            if len(original) != len(landed):
                raise Refused("%s replayed as %d commits, not %d" % (m["branch"], len(landed), len(original)))
            m["commit_map"] = [{"original": o, "landed": n} for o, n in zip(original, landed)]
    except BaseException:
        _quiet_remove(tmp)
        raise
    mergeflow.remove_worktree(tmp)
    ref = TRAIN_REF + attempt
    common.git("update-ref", ref, tip, ZERO)
    return tip, ref


def _replay(tmp, member, tip):
    code, _, _, _ = common.run(["git", "cherry-pick", "%s..%s" % (member["base"], member["head"])], cwd=tmp)
    if code == 0:
        return
    conflicts = [p for p in common.git("diff", "--name-only", "-z", "--diff-filter=U", cwd=tmp).split("\0") if p]
    common.run(["git", "cherry-pick", "--abort"], cwd=tmp)
    reason = "conflicts: " + _listing(sorted(conflicts)) if conflicts else "cherry-pick exit %d" % code
    raise Refused("%s does not apply cleanly on %s (%s); rebase it and review it on its own" %
                  (member["branch"], tip[:12], reason))


def _quiet_remove(path):
    try:
        if os.path.exists(path):
            mergeflow.remove_worktree(path)
    except Exception:  # noqa: BLE001 - keep the primary refusal
        print("ERROR: temporary worktree cleanup failed: %s" % path, file=sys.stderr)


def member_freeze(m):
    return {"main": m["pred"], "candidate": m["boundary"], "tree": m["tree"], "branch": m["branch"]}


def per_member(members, step):
    out = []
    for m in members:
        try:
            out.append(step(member_freeze(m), m))
        except GateFailed:
            raise
        except Refused as err:
            raise Refused("%s: %s" % (m["branch"], err)) from err
    return out


def review(members):
    """Step 3 for every member against its predecessor: the single-merge rules, approval carry included."""
    return per_member(members, lambda frozen, m: mergeflow.review_step(frozen, m["notes"])[0])


def tier_catalog(members, tip):
    """Refuse when the tip removes or redefines a test item, of any tier, that an earlier member's boundary
    defines: a later member must not change the gates an earlier member has to pass."""
    final = {item["id"]: testsrun.item_config(item) for item in longev.candidate_items(tip)}
    for m in members[:-1]:
        for item in longev.candidate_items(m["boundary"]):
            if final.get(item["id"]) != testsrun.item_config(item):
                raise Refused("test item %s at %s's boundary is removed or redefined by a later member; merge "
                              "them in separate runs" % (item["id"], m["branch"]))


def long_union(members, tip, all_paths, *, direct_main=False):
    """Select each member's obligations in train tip order."""
    tip_items = testsrun.items_for("long", longev.candidate_items(tip))
    wanted = set()
    for m in members:
        paths = mergeflow.changed_paths(m["pred"], m["boundary"])
        boundary = longev.candidate_items(m["boundary"])
        if direct_main:
            own, final = longev.required(boundary, paths), longev.required(tip_items, paths)
        else:
            before = longev.candidate_items(m["pred"])
            own = mergeflow.select_long(before, boundary, paths)
            final = mergeflow.select_long(boundary, tip_items, paths)
        ids = {i["id"] for i in own} | {i["id"] for i in final}
        m["long"] = [item["id"] for item in tip_items if item["id"] in ids]
        wanted |= ids
    union = [item for item in tip_items if item["id"] in wanted]
    whole = (longev.required(tip_items, all_paths) if direct_main else
             mergeflow.select_long(longev.candidate_items(members[0]["pred"]), tip_items, all_paths))
    missing = [i["id"] for i in whole if i["id"] not in wanted]
    if missing:
        raise Refused("the Long union misses obligations of the whole train: %s" % ", ".join(missing))
    return union


def _shared_digest(bundles):
    files = []
    for tier, bundle in sorted(bundles.items()):
        files.append(("checks/%s/%s" % (tier, bundle.record_name), common.sha384_bytes(bundle.record_bytes)))
        files += [("checks/%s/%s/%s" % (tier, bundle.dir_name, rel), common.sha384_bytes(data))
                  for rel, data in sorted(bundle.files.items())]
    return common.sha384_bytes(json.dumps(files).encode("utf-8"))


def store(store_root, run, summaries, bundles, commands, config):
    """Step 5: stage and scan every member's record, then finalize them all; main is still unchanged."""
    members, staged = run["members"], []
    try:
        for m in members:
            staging, final = evstore.stage(store_root, {"candidate": m["boundary"]})
            staged.append((staging, final))
            evstore.add_bundles(staging, bundles)
            m["note_refs"] = evstore.add_notes(staging, m["notes"])
            m["scan"] = evstore.scan_staging(staging, config)
    except BaseException:
        for staging, _ in staged:
            shutil.rmtree(staging, ignore_errors=True)
        raise
    shared = {"attempt": run["attempt"], "size": len(members), "main_before": run["main"],
              "tested_tip": run["tip"], "tested_tree": run["tree"], "evidence_sha384": _shared_digest(bundles),
              "long_union": run["long_ids"], "records": [os.path.basename(final) for _, final in staged],
              "members": [{"branch": m["branch"], "head": m["head"], "boundary": m["boundary"]} for m in members]}
    checks = mergeflow.summarize(bundles)
    finals = run["finals"]
    try:
        for index, (m, summary, (staging, final)) in enumerate(zip(members, summaries, staged)):
            record = {"process": "6.1", "mode": "train", "created": common.utc_now(), "candidate": m["boundary"],
                      "tree": m["tree"], "reviewed_base": m["pred"], "branch": m["branch"],
                      "branch_head": m["head"], "preparation": m["action"], "commit_map": m["commit_map"],
                      "review": summary, "review_notes": m["note_refs"], "long_obligations": m["long"],
                      "tested_tip": run["tip"], "tested_tree": run["tree"],
                      "train": dict(shared, position=index + 1), "commands": commands, "checks": checks,
                      "disclosure_scan": m["scan"], "status": "stored before the main update; see outcome.json"}
            path = evstore.finalize(staging, final, record)
            finals.append(final)
            print("step 5: stored %s (sha384 %s)" % (path, common.sha384_file(path)[:16]))
    finally:
        for staging, _ in staged:
            shutil.rmtree(staging, ignore_errors=True)


def advance(main_ref, run):
    """Step 6: one transaction verifies every member branch and moves main from the frozen commit."""
    ref = "refs/heads/" + main_ref
    mergeflow.require_main_unheld(main_ref)
    pins = {m["branch_ref"]: m["head"] for m in run["members"]}
    pins.update(run.get("verify_refs", {}))
    extra = {}
    if run.get("dev"):
        if ref != mergeflow.DEV_REF or run["dev"]["target_ref"] != mergeflow.DEV_REF:
            raise Refused("a deferred train can advance only the local dev ref")
        mergeflow.require_main_unheld("main")
        pins.update(run["dev"]["verify_refs"])
        digest = run["record_sha384"]
        record_id = os.path.basename(run["finals"][0])
        extra = {"message": devmerge.ref_message(digest),
                 "create": (devmerge.admission_ref(record_id, digest), run["tip"])}
    mergeflow.update_refs(ref, run["main"], run["tip"], pins, delete=(run["ref"], run["tip"]),
                          mode=run.get("dev", {}).get("mode"), **extra)


def attempt(members, ctx):
    """The train on the current main: lands every member, or raises with main unchanged."""
    run = {"members": [{k: m[k] for k in ("branch", "review", "notes", "head") if k in m} for m in members],
           "finals": [], "workdir": None, "ref": None, "advanced": False,
           "attempt": "%s-%d" % (time.strftime("%Y%m%dT%H%M%SZ", time.gmtime()), os.getpid())}
    try:
        _attempt_steps(run, ctx)
    finally:
        _finish_attempt(run, ctx)
    return run


def _attempt_steps(run, ctx):
    members = run["members"]
    run["main"] = main = freeze(members, ctx["main_ref"], ctx.get("expected_main"))
    if "dev_main" in ctx and any(m["branch_ref"] in (mergeflow.MAIN_REF, mergeflow.DEV_REF) for m in members):
        raise Refused("main and dev cannot be dev train member refs")
    if ctx["main_ref"] == "main":
        run["verify_refs"] = devmerge.ordinary_main_pin(main, [m["head"] for m in members])
    check_disjoint(members)
    mergeflow.require_safe_paths(main)
    for member in members:
        mergeflow.require_safe_paths(member["head"])
        mergeflow.require_safe_history(member["base"], member["head"])
    tip, run["ref"] = stack(main, members, run["attempt"])
    run["tip"] = tip
    if ctx["main_ref"] == "main" and devmerge.ordinary_main_pin(main, [tip]) != run["verify_refs"]:
        raise Refused("local dev moved while stacking an ordinary main train")
    if ctx["main_ref"] == "main":
        mergeflow.require_pinned_store(ctx["store_root"], main, tip)
    run["tree"] = common.git("rev-parse", tip + "^{tree}").strip()
    print("step 1-2: stacked %s on main %s as %s" % (", ".join("%s (%s)" % (m["branch"], m["action"])
                                                                for m in members), main[:12], tip[:12]))
    check_landed(members)
    per_member(members, lambda frozen, m: mergeflow.lifecycle_step(frozen))
    life = mergeflow.lifecycle_step({"main": main, "candidate": tip})
    review(members)
    paths = mergeflow.changed_paths(main, tip)
    tier_catalog(members, tip)
    frozen = {"main": main, "candidate": tip, "tree": run["tree"], "branch": run["ref"]}
    provenance = {}
    if "dev_main" in ctx:
        live_main = devmerge.require_workspace("integrate-dev", main, tip, ctx["store_root"])
        if live_main != ctx["dev_main"]:
            raise Refused("main moved while stacking the dev train")
        frozen.update(mode="integrate-dev", target_ref=mergeflow.DEV_REF, action="train",
                      verify_refs={mergeflow.MAIN_REF: ctx["dev_main"]})
        run["dev"] = frozen
        plan = devmerge.LongPlan()
        for member in members:
            base, boundary = member["pred"], member["boundary"]
            mergeflow.catalog_transition(base, boundary)
            devmerge.verified_member(base, boundary, member["notes"])
            member["long"] = devmerge.item_ids(plan.member(base, boundary, tip))
        plan.aggregate(main, tip)
        plan.validate_history(main, tip)
        union, provenance = plan.items(tip), plan.provenance
    else:
        direct_main = ctx["main_ref"] == "main"
        if direct_main:
            frozen["mode"] = "merge-main"
        else:
            for member in members:
                mergeflow.select_full(member["pred"], member["boundary"])
        union = long_union(members, tip, paths, direct_main=direct_main)
    run["long_ids"] = devmerge.item_ids(union)
    run["workdir"] = tempfile.mkdtemp(prefix="sigrelay-merge-check-")
    os.rmdir(run["workdir"])
    bundles, _, commands = mergeflow.check_step(frozen, paths, run["workdir"], None, life, items=union)
    print("step 4: checks passed on the tip: %s (%sLong: %s)" % (", ".join(sorted(bundles)),
          "deferred " if run.get("dev") else "", ", ".join(run["long_ids"]) or "none"))
    summaries = review(members)
    print("step 3: reviews verified again after the checks for %d member(s)" % len(members))
    config = os.path.join(run["workdir"], ".gitleaks.toml")
    if run.get("dev"):
        store_dev(ctx["store_root"], run, summaries, bundles, commands, config, provenance)
    else:
        store(ctx["store_root"], run, summaries, bundles, commands, config)
    with common.blocked_signals():
        for final in run["finals"]:
            evstore.require_final_record(ctx["store_root"], final)
        advance(ctx["main_ref"], run)
        run["advanced"] = True
        if run.get("dev"):
            devmerge.finish(run["finals"][0], frozen, True, record_sha384=run["record_sha384"])
    print("step 6: %s %s -> %s (%d member(s))" % (ctx["main_ref"], main[:12], tip[:12], len(members)))


def store_dev(root, run, summaries, bundles, commands, config, provenance):
    members, notes = [], []
    for member, summary in zip(run["members"], summaries):
        selected = {key: member[key] for key in ("branch", "head", "pred", "boundary", "tree", "action", "commit_map")}
        members.append(dict(selected, review=summary, note_count=len(member["notes"]), long_obligations=member["long"]))
        notes.extend(member["notes"])
    train = {"base": run["main"], "tested_tip": run["tip"], "tested_tree": run["tree"],
             "members": members, "long_union": run["long_ids"], "attempt": run["attempt"]}
    path, final = devmerge.store(root, run["dev"], {"members": summaries}, notes, bundles, run["long_ids"],
                                 commands, config, long_provenance=provenance, train=train)
    run["finals"].append(final)
    run["record_sha384"] = devmerge.record_digest(path)
    devmerge.prepare_outcome(final, run["dev"], run["record_sha384"])
    print("step 4: stored %s (sha384 %s)" % (path, run["record_sha384"][:16]))


def _finish_attempt(run, ctx):
    workdir = run["workdir"]
    if workdir and os.path.exists(workdir):
        if not run["advanced"]:
            try:
                retained = mergeflow.retain_refused_checks(workdir)
                if retained:
                    print("refused check diagnostics: %s" % retained, file=sys.stderr)
            except (Exception, SystemExit, KeyboardInterrupt):
                print("ERROR: could not retain refused check diagnostics", file=sys.stderr)
        try:
            mergeflow.remove_worktree(workdir)
        except Exception:  # noqa: BLE001
            run["cleanup_failure"] = ctx["cleanup_failure"] = workdir
            print("ERROR: temporary worktree cleanup failed: %s" % workdir, file=sys.stderr)
    if run["ref"] and not run["advanced"] and common.run(["git", "update-ref", "-d", run["ref"], run["tip"]])[0]:
        run["cleanup_failure"] = ctx["cleanup_failure"] = run["ref"]
        print("ERROR: could not delete %s" % run["ref"], file=sys.stderr)
    if run.get("dev"):
        if run["finals"]:
            try:
                devmerge.finish(run["finals"][0], run["dev"], run["advanced"], 2,
                                run.get("cleanup_failure"), run.get("record_sha384"))
            except OSError:
                print("could not write dev train outcome.json", file=sys.stderr)
        return
    for final, m in zip(run["finals"], run["members"]):
        try:
            evstore.outcome(final, {"main_actual": _actual(ctx["main_ref"]), "recorded_main": run["main"],
                                    "candidate": m["boundary"], "tested_tip": run["tip"], "at": common.utc_now(),
                                    "main": "fast-forwarded" if run["advanced"] else "not advanced",
                                    "train_attempt": run["attempt"], "cleanup_failure": run.get("cleanup_failure")})
        except Exception:  # noqa: BLE001 - the console reports the verified main
            print("could not write outcome.json in %s" % final, file=sys.stderr)


def _actual(main_ref):
    try:
        return mergeflow._rev(main_ref)
    except Exception:  # noqa: BLE001
        return None


def _failure_text(failed):
    parts = []
    for row in failed:
        text = row["check"] + ("/" + str(row["item"]) if row.get("item") else "")
        if row.get("failed_tests"):
            text += " (%s)" % ", ".join(row["failed_tests"][:5])
        elif row.get("timed_out"):
            text += " (timed out)"
        elif not row.get("item") and row.get("summary"):
            text += " (%s)" % str(row["summary"])[:160]
        parts.append(text)
    return "; ".join(parts) or "no failing check named"


def main(argv):
    common.install_signal_handlers()
    args = parse(argv)
    ctx = {"main_ref": args.main, "cleanup_failure": None, "expected_main": args.expect_dev if args.integrate_dev else args.expect_main}
    names = [m["branch"] for m in args.members]
    log, code, pending_exit = [], 0, None
    try:
        if WORKSPACE_DEV_TRAIN_DISABLED:
            _, target, _, _ = common.run(["git", "symbolic-ref", "-q", "refs/heads/" + args.main])
            if target.strip() == mergeflow.DEV_REF.encode():
                raise Refused(PILOT_TRAIN_REFUSAL)
        try:
            capacity.require_unscaled()
        except ValueError as err:
            raise Refused(str(err)) from err
        main_pin = mergeflow._rev(mergeflow.MAIN_REF) if args.main == "main" or args.integrate_dev else None
        ctx["store_root"] = mergeflow.evidence_store(main=main_pin)
        mergeflow.require_main_unheld(args.main)
        mergeflow.require_dev_update("refs/heads/" + args.main, "integrate-dev" if args.integrate_dev else None)
        if args.main == "main":
            mergeflow.require_pinned_store(ctx["store_root"], main_pin)
        if args.integrate_dev:
            ctx["dev_main"] = devmerge.require_workspace("integrate-dev", args.expect_dev, None, ctx["store_root"])
        for member in args.members:
            member["notes"] = mergeflow.read_notes(member["review"])
        try:
            run = attempt(args.members, ctx)
        except GateFailed as err:
            log.append({"members": names, "result": "gate failed", "tier": err.tier, "failed": err.failed})
            print("REFUSED: %s\nfailed items: %s\nnothing was merged; merge the members one by one" % (
                err, _failure_text(err.failed)), file=sys.stderr)
            code = 2
        else:
            log.append({"members": names, "result": "landed", "tip": run["tip"],
                        "records": [os.path.basename(f) for f in run["finals"]]})
            code = 4 if ctx["cleanup_failure"] else 0
    except (Refused, evstore.StoreError) as err:
        print("REFUSED: %s" % err, file=sys.stderr)
        log.append({"members": names, "result": "refused", "reason": str(err)})
        code = 2
    except Exception as err:  # noqa: BLE001 - details stay out of the console (process 2.2)
        print("ERROR: %s during the merge train" % type(err).__name__, file=sys.stderr)
        code = 3
    except SystemExit as err:
        code, pending_exit = err.code, err
    main_now = _actual(args.main)
    print("%s is at %s." % (args.main, main_now[:12] if main_now else "an unreadable commit; verify it manually"),
          file=sys.stderr)
    print("train result: %s" % json.dumps({"exit": code, args.main if args.integrate_dev else "main": main_now,
                                           "attempts": log}, sort_keys=True))
    if pending_exit is not None:
        raise pending_exit
    return code
