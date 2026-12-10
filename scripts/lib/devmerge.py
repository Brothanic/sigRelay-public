"""Frozen dev admissions and main promotion for scripts/merge."""

import json
import os
from pathlib import Path
import re
import shutil
import stat

from . import common, evbundle, evstore, fileio, lifecycle, longev, mergeflow, reviews, sources, testsrun

Refused = mergeflow.Refused
MAIN, DEV = mergeflow.MAIN_REF, mergeflow.DEV_REF
SHA = re.compile(r"[0-9a-f]{40}")
RECORD_ID = re.compile(r"[0-9A-Za-z][0-9A-Za-z_-]{0,127}")
ADMISSION_REFS = "refs/sigrelay/dev-admissions/"


def require_workspace(mode, base, candidate, store, live_dev=None):
    """Check the live local refs, clean tracking checkout and frozen store configuration."""
    target = DEV if mode == "integrate-dev" else MAIN
    tracking = "refs/heads/manager/tracking-" + target.rsplit("/", 1)[-1]
    for ref in (MAIN, DEV):
        mergeflow.require_main_unheld(ref.rsplit("/", 1)[-1])
        if common.run(["git", "symbolic-ref", "-q", ref])[0] == 0:
            raise Refused("dev modes require direct local main and dev refs")
    if common.run(["git", "reflog", "exists", DEV])[0] != 0:
        raise Refused("local dev must have a reflog before the pilot")
    main = mergeflow._rev(MAIN)
    if mergeflow._rev(target) != base or (mode == "promote-dev" and mergeflow._rev(DEV) != live_dev):
        raise Refused("a local main or dev pin moved")
    if common.run(["git", "symbolic-ref", "-q", "HEAD"])[1].decode().strip() != tracking:
        raise Refused("dev mode requires the checkout on " + tracking)
    mergeflow.worktree_clean(common.ROOT, base)
    # A dev train has no candidate until it has stacked its members.
    pins = (main, base) if candidate is None else (main, base, candidate)
    if any(mergeflow.pinned_evidence_store(pin, direct=True) != store for pin in dict.fromkeys(pins)):
        raise Refused("dev mode requires the evidence store pinned by main, the base and candidate")
    if os.path.realpath(store) != os.path.abspath(store) or os.path.islink(os.path.join(store, "merges")):
        raise Refused("dev evidence store and its merges directory must be direct paths")
    if mode == "integrate-dev" and not mergeflow._ancestor(main, base):
        raise Refused("dev must descend from current main")
    return main


def freeze(args, store):
    promotion = args.promote_dev
    mode = "promote-dev" if promotion else "integrate-dev"
    base = args.expect_main if promotion else args.expect_dev
    candidate = args.expect_dev if promotion else args.expect_candidate
    live_dev = (getattr(args, "expect_dev_tip", None) or mergeflow._rev(DEV)) if promotion else None
    main = require_workspace(mode, base, candidate, store, live_dev=live_dev)
    branch = "dev" if promotion else args.integrate_dev
    branch_ref = mergeflow._branch_ref(branch)
    if (promotion and branch_ref != DEV) or (not promotion and branch_ref in (DEV, MAIN)):
        raise Refused("invalid candidate branch for " + mode)
    if not promotion and mergeflow._rev(branch_ref) != candidate:
        raise Refused("candidate branch moved from its exact pin")
    linear_commits(base, candidate)
    result = {"mode": mode, "target_ref": MAIN if promotion else DEV, "main": base, "branch": branch,
              "candidate": candidate, "tree": tree(candidate), "branch_ref": branch_ref, "action": "reuse"}
    if promotion:
        if candidate != live_dev:
            linear_commits(candidate, live_dev)
        result.update(promotion_date=args.promotion_date, verify_refs={DEV: live_dev})
    else:
        result["verify_refs"] = {MAIN: main}
    return result


def pinned_store(base):
    return mergeflow.pinned_evidence_store(base)


def admission_ref(record_id, digest):
    return ADMISSION_REFS + record_id + "/" + digest


def admission_anchors():
    """Local refs written atomically with dev, independent of evidence-store restores."""
    anchors = {}
    rows = common.git("for-each-ref", "--format=%(refname) %(objectname) %(symref)", ADMISSION_REFS)
    for row in rows.splitlines():
        ref, tip, alias = row.split(" ", 2)
        name, _, digest = ref.removeprefix(ADMISSION_REFS).partition("/")
        if (alias or not RECORD_ID.fullmatch(name) or not re.fullmatch(r"[0-9a-f]{96}", digest)
                or not SHA.fullmatch(tip) or name in anchors):
            raise Refused("invalid local dev admission checkpoint")
        anchors[name] = (tip, digest)
    return anchors


def recorded_dev_tips(store):
    """Include durable admissions even after ref deletion, rewind or reflog expiry."""
    anchors = admission_anchors()
    if not anchors:
        if not os.path.isdir(store):
            raise Refused("pinned dev admission history is missing")
        return
    try:
        with fileio.directory(store, "merges") as merges:
            for name, anchor in sorted(anchors.items()):
                with fileio.directory(merges, name) as folder:
                    record, digest = json_receipt(folder, "merge-record.json")
                if record.get("mode") != "integrate-dev" or record.get("target_ref") != DEV:
                    raise Refused("dev admission checkpoint no longer names an admission")
                if anchor != (record.get("candidate"), digest):
                    raise Refused("dev admission is not the record pinned by its local checkpoint")
                yield anchor[0]
    except FileNotFoundError as err:
        raise Refused("an admission pinned by the local checkpoint is missing") from err


def ordinary_main_pin(base, candidates):
    """Refuse shared unpromoted ancestry from the live ref or the pinned ledger."""
    code, _, _, _ = common.run(["git", "show-ref", "--verify", "--quiet", DEV])
    if code not in (0, 1):
        raise Refused("could not verify the local dev ref")
    dev = mergeflow._rev(DEV) if code == 0 else None
    endpoints = set(recorded_dev_tips(pinned_store(base)))
    if dev:
        if common.run(["git", "reflog", "exists", DEV])[0] != 0:
            raise Refused("local dev must have a reflog before ordinary main merges")
        endpoints.add(dev)
        endpoints.update(common.git("reflog", "show", "--format=%H", DEV).splitlines())
    outstanding = [tip for tip in sorted(endpoints) if not mergeflow._ancestor(tip, base)]
    if outstanding:
        tips = common.git("merge-base", "--independent", *outstanding).splitlines()
        for candidate in candidates:
            for tip in tips:
                code, out, _, _ = common.run(["git", "merge-base", "--all", tip, candidate])
                if code not in (0, 1):
                    raise Refused("could not verify candidate ancestry against local dev")
                if any(not mergeflow._ancestor(shared, base) for shared in out.decode().splitlines()):
                    raise Refused("candidate contains unpromoted dev history; use --promote-dev")
    return {DEV: dev or "0" * 40}


def tree(commit):
    return common.git("rev-parse", "--verify", commit + "^{tree}").strip()


def linear_commits(base, candidate):
    """One nonempty parent-to-child chain, including commits reverted before its end."""
    rows = common.git("rev-list", "--parents", "--reverse", "--topo-order", base + ".." + candidate).splitlines()
    parent, commits = base, []
    for row in rows:
        commit, *parents = row.split()
        if parents != [parent]:
            raise Refused("dev requires a linear, gap-free range from the pinned base")
        commits.append((parent, commit))
        parent = commit
    if not commits or parent != candidate:
        raise Refused("dev range is empty or diverges from its pinned base")
    return commits


def require_definition(item, current):
    try:
        longev.require_same_definition(item, current)
    except ValueError as err:
        raise Refused(str(err) + "; review a registry transition before continuing") from err


class LongPlan:
    """Track required definitions, final order and the exact triggering paths."""

    def __init__(self):
        self.catalogs = {}
        self.provenance = {}
        self.definitions = {}

    def catalog(self, commit):
        if commit not in self.catalogs:
            self.catalogs[commit] = longev.candidate_items(commit)
        return self.catalogs[commit]

    def _select(self, paths, registries, admission, parent, commit):
        why = {}
        for revision in dict.fromkeys(registries):
            for item in longev.required(self.catalog(revision), paths):
                name = item["id"]
                previous = self.definitions.setdefault(name, item)
                require_definition(previous, item)
                why.setdefault(name, set()).update(longev.triggering_paths(item, paths))
        for name, touched in why.items():
            self.provenance.setdefault(name, []).append(
                {"admission": admission, "parent": parent, "commit": commit, "paths": sorted(touched)})
        return why.keys()

    def member(self, base, boundary, tip, admission=None):
        names = set()
        for parent, commit in linear_commits(base, boundary):
            paths = mergeflow.changed_paths(parent, commit)
            names.update(self._select(paths, (base, boundary, parent, commit, tip), admission, parent, commit))
        return self.items(tip, names)

    def record_deferrals(self, recorded, base, boundary, admission_tip, admission):
        """Keep recorded IDs even when main's current selectors no longer choose them."""
        if (not isinstance(recorded, list) or any(not isinstance(i, str) for i in recorded)
                or len(recorded) != len(set(recorded))):
            raise Refused("admission has invalid recorded Long IDs")
        binding = longev.binding_items(self.catalog(admission_tip))
        for name in recorded:
            if name not in binding:
                raise Refused("recorded Long item %s is no longer binding at admission" % name)
            item = binding[name]
            require_definition(self.definitions.setdefault(name, item), item)
            self.provenance.setdefault(name, []).append(
                {"admission": admission, "parent": base, "commit": boundary, "paths": [],
                 "source": "recorded deferral"})

    def aggregate(self, base, tip, admission=None, *, candidate_only=False):
        registries = (tip,) if candidate_only else (base, tip)
        self._select(mergeflow.changed_paths(base, tip), registries, admission, base, tip)

    def include(self, other):
        for name, definition in other.definitions.items():
            require_definition(self.definitions.setdefault(name, definition), definition)
            for record in other.provenance[name]:
                if record not in self.provenance.setdefault(name, []):
                    self.provenance[name].append(record)

    def items(self, tip, names=None):
        binding = longev.binding_items(self.catalog(tip))
        names = self.definitions.keys() if names is None else names
        for name in sorted(names):
            require_definition(self.definitions[name], binding.get(name))
        return [item for name, item in binding.items() if name in names]

    def validate_history(self, base, tip):
        """Once binding, a selected ID must keep its definition across intervening commits."""
        seen = set()
        for revision in [base] + [commit for _, commit in linear_commits(base, tip)]:
            binding = longev.binding_items(self.catalog(revision))
            seen.update(self.definitions.keys() & binding.keys())
            for name in sorted(seen):
                require_definition(self.definitions[name], binding.get(name))


def item_ids(items):
    return [item["id"] for item in items]


def obligation_fields(mode, items, provenance):
    return {"long_obligations": items, "long_provenance": provenance,
            "obligation_state": ("deferred" if mode == "integrate-dev" else "passed") if items else "none"}


def transition(frozen, advanced):
    return {"mode": frozen["mode"], "target_ref": frozen["target_ref"],
            "state": "fast-forwarded" if advanced else "not advanced",
            "from": frozen["main"], "to": frozen["candidate"]}


def ref_message(digest):
    return "sigrelay merge " + digest


def prepare_outcome(final, frozen, digest):
    result = transition(frozen, False)
    result.update(state="prepared", at=common.utc_now(), record_sha384=digest)
    evstore.outcome(final, result)


def write_reconciled(folder, result):
    temp = "outcome.json.tmp"
    fd = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=folder)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            json.dump(result, handle, indent=2, sort_keys=True)
            handle.write("\n")
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(temp, "outcome.json", src_dir_fd=folder, dst_dir_fd=folder)
        os.fsync(folder)
    finally:
        try:
            os.unlink(temp, dir_fd=folder)
        except FileNotFoundError:
            pass


def outcome_temps(folder):
    return [name for name in os.listdir(folder)
            if name == "outcome.json.tmp" or re.fullmatch(r"\.outcome-[0-9a-f]{32}", name)]


def discard_outcome_temps(folder, temp_names):
    for name in temp_names:
        info = os.stat(name, dir_fd=folder, follow_symlinks=False)
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_uid != os.geteuid():
            raise Refused("unsafe interrupted outcome temporary file")
    for name in temp_names:
        os.unlink(name, dir_fd=folder)
    if temp_names:
        os.fsync(folder)


def reconcile(record_id):
    """Finalize a prepared outcome only with a matching durable ref-transaction witness."""
    if not RECORD_ID.fullmatch(record_id):
        raise Refused("invalid reconciliation record ID")
    main = mergeflow._rev(MAIN)
    store = pinned_store(main)
    with fileio.directory(store, "merges/" + record_id) as folder:
        record, digest = json_receipt(folder, "merge-record.json")
        outcome, _ = json_receipt(folder, "outcome.json", 256 * 1024)
        mode, target = record.get("mode"), record.get("target_ref")
        base, tip = record.get("reviewed_base"), record.get("candidate")
        if ({"integrate-dev": DEV, "promote-dev": MAIN, "merge-main": MAIN}.get(mode) != target
                or target not in (MAIN, DEV)
                or not all(isinstance(pin, str) and SHA.fullmatch(pin) for pin in (base, tip))
                or base == tip or not record_id.endswith("-" + tip[:12])
                or record.get("tree") != tree(tip) or not mergeflow._ancestor(base, tip)):
            raise Refused("record does not describe a supported fast-forward")
        frozen = {"mode": mode, "target_ref": target, "main": base, "candidate": tip}
        expected = transition(frozen, True)
        if (outcome.get("record_sha384") != digest
                or any(outcome.get(key) != value for key, value in expected.items() if key != "state")):
            raise Refused("outcome does not bind the exact merge record")
        if target == DEV and admission_anchors().get(record_id) != (tip, digest):
            raise Refused("dev is missing the exact prepared ref-transaction witness")
        completed = outcome.get("state") == "fast-forwarded" and type(outcome.get("exit")) is int and outcome["exit"] == 0
        temp_names = outcome_temps(folder)
        if completed and not temp_names:
            return
        if not completed and outcome.get("state") != "prepared":
            raise Refused("reconciliation requires a prepared outcome")
        if target == MAIN:
            witness = common.git("reflog", "show", "-1", "--format=%H%x09%gs", target).strip()
            if witness != tip + "\t" + ref_message(digest) or mergeflow._rev(target) != tip:
                raise Refused("target is missing the exact prepared ref-transaction witness")
        discard_outcome_temps(folder, temp_names)
        if completed:
            return
        expected.update(record_sha384=digest, exit=0, at=common.utc_now(), reconciled=True)
        if target == MAIN:
            expected.update(main="fast-forwarded", recorded_main=base, candidate=tip, main_actual=tip)
        write_reconciled(folder, expected)


def finish(final, frozen, advanced, code=0, cleanup_failure=None, record_sha384=None):
    """Preserve the accepted transition independently of cleanup status."""
    result = transition(frozen, advanced)
    result.update(at=common.utc_now(), exit=0 if advanced else code,
                  cleanup_failure=cleanup_failure, record_sha384=record_sha384)
    if frozen["target_ref"] == MAIN:
        result.update(main=result["state"], recorded_main=frozen["main"], candidate=frozen["candidate"],
                      main_actual=mergeflow._rev(MAIN))
    evstore.outcome(final, result)


def json_receipt(folder, name, limit=evbundle.MAX_RECORD_BYTES):
    raw = fileio.read(folder, name, limit)
    record = json.loads(raw)
    if not isinstance(record, dict):
        raise Refused("dev receipt must contain a JSON object")
    return record, common.sha384_bytes(raw)


def record_digest(path):
    parent, name = os.path.split(path)
    return common.sha384_bytes(fileio.read(parent, name, evbundle.MAX_RECORD_BYTES))


def checked_bytes(files, rel, digest, data):
    if not evbundle.safe_rel(rel) or files.get(rel) != {"sha384": digest, "bytes": len(data)} \
            or common.sha384_bytes(data) != digest:
        raise Refused("dev receipt hash or manifest mismatch")
    return data


def archived_notes(folder, record):
    notes, seen = [], set()
    for ref in record["review_notes"]:
        rel = ref["file"]
        if not evbundle.safe_rel(rel) or not rel.startswith("reviews/") or rel in seen:
            raise Refused("missing, unsafe or repeated archived review notes")
        seen.add(rel)
        data = fileio.read(folder, rel, mergeflow.MAX_REVIEW_BYTES)
        checked_bytes(record["files"], rel, ref["sha384"], data)
        notes.append((rel, data))
    if not notes:
        raise Refused("missing archived review notes")
    return notes


def archived_gates(folder, record, frozen):
    checks, files = record["checks"], record["files"]
    if "long" in checks:
        raise Refused("a dev admission cannot claim Long passed")
    base, candidate = frozen["main"], frozen["candidate"]
    _, catalog, digests, policy = mergeflow.catalog_transition(base, candidate)
    life = lifecycle.load(sources.Source(candidate))
    paths = mergeflow.changed_paths(base, candidate)
    for tier in ("fast", "full"):
        check = checks[tier]
        rel = check["record"]
        if check["result"] != "pass" or not evbundle.safe_rel(rel) or not rel.startswith("checks/" + tier + "/"):
            raise Refused("missing archived passing " + tier + " check")
        bundle = mergeflow.load_bundle(rel, root=folder)
        checked_bytes(files, rel, check["record_sha384"], bundle.record_bytes)
        for name, data in bundle.files.items():
            report = str(Path(rel).parent / bundle.dir_name / name)
            checked_bytes(files, report, files[report]["sha384"], data)
        mergeflow.verify_tier(bundle, frozen, tier, 0, digests, testsrun.items_for(tier, catalog), paths, policy,
                              life=life)


def verified_member(base, candidate, note_bytes):
    frozen = {"main": base, "candidate": candidate}
    summary, paths = mergeflow.review_step(frozen, note_bytes)
    patterns = reviews.load_patterns(text=common.git("show", base + ":gates/review-paths.txt"))
    protected = bool(reviews.sensitive(mergeflow._touched_paths(base, candidate), patterns))
    authors = set()
    if protected:
        notes = [reviews.parse_note(data.decode("utf-8")) for _, data in note_bytes]
        authors = {note["author_family"] for note in notes}
        cross = {n["author_family"] for n in notes if n["reviewer_family"] != n["author_family"]}
        for author in sorted(authors - cross):
            raise Refused("protected dev admission lacks cross-family review for " + author)
    return summary, paths, authors


def review_dev(frozen, notes):
    summary, paths, _ = verified_member(frozen["main"], frozen["candidate"], notes)
    return summary, paths


def read_admission(store, merges, supplied, base, anchors):
    path = Path(os.path.abspath(supplied))
    folder = path.parent
    if path.name != "merge-record.json" or folder.parent != Path(store) / "merges" \
            or not RECORD_ID.fullmatch(folder.name):
        raise Refused("admission must name a merge record in the pinned store")
    with fileio.directory(merges, folder.name) as descriptor:
        record, digest = json_receipt(descriptor, "merge-record.json")
        outcome, _ = json_receipt(descriptor, "outcome.json", 256 * 1024)
        candidate = record["candidate"]
        if not isinstance(candidate, str) or not SHA.fullmatch(candidate):
            raise Refused("invalid candidate in admission")
        if anchors.get(folder.name) != (candidate, digest):
            raise Refused("admission does not match its local checkpoint")
        frozen = {"mode": "integrate-dev", "target_ref": DEV, "candidate": candidate,
                  "tree": tree(candidate), "main": base}
        expected = transition(frozen, True)
        if (not folder.name.endswith("-" + candidate[:12])
                or record["reviewed_base"] != base or record["tree"] != frozen["tree"]
                or record.get("mode") != expected["mode"] or record.get("target_ref") != expected["target_ref"]
                or any(outcome.get(key) != value for key, value in expected.items())
                or type(outcome.get("exit")) is not int or outcome["exit"] != 0
                or outcome.get("record_sha384") != digest):
            raise Refused("admission outcome does not prove the frozen dev transition")
        linear_commits(base, candidate)
        archived_gates(descriptor, record, frozen)
        notes = archived_notes(descriptor, record)
        return record, notes, {"id": folder.name, "sha384": digest, "from": base, "to": candidate}


def admission_members(record, notes, base):
    """Expand a single admission or the exact member partitions of a dev train."""
    tip = record["candidate"]
    if "train" not in record:
        yield base, tip, notes, record["long_obligations"]
        return
    train = record["train"]
    members = train["members"]
    if (len(members) < 2 or train["tested_tip"] != tip or train["tested_tree"] != record["tree"]
            or train["base"] != base or train["long_union"] != record["long_obligations"]):
        raise Refused("invalid dev train admission header")
    offset, cursor = 0, base
    for member in members:
        count = member["note_count"]
        if (type(count) is not int or count < 1 or offset + count > len(notes)
                or member["pred"] != cursor or not SHA.fullmatch(member["boundary"])
                or member["tree"] != tree(member["boundary"])):
            raise Refused("invalid dev train admission member")
        landed = [commit for _, commit in linear_commits(cursor, member["boundary"])]
        if [entry["landed"] for entry in member["commit_map"]] != landed:
            raise Refused("dev train member commit map differs from its frozen boundary")
        end = offset + count
        yield cursor, member["boundary"], notes[offset:end], member["long_obligations"]
        offset, cursor = end, member["boundary"]
    if offset != len(notes) or cursor != tip:
        raise Refused("dev train members do not cover the frozen tip and all notes")


def note_drift(drift, admission, boundary, recorded, expected, scope="member"):
    if not isinstance(recorded, list) or any(not isinstance(i, str) for i in recorded):
        raise Refused("admission has invalid recorded Long IDs")
    if set(recorded) != set(expected):
        drift.append({"admission": admission, "boundary": boundary, "scope": scope,
                      "recorded_only": sorted(set(recorded) - set(expected)),
                      "recomputed_only": sorted(set(expected) - set(recorded))})


def verify_admissions(frozen, paths, store):
    """Validate successful receipts in order and recompute each admission's deferrals."""
    cursor, tip = frozen["main"], frozen["candidate"]
    receipts, protected_authors, plan, drift = [], set(), LongPlan(), []
    if not paths or len(paths) != len(set(paths)):
        raise Refused("promotion needs unique, ordered admission receipts")
    try:
        anchors = admission_anchors()
        with fileio.directory(store, "merges") as merges:
            for path in paths:
                record, notes, receipt = read_admission(store, merges, path, cursor, anchors)
                admission_tip = record["candidate"]
                archived, recomputed = LongPlan(), LongPlan()
                for base, boundary, member_notes, deferred in admission_members(record, notes, cursor):
                    if "train" in record:
                        mergeflow.catalog_transition(base, boundary)
                    _, _, authors = verified_member(base, boundary, member_notes)
                    protected_authors.update(authors)
                    expected = recomputed.member(base, boundary, admission_tip, receipt["id"])
                    note_drift(drift, receipt["id"], boundary, deferred, item_ids(expected))
                    archived.record_deferrals(deferred, base, boundary, admission_tip, receipt["id"])
                    plan.member(base, boundary, tip, receipt["id"])
                recomputed.aggregate(cursor, admission_tip, receipt["id"])
                archived.include(recomputed)
                recorded = record["long_obligations"]
                note_drift(drift, receipt["id"], admission_tip, recorded, item_ids(recomputed.items(admission_tip)),
                           scope="admission")
                state = "deferred" if recorded else "none"
                if record["obligation_state"] != state:
                    raise Refused("admission receipt has an invalid Long obligation state")
                archived.record_deferrals(recorded, cursor, admission_tip, admission_tip, receipt["id"])
                archived.validate_history(cursor, admission_tip)
                plan.include(archived)
                receipts.append(receipt)
                cursor = admission_tip
        if cursor != tip:
            raise Refused("admission receipts do not cover the frozen dev tip")
        plan.aggregate(frozen["main"], tip)
        plan.validate_history(frozen["main"], tip)
        return plan.items(tip), plan.provenance, receipts, protected_authors, drift
    except (OSError, ValueError, TypeError, KeyError, common.GitError) as err:
        raise Refused("could not validate the frozen admission ledger (%s)" % type(err).__name__) from err


def review_promotion(frozen, notes, receipts, protected_authors):
    """Require exact aggregate approval, ordered receipt references and family coverage."""
    candidate, base = frozen["candidate"], frozen["main"]
    expected = ["admission_ids: " + " ".join(receipt["id"] for receipt in receipts)]
    reviewers = set()
    for path, data in notes:
        text = data.decode("utf-8")
        parts = re.split(r"\n[ \t]*\n", text.replace("\r\n", "\n"), maxsplit=1)
        header, body = parts if len(parts) == 2 else (parts[0], "")
        try:
            note = reviews.parse_note(header)
        except ValueError as err:
            raise Refused("invalid promotion review note: " + path) from err
        if reviews.check_note(note, candidate, base):
            raise Refused("promotion review must approve the exact frozen main and dev pins: " + path)
        references = [line.strip() for line in body.splitlines() if line.strip().startswith("admission_ids:")]
        if references != expected:
            raise Refused("promotion review must name the ordered admission IDs: " + path)
        reviewers.add(note["reviewer_family"])
    for author in sorted(protected_authors):
        if not reviewers - {author}:
            raise Refused("promotion has no aggregate cross-family reviewer for protected " + author + " changes")
    summary, paths = mergeflow.review_step(frozen, notes)
    summary["protected_author_families"] = sorted(protected_authors)
    return summary, paths


def failure_receipt(args, state, retained):
    """Hold all intake until reviewed classification establishes an item-specific cause."""
    path = os.environ.get("SIGRELAY_PROMOTION_FAILURE_RECEIPT")
    if not path:
        return
    failed = state.get("gate_failure")
    details = {"from": args.expect_main, "to": args.expect_dev, "tier": failed.tier if failed else None,
               "failed_item": None, "global": True, "evidence": retained,
               "obligation_state": "failed" if failed and failed.tier == "long" else None,
               "diagnostic_item": failed.diagnostic_item if failed else None,
               "unstarted": failed.unstarted if failed else [],
               "long_provenance": state.get("long_provenance", {}).get(
                   failed.diagnostic_item if failed else None, [])}
    common.write_json(path, details)
    common.fsync_file(path)
    common.fsync_dir(os.path.dirname(os.path.abspath(path)))


def store(store_root, freeze, review_summary, notes, bundles, long_ids, commands, config, long_provenance, **fields):
    """Step 4: stage the exact validated bundle bytes, scan them, record hashes, fsync, rename atomically."""
    staging, final = evstore.stage(store_root, freeze)
    try:
        evstore.add_bundles(staging, bundles)
        note_refs = evstore.add_notes(staging, notes)
        scan = evstore.scan_staging(staging, config)
    except BaseException:
        shutil.rmtree(staging, ignore_errors=True)
        raise
    record = {"process": "6.1", "created": common.utc_now(), "candidate": freeze["candidate"],
              "tree": freeze["tree"], "reviewed_base": freeze["main"], "branch": freeze["branch"],
              "preparation": freeze["action"], "review": review_summary, "review_notes": note_refs,
              "commands": commands, "checks": mergeflow.summarize(bundles),
              "disclosure_scan": scan, "status": "stored before the target update; see outcome.json",
              "mode": freeze["mode"], "target_ref": freeze["target_ref"],
              **obligation_fields(freeze["mode"], long_ids, long_provenance), **fields}
    try:
        return evstore.finalize(staging, final, record), final
    finally:
        shutil.rmtree(staging, ignore_errors=True)
