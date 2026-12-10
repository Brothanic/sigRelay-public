"""Check-record evidence bundles (process 6.1 steps 2 and 4, 9.1).

A bundle is one scripts/check JSON record plus its report folder (`<record>.d/`: raw
logs and scanner reports). scripts/merge reads every bundle exactly once into memory,
validates those bytes and stores the same bytes; nothing is reopened later. A record
that names no report folder, a missing folder, a symlink or other non-regular entry, an
unsafe referenced path, a missing referenced file or a hash mismatch is refused.
Merge-produced and supplied (--long-evidence) bundles get the same treatment.
"""

import json
import os
import posixpath
import stat

from . import common, fileio


class BundleError(Exception):
    pass


class Bundle(object):
    def __init__(self, record_name, record_bytes, dir_name, files):
        self.record_name, self.record_bytes = record_name, record_bytes
        self.dir_name, self.files = dir_name, files
        try:
            self.record = json.loads(record_bytes.decode("utf-8"))
        except ValueError:
            raise BundleError("evidence record %s is not valid JSON" % record_name)
        if not isinstance(self.record, dict):
            raise BundleError("evidence record %s is not a JSON object" % record_name)


def safe_rel(rel):
    """A normalized relative POSIX path inside the bundle (no absolute, `..` or empty parts)."""
    return isinstance(rel, str) and bool(rel) and not rel.startswith("/") and "\\" not in rel and \
        posixpath.normpath(rel) == rel and not rel.startswith("../") and rel not in (".", "..")


MAX_RECORD_BYTES = 64 * 1024 * 1024
MAX_REPORT_BYTES = 256 * 1024 * 1024
MAX_BUNDLE_BYTES = 1024 * 1024 * 1024


def _read_folder(folder, expected):
    files, remaining = {}, MAX_BUNDLE_BYTES

    def walk(directory, relative=""):
        nonlocal remaining
        for name in sorted(os.listdir(directory)):
            mode = os.stat(name, dir_fd=directory, follow_symlinks=False).st_mode
            rel = relative + name
            if stat.S_ISDIR(mode):
                with fileio.directory(directory, name) as child:
                    walk(child, rel + "/")
            elif stat.S_ISREG(mode) and len(files) < 10000:
                data = fileio.read(directory, name, min(remaining, MAX_REPORT_BYTES))
                remaining -= len(data)
                files[rel] = data
            else:
                raise BundleError("report folder has a link, special file or too many files")

    try:
        with fileio.directory(folder, expected) as report:
            walk(report)
    except FileNotFoundError as err:
        raise BundleError("report folder %s is missing (the evidence bundle is incomplete)" % expected) from err
    return files


def load(log_path, root=None):
    """Read the record and report folder under the same pinned parent directory."""
    if root is None:
        # Legacy Long evidence can be supplied under a caller-selected directory.
        parent, name = os.path.split(os.path.abspath(log_path))
        root, log_path = os.path.realpath(parent), name
    if not safe_rel(log_path):
        raise BundleError("unsafe check record path")
    parent, name = posixpath.split(log_path)
    expected = os.path.splitext(name)[0] + ".d"
    with fileio.directory(root, parent or None) as folder:
        try:
            data = fileio.read(folder, name, MAX_RECORD_BYTES)
        except (FileNotFoundError, fileio.NotRegular) as err:
            raise BundleError("evidence record %s is missing or not a regular file" % name) from err
        bundle = Bundle(name, data, expected, {})
        if bundle.record.get("report_dir") != expected:
            raise BundleError("record %s names report folder %r, expected %r" % (
                bundle.record_name, bundle.record.get("report_dir"), expected))
        bundle.files = _read_folder(folder, expected)
    return bundle


def references(record):
    """[(relative path, sha384 or None)] of every raw log and report the record names."""
    refs = []

    def walk(value):
        if isinstance(value, dict):
            raw = value.get("raw_log")
            if isinstance(raw, dict):
                refs.append((raw.get("file"), raw.get("sha384")))
            for item in value.values():
                walk(item)
        elif isinstance(value, list):
            for item in value:
                walk(item)

    for check in record.get("checks") or []:
        details = check.get("details") if isinstance(check, dict) else None
        if isinstance(details, dict) and "report" in details:
            refs.append((details.get("report"), details.get("report_sha384")))
        walk(details)
    return refs


def problems(bundle):
    """Problems that make the bundle incomplete or inconsistent with its record."""
    out = []
    for rel, digest in references(bundle.record):
        if not safe_rel(rel):
            out.append("unsafe or missing evidence path in the record: %r" % (rel,))
        elif rel not in bundle.files:
            out.append("referenced evidence file is missing from the bundle: %s" % rel)
        elif digest is not None and common.sha384_bytes(bundle.files[rel]) != digest:
            out.append("evidence file does not match its recorded SHA-384: %s" % rel)
    return out
