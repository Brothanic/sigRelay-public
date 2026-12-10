"""Path policy (process 2.2): what is never committed.

Refuses `.env*` files, app binaries and build outputs, and generated `.bin` evidence.
Released vectors under the reviewed prefixes in gates/path-policy.toml (test-vectors/)
are allowed `.bin` data. Decisions use the path first; only a path that passes is
sniffed for executable magic bytes, so a forbidden name such as `.env.local` is never
read. Existing tracked violations are cleanup debt, listed by exact path in
gates/path-debt.txt; the list may only shrink, and a listed path that no longer exists
must be removed from it.
"""

import os
import posixpath
import re

from . import common, pathtriggers, sources, tomlmini

POLICY = "gates/path-policy.toml"
DEBT = "gates/path-debt.txt"
_MAGIC = (b"\x7fELF", b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe", b"\xfe\xed\xfa\xcf", b"\xfe\xed\xfa\xce",
          b"\xca\xfe\xba\xbe", b"\x00asm")

_ARCHIVE_MAGIC = (b"PK\x03\x04", b"PK\x05\x06", b"PK\x07\x08", b"\x1f\x8b",
                  b"BZh", b"\xfd7zXZ\x00", b"7z\xbc\xaf\x27\x1c", b"\x28\xb5\x2f\xfd", b"Rar!",
                  b"MSCF", b"!<arch>\n", b"LZIP", b"\x04\x22\x4d\x18", b"\x1f\x9d", b"\xed\xab\xee\xdb")
_ARCHIVE_MAGIC += tuple(bytes((value, 0x2a, 0x4d, 0x18)) for value in range(0x50, 0x60))
_ARCHIVE_EXT = {".zip", ".gz", ".tgz", ".bz2", ".tbz2", ".xz", ".txz", ".tar", ".7z",
                ".zst", ".rar", ".lz", ".lz4", ".sz", ".br", ".minlz", ".crate"}
_HEADER_BYTES = 262  # Include the ustar marker at byte 257.


def load_policy(text):
    data = tomlmini.loads(text)
    forbid = data.get("forbid", {})
    allowed = {row["path"]: row["reason"] for row in data.get("allowed", [])}
    if any(not r for r in allowed.values()):
        raise ValueError("path-policy.toml: every [[allowed]] needs a reason")
    archives = {}
    for row in data.get("archive", []):
        path, digest = row.get("path"), row.get("sha384")
        if not path or path in archives or not re.fullmatch(r"[0-9a-f]{96}", digest or "") or not row.get("reason"):
            raise ValueError("path-policy.toml: each reviewed archive needs an exact path, SHA-384 and reason")
        archives[path] = digest
    return {"archives": archives, "extensions": tuple(e.lower() for e in forbid.get("extensions", [])),
            "dirs": {pathtriggers.path_key(p) for p in forbid.get("dirs", [])},
            "dir_suffixes": tuple(pathtriggers.path_key(p) for p in forbid.get("dir_suffixes", [])),
            "bin_allowed": tuple(forbid.get("bin_allowed_prefixes", [])), "allowed": allowed}


def load_debt(text):
    """gates/path-debt.txt: `dir/` header lines followed by indented file names."""
    paths, folder = set(), None
    for line in text.splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if not line.startswith(" "):
            if not line.endswith("/"):
                raise ValueError("path-debt.txt: folder lines end with '/': %r" % line)
            folder = line
        elif folder is None:
            raise ValueError("path-debt.txt: file name before any folder line")
        else:
            paths.add(folder + line.strip() if folder != "./" else line.strip())
    return paths


def path_reason(path, policy):
    """Why a path is forbidden by name, or None."""
    parts = pathtriggers.path_key(path).split("/")
    name = parts[-1]
    if protected_name(path):
        return ".env file or directory"
    for part in parts[:-1]:
        if part in policy["dirs"] or part.endswith(policy["dir_suffixes"]):
            return "build output or app bundle folder %s/" % part
    ext = os.path.splitext(name)[1].lower()
    if ext == ".bin":
        return None if path.startswith(policy["bin_allowed"]) else "generated .bin evidence outside test-vectors/"
    if ext and ext in policy["extensions"]:
        return "binary or build output (%s)" % ext
    return None


def protected_name(path):
    return any(part.startswith(".env") for part in pathtriggers.path_key(path).split("/"))


# Exact reviewed path -> literal target. Links are excluded from content inventories.
SYMLINKS = {}
CANONICAL_ROOTS = {p.casefold(): p for p in ("scripts", "gates", "hooks", ".github", ".cargo", ".gitleaks.toml")}


def entry_reason(mode, path, policy, debt):
    if protected_name(path):
        return ".env file or directory"
    if any(ord(ch) < 32 or ord(ch) == 127 for ch in path):
        return "control character in path"
    root = path.split("/", 1)[0]
    canonical = CANONICAL_ROOTS.get(pathtriggers.path_key(root), root)
    if root != canonical:
        return "noncanonical spelling of protected path %s" % canonical
    if mode == "120000" and path not in SYMLINKS:
        return "symbolic link needs a reviewed exception"
    if mode not in sources.REGULAR and mode != "120000":
        return "unsupported Git or filesystem mode"
    if path not in policy["allowed"] and path not in debt:
        return path_reason(path, policy)
    return None


def collisions(paths):
    """Report ambiguous checkout names, including aliases of directory components."""
    seen, problems = {}, set()
    for path in sorted(set(paths)):
        parts = path.split("/")
        for depth in range(1, len(parts) + 1):
            raw = "/".join(parts[:depth])
            entry = raw, depth == len(parts)
            previous = seen.setdefault(pathtriggers.path_key(raw), entry)
            if previous != entry:
                problems.add((path, "checkout name collides with %s" % previous[0]))
    return sorted(problems)


def name_rules(source, optional=False, entries=None):
    """Read policy files as regular entries only. Synthetic scan roots may omit them."""
    if entries is None:
        entries = source.entries()
    for path in (POLICY, DEBT):
        if any(name == path and mode not in sources.REGULAR for mode, name in entries):
            raise ValueError("path policy requires regular configuration files")
    policy, debt = source.read(POLICY), source.read(DEBT)
    if not optional and (policy is None or debt is None):
        raise ValueError("path policy configuration is missing")
    return load_policy(policy.decode("utf-8") if policy else ""), load_debt(debt.decode("utf-8") if debt else "")


def preflight(source, *, optional=False, name="path-preflight"):
    """Read names and modes before any monitored file content."""
    entries = source.entries()
    policy, debt = name_rules(source, optional, entries)
    found = collisions(path for _, path in entries)
    for mode, path in entries:
        reason = entry_reason(mode, path, policy, debt)
        if reason:
            found.append((path, reason))
    if not found and SYMLINKS:
        regular = set(source.paths()) - {p for mode, p in entries if mode not in sources.REGULAR}
        for mode, path in entries:
            if mode != "120000":
                continue
            target = SYMLINKS[path]
            resolved = posixpath.normpath(posixpath.join(posixpath.dirname(path), target))
            if resolved not in regular or source.link_target(path) != os.fsencode(target):
                found.append((path, "symbolic link must point to its pinned in-tree regular file"))
    return _result(name, found, debt, sorted(debt - {path for _, path in entries}))


def _heads(source, paths):
    """(path, leading bytes) without reading whole files in tree mode."""
    if source.mode == "tree":
        for path in paths:
            try:
                data = source.read_tree(path, _HEADER_BYTES, prefix=True)
            except OSError as err:
                raise common.GitError("could not read regular working-tree header") from err
            yield path, data
        return
    for path, data in source.read_many(paths):
        yield path, data[:_HEADER_BYTES]


def violations(source, paths, policy, debt, sniff_paths=None):
    """[(path, reason)] for paths that break the policy and are neither allowed nor listed debt.

    Names are checked for every path; magic bytes only for sniff_paths (default: all
    paths) that passed the name check.
    """
    out, clean = [], []
    for path in paths:
        if path in policy["allowed"] or path in debt:
            continue
        reason = path_reason(path, policy)
        if reason:
            out.append((path, reason))
        else:
            clean.append(path)
    wanted = set(clean) if sniff_paths is None else set(clean) & set(sniff_paths)
    for path, head in _heads(source, sorted(wanted)):
        if head[:4] in _MAGIC or head.startswith(b"MZ"):
            out.append((path, "executable binary (magic bytes)"))
        elif (head.startswith(_ARCHIVE_MAGIC) or head[257:262] == b"ustar"
              or os.path.splitext(path)[1].lower() in _ARCHIVE_EXT):
            pin = policy["archives"].get(path)
            data = source.read(path) if pin else None
            if data is None or common.sha384_bytes(data) != pin:
                out.append((path, "archive requires a reviewed exact path and SHA-384"))
    return sorted(out)


def check(source, sniff_paths=None, *, name="path-policy"):
    """Result for every path of source (tree, index or commit)."""
    safe = preflight(source, name=name)
    if safe.status == "fail":
        return safe
    policy, debt = name_rules(source)
    every = source.paths()
    found = violations(source, every, policy, debt, sniff_paths)
    return _result(name, found, debt, sorted(debt - set(every)))


def _result(name, found, debt, stale=()):
    problems = ["%s: %s" % (p, r) for p, r in sorted(set(found))]
    problems += ["listed debt no longer exists, remove it from gates/path-debt.txt: %s" % p for p in stale]
    status = "fail" if problems else "pass"
    return common.Result(name, status, "%d problem(s)" % len(problems) if problems else
                         "no forbidden paths (%d listed as cleanup debt)" % len(debt),
                         {"problems": problems[:200], "problem_count": len(problems), "debt_entries": len(debt)})


def debt_transition(old_text, new_text):
    """The debt list may only shrink between an accepted base and a candidate."""
    added = sorted(load_debt(new_text) - load_debt(old_text)) if old_text is not None else []
    return ["path debt added: %s" % p for p in added]
