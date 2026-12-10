"""Shared path-trigger matching for Fast selection and Long merge obligations."""
import os
import unicodedata

from . import common


def path_key(path):
    return unicodedata.normalize("NFC", unicodedata.normalize("NFC", path).casefold())


def matches(item, paths, machinery=(), workspace=False):
    """Whether a changed path triggers `item`: its own `paths`, the defining machinery, and (for Long obligations)
    its whole Cargo workspace unless the item sets `trigger_workspace = false` (META042 C7b SOL-07: the workspace then
    only names the Cargo working directory, and the item's `paths` alone select it)."""
    triggers = tuple(item.get("paths", [])) + tuple(machinery)
    if workspace and item.get("workspace") and item.get("trigger_workspace", True):
        triggers += (item["workspace"].rstrip("/") + "/",)
    keys = tuple(path_key(trigger) for trigger in triggers)
    return any(path_key(path).startswith(keys) for path in paths)


def resolve_base():
    """Resolve the same comparison base used by Fast path selection."""
    refs = [os.environ["SIGRELAY_CHECK_BASE"]] if os.environ.get("SIGRELAY_CHECK_BASE") else ["main", "origin/main"]
    for ref in refs:
        try:
            base = common.git("merge-base", ref, "HEAD").strip()
            if base:
                return base
        except common.GitError:
            continue
    return None


def paths_from_base(base):
    """Committed branch delta plus index/worktree/untracked paths; missing base fails closed."""
    if not base:
        return None
    try:
        diff = ("diff", "--name-only", "--no-renames", "-z")
        committed = common.git(*diff, base, "HEAD")
        staged = common.git(*diff, "--cached", "HEAD")
        unstaged = common.git(*diff)
        untracked = common.git("ls-files", "--others", "--exclude-standard", "-z")
        return sorted(set((committed + staged + unstaged + untracked).split("\0")) - {""})
    except common.GitError:
        return None  # No reliable comparison: run every conditional item.


def changed_paths():
    return paths_from_base(resolve_base())
