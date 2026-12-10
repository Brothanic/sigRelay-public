"""Read repository files from the working tree, the index, or a commit."""

import os
import stat

from . import common, fileio

MAX_TREE_BYTES = 64 * 1024 * 1024
REGULAR = frozenset(("100644", "100755"))


class Source(object):
    """mode: 'tree' (tracked + untracked-not-ignored files), 'index', or a commit id."""

    def __init__(self, mode="tree", root=None):
        self.mode = mode
        self.root = root or common.ROOT

    def entries(self):
        """Git modes and names, including entries without regular file content."""
        if self.mode in ("index", "tree"):
            out = common.git("ls-files", "-z", "--stage", cwd=self.root)
        else:
            out = common.git("ls-tree", "-r", "-z", self.mode, cwd=self.root)
        entries = set()
        for row in filter(None, out.split("\0")):
            metadata, path = row.split("\t", 1)
            fields = metadata.split()
            mode = "unmerged" if self.mode in ("index", "tree") and fields[2] != "0" else fields[0]
            entries.add((mode, path))
        if self.mode == "tree":
            out = common.git("ls-files", "-z", "--others", "--exclude-standard", cwd=self.root)
            names = {path for _, path in entries} | set(filter(None, out.split("\0")))
            for path in names:
                mode = self.tree_mode(path)
                if mode:
                    entries.add((mode, path))
        return sorted(entries)

    def tree_mode(self, path):
        """Classify a filesystem entry without following a symbolic link."""
        root = os.path.realpath(self.root)
        full = os.path.join(root, path)
        try:
            mode = os.lstat(full).st_mode if os.path.realpath(os.path.dirname(full)) == os.path.dirname(full) else None
        except (FileNotFoundError, NotADirectoryError):
            return None
        if mode is not None and stat.S_ISREG(mode):
            return "100755" if mode & 0o111 else "100644"
        return "120000" if mode is None or stat.S_ISLNK(mode) else "other"

    def paths(self):
        return sorted({path for mode, path in self.entries() if mode in REGULAR and
                       (self.mode != "tree" or self.tree_mode(path) in REGULAR)})

    def link_target(self, path):
        if self.mode == "tree":
            parent, name = os.path.split(path)
            try:
                with fileio.directory(os.path.realpath(self.root), parent or None) as folder:
                    return os.readlink(os.fsencode(name), dir_fd=folder)
            except OSError:
                return None
        return self.read(path)  # Git stores the literal link target as a blob.

    def read_tree(self, path, limit=MAX_TREE_BYTES, *, prefix=False):
        """Read a regular working-tree file under the canonical Git root."""
        return fileio.read(os.path.realpath(self.root), path, limit, prefix=prefix)

    def read(self, path):
        """Bytes of one file, or None when it does not exist in this source."""
        if self.mode == "tree":
            try:
                return self.read_tree(path)
            except (FileNotFoundError, NotADirectoryError, fileio.NotRegular):
                return None
        spec = (":" if self.mode == "index" else self.mode + ":") + path
        code, out, _, _ = common.run(["git", "cat-file", "blob", spec], cwd=self.root)
        return out if code == 0 else None

    def read_many(self, paths):
        """Yield (path, bytes) for each path."""
        if self.mode == "tree":
            with fileio.directory(os.path.realpath(self.root)) as root:
                for path in paths:
                    try:
                        data = fileio.read(root, path, MAX_TREE_BYTES)
                    except OSError as err:
                        raise common.GitError("could not read bounded regular working-tree input") from err
                    yield path, data
            return
        paths = list(paths)
        prefix = ":" if self.mode == "index" else self.mode + ":"
        code, out, _, _ = common.run(["git", "cat-file", "--batch"], cwd=self.root,
                                     input_bytes="".join(prefix + p + "\n" for p in paths).encode())
        if code != 0:
            raise common.GitError("git cat-file batch failed (exit %d)" % code)
        offset = 0
        for path in paths:
            end = out.index(b"\n", offset)
            header = out[offset:end].split()
            offset = end + 1
            if len(header) < 3 or header[1] != b"blob":
                yield path, b""
                continue
            size = int(header[2])
            if len(out) < offset + size + 1:
                raise common.GitError("git cat-file batch truncated")
            yield path, out[offset:offset + size]
            offset += size + 1
