"""Evidence store writes for scripts/merge (process 6.1 step 4, 9.1).

The whole evidence set (check records, their report folders with raw logs and scanner
reports, and the exact review-note bytes that were verified) is copied into a staging
folder inside the store before the temporary worktree goes away. The staged files are
scanned with gitleaks (redacted); any finding refuses the merge as a suspected
disclosure and the staging folder is deleted. Then every file is hashed into the merge
record, files and folders are fsynced, and the staging folder is renamed atomically to
its final name and the parent folders fsynced. Only then may main move.
"""

import os
import shutil
import tempfile

from . import common, secrets


class StoreError(Exception):
    pass


def _unique(name, taken):
    base, n = name, 2
    while name in taken:
        name = "%s-%d" % (base, n)
        n += 1
    taken.add(name)
    return name


def merges_directory(store_root):
    """The backup reader expects a real merges directory directly below the store."""
    merges = os.path.join(os.path.realpath(store_root), "merges")
    if os.path.realpath(merges) != merges or not os.path.isdir(merges):
        raise StoreError("merges must be a real directory inside the evidence store")
    return merges


def stage(store_root, freeze):
    merges = os.path.join(os.path.realpath(store_root), "merges")
    if os.path.realpath(merges) != merges:
        raise StoreError("merges must be a real directory inside the evidence store")
    os.makedirs(merges, exist_ok=True)
    merges_directory(store_root)
    final = "%s-%s" % (common.utc_now().replace(":", ""), freeze["candidate"][:12])
    staging = os.path.join(merges, ".staging-" + final)
    os.makedirs(staging)
    return staging, os.path.join(merges, final)


def add_tree(staging, label, src_dir):
    """Copy a folder (a check record's report folder) into staging/checks/<label>/."""
    dest = os.path.join(staging, "checks", label)
    shutil.copytree(src_dir, dest)


def add_bytes(staging, rel, data):
    path = os.path.join(staging, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as handle:
        handle.write(data)


def add_bundles(staging, bundles):
    """{tier: evbundle.Bundle}: the exact validated record bytes and report folder files."""
    for tier, bundle in bundles.items():
        add_bytes(staging, os.path.join("checks", tier, bundle.record_name), bundle.record_bytes)
        for rel, data in sorted(bundle.files.items()):
            add_bytes(staging, os.path.join("checks", tier, bundle.dir_name, rel), data)


def add_notes(staging, notes):
    """notes: [(original path, verified bytes)]. Stored under unique names, exact bytes."""
    taken, refs = set(), []
    for index, (path, data) in enumerate(notes):
        name = _unique("%02d-%s-%s" % (index + 1, common.sha384_bytes(data)[:12], os.path.basename(path)), taken)
        add_bytes(staging, os.path.join("reviews", name), data)
        refs.append({"given_path": path, "file": "reviews/" + name, "sha384": common.sha384_bytes(data)})
    return refs


def disclosure_scan(staging, config, report_path):
    result = secrets.scan("dir", report_path, folder=staging, config=config)
    if result.status != "pass":
        shutil.rmtree(staging, ignore_errors=True)
        raise StoreError("suspected disclosure: the secret scan of the evidence set did not pass (%s); nothing "
                         "was stored" % result.summary)
    return {"result": result.status, "files_scanned_by": "gitleaks dir (redacted)", "summary": result.summary}


def scan_staging(staging, config):
    """disclosure_scan with its report in a temporary folder outside the store."""
    scan_dir = tempfile.mkdtemp(prefix="sigrelay-merge-scan-")
    try:
        return disclosure_scan(staging, config, os.path.join(scan_dir, "scan.json"))
    finally:
        shutil.rmtree(scan_dir, ignore_errors=True)


def inventory(staging):
    files = {}
    for folder, _, names in os.walk(staging):
        for name in names:
            path = os.path.join(folder, name)
            rel = os.path.relpath(path, staging)
            files[rel] = {"sha384": common.sha384_file(path), "bytes": os.path.getsize(path)}
    return dict(sorted(files.items()))


def finalize(staging, final, record):
    """Write the record, fsync everything, rename atomically, fsync parents."""
    merges_directory(os.path.dirname(os.path.dirname(final)))
    if os.path.exists(final):
        raise StoreError("evidence folder %s already exists" % final)
    record["files"] = inventory(staging)
    common.write_json(os.path.join(staging, "merge-record.json"), record)
    for folder, dirs, names in os.walk(staging, topdown=False):
        for name in names:
            common.fsync_file(os.path.join(folder, name))
        common.fsync_dir(folder)
    os.rename(staging, final)
    common.fsync_dir(os.path.dirname(final))
    common.fsync_dir(os.path.dirname(os.path.dirname(final)))
    return os.path.join(final, "merge-record.json")


def require_final_record(store_root, final):
    record = os.path.join(final, "merge-record.json")
    if (os.path.dirname(final) != merges_directory(store_root) or os.path.realpath(final) != final
            or os.path.realpath(record) != record or not os.path.isfile(record)):
        raise StoreError("finalized record is no longer inside the evidence store")


def outcome(final, data):
    path = os.path.join(final, "outcome.json")
    common.write_json(path, data)
    common.fsync_file(path)
    common.fsync_dir(final)
    return path
